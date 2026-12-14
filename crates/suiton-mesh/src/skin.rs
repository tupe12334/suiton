//! Skinning weights: each vertex follows the nearest bone segment.

use glam::Vec3;

/// Joint indices and weights for point `p`.
///
/// `segments` lists bones as pairs of joint indices into `rest`. The vertex
/// blends the two ends of the nearest segment, by its position along it.
pub fn weights(p: Vec3, segments: &[(usize, usize)], rest: &[Vec3]) -> ([u8; 4], [f32; 4]) {
    let mut best = (f32::INFINITY, 0usize, 0usize, 0.0f32);
    for &(from, to) in segments {
        let (a, b) = (rest[from], rest[to]);
        let ab = b - a;
        let len2 = ab.length_squared();
        let t = if len2 > 0.0 {
            ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = (a + ab * t - p).length_squared();
        if d < best.0 {
            best = (d, from, to, t);
        }
    }
    let (_, from, to, t) = best;
    ([from as u8, to as u8, 0, 0], [1.0 - t, t, 0.0, 0.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_sum_to_one_and_follow_the_segment() {
        let rest = [Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0)];
        let (joints, w) = weights(Vec3::new(0.3, 0.25, 0.0), &[(0, 1)], &rest);
        assert_eq!(&joints[..2], &[0, 1]);
        assert!((w[0] - 0.75).abs() < 1e-6 && (w[1] - 0.25).abs() < 1e-6);
    }
}
