use crate::one_euro::OneEuroFilter;
use crate::{Pose, PoseError, PoseModel};

const DEFAULT_MIN_CUTOFF: f32 = 1.0;
const DEFAULT_BETA: f32 = 0.05;
const FIRST_FRAME_DT: f64 = 1.0 / 30.0;

/// Runs `PoseModel` on a video stream and smooths each keypoint with One Euro filters.
pub struct PoseTracker {
    model: PoseModel,
    /// Per keypoint: an x filter and a y filter.
    filters: [[OneEuroFilter; 2]; 17],
    last_timestamp: Option<f64>,
}

impl PoseTracker {
    pub fn new(model: PoseModel) -> Self {
        Self::with_params(model, DEFAULT_MIN_CUTOFF, DEFAULT_BETA)
    }

    pub fn with_params(model: PoseModel, min_cutoff: f32, beta: f32) -> Self {
        Self {
            model,
            filters: std::array::from_fn(|_| {
                [
                    OneEuroFilter::new(min_cutoff, beta),
                    OneEuroFilter::new(min_cutoff, beta),
                ]
            }),
            last_timestamp: None,
        }
    }

    /// Estimates and smooths the pose for one frame. `timestamp_secs` must increase per frame.
    pub fn update(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        timestamp_secs: f64,
    ) -> Result<Pose, PoseError> {
        let dt = self
            .last_timestamp
            .map_or(FIRST_FRAME_DT, |last| (timestamp_secs - last).max(1e-3));
        self.last_timestamp = Some(timestamp_secs);

        let mut pose = self.model.estimate(rgba, width, height)?;
        for (kp, [fx, fy]) in pose.keypoints.iter_mut().zip(self.filters.iter_mut()) {
            kp.x = fx.filter(kp.x, dt as f32);
            kp.y = fy.filter(kp.y, dt as f32);
        }
        Ok(pose)
    }
}
