//! Mesh building blocks: profiles, lofts, discs, patches, normals and triangulation.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

/// Extra rings sampled inside each profile span, for smooth curves.
const SUBDIVISIONS: usize = 4;

/// Triangle soup with shared vertices. Normals, UVs and skinning come later.
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
}

/// An ellipse at height `y`, with semi-axes `a` (x) and `b` (z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub y: f32,
    pub a: f32,
    pub b: f32,
}

/// Ellipse profile against height. Knots are joined with smoothstep.
#[derive(Debug, Clone)]
pub struct Profile {
    knots: Vec<Ring>,
}

impl Profile {
    /// Sorts the knots by height. Needs at least one knot.
    pub fn new(mut knots: Vec<Ring>) -> Self {
        knots.sort_by(|p, q| p.y.total_cmp(&q.y));
        Self { knots }
    }

    pub fn knots(&self) -> &[Ring] {
        &self.knots
    }

    /// Semi-axes `(a, b)` at height `y`. Clamps outside the knots.
    pub fn at(&self, y: f32) -> (f32, f32) {
        let (first, last) = (self.knots[0], self.knots[self.knots.len() - 1]);
        if y <= first.y {
            return (first.a, first.b);
        }
        if y >= last.y {
            return (last.a, last.b);
        }
        let i = self.knots.windows(2).position(|w| y <= w[1].y).unwrap_or(0);
        let (p, q) = (self.knots[i], self.knots[i + 1]);
        let span = q.y - p.y;
        let t = if span > 0.0 { (y - p.y) / span } else { 0.0 };
        let s = t * t * (3.0 - 2.0 * t);
        (p.a + (q.a - p.a) * s, p.b + (q.b - p.b) * s)
    }

    /// Rings for [`loft`]: every knot, with `SUBDIVISIONS` samples per span.
    pub fn rings(&self) -> Vec<Ring> {
        let mut rings = Vec::new();
        for w in self.knots.windows(2) {
            for s in 0..SUBDIVISIONS {
                let y = w[0].y + (w[1].y - w[0].y) * s as f32 / SUBDIVISIONS as f32;
                let (a, b) = self.at(y);
                rings.push(Ring { y, a, b });
            }
        }
        rings.push(self.knots[self.knots.len() - 1]);
        rings
    }
}

/// Semi-axes `(a, b)` of the ellipse with the given circumference and `b = ratio * a`.
pub fn ellipse_for_circumference(circumference: f32, ratio: f32) -> (f32, f32) {
    // Ramanujan's perimeter approximation, for a = 1.
    let unit = PI * (3.0 * (1.0 + ratio) - ((3.0 + ratio) * (1.0 + 3.0 * ratio)).sqrt());
    let a = circumference / unit;
    (a, ratio * a)
}

/// Lofts an elliptic tube through `rings`, which must rise in `y`.
///
/// Vertex `j` of ring `r` is at index `r * segments + j`. Angle 0 is +X and
/// PI/2 is +Z (the front). A quad is dropped when `keep(mid_ring, mid_angle)`
/// is false.
pub fn loft(
    centre_x: f32,
    rings: &[Ring],
    segments: usize,
    keep: impl Fn(Ring, f32) -> bool,
) -> Mesh {
    let mut positions = Vec::with_capacity(rings.len() * segments);
    for ring in rings {
        for j in 0..segments {
            let theta = TAU * j as f32 / segments as f32;
            positions.push(Vec3::new(
                centre_x + ring.a * theta.cos(),
                ring.y,
                ring.b * theta.sin(),
            ));
        }
    }

    let mut indices = Vec::new();
    for (r, pair) in rings.windows(2).enumerate() {
        let mid = Ring {
            y: (pair[0].y + pair[1].y) / 2.0,
            a: (pair[0].a + pair[1].a) / 2.0,
            b: (pair[0].b + pair[1].b) / 2.0,
        };
        let (lo, hi) = (r * segments, (r + 1) * segments);
        for j in 0..segments {
            let theta = TAU * (j as f32 + 0.5) / segments as f32;
            if !keep(mid, theta) {
                continue;
            }
            let k = (j + 1) % segments;
            let (v00, v01) = ((lo + j) as u32, (lo + k) as u32);
            let (v10, v11) = ((hi + j) as u32, (hi + k) as u32);
            indices.extend([v00, v10, v11, v00, v11, v01]);
        }
    }
    Mesh { positions, indices }
}

/// A flat round button facing +Z, centred on `centre`.
pub fn disc(centre: Vec3, radius: f32, half_thickness: f32, segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity(2 * segments + 2);
    for z in [half_thickness, -half_thickness] {
        for j in 0..segments {
            let theta = TAU * j as f32 / segments as f32;
            let offset = Vec3::new(radius * theta.cos(), radius * theta.sin(), z);
            positions.push(centre + offset);
        }
    }
    let front = positions.len() as u32;
    positions.push(centre + Vec3::Z * half_thickness);
    let back = front + 1;
    positions.push(centre - Vec3::Z * half_thickness);

    let n = segments as u32;
    let mut indices = Vec::new();
    for j in 0..n {
        let k = (j + 1) % n;
        let (f0, f1, b0, b1) = (j, k, n + j, n + k);
        indices.extend([f0, f1, b1, f0, b1, b0]);
        indices.extend([front, f0, f1]);
        indices.extend([back, b1, b0]);
    }
    Mesh { positions, indices }
}

