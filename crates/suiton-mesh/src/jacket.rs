//! Jacket pieces: body, lining, lapels, collar, pockets, buttons and sleeves.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};
use suiton_design::{
    Breasting, Fit, Jacket, Lapel, Measurements, Pockets, Shoulder, SuitDesign, Vents,
};

use crate::geometry::{self, Mesh, Profile, Ring};
use crate::layout::Levels;
use crate::skeleton::JointName as J;
use crate::{Material, PartName, Piece, SEGMENTS, TORSO, piece};

/// Jacket depth over width.
const DEPTH_RATIO: f32 = 0.75;
/// Lining sits this far inside the cloth, in metres.
const LINING_INSET: f32 = 0.005;
/// Half-width of the open V at the neck, in metres.
const GORGE_HALF: f32 = 0.03;
/// Lapel lift off the cloth, front and back layer, in metres.
const LAPEL_FRONT: f32 = 0.006;
const LAPEL_BACK: f32 = 0.002;
/// Collar arc, from front-left round the back to front-right.
const COLLAR_ARC: (f32, f32) = (0.55 * PI, 2.45 * PI);

const LEFT_ARM: [(J, J); 2] = [
    (J::LeftUpperArm, J::LeftLowerArm),
    (J::LeftLowerArm, J::LeftHand),
];
const RIGHT_ARM: [(J, J); 2] = [
    (J::RightUpperArm, J::RightLowerArm),
    (J::RightLowerArm, J::RightHand),
];

pub fn pieces(design: &SuitDesign, lv: &Levels) -> Vec<Piece> {
    let (m, jacket) = (&design.measurements, &design.jacket);
    let ease = match jacket.fit {
        Fit::Slim => 6.0,
        Fit::Regular => 10.0,
        Fit::Classic => 14.0,
    };
    let fit_scale = match jacket.fit {
        Fit::Slim => 0.92,
        Fit::Regular => 1.0,
        Fit::Classic => 1.08,
    };
    let pad = match jacket.shoulder {
        Shoulder::Natural => 0.0,
        Shoulder::Structured => 0.01,
        Shoulder::Roped => 0.02,
    };

    let body = body_profile(m, lv, ease, pad);
    let lining = Profile::new(
        body.knots()
            .iter()
            .map(|k| Ring {
                y: k.y,
                a: k.a - LINING_INSET,
                b: k.b - LINING_INSET,
            })
            .collect(),
    );
    let cut = Cut {
        v_opening: jacket.breasted == Breasting::Single,
        top_button_y: lv.top_button_y,
        neck_y: lv.neck_y,
        hem_y: lv.hem_y,
        vents: jacket.vents,
    };

    let mut out = vec![
        piece(
            PartName::JacketBody,
            Material::Cloth,
            geometry::loft(0.0, &body.rings(), SEGMENTS, |r, t| cut.keep(r, t)),
            &TORSO,
        ),
        piece(
            PartName::JacketLining,
            Material::Lining,
            geometry::flip(geometry::loft(0.0, &lining.rings(), SEGMENTS, |r, t| {
                cut.keep(r, t)
            })),
            &TORSO,
        ),
        piece(
            PartName::LapelLeft,
            Material::Cloth,
            lapel(1.0, jacket, lv, &body),
            &TORSO,
        ),
        piece(
            PartName::LapelRight,
            Material::Cloth,
            lapel(-1.0, jacket, lv, &body),
            &TORSO,
        ),
        piece(
            PartName::CollarBack,
            Material::Cloth,
            collar(lv, &body),
            &TORSO,
        ),
        piece(
            PartName::SleeveLeft,
            Material::Cloth,
            sleeve(1.0, fit_scale, pad, lv),
            &LEFT_ARM,
        ),
        piece(
            PartName::SleeveRight,
            Material::Cloth,
            sleeve(-1.0, fit_scale, pad, lv),
            &RIGHT_ARM,
        ),
    ];
    out.extend(pockets(jacket, lv, &body));
    out.extend(buttons(jacket, lv, &body));
    out
}

