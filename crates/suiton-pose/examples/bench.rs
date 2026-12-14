use std::time::Instant;

use suiton_pose::PoseModel;

const RUNS: usize = 50;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let crate_dir = env!("CARGO_MANIFEST_DIR");
    let bytes = std::fs::read(format!("{crate_dir}/../../models/rtmpose-m-256x192.onnx"))?;
    let model = PoseModel::from_onnx_bytes(&bytes)?;

    let photo = image::open(format!("{crate_dir}/tests/fixtures/person.jpg"))?.to_rgba8();
    let (width, height) = photo.dimensions();

    let mut millis = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = Instant::now();
        model.estimate(photo.as_raw(), width, height)?;
        millis.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    millis.sort_by(f64::total_cmp);
    let median = (millis[RUNS / 2 - 1] + millis[RUNS / 2]) / 2.0;
    println!("median {median:.2} ms over {RUNS} runs ({width}x{height} fixture)");
    Ok(())
}
