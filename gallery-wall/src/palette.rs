//! Two walls, one accent.

use egui::Color32;

/// Which wall the work hangs on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Wall {
    /// Daylight. For pages, drawings and layouts.
    #[default]
    Bright,
    /// Lights down. For photographs, film and motion, and for working at night.
    Dim,
}

impl Wall {
    pub const ALL: [Wall; 2] = [Wall::Bright, Wall::Dim];

    pub fn label(self) -> &'static str {
        match self {
            Wall::Bright => "Gallery Wall",
            Wall::Dim => "Gallery Wall (Dim)",
        }
    }

    /// The name used in preferences and over the control channel.
    pub fn id(self) -> &'static str {
        match self {
            Wall::Bright => "wall",
            Wall::Dim => "wallDim",
        }
    }

    /// Reads [`Wall::id`] and [`Wall::label`], ignoring case, spaces and punctuation.
    pub fn from_name(s: &str) -> Option<Wall> {
        let key: String = s
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        match key.as_str() {
            "wall" | "gallerywall" | "brightwall" | "wallbright" => Some(Wall::Bright),
            "walldim" | "gallerywalldim" | "dimwall" => Some(Wall::Dim),
            _ => None,
        }
    }

    pub fn palette(self) -> Palette {
        Palette::of(self)
    }
}

/// Every colour the interface may use. `mark` is the only accent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub wall: Wall,
    /// Behind the tools. Tools sit straight on it: there are no panels.
    pub ground: Color32,
    /// Behind the work, a step away from `ground` so the piece stands out.
    pub hang: Color32,
    /// Fields, menus and dialogs: a sheet of paper on the wall.
    pub paper: Color32,
    pub ink: Color32,
    /// Labels and secondary text. Readable at 11 points on `ground` and `paper`.
    pub label: Color32,
    /// Hints and things that cannot be used right now.
    pub faint: Color32,
    pub hairline: Color32,
    /// The edge of something that can be typed in or grabbed.
    pub edge: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    /// The row, clip or tool that is selected. The red dot goes with it.
    pub selected: Color32,
    /// Selected text.
    pub text_selection: Color32,
    /// The red dot: selected, live, or asking for attention. The only accent there is.
    pub mark: Color32,
    pub on_mark: Color32,
    /// "Look at this before you go on". Words carry the meaning, the colour only helps.
    pub caution: Color32,
    /// Finished and safe, in the few places that show it by colour (caches, renders).
    pub done: Color32,
    /// The shadow under the work itself. Nothing else casts one, except paper laid over the wall.
    pub shadow: Color32,
    /// Dims the wall behind a dialog.
    pub scrim: Color32,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Palette {
    pub fn of(wall: Wall) -> Self {
        match wall {
            Wall::Bright => Palette {
                wall,
                ground: hex(0xEBECEC),
                hang: hex(0xE1E3E3),
                paper: hex(0xFAFAFA),
                ink: hex(0x17181A),
                label: hex(0x5A5D62),
                faint: hex(0x7B7E83),
                hairline: hex(0xCFD1D2),
                edge: hex(0xB2B5B8),
                hover: hex(0xDFE1E2),
                pressed: hex(0xD3D6D7),
                selected: hex(0xD6D9DA),
                text_selection: hex(0xC6CACD),
                mark: hex(0xCF2A1A),
                on_mark: hex(0xFFFFFF),
                caution: hex(0x875300),
                done: hex(0x2E6B45),
                shadow: Color32::from_black_alpha(46),
                scrim: Color32::from_black_alpha(70),
            },
            Wall::Dim => Palette {
                wall,
                ground: hex(0x202123),
                hang: hex(0x18191A),
                paper: hex(0x2A2B2E),
                ink: hex(0xECECEA),
                label: hex(0xA8AAAD),
                faint: hex(0x85888C),
                hairline: hex(0x393B3E),
                edge: hex(0x54575B),
                hover: hex(0x2E3033),
                pressed: hex(0x3A3C40),
                selected: hex(0x3A3C40),
                text_selection: hex(0x4C5055),
                mark: hex(0xF2604D),
                on_mark: hex(0x17181A),
                caution: hex(0xDDA94B),
                done: hex(0x7DB48E),
                shadow: Color32::from_black_alpha(130),
                scrim: Color32::from_black_alpha(130),
            },
        }
    }

    pub fn is_dim(&self) -> bool {
        self.wall == Wall::Dim
    }

    /// The main button on a screen: ink on the wall, never the red.
    pub fn primary(&self) -> (Color32, Color32) {
        match self.wall {
            Wall::Bright => (self.ink, self.paper),
            Wall::Dim => (self.ink, hex(0x17181A)),
        }
    }
}

/// WCAG contrast between two opaque colours, from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let f = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_everywhere_it_can_land() {
        for wall in Wall::ALL {
            let p = wall.palette();
            for (name, back) in [
                ("ground", p.ground),
                ("hang", p.hang),
                ("paper", p.paper),
                ("selected", p.selected),
            ] {
                assert!(contrast(p.ink, back) >= 9.0, "{wall:?} ink on {name}");
                assert!(
                    contrast(p.label, back) >= 4.5,
                    "{wall:?} label on {name}: {}",
                    contrast(p.label, back)
                );
            }
            assert!(contrast(p.faint, p.ground) >= 3.0, "{wall:?} faint");
            assert!(contrast(p.on_mark, p.mark) >= 4.5, "{wall:?} text on the red");
            assert!(contrast(p.mark, p.ground) >= 4.0, "{wall:?} the red dot");
            assert!(contrast(p.caution, p.ground) >= 4.5, "{wall:?} caution");
            let (fill, text) = p.primary();
            assert!(contrast(fill, text) >= 9.0, "{wall:?} primary button");
        }
    }

    /// One accent: every colour that is not a signal is close to grey.
    #[test]
    fn only_signals_have_colour() {
        let grey = |c: Color32| c.r().max(c.g()).max(c.b()) - c.r().min(c.g()).min(c.b()) <= 10;
        for wall in Wall::ALL {
            let p = wall.palette();
            for c in [
                p.ground,
                p.hang,
                p.paper,
                p.ink,
                p.label,
                p.faint,
                p.hairline,
                p.edge,
                p.hover,
                p.pressed,
                p.selected,
                p.text_selection,
            ] {
                assert!(grey(c), "{wall:?} {c:?}");
            }
            assert!(!grey(p.mark));
        }
    }

    #[test]
    fn names_round_trip() {
        for wall in Wall::ALL {
            assert_eq!(Wall::from_name(wall.id()), Some(wall));
            assert_eq!(Wall::from_name(wall.label()), Some(wall));
        }
        assert_eq!(Wall::from_name("Studio"), None);
    }
}
