use prost::Message;
use tract_onnx::pb;
use tract_onnx::prelude::*;

use crate::letterbox::{INPUT_HEIGHT, INPUT_WIDTH, Letterbox};
use crate::{Keypoint, Pose, PoseError};

const KEYPOINTS: usize = 17;
/// SimCC bins per input pixel, as in RTMPose.
const SIMCC_SPLIT_RATIO: f32 = 2.0;
/// Reference pipeline crops a box 1.25 times the image size around it.
const BOX_PADDING: f32 = 1.25;
/// Per-channel RGB mean and standard deviation on the 0..255 scale.
const MEAN: [f32; 3] = [123.675, 116.28, 103.53];
const STD: [f32; 3] = [58.395, 57.12, 57.375];

/// RTMPose-M (256x192, SimCC) loaded as an optimised tract plan with a fixed input shape.
pub struct PoseModel {
    plan: TypedRunnableModel<TypedModel>,
}

impl PoseModel {
    pub fn from_onnx_bytes(bytes: &[u8]) -> Result<Self, PoseError> {
        let mut proto = pb::ModelProto::decode(bytes).map_err(PoseError::model)?;
        if let Some(graph) = proto.graph.as_mut() {
            pin_batch_dim(graph);
        }
        let shape = [1, 3, INPUT_HEIGHT as usize, INPUT_WIDTH as usize];
        let plan = tract_onnx::onnx()
            .model_for_proto_model(&proto)
            .map_err(PoseError::model)?
            .with_input_fact(0, f32::fact(shape).into())
            .map_err(PoseError::model)?
            .into_optimized()
            .map_err(PoseError::model)?
            .into_runnable()
            .map_err(PoseError::model)?;
        Ok(Self { plan })
    }

    /// Estimates one person's pose from an RGBA buffer of `width * height * 4` bytes.
    pub fn estimate(&self, rgba: &[u8], width: u32, height: u32) -> Result<Pose, PoseError> {
        if width == 0 || height == 0 {
            return Err(PoseError::InvalidInput("zero-sized image".into()));
        }
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected {
            return Err(PoseError::InvalidInput(format!(
                "expected {expected} bytes, got {}",
                rgba.len()
            )));
        }

        let (w, h) = (INPUT_WIDTH as usize, INPUT_HEIGHT as usize);
        let letterbox = Letterbox::new(width, height, INPUT_WIDTH, INPUT_HEIGHT, 1.0 / BOX_PADDING);
        let rgb = letterbox.render(rgba, width, height);
        // Reorder HWC to CHW and normalise each channel.
        let plane = w * h;
        let mut chw = vec![0.0f32; 3 * plane];
        let (pixels, _) = rgb.as_chunks::<3>();
        for (i, px) in pixels.iter().enumerate() {
            for c in 0..3 {
                chw[c * plane + i] = (px[c] - MEAN[c]) / STD[c];
            }
        }
        let input = Tensor::from_shape(&[1, 3, h, w], &chw).map_err(PoseError::model)?;
        let outputs = self
            .plan
            .run(tvec!(input.into()))
            .map_err(PoseError::model)?;

        let simcc_x = flatten(&outputs[0])?;
        let simcc_y = flatten(&outputs[1])?;
        let bins_x = w * SIMCC_SPLIT_RATIO as usize;
        let bins_y = h * SIMCC_SPLIT_RATIO as usize;
        if simcc_x.len() != KEYPOINTS * bins_x || simcc_y.len() != KEYPOINTS * bins_y {
            return Err(PoseError::Model(format!(
                "unexpected SimCC sizes {} and {}",
                simcc_x.len(),
                simcc_y.len()
            )));
        }

        let mut keypoints = [Keypoint::default(); KEYPOINTS];
        for (k, kp) in keypoints.iter_mut().enumerate() {
            let (bx, vx) = argmax(&simcc_x[k * bins_x..(k + 1) * bins_x]);
            let (by, vy) = argmax(&simcc_y[k * bins_y..(k + 1) * bins_y]);
            let cx = bx as f32 / SIMCC_SPLIT_RATIO / w as f32;
            let cy = by as f32 / SIMCC_SPLIT_RATIO / h as f32;
            let (x, y) = letterbox.canvas_to_image_norm(cx, cy);
            *kp = Keypoint {
                x,
                y,
                score: vx.min(vy),
            };
        }
        Ok(Pose { keypoints })
    }
}

fn flatten(value: &TValue) -> Result<Vec<f32>, PoseError> {
    let view = value.to_array_view::<f32>().map_err(PoseError::model)?;
    Ok(view.iter().copied().collect())
}

/// Index and value of the first maximum.
fn argmax(values: &[f32]) -> (usize, f32) {
    values
        .iter()
        .copied()
        .enumerate()
        .fold((0, f32::NEG_INFINITY), |best, (i, v)| {
            if v > best.1 { (i, v) } else { best }
        })
}

/// The exported graph declares a symbolic batch dimension that tract cannot analyse.
/// This model only ever runs with batch 1, so pin every symbolic dimension to 1.
fn pin_batch_dim(graph: &mut pb::GraphProto) {
    let infos = graph
        .input
        .iter_mut()
        .chain(&mut graph.output)
        .chain(&mut graph.value_info);
    for info in infos {
        pin_value_info(info);
    }
    for node in &mut graph.node {
        for attr in &mut node.attribute {
            if let Some(sub) = attr.g.as_mut() {
                pin_batch_dim(sub);
            }
            for sub in &mut attr.graphs {
                pin_batch_dim(sub);
            }
        }
    }
}

fn pin_value_info(info: &mut pb::ValueInfoProto) {
    let Some(type_proto) = info.r#type.as_mut() else {
        return;
    };
    let Some(pb::type_proto::Value::TensorType(tensor)) = type_proto.value.as_mut() else {
        return;
    };
    let Some(shape) = tensor.shape.as_mut() else {
        return;
    };
    for dim in &mut shape.dim {
        if let Some(pb::tensor_shape_proto::dimension::Value::DimParam(_)) = &dim.value {
            dim.value = Some(pb::tensor_shape_proto::dimension::Value::DimValue(1));
        }
    }
}
