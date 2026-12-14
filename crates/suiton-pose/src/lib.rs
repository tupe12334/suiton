//! Single-person pose estimation in pure Rust, compiled to WebAssembly.
//!
//! `PoseModel` runs RTMPose-M (SimCC, 17 COCO keypoints) through `tract`.
//! `PoseTracker` adds One Euro smoothing so live video stays steady.

mod letterbox;
mod model;
mod one_euro;
mod tracker;

pub use model::PoseModel;
pub use one_euro::OneEuroFilter;
pub use tracker::PoseTracker;

/// A detected keypoint in normalised image coordinates (0..1, origin top-left).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Keypoint {
    pub x: f32,
    pub y: f32,
    pub score: f32,
}

/// The 17 COCO keypoints, in the order the model emits them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum KeypointName {
    Nose,
    LeftEye,
    RightEye,
    LeftEar,
    RightEar,
    LeftShoulder,
    RightShoulder,
    LeftElbow,
    RightElbow,
    LeftWrist,
    RightWrist,
    LeftHip,
    RightHip,
    LeftKnee,
    RightKnee,
    LeftAnkle,
    RightAnkle,
}

/// One person's pose: 17 keypoints in COCO order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub keypoints: [Keypoint; 17],
}

impl Pose {
    pub fn get(&self, name: KeypointName) -> Keypoint {
        self.keypoints[name as usize]
    }
}

#[derive(Debug)]
pub enum PoseError {
    /// Model loading or inference failed.
    Model(String),
    /// The RGBA buffer does not match the stated size.
    InvalidInput(String),
}

impl PoseError {
    fn model(err: impl std::fmt::Display) -> Self {
        Self::Model(err.to_string())
    }
}

impl std::fmt::Display for PoseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Model(msg) => write!(f, "model error: {msg}"),
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
        }
    }
}

impl std::error::Error for PoseError {}
