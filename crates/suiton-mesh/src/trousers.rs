//! Trouser pieces: two leg tubes and a waistband ring.

use suiton_design::{Pleats, Rise, SuitDesign};

use crate::geometry::{self, Profile, Ring};
use crate::layout::Levels;
use crate::skeleton::JointName as J;
use crate::{Material, PartName, Piece, SEGMENTS, TORSO, piece};

/// Leg depth over width. Legs are close to round.
const LEG_RATIO: f32 = 0.8;
const WAIST_BAND_RATIO: f32 = 0.5;
/// Mid-thigh height.
const THIGH_Y: f32 = -0.15;
/// Height of the turned-up cuff above the hem.
const CUFF_HEIGHT: f32 = 0.035;

const LEFT_LEG: [(J, J); 2] = [
    (J::LeftUpperLeg, J::LeftLowerLeg),
    (J::LeftLowerLeg, J::LeftFoot),
];
const RIGHT_LEG: [(J, J); 2] = [
    (J::RightUpperLeg, J::RightLowerLeg),
    (J::RightLowerLeg, J::RightFoot),
];

pub fn pieces(design: &SuitDesign, lv: &Levels) -> Vec<Piece> {
    let (m, t) = (&design.measurements, &design.trousers);
    let top = match t.rise {
        Rise::Low => lv.waist_y - 0.08,
        Rise::Mid => lv.waist_y - 0.04,
        Rise::High => lv.waist_y,
    };
    let pleat = match t.pleats {
        Pleats::None => 0.0,
        Pleats::Single => 0.006,
        Pleats::Double => 0.012,
    };
    // Circumferences in centimetres; each leg gets half of the hip.
    let thigh = m.thigh + 8.0;
    let hem = 2.0 * t.leg_opening_cm;
    let mut knots = vec![
        leg_ring(top, (m.hips + 8.0) / 2.0, pleat),
        leg_ring(THIGH_Y, thigh, pleat),
        leg_ring(lv.knee_y, 0.8 * thigh, 0.0),
        leg_ring(lv.ankle_y, hem, 0.0),
    ];
    if t.cuffs {
        knots.push(leg_ring(lv.ankle_y + CUFF_HEIGHT, hem * 1.04, 0.0));
    }

    // Each leg is centred so that the two legs just touch at the top.
    let (thigh_a, _) = geometry::ellipse_for_circumference(thigh / 100.0, LEG_RATIO);
    let mut out = Vec::new();
    for (side, name, bones) in [
        (1.0, PartName::TrouserLeft, LEFT_LEG),
        (-1.0, PartName::TrouserRight, RIGHT_LEG),
    ] {
        let profile = Profile::new(knots.clone());
        let mesh = geometry::loft(
            side * (thigh_a + 0.005),
            &profile.rings(),
            SEGMENTS,
            |_, _| true,
        );
        out.push(piece(name, Material::Cloth, mesh, &bones));
    }

    let (a, b) = geometry::ellipse_for_circumference((m.waist + 8.0) / 100.0, WAIST_BAND_RATIO);
    let band = Profile::new(vec![
        Ring { y: top, a, b },
        Ring {
            y: top + 0.03,
            a,
            b,
        },
    ]);
    let mesh = geometry::loft(0.0, &band.rings(), SEGMENTS, |_, _| true);
    out.push(piece(PartName::Waistband, Material::Cloth, mesh, &TORSO));
    out
}

/// One leg ring. `circumference_cm` is the leg circumference; `pleat` bulges the front.
fn leg_ring(y: f32, circumference_cm: f32, pleat: f32) -> Ring {
    let (a, b) = geometry::ellipse_for_circumference(circumference_cm / 100.0, LEG_RATIO);
    Ring { y, a, b: b + pleat }
}
