//! Tailoring rules. Each broken rule becomes one [`DesignError`].

use std::fmt;

use crate::{Breasting, Lapel, SuitDesign};

/// One broken tailoring rule.
#[derive(Debug, Clone, PartialEq)]
pub enum DesignError {
    /// A value lies outside its allowed range.
    OutOfRange {
        field: &'static str,
        value: f32,
        min: f32,
        max: f32,
    },
    /// The button count does not suit the breasting.
    Buttons {
        field: &'static str,
        message: &'static str,
    },
    /// A lapel does not suit the jacket style.
    Style {
        field: &'static str,
        message: &'static str,
    },
    /// Two measurements contradict each other.
    Relation {
        field: &'static str,
        message: &'static str,
    },
}

impl DesignError {
    /// The camelCase name of the field that broke the rule.
    pub fn field(&self) -> &'static str {
        match self {
            Self::OutOfRange { field, .. }
            | Self::Buttons { field, .. }
            | Self::Style { field, .. }
            | Self::Relation { field, .. } => field,
        }
    }
}

impl fmt::Display for DesignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange {
                field,
                value,
                min,
                max,
            } => write!(f, "{field} must be between {min} and {max}, got {value}"),
            Self::Buttons { message, .. }
            | Self::Style { message, .. }
            | Self::Relation { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for DesignError {}

pub(crate) fn check(design: &SuitDesign) -> Result<(), Vec<DesignError>> {
    let mut errors = Vec::new();
    let (m, j, t, c) = (
        &design.measurements,
        &design.jacket,
        &design.trousers,
        &design.cloth,
    );

    let ranges = [
        ("height", m.height, 140.0, 210.0),
        ("chest", m.chest, 70.0, 160.0),
        ("waist", m.waist, 50.0, 150.0),
        ("hips", m.hips, 70.0, 170.0),
        ("shoulderWidth", m.shoulder_width, 30.0, 60.0),
        ("neck", m.neck, 30.0, 50.0),
        ("armLength", m.arm_length, 45.0, 80.0),
        ("jacketLength", m.jacket_length, 55.0, 95.0),
        ("inseam", m.inseam, 60.0, 100.0),
        ("thigh", m.thigh, 40.0, 90.0),
        ("lapelWidthCm", j.lapel_width_cm, 4.0, 12.0),
        ("legOpeningCm", t.leg_opening_cm, 14.0, 35.0),
        ("patternScaleCm", c.pattern_scale_cm, 0.5, 50.0),
        ("sheen", c.sheen, 0.0, 1.0),
    ];
    for (field, value, min, max) in ranges {
        if !(min..=max).contains(&value) {
            errors.push(DesignError::OutOfRange {
                field,
                value,
                min,
                max,
            });
        }
    }

    if m.waist > m.chest + 30.0 {
        errors.push(DesignError::Relation {
            field: "waist",
            message: "waist must not exceed chest plus 30 cm",
        });
    }
    if m.hips > m.chest + 40.0 {
        errors.push(DesignError::Relation {
            field: "hips",
            message: "hips must not exceed chest plus 40 cm",
        });
    }

    let buttons_ok = match j.breasted {
        Breasting::Single => (1..=3).contains(&j.buttons),
        Breasting::Double => matches!(j.buttons, 2 | 4 | 6),
    };
    if !buttons_ok {
        let message = match j.breasted {
            Breasting::Single => "single-breasted jackets have 1 to 3 buttons",
            Breasting::Double => "double-breasted jackets have 2, 4 or 6 buttons",
        };
        errors.push(DesignError::Buttons {
            field: "buttons",
            message,
        });
    }

    let shawl_ok = j.breasted == Breasting::Single && (1..=2).contains(&j.buttons);
    if j.lapel == Lapel::Shawl && !shawl_ok {
        errors.push(DesignError::Style {
            field: "lapel",
            message: "shawl lapels need a single-breasted jacket with 1 or 2 buttons",
        });
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Jacket, Pattern};

    fn with_jacket(jacket: Jacket) -> SuitDesign {
        SuitDesign {
            jacket,
            ..SuitDesign::default()
        }
    }

    fn jacket(breasted: Breasting, buttons: u8, lapel: Lapel) -> Jacket {
        Jacket {
            breasted,
            buttons,
            lapel,
            ..Jacket::default()
        }
    }

    #[test]
    fn default_design_is_valid() {
        assert_eq!(SuitDesign::default().validate(), Ok(()));
    }

    #[test]
    fn single_breasted_buttons_must_be_one_to_three() {
        for buttons in [0, 4] {
            let d = with_jacket(jacket(Breasting::Single, buttons, Lapel::Notch));
            let errors = d.validate().expect_err("rule must reject");
            assert!(errors.iter().any(|e| e.field() == "buttons"));
        }
        let d = with_jacket(jacket(Breasting::Single, 3, Lapel::Notch));
        assert!(d.validate().is_ok());
    }

    #[test]
    fn double_breasted_buttons_must_be_two_four_or_six() {
        for buttons in [1, 3, 5, 8] {
            let d = with_jacket(jacket(Breasting::Double, buttons, Lapel::Peak));
            assert!(d.validate().is_err(), "{buttons} buttons must fail");
        }
        for buttons in [2, 4, 6] {
            let d = with_jacket(jacket(Breasting::Double, buttons, Lapel::Peak));
            assert!(d.validate().is_ok(), "{buttons} buttons must pass");
        }
    }

    #[test]
    fn shawl_lapel_needs_single_breasted_with_one_or_two_buttons() {
        let bad = [
            jacket(Breasting::Single, 3, Lapel::Shawl),
            jacket(Breasting::Double, 2, Lapel::Shawl),
        ];
        for j in bad {
            let errors = with_jacket(j).validate().expect_err("rule must reject");
            assert!(errors.iter().any(|e| e.field() == "lapel"));
        }
        let good = jacket(Breasting::Single, 1, Lapel::Shawl);
        assert!(with_jacket(good).validate().is_ok());
    }

    #[test]
    fn chest_outside_human_range_is_rejected() {
        let mut d = SuitDesign::default();
        d.measurements.chest = 60.0;
        let errors = d.validate().expect_err("rule must reject");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].field(), "chest");
        assert!(errors[0].to_string().contains("between 70 and 160"));
    }

    #[test]
    fn waist_more_than_thirty_cm_above_chest_is_rejected() {
        let mut d = SuitDesign::default();
        d.measurements.waist = 140.0;
        d.measurements.chest = 100.0;
        let errors = d.validate().expect_err("rule must reject");
        assert!(errors.iter().any(|e| e.field() == "waist"));
    }

    #[test]
    fn every_broken_rule_is_reported() {
        let mut d = SuitDesign::default();
        d.measurements.height = 100.0;
        d.cloth.sheen = 2.0;
        d.cloth.pattern = Pattern::Herringbone;
        let errors = d.validate().expect_err("rules must reject");
        assert_eq!(errors.len(), 2);
    }
}
