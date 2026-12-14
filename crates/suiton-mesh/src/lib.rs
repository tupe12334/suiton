//! Parametric suit mesh generator.
//!
//! [`generate`] turns a [`SuitDesign`] into skinned triangle parts and a
//! humanoid skeleton. It is pure and deterministic. Units are metres: Y up,
//! Z toward the camera, origin at the centre between the hip joints.

mod geometry;
mod jacket;
mod layout;
mod skeleton;
mod skin;
mod trousers;

#[cfg(test)]
mod tests;

use glam::Vec3;
use suiton_design::SuitDesign;

pub use skeleton::{Joint, JointName, Skeleton};

/// Radial segments per tube. Enough for a smooth silhouette on a phone.
pub(crate) const SEGMENTS: usize = 40;

/// Torso bones, used by every part that follows the body.
pub(crate) const TORSO: [(JointName, JointName); 3] = [
    (JointName::Hips, JointName::Spine),
    (JointName::Spine, JointName::Chest),
    (JointName::Chest, JointName::Neck),
];

/// Which garment part a mesh belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartName {
    JacketBody,
    /// Inner layer, just inside the jacket body.
    JacketLining,
    LapelLeft,
    LapelRight,
    SleeveLeft,
    SleeveRight,
    CollarBack,
    /// Pocket by index: 0 left hip, 1 right hip, 2 ticket.
    PocketFlap(u8),
    /// Button by index, from the top.
    Button(u8),
    TrouserLeft,
    TrouserRight,
    Waistband,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Cloth,
    Lining,
    Button,
}

/// One garment part, ready to render and skin.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: PartName,
    pub material: Material,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Planar projection in cloth centimetres divided by the pattern scale.
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    /// Per vertex: up to two joint indices into `skeleton.joints`.
    pub joints: Vec<[u8; 4]>,
    /// Per vertex: weights for `joints`, summing to 1.
    pub weights: Vec<[f32; 4]>,
}

/// A generated suit: garment parts and the skeleton that drives them.
#[derive(Debug, Clone, PartialEq)]
pub struct SuitMesh {
    pub parts: Vec<Part>,
    pub skeleton: Skeleton,
}

/// A part before normals, UVs and skinning are added.
pub(crate) struct Piece {
    name: PartName,
    material: Material,
    mesh: geometry::Mesh,
    bones: Vec<(JointName, JointName)>,
}

pub(crate) fn piece(
    name: PartName,
    material: Material,
    mesh: geometry::Mesh,
    bones: &[(JointName, JointName)],
) -> Piece {
    Piece {
        name,
        material,
        mesh,
        bones: bones.to_vec(),
    }
}

/// Builds the suit mesh for `design`.
pub fn generate(design: &SuitDesign) -> SuitMesh {
    let levels = layout::Levels::new(&design.measurements);
    let skeleton = skeleton::build(&levels);
    let rest: Vec<Vec3> = skeleton.rest_positions();
    let scale_cm = design.cloth.pattern_scale_cm.max(1e-3);

    let mut pieces = jacket::pieces(design, &levels);
    pieces.extend(trousers::pieces(design, &levels));

    let parts = pieces
        .into_iter()
        .map(|p| finish(p, &skeleton, &rest, scale_cm))
        .collect();
    SuitMesh { parts, skeleton }
}

fn finish(piece: Piece, skeleton: &Skeleton, rest: &[Vec3], scale_cm: f32) -> Part {
    let bones: Vec<(usize, usize)> = piece
        .bones
        .iter()
        .map(|&(from, to)| (skeleton.index_of(from), skeleton.index_of(to)))
        .collect();
    let mesh = piece.mesh;
    let normals = geometry::vertex_normals(&mesh.positions, &mesh.indices);
    let (joints, weights): (Vec<[u8; 4]>, Vec<[f32; 4]>) = mesh
        .positions
        .iter()
        .map(|&p| skin::weights(p, &bones, rest))
        .unzip();
    Part {
        name: piece.name,
        material: piece.material,
        positions: mesh.positions.iter().map(|p| p.to_array()).collect(),
        normals: normals.iter().map(|n| n.to_array()).collect(),
        uvs: mesh
            .positions
            .iter()
            .map(|p| [p.x * 100.0 / scale_cm, p.y * 100.0 / scale_cm])
            .collect(),
        indices: mesh.indices,
        joints,
        weights,
    }
}
