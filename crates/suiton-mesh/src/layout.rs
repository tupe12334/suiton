//! Body landmarks derived from the measurements. Metres, origin at the hip joints, Y up.

use suiton_design::Measurements;

/// Waist height above the hip joints. A fixed body landmark, not a measurement.
const WAIST_Y: f32 = 0.12;

/// Heights and half-widths that the jacket, trousers and skeleton share.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Levels {
    pub hip_half: f32,
    pub shoulder_half: f32,
    pub hem_y: f32,
    pub waist_y: f32,
    pub chest_y: f32,
    pub shoulder_y: f32,
    pub elbow_y: f32,
    pub wrist_y: f32,
    pub neck_y: f32,
    /// Top button of the jacket. The open V runs from here up to the neck.
    pub top_button_y: f32,
    pub knee_y: f32,
    pub ankle_y: f32,
}

impl Levels {
    pub fn new(m: &Measurements) -> Self {
        let height = m.height / 100.0;
        // Hip joints sit about 10 cm above the crotch.
        let hip_height = m.inseam / 100.0 + 0.10;
        let shoulder_y = 0.82 * height - hip_height;
        let neck_y = 0.87 * height - hip_height;
        let chest_y = WAIST_Y + 0.6 * (shoulder_y - WAIST_Y);
        // Hip joint to ankle.
        let leg = hip_height - 0.07;
        Self {
            hip_half: m.hips / 100.0 * 0.095,
            shoulder_half: m.shoulder_width / 200.0,
            hem_y: neck_y - m.jacket_length / 100.0,
            waist_y: WAIST_Y,
            chest_y,
            shoulder_y,
            elbow_y: shoulder_y - m.arm_length / 200.0,
            wrist_y: shoulder_y - m.arm_length / 100.0,
            neck_y,
            top_button_y: neck_y - 0.22,
            knee_y: -leg / 2.0,
            ankle_y: -leg,
        }
    }
}