/// Point on the garment surface at `(x, y)`, lifted `lift` metres along +Z.
/// Reverses every triangle, turning the outside normals inside out.
pub fn flip(mut mesh: Mesh) -> Mesh {
    for tri in mesh.indices.as_chunks_mut::<3>().0 {
        tri.swap(1, 2);
    }
    mesh
}

pub fn surface_point(profile: &Profile, x: f32, y: f32, lift: f32) -> Vec3 {
    let (a, b) = profile.at(y);
    let s = (1.0 - (x / a).powi(2)).max(0.0).sqrt();
    Vec3::new(x, y, b * s + lift)
}

/// A rectangle of `cols` by `rows` quads that follows the body front.
pub fn patch(
    profile: &Profile,
    x: [f32; 2],
    y: [f32; 2],
    (cols, rows): (usize, usize),
    lift: f32,
) -> Mesh {
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    for r in 0..=rows {
        let yy = y[0] + (y[1] - y[0]) * r as f32 / rows as f32;
        for c in 0..=cols {
            let xx = x[0] + (x[1] - x[0]) * c as f32 / cols as f32;
            positions.push(surface_point(profile, xx, yy, lift));
        }
    }
    let stride = (cols + 1) as u32;
    let mut indices = Vec::new();
    for r in 0..rows as u32 {
        for c in 0..cols as u32 {
            let p00 = r * stride + c;
            let p01 = p00 + stride;
            indices.extend([p00, p00 + 1, p01 + 1, p00, p01 + 1, p01]);
        }
    }
    Mesh { positions, indices }
}

/// Area-weighted vertex normals, normalised. Unused vertices point up.
pub fn vertex_normals(positions: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; positions.len()];
    for tri in indices.as_chunks::<3>().0 {
        let (a, b, c) = (
            positions[tri[0] as usize],
            positions[tri[1] as usize],
            positions[tri[2] as usize],
        );
        let n = (b - a).cross(c - a);
        for &i in tri {
            normals[i as usize] += n;
        }
    }
    normals
        .into_iter()
        .map(|n| n.try_normalize().unwrap_or(Vec3::Y))
        .collect()
}

/// Ear-clipping triangulation of a simple polygon. Returns counter-clockwise
/// triangles as indices into `poly`.
pub fn triangulate(poly: &[Vec2]) -> Vec<[usize; 3]> {
    let mut order: Vec<usize> = (0..poly.len()).collect();
    if signed_area(poly) < 0.0 {
        order.reverse();
    }
    let mut tris = Vec::new();
    while order.len() > 3 {
        let n = order.len();
        let ear = (0..n).find(|&k| {
            let (p, q, r) = (
                poly[order[(k + n - 1) % n]],
                poly[order[k]],
                poly[order[(k + 1) % n]],
            );
            cross2(q - p, r - q) > 1e-12
                && order.iter().enumerate().all(|(m, &v)| {
                    let corner = m == k || m == (k + n - 1) % n || m == (k + 1) % n;
                    corner || !inside(poly[v], p, q, r)
                })
        });
        let Some(k) = ear else { break };
        tris.push([order[(k + n - 1) % n], order[k], order[(k + 1) % n]]);
        order.remove(k);
    }
    if order.len() == 3 {
        tris.push([order[0], order[1], order[2]]);
    }
    tris
}

fn signed_area(poly: &[Vec2]) -> f32 {
    let n = poly.len();
    (0..n)
        .map(|i| cross2(poly[i], poly[(i + 1) % n]))
        .sum::<f32>()
        / 2.0
}

fn cross2(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

/// Whether `p` lies inside or on the counter-clockwise triangle `a, b, c`.
fn inside(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    cross2(b - a, p - a) >= 0.0 && cross2(c - b, p - b) >= 0.0 && cross2(a - c, p - c) >= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ellipse_circumference_matches_request() {
        let (a, b) = ellipse_for_circumference(1.0, 0.75);
        let rings = [Ring { y: 0.0, a, b }];
        let mesh = loft(0.0, &rings, 720, |_, _| true);
        let perimeter: f32 = (0..720)
            .map(|j| mesh.positions[j].distance(mesh.positions[(j + 1) % 720]))
            .sum();
        assert!((perimeter - 1.0).abs() < 1e-3);
    }

    #[test]
    fn triangulate_covers_an_l_shape() {
        let poly = [
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(1.0, 2.0),
            Vec2::new(0.0, 2.0),
        ];
        let tris = triangulate(&poly);
        assert_eq!(tris.len(), 4);
        let area: f32 = tris
            .iter()
            .map(|t| cross2(poly[t[1]] - poly[t[0]], poly[t[2]] - poly[t[0]]) / 2.0)
            .sum();
        assert!((area - 3.0).abs() < 1e-5);
    }
}
