//! Step back: hold Tab and everything but the work leaves the wall.
//!
//! The piece hangs alone with a museum label beside it, and comes back to the desk when Tab is let
//! go. The app draws its canvas as usual (fitted, panels hidden); [`cover`] paints bare wall over
//! everything around the piece.
//!
//! A quick tap of Tab keeps doing whatever the app already used it for.

use egui::{Color32, FontId, Key, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::{Palette, motion, size, space, style};

/// How long Tab is held before the wall clears. Shorter than this is a tap.
pub const HOLD: f64 = 0.22;

#[derive(Clone, Copy, Debug, Default)]
struct State {
    since: Option<f64>,
    open: bool,
}

/// What changed this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Step {
    /// The wall is clear, or on its way there: draw with [`cover`].
    pub open: bool,
    /// It opened this frame. Save the view and fit the work to the window.
    pub opened: bool,
    /// It closed this frame. Put the view back.
    pub closed: bool,
    /// 0 while the tools are still there, 1 when only the work is left. Settled.
    pub shown: f32,
}

/// Follow the Tab key. Call once at the top of a frame, before the app reads its shortcuts.
///
/// `allowed` is false while Tab means something else: typing in a field, or a dialog in front.
pub fn follow(ctx: &egui::Context, allowed: bool) -> Step {
    let id = egui::Id::new("gallery-wall.step-back");
    let mut s: State = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let was = s.open;
    let (now, down, pressed, focused) = ctx.input_mut(|i| {
        // Holding a key repeats it. The app sees the first press only, so a hold is not many taps.
        i.events.retain(|e| {
            !matches!(
                e,
                egui::Event::Key {
                    key: Key::Tab,
                    pressed: true,
                    repeat: true,
                    ..
                }
            )
        });
        (
            i.time,
            i.key_down(Key::Tab),
            i.key_pressed(Key::Tab) && i.modifiers.is_none(),
            i.focused,
        )
    });
    if pressed && allowed && s.since.is_none() {
        s.since = Some(now);
    }
    if !down || !focused {
        s.since = None;
    }
    s.open = s.since.is_some_and(|t| now - t >= HOLD);
    if s.since.is_some() && !s.open {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    ctx.data_mut(|d| d.insert_temp(id, s));
    let raw = ctx.animate_bool_with_time(id.with("shown"), s.open, motion::SETTLE);
    Step {
        open: s.open,
        opened: s.open && !was,
        closed: was && !s.open,
        shown: motion::settle(raw),
    }
}

/// The museum label. Text already translated.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plaque {
    /// What the piece is called.
    pub title: String,
    /// Medium, size, date: one fact a line, as on a real label.
    pub lines: Vec<String>,
}

/// How much wall to leave around the piece when fitting it: `(sides and top, bottom)`. The label
/// hangs in the space below.
pub fn margins(area: Rect) -> (f32, f32) {
    let m = (area.width().min(area.height()) * 0.08).max(space::WALL);
    (m, m + space::WALL)
}

/// The largest rectangle with the proportions of `work` that hangs well in `area`.
pub fn hang(area: Rect, work: egui::Vec2) -> Rect {
    let (side, bottom) = margins(area);
    let room = Rect::from_min_max(area.min + vec2(side, side), area.max - vec2(side, bottom));
    let room = if room.is_positive() { room } else { area };
    let (w, h) = (work.x.max(1.0), work.y.max(1.0));
    let k = (room.width() / w).min(room.height() / h);
    Rect::from_center_size(room.center(), vec2(w * k, h * k))
}

/// Paint the wall over everything in `area` except `piece`, then the shadow and the label.
///
/// `painter` must be on a layer above the app's tools and cover `area`.
pub fn cover(painter: &egui::Painter, area: Rect, piece: Rect, p: &Palette, shown: f32, plaque: &Plaque) {
    let a = shown.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let wall = style::faded(p.ground, a);
    let piece = piece.intersect(area);
    if !piece.is_positive() {
        painter.rect_filled(area, 0.0, wall);
        return;
    }
    for r in around(area, piece) {
        painter.rect_filled(r, 0.0, wall);
    }
    // The shadow is wall-side only: clip it to the four strips so it never tints the work.
    let mut shadow = style::hung(p);
    shadow.color = style::faded(shadow.color, a);
    for r in around(area, piece) {
        painter
            .with_clip_rect(r.intersect(painter.clip_rect()))
            .add(shadow.as_shape(piece, 0.0));
    }
    painter.rect_stroke(
        piece,
        0.0,
        Stroke::new(1.0, style::faded(p.hairline, a)),
        StrokeKind::Outside,
    );
    label(painter, area, piece, p, a, plaque);
}

/// The four strips of `area` around `piece`.
fn around(area: Rect, piece: Rect) -> [Rect; 4] {
    [
        Rect::from_min_max(area.min, pos2(area.right(), piece.top())),
        Rect::from_min_max(pos2(area.left(), piece.bottom()), area.max),
        Rect::from_min_max(pos2(area.left(), piece.top()), pos2(piece.left(), piece.bottom())),
        Rect::from_min_max(pos2(piece.right(), piece.top()), pos2(area.right(), piece.bottom())),
    ]
}