/// Outer body. Knots run hem, waist, chest, shoulder and neck.
fn body_profile(m: &Measurements, lv: &Levels, ease: f32, pad: f32) -> Profile {
    let ring = |circumference_cm: f32, y: f32| {
        let (a, b) =
            geometry::ellipse_for_circumference((circumference_cm + ease) / 100.0, DEPTH_RATIO);
        Ring { y, a, b }
    };
    let shoulder_a = lv.shoulder_half + 0.02 + pad;
    let neck_a = m.neck / 100.0 / TAU + 0.01;
    Profile::new(vec![
        ring(m.hips, lv.hem_y),
        ring(m.waist, lv.waist_y),
        ring(m.chest, lv.chest_y),
        Ring {
            y: lv.shoulder_y,
            a: shoulder_a,
            b: 0.55 * shoulder_a,
        },
        Ring {
            y: lv.neck_y,
            a: neck_a,
            b: 0.8 * neck_a,
        },
    ])
}

/// Quads removed from the body and lining: the open V and the back or side vent.
struct Cut {
    v_opening: bool,
    top_button_y: f32,
    neck_y: f32,
    hem_y: f32,
    vents: Vents,
}

impl Cut {
    /// Whether the quad at mid-ring `ring` and angle `theta` stays in the mesh.
    fn keep(&self, ring: Ring, theta: f32) -> bool {
        let front = theta.sin() > 0.0;
        let in_v =
            self.v_opening && front && ring.y >= self.top_button_y && ring.y <= self.neck_y && {
                let half =
                    GORGE_HALF * (ring.y - self.top_button_y) / (self.neck_y - self.top_button_y);
                (ring.a * theta.cos()).abs() < half
            };
        let low = ring.y < self.hem_y + 0.2;
        let vent = low
            && match self.vents {
                Vents::Center => theta.cos().abs() < 0.12 && theta.sin() < 0.0,
                Vents::Side => theta.sin().abs() < 0.12,
                Vents::None => false,
            };
        !(in_v || vent)
    }
}

/// One lapel, as a thin two-layer sheet lying on the front edge of the V.
/// `side` is +1 for the left lapel and -1 for the right.
fn lapel(side: f32, jacket: &Jacket, lv: &Levels, profile: &Profile) -> Mesh {
    let wn = match jacket.breasted {
        Breasting::Single => GORGE_HALF,
        Breasting::Double => 0.045,
    };
    let (g, yb) = (lv.neck_y - 0.02, lv.top_button_y);
    let l = jacket.lapel_width_cm / 100.0;
    // Outline as (outward offset, height), starting at the bottom of the V.
    let outline = match jacket.lapel {
        Lapel::Notch => vec![
            (0.0, yb),
            (wn, g),
            (wn + l, g + 0.035),
            (wn + 0.55 * l, g - 0.005),
            (wn + 0.9 * l, yb),
        ],
        Lapel::Peak => vec![
            (0.0, yb),
            (wn, g),
            (wn + 1.1 * l, g + 0.07),
            (wn + 0.45 * l, g - 0.01),
            (wn + 0.9 * l, yb),
        ],
        Lapel::Shawl => vec![
            (0.0, yb),
            (wn, g),
            (wn + 0.6 * l, g + 0.01),
            (wn + l, g - 0.02),
            (wn + 1.05 * l, yb + 0.05),
            (wn + 0.9 * l, yb),
        ],
    };
    let poly: Vec<Vec2> = outline
        .iter()
        .map(|&(u, y)| Vec2::new(side * u, y))
        .collect();
    let n = poly.len() as u32;

    let mut positions: Vec<Vec3> = poly
        .iter()
        .map(|p| geometry::surface_point(profile, p.x, p.y, LAPEL_FRONT))
        .collect();
    positions.extend(
        poly.iter()
            .map(|p| geometry::surface_point(profile, p.x, p.y, LAPEL_BACK)),
    );
    let tris = geometry::triangulate(&poly);
    let mut indices = Vec::new();
    for &t in &tris {
        indices.extend(t.map(|i| i as u32));
    }
    for &t in &tris {
        indices.extend([t[0] as u32 + n, t[2] as u32 + n, t[1] as u32 + n]);
    }
    Mesh { positions, indices }
}

