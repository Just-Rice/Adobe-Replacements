//! One family: Instrument Sans (OFL-1.1, see `ATTRIBUTION.md`).

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

static REGULAR: &[u8] = include_bytes!("../fonts/InstrumentSans-Regular.ttf");
/// The same letters with figures of one width, so a changing number does not shuffle sideways.
static FIGURES: &[u8] = include_bytes!("../fonts/InstrumentSans-Figures.ttf");
static MEDIUM: &[u8] = include_bytes!("../fonts/InstrumentSans-Medium.ttf");
static SEMIBOLD: &[u8] = include_bytes!("../fonts/InstrumentSans-SemiBold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    /// Regular with figures of one width, for values.
    Figures,
    Medium,
    SemiBold,
}

impl Weight {
    pub fn name(self) -> &'static str {
        match self {
            Weight::Regular => "instrument-sans",
            Weight::Figures => "instrument-sans-figures",
            Weight::Medium => "instrument-sans-medium",
            Weight::SemiBold => "instrument-sans-semibold",
        }
    }
}

/// Puts Instrument Sans in front of `families`, leaving everything the app already had behind it as
/// fallback for the scripts and symbols it does not cover.
pub fn lead(fonts: &mut FontDefinitions, families: &[(FontFamily, Weight)]) {
    for (weight, bytes) in [
        (Weight::Regular, REGULAR),
        (Weight::Figures, FIGURES),
        (Weight::Medium, MEDIUM),
        (Weight::SemiBold, SEMIBOLD),
    ] {
        let mut data = FontData::from_static(bytes);
        if weight == Weight::Figures {
            // Figures have no descenders, so centring the line sets them low. Lift them to the middle.
            data.tweak.y_offset_factor = -0.07;
        }
        fonts.font_data.insert(weight.name().to_owned(), Arc::new(data));
    }
    for (family, weight) in families {
        let stack = fonts.families.entry(family.clone()).or_default();
        stack.retain(|n| n != weight.name());
        stack.insert(0, weight.name().to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leads_and_keeps_fallbacks() {
        let mut f = FontDefinitions::empty();
        f.families.insert(FontFamily::Proportional, vec!["old".into()]);
        let semi = FontFamily::Name("semibold".into());
        let ask = [
            (FontFamily::Proportional, Weight::Regular),
            (semi.clone(), Weight::SemiBold),
        ];
        lead(&mut f, &ask);
        lead(&mut f, &ask);
        assert_eq!(f.families[&FontFamily::Proportional], ["instrument-sans", "old"]);
        assert_eq!(f.families[&semi], ["instrument-sans-semibold"]);
    }
}
