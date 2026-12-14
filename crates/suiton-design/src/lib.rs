//! Tailoring model for a men's suit: body measurements, garment choices and cloth.
//!
//! Lengths and circumferences are centimetres. Colours are sRGB bytes.

mod validate;

use serde::{Deserialize, Serialize};

pub use validate::DesignError;

/// A complete suit order: measurements, jacket, trousers and cloth.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuitDesign {
    pub measurements: Measurements,
    pub jacket: Jacket,
    pub trousers: Trousers,
    pub cloth: Cloth,
}

impl SuitDesign {
    /// Checks every tailoring rule. Returns all broken rules, not only the first.
    pub fn validate(&self) -> Result<(), Vec<DesignError>> {
        validate::check(self)
    }
}

/// Body measurements in centimetres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurements {
    /// Floor to crown.
    pub height: f32,
    pub chest: f32,
    pub waist: f32,
    pub hips: f32,
    /// Shoulder point to shoulder point, across the back.
    pub shoulder_width: f32,
    pub neck: f32,
    /// Shoulder point to wrist, arm hanging.
    pub arm_length: f32,
    /// Collar base to hem.
    pub jacket_length: f32,
    /// Crotch to floor.
    pub inseam: f32,
    pub thigh: f32,
}

impl Default for Measurements {
    /// Men's size 40R.
    fn default() -> Self {
        Self {
            height: 180.0,
            chest: 102.0,
            waist: 88.0,
            hips: 100.0,
            shoulder_width: 46.0,
            neck: 40.0,
            arm_length: 64.0,
            jacket_length: 76.0,
            inseam: 81.0,
            thigh: 58.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Breasting {
    #[default]
    Single,
    Double,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Lapel {
    #[default]
    Notch,
    Peak,
    Shawl,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pockets {
    #[default]
    Flap,
    Jetted,
    Patch,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Vents {
    None,
    #[default]
    Center,
    Side,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fit {
    Slim,
    #[default]
    Regular,
    Classic,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Shoulder {
    #[default]
    Natural,
    Structured,
    Roped,
}

/// Jacket choices. Defaults to a single-breasted, two-button notch lapel jacket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Jacket {
    pub breasted: Breasting,
    /// Single-breasted: 1 to 3. Double-breasted: 2, 4 or 6.
    pub buttons: u8,
    pub lapel: Lapel,
    /// Gorge to outer lapel edge.
    pub lapel_width_cm: f32,
    pub pockets: Pockets,
    pub ticket_pocket: bool,
    pub vents: Vents,
    pub fit: Fit,
    pub shoulder: Shoulder,
}

impl Default for Jacket {
    fn default() -> Self {
        Self {
            breasted: Breasting::Single,
            buttons: 2,
            lapel: Lapel::Notch,
            lapel_width_cm: 7.5,
            pockets: Pockets::Flap,
            ticket_pocket: true,
            vents: Vents::Center,
            fit: Fit::Regular,
            shoulder: Shoulder::Natural,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Rise {
    Low,
    #[default]
    Mid,
    High,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pleats {
    #[default]
    None,
    Single,
    Double,
}

/// Trouser choices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trousers {
    pub rise: Rise,
    pub pleats: Pleats,
    pub cuffs: bool,
    /// Flat width of one leg opening. Its circumference is twice this value.
    pub leg_opening_cm: f32,
}

impl Default for Trousers {
    fn default() -> Self {
        Self {
            rise: Rise::Mid,
            pleats: Pleats::None,
            cuffs: false,
            leg_opening_cm: 22.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pattern {
    #[default]
    Plain,
    Pinstripe,
    Chalkstripe,
    Glencheck,
    Windowpane,
    Herringbone,
    Houndstooth,
}

/// Cloth colour and pattern.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cloth {
    /// Base colour, sRGB.
    pub color: [u8; 3],
    pub pattern: Pattern,
    /// Pattern colour, sRGB.
    pub pattern_color: [u8; 3],
    /// Width of one pattern repeat.
    pub pattern_scale_cm: f32,
    /// 0 is matte, 1 is glossy.
    pub sheen: f32,
}

impl Default for Cloth {
    fn default() -> Self {
        Self {
            color: [38, 42, 56],
            pattern: Pattern::Plain,
            pattern_color: [200, 200, 200],
            pattern_scale_cm: 10.0,
            sheen: 0.2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip_keeps_every_field() {
        let design = SuitDesign::default();
        let json = serde_json::to_string(&design).expect("serialises");
        let back: SuitDesign = serde_json::from_str(&json).expect("deserialises");
        assert_eq!(back, design);
    }

    #[test]
    fn json_uses_camel_case_keys() {
        let json = serde_json::to_string(&SuitDesign::default()).expect("serialises");
        assert!(json.contains("\"shoulderWidth\""));
        assert!(json.contains("\"patternScaleCm\""));
        assert!(json.contains("\"legOpeningCm\""));
    }
}