/// Back collar: a band round the back of the neck.
fn collar(lv: &Levels, profile: &Profile) -> Mesh {
    const STEPS: usize = 24;
    let (y_low, y_high) = (lv.neck_y - 0.01, lv.neck_y + 0.03);
    let (a_low, b_low) = profile.at(y_low);
    let (a_high, b_high) = profile.at(y_high);
    let mut positions = Vec::with_capacity(2 * (STEPS + 1));
    for j in 0..=STEPS {
        let t = COLLAR_ARC.0 + (COLLAR_ARC.1 - COLLAR_ARC.0) * j as f32 / STEPS as f32;
        positions.push(Vec3::new(a_low * t.cos(), y_low, b_low * t.sin()));
        positions.push(Vec3::new(
            (a_high + 0.012) * t.cos(),
            y_high,
            (b_high + 0.012) * t.sin(),
        ));
    }
    let mut indices = Vec::new();
    for j in 0..STEPS as u32 {
        let (lo, hi) = (2 * j, 2 * j + 1);
        indices.extend([lo, hi, hi + 2, lo, hi + 2, lo + 2]);
    }
    Mesh { positions, indices }
}

/// Hip pockets (0 left, 1 right) and an optional ticket pocket (2).
fn pockets(jacket: &Jacket, lv: &Levels, profile: &Profile) -> Vec<Piece> {
    let (w, h, lift, cols, rows) = match jacket.pockets {
        Pockets::Flap => (0.14, 0.04, 0.005, 4, 2),
        Pockets::Jetted => (0.14, 0.008, 0.003, 4, 1),
        Pockets::Patch => (0.13, 0.13, 0.008, 3, 3),
    };
    let y = lv.waist_y - 0.14;
    let a = profile.at(y).0;
    let mut out: Vec<Piece> = [1.0, -1.0]
        .iter()
        .enumerate()
        .map(|(i, &side)| {
            let x = side * 0.45 * a;
            let mesh = geometry::patch(
                profile,
                [x - w / 2.0, x + w / 2.0],
                [y - h / 2.0, y + h / 2.0],
                (cols, rows),
                lift,
            );
            piece(PartName::PocketFlap(i as u8), Material::Cloth, mesh, &TORSO)
        })
        .collect();
    if jacket.ticket_pocket {
        let ticket_y = y + 0.07;
        let x = 0.4 * profile.at(ticket_y).0;
        let mesh = geometry::patch(
            profile,
            [x - 0.025, x + 0.025],
            [ticket_y - 0.01, ticket_y + 0.01],
            (2, 1),
            0.005,
        );
        out.push(piece(
            PartName::PocketFlap(2),
            Material::Cloth,
            mesh,
            &TORSO,
        ));
    }
    out
}

/// Buttons down the front. Double-breasted buttons form two columns.
fn buttons(jacket: &Jacket, lv: &Levels, profile: &Profile) -> Vec<Piece> {
    let double = jacket.breasted == Breasting::Double;
    (0..jacket.buttons as usize)
        .map(|i| {
            let (row, x) = if double {
                (i / 2, if i % 2 == 0 { 0.035 } else { -0.035 })
            } else {
                (i, 0.0)
            };
            let y = lv.top_button_y - 0.07 * row as f32;
            let centre = geometry::surface_point(profile, x, y, 0.006);
            let mesh = geometry::disc(centre, 0.0085, 0.002, 12);
            piece(PartName::Button(i as u8), Material::Button, mesh, &TORSO)
        })
        .collect()
}

/// One sleeve: a tapered tube from the shoulder joint down to the wrist.
fn sleeve(side: f32, fit_scale: f32, pad: f32, lv: &Levels) -> Mesh {
    let top = 0.055 * fit_scale + pad;
    let (mid, bottom) = (0.048 * fit_scale, 0.042 * fit_scale);
    let profile = Profile::new(vec![
        Ring {
            y: lv.wrist_y,
            a: bottom,
            b: bottom,
        },
        Ring {
            y: lv.elbow_y,
            a: mid,
            b: mid,
        },
        Ring {
            y: lv.shoulder_y,
            a: top,
            b: top,
        },
    ]);
    geometry::loft(
        side * lv.shoulder_half,
        &profile.rings(),
        SEGMENTS,
        |_, _| true,
    )
}
