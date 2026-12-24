//! The Gallery wall look, shared by all seven apps.
//!
//! The work hangs on a plain wall. Tools are quiet, one red dot marks what is selected or live, and
//! holding Tab steps back so only the work is left. `DESIGN.md` at the root of the repository is the
//! written version of these rules; this crate is the version the apps compile.
//!
//! * [`Palette`]: the bright wall and the dim wall.
//! * [`space`], [`size`], [`motion`]: the one spacing scale, type scale and set of timings.
//! * [`style`]: egui visuals built from a palette.
//! * [`fonts`]: Instrument Sans, put in front of an app's own fallbacks.
//! * [`note`]: what just happened, how to take it back, what to do next.
//! * [`empty`]: a wall with nothing on it yet, and what to do about that.
//! * [`start`]: the first screen of every app.
//! * [`step_back`]: hold Tab to see only the work.
//! * [`words`]: what the shared pieces say, in every language the apps ship.

pub mod empty;
pub mod fonts;
pub mod note;
pub mod palette;
pub mod start;
pub mod step_back;
pub mod style;
pub mod words;

pub use palette::{Palette, Wall};

/// The spacing scale in points. Nothing in the interface is spaced by any other number.
pub mod space {
    pub const HAIR: f32 = 1.0;
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 40.0;
    /// The least wall left around a piece when it hangs alone.
    pub const WALL: f32 = 64.0;
}

/// The type scale in points. One family, big values, small labels.
pub mod size {
    /// A number someone is changing.
    pub const VALUE: f32 = 34.0;
    /// The one title on a screen.
    pub const TITLE: f32 = 24.0;
    pub const HEADING: f32 = 15.0;
    pub const BODY: f32 = 13.0;
    pub const LABEL: f32 = 12.0;
    pub const SMALL: f32 = 11.0;
    /// The red dot on the tool in hand, across.
    pub const DOT: f32 = 5.0;
}

/// Things settle, and never bounce. Tools fade, and never slide.
pub mod motion {
    /// A piece of work finding its place.
    pub const SETTLE: f32 = 0.24;
    /// A tool or a hover state fading in or out.
    pub const FADE: f32 = 0.12;

    /// Fast at first, then slower until it rests. Never overshoots.
    pub fn settle(t: f32) -> f32 {
        1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
    }
}

#[cfg(test)]
mod tests {
    use super::motion::settle;

    #[test]
    fn motion_rests_without_overshooting() {
        let steps: Vec<f32> = (0..=20).map(|i| settle(i as f32 / 20.0)).collect();
        assert_eq!((steps[0], steps[20]), (0.0, 1.0));
        assert!(steps.windows(2).all(|w| w[1] >= w[0] && w[1] <= 1.0));
        assert_eq!(settle(7.0), 1.0);
    }
}
