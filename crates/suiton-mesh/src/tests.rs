use glam::Vec3;
use suiton_design::{Breasting, Jacket, Lapel, SuitDesign};

use crate::layout::Levels;
use crate::{JointName, Part, PartName, SuitMesh, generate};

fn part(mesh: &SuitMesh, name: PartName) -> &Part {
    mesh.parts
        .iter()
        .find(|p| p.name == name)
        .expect("part exists")
}

fn point(p: [f32; 3]) -> Vec3 {
    Vec3::from_array(p)
}

/// The invariants every part must hold.
fn assert_valid(part: &Part) {
    let n = part.positions.len();
    assert!(
        part.positions.iter().flatten().all(|v| v.is_finite()),
        "{:?} has a non-finite position",
        part.name
    );
    assert_eq!(part.normals.len(), n, "{:?} normal count", part.name);
    assert_eq!(part.uvs.len(), n, "{:?} uv count", part.name);
    assert_eq!(part.joints.len(), n, "{:?} joint count", part.name);
    assert_eq!(part.weights.len(), n, "{:?} weight count", part.name);
    assert_eq!(part.indices.len() % 3, 0, "{:?} index count", part.name);
    assert!(
        part.indices.iter().all(|&i| (i as usize) < n),
        "{:?} index out of range",
        part.name
    );
    for normal in &part.normals {
        let len = Vec3::from_array(*normal).length();
        assert!(
            (len - 1.0).abs() < 1e-3,
            "{:?} normal length {len}",
            part.name
        );
    }
    for w in &part.weights {
        let sum: f32 = w.iter().sum();
        assert!(
            (sum - 1.0).abs() < 1e-4,
            "{:?} weights sum {sum}",
            part.name
        );
    }
    for tri in part.indices.as_chunks::<3>().0 {
        let (a, b, c) = (
            point(part.positions[tri[0] as usize]),
            point(part.positions[tri[1] as usize]),
            point(part.positions[tri[2] as usize]),
        );
        let area = (b - a).cross(c - a).length() / 2.0;
        assert!(area > 1e-10, "{:?} has a degenerate triangle", part.name);
    }
}

fn design_with(breasted: Breasting, buttons: u8) -> SuitDesign {
    let base = SuitDesign::default();
    SuitDesign {
        jacket: Jacket {
            breasted,
            buttons,
            ..base.jacket
        },
        ..base
    }
}

#[test]
fn default_suit_has_fifteen_valid_parts() {
    let mesh = generate(&SuitDesign::default());
    assert_eq!(mesh.parts.len(), 15);
    for p in &mesh.parts {
        assert_valid(p);
    }
}

#[test]
fn jacket_body_normals_point_outward() {
    let mesh = generate(&SuitDesign::default());
    let body = part(&mesh, PartName::JacketBody);
    let mut used = vec![false; body.positions.len()];
    for &i in &body.indices {
        used[i as usize] = true;
    }
    for (k, (p, n)) in body.positions.iter().zip(&body.normals).enumerate() {
        if !used[k] {
            continue;
        }
        let radial = Vec3::new(p[0], 0.0, p[2]);
        if radial.length() > 1e-3 {
            assert!(
                Vec3::from_array(*n).dot(radial) > 0.0,
                "normal points inward at {p:?}"
            );
        }
    }
}

#[test]
fn chest_circumference_is_chest_plus_ease() {
    let design = SuitDesign::default();
    let lv = Levels::new(&design.measurements);
    let mesh = generate(&design);
    let body = part(&mesh, PartName::JacketBody);

    let mut ring: Vec<Vec3> = body
        .positions
        .iter()
        .map(|&p| point(p))
        .filter(|p| (p.y - lv.chest_y).abs() < 1e-6)
        .collect();
    ring.sort_by(|p, q| p.z.atan2(p.x).total_cmp(&q.z.atan2(q.x)));
    let count = ring.len();
    let perimeter: f32 = (0..count)
        .map(|i| ring[i].distance(ring[(i + 1) % count]))
        .sum();

    // Regular fit adds 10 cm of ease.
    let target = (design.measurements.chest + 10.0) / 100.0;
    let error = (perimeter - target).abs() / target;
    assert!(error < 0.05, "chest perimeter {perimeter} vs {target}");
}

#[test]
fn button_parts_match_the_design() {
    for (breasted, buttons) in [
        (Breasting::Single, 1),
        (Breasting::Single, 3),
        (Breasting::Double, 2),
        (Breasting::Double, 4),
        (Breasting::Double, 6),
    ] {
        let design = design_with(breasted, buttons);
        assert!(
            design.validate().is_ok(),
            "{breasted:?} {buttons} must validate"
        );
        let mesh = generate(&design);
        let count = mesh
            .parts
            .iter()
            .filter(|p| matches!(p.name, PartName::Button(_)))
            .count();
        assert_eq!(count, buttons as usize, "{breasted:?} {buttons} buttons");
        for p in &mesh.parts {
            assert_valid(p);
        }
    }
}

#[test]
fn changing_the_lapel_changes_its_geometry() {
    let notch = generate(&SuitDesign::default());
    let mut peak_design = SuitDesign::default();
    peak_design.jacket.lapel = Lapel::Peak;
    let peak = generate(&peak_design);
    assert_ne!(
        part(&notch, PartName::LapelLeft).positions,
        part(&peak, PartName::LapelLeft).positions
    );
}

#[test]
fn generate_is_deterministic() {
    let design = SuitDesign::default();
    assert_eq!(generate(&design), generate(&design));
}

#[test]
fn skeleton_has_eighteen_joints_with_parents_first() {
    let mesh = generate(&SuitDesign::default());
    let joints = &mesh.skeleton.joints;
    assert_eq!(joints.len(), 18);
    for (i, joint) in joints.iter().enumerate() {
        if let Some(parent) = joint.parent {
            assert!(parent < i, "{:?} lists its parent later", joint.name);
        }
    }
    let hips = mesh.skeleton.index_of(JointName::Hips);
    assert_eq!(joints[hips].parent, None);
}