fn label(painter: &egui::Painter, area: Rect, piece: Rect, p: &Palette, a: f32, plaque: &Plaque) {
    let ink = style::faded(p.ink, a);
    let grey = style::faded(p.label, a);
    let wide = 260.0_f32.min(area.width() - 2.0 * space::L).max(60.0);
    let title = clipped(painter, &plaque.title, size::HEADING, ink, wide);
    let lines: Vec<_> = plaque
        .lines
        .iter()
        .map(|l| clipped(painter, l, size::LABEL, grey, wide))
        .collect();
    let tall = title.size().y + space::XS + lines.iter().map(|g| g.size().y).sum::<f32>();
    // Beside the piece at its foot when there is room, as in a gallery; otherwise under it.
    let beside = area.right() - piece.right() >= wide + space::XL + space::L;
    let mut at = if beside {
        pos2(piece.right() + space::XL, piece.bottom() - tall)
    } else {
        pos2(piece.left().max(area.left() + space::L), piece.bottom() + space::XL)
    };
    at.y = at.y.min(area.bottom() - tall - space::S).max(area.top());
    let step = title.size().y + space::XS;
    painter.galley(at, title, ink);
    at.y += step;
    for g in lines {
        let h = g.size().y;
        painter.galley(at, g, grey);
        at.y += h;
    }
}

fn clipped(painter: &egui::Painter, text: &str, size: f32, c: Color32, wide: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(size), c);
    job.wrap = egui::text::TextWrapping::truncate_at_width(wide);
    painter.layout_job(job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Wall;

    fn key(pressed: bool, repeat: bool) -> egui::Event {
        egui::Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed,
            repeat,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn frame(ctx: &egui::Context, time: f64, events: Vec<egui::Event>, allowed: bool) -> (Step, usize) {
        let input = egui::RawInput {
            time: Some(time),
            events,
            focused: true,
            ..Default::default()
        };
        let mut got = (Step::default(), 0);
        let mut out = ctx.run_ui(input, |ui| {
            let s = follow(ui.ctx(), allowed);
            got = (s, ui.ctx().input(|i| i.num_presses(Key::Tab)));
        });
        out.textures_delta.clear();
        got
    }

    #[test]
    fn a_tap_is_still_a_tap() {
        let ctx = egui::Context::default();
        let (s, presses) = frame(&ctx, 0.0, vec![key(true, false)], true);
        assert!(!s.open && presses == 1, "the app still gets its Tab");
        assert!(!frame(&ctx, 0.1, vec![key(false, false)], true).0.open);
        assert!(!frame(&ctx, 1.0, vec![], true).0.open);
    }

    #[test]
    fn a_hold_opens_once_and_letting_go_closes_once() {
        let ctx = egui::Context::default();
        frame(&ctx, 0.0, vec![key(true, false)], true);
        let (s, presses) = frame(&ctx, 0.3, vec![key(true, true)], true);
        assert!(s.open && s.opened && presses == 0, "repeats are swallowed");
        let (s, _) = frame(&ctx, 1.0, vec![key(true, true)], true);
        assert!(s.open && !s.opened);
        let (s, _) = frame(&ctx, 1.1, vec![key(false, false)], true);
        assert!(!s.open && s.closed);
        assert!(!frame(&ctx, 1.2, vec![], true).0.closed);
    }

    #[test]
    fn never_while_typing() {
        let ctx = egui::Context::default();
        frame(&ctx, 0.0, vec![key(true, false)], false);
        assert!(!frame(&ctx, 0.5, vec![], true).0.open);
    }

    #[test]
    fn the_piece_keeps_its_shape_and_the_strips_miss_it() {
        let area = Rect::from_min_size(pos2(10.0, 20.0), vec2(1400.0, 860.0));
        for work in [vec2(4000.0, 3000.0), vec2(300.0, 2000.0), vec2(0.0, 0.0)] {
            let r = hang(area, work);
            assert!(area.contains_rect(r), "{r:?}");
            assert!((r.aspect_ratio() - work.x.max(1.0) / work.y.max(1.0)).abs() < 0.01);
            let strips = around(area, r);
            assert!(strips.iter().all(|s| !s.intersect(r).is_positive()));
            let total: f32 = strips.iter().map(|s| s.area()).sum::<f32>() + r.area();
            assert!((total - area.area()).abs() < 4.0);
        }
    }

    #[test]
    fn covering_a_tiny_window_is_fine() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 30.0));
            let plaque = Plaque {
                title: "Red fox".into(),
                lines: vec!["14 layers".into(), "3840 × 2160".into()],
            };
            cover(
                ui.painter(),
                area,
                hang(area, vec2(3.0, 2.0)),
                &Wall::Bright.palette(),
                1.0,
                &plaque,
            );
        });
        out.textures_delta.clear();
    }
}
