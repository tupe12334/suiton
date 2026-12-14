//! Humanoid skeleton. Its rest pose comes from the measurements.

use glam::Vec3;

use crate::layout::Levels;

/// Named joints. Left is +X, the wearer's left as seen from the front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JointName {
    Hips,
    Spine,
    Chest,
    Neck,
    LeftShoulder,
    LeftUpperArm,
    LeftLowerArm,
    LeftHand,
    RightShoulder,
    RightUpperArm,
    RightLowerArm,
    RightHand,
    LeftUpperLeg,
    LeftLowerLeg,
    LeftFoot,
    RightUpperLeg,
    RightLowerLeg,
    RightFoot,
}

/// One joint. `rest` is an absolute position in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Joint {
    pub name: JointName,
    /// Index of the parent joint in `Skeleton::joints`. Parents come first.
    pub parent: Option<usize>,
    pub rest: [f32; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Skeleton {
    pub joints: Vec<Joint>,
}

impl Skeleton {
    /// Index of `name` in `joints`.
    pub fn index_of(&self, name: JointName) -> usize {
        self.joints
            .iter()
            .position(|j| j.name == name)
            .expect("every joint is listed")
    }

    pub(crate) fn rest_positions(&self) -> Vec<Vec3> {
        self.joints
            .iter()
            .map(|j| Vec3::from_array(j.rest))
            .collect()
    }
}

type Spec = (JointName, Option<JointName>, Vec3);

pub(crate) fn build(lv: &Levels) -> Skeleton {
    use JointName::*;

    let mut spec: Vec<Spec> = vec![
        (Hips, None, Vec3::ZERO),
        (Spine, Some(Hips), Vec3::new(0.0, lv.waist_y, 0.0)),
        (Chest, Some(Spine), Vec3::new(0.0, lv.chest_y, 0.0)),
        (Neck, Some(Chest), Vec3::new(0.0, lv.neck_y, 0.0)),
    ];
    limb(
        &mut spec,
        lv,
        1.0,
        [
            LeftShoulder,
            LeftUpperArm,
            LeftLowerArm,
            LeftHand,
            LeftUpperLeg,
            LeftLowerLeg,
            LeftFoot,
        ],
    );
    limb(
        &mut spec,
        lv,
        -1.0,
        [
            RightShoulder,
            RightUpperArm,
            RightLowerArm,
            RightHand,
            RightUpperLeg,
            RightLowerLeg,
            RightFoot,
        ],
    );

    let joints = spec
        .iter()
        .map(|&(name, parent, rest)| Joint {
            name,
            parent: parent.map(|p| {
                spec.iter()
                    .position(|s| s.0 == p)
                    .expect("parent is listed first")
            }),
            rest: rest.to_array(),
        })
        .collect();
    Skeleton { joints }
}

/// Adds one side: shoulder, arm and leg. `sign` is +1 for left, -1 for right.
fn limb(spec: &mut Vec<Spec>, lv: &Levels, sign: f32, names: [JointName; 7]) {
    use JointName::{Chest, Hips};
    let [
        shoulder,
        upper_arm,
        lower_arm,
        hand,
        upper_leg,
        lower_leg,
        foot,
    ] = names;
    let (x, hx) = (sign * lv.shoulder_half, sign * lv.hip_half);

    spec.push((
        shoulder,
        Some(Chest),
        Vec3::new(0.5 * x, lv.shoulder_y - 0.03, 0.0),
    ));
    spec.push((upper_arm, Some(shoulder), Vec3::new(x, lv.shoulder_y, 0.0)));
    spec.push((lower_arm, Some(upper_arm), Vec3::new(x, lv.elbow_y, 0.0)));
    spec.push((hand, Some(lower_arm), Vec3::new(x, lv.wrist_y, 0.0)));
    spec.push((upper_leg, Some(Hips), Vec3::new(hx, 0.0, 0.0)));
    spec.push((lower_leg, Some(upper_leg), Vec3::new(hx, lv.knee_y, 0.0)));
    spec.push((foot, Some(lower_leg), Vec3::new(hx, lv.ankle_y, 0.0)));
}
