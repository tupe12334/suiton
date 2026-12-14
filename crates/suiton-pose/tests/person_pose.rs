use std::path::PathBuf;

use suiton_pose::{KeypointName, PoseModel};

const MIN_SCORE: f32 = 0.3;

fn repo_file(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// Needs `scripts/fetch-pose-model.sh` first. Skips with a message if the model is absent.
#[test]
#[ignore = "needs models/rtmpose-m-256x192.onnx from scripts/fetch-pose-model.sh"]
fn finds_upper_body_on_standing_person() {
    let model_path = repo_file("../../models/rtmpose-m-256x192.onnx");
    let Ok(bytes) = std::fs::read(&model_path) else {
        eprintln!("skipped: {} not found", model_path.display());
        return;
    };
    let model = PoseModel::from_onnx_bytes(&bytes).expect("load model");

    let photo = image::open(repo_file("tests/fixtures/person.jpg"))
        .expect("decode fixture")
        .to_rgba8();
    let (width, height) = photo.dimensions();
    let pose = model
        .estimate(photo.as_raw(), width, height)
        .expect("estimate pose");

    let ls = pose.get(KeypointName::LeftShoulder);
    let rs = pose.get(KeypointName::RightShoulder);
    let lh = pose.get(KeypointName::LeftHip);
    let rh = pose.get(KeypointName::RightHip);
    for kp in [ls, rs, lh, rh] {
        assert!(kp.score > MIN_SCORE, "keypoint score too low: {kp:?}");
    }

    // The photo faces the camera. The person's left side appears on the image right.
    assert!(
        ls.x > rs.x,
        "left shoulder should be on the image right: {ls:?} {rs:?}"
    );
    assert!(
        lh.x > rh.x,
        "left hip should be on the image right: {lh:?} {rh:?}"
    );
    // Hips sit below shoulders (y grows downwards).
    assert!(lh.y > ls.y && rh.y > rs.y, "hips should be below shoulders");
}
