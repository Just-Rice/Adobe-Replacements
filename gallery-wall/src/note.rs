//! Notes: what just happened, how to take it back, and what to do next.
//!
//! Every app shows the same slip of paper in the same place (bottom centre) for the same three
//! situations, so nobody has to learn a second pattern:
//!
//! * [`Tone::Did`]: something finished that is easy to miss or hard to get back. Offers Undo.
//! * [`Tone::Working`]: something is still running. Says how far along it is, and offers Cancel.
//! * [`Tone::Failed`]: something went wrong. Says what, keeps the work safe, offers the way on, and
//!   stays until it is read.
//!
//! A brush stroke needs no note: the work itself is the feedback. [`needs_a_word`] draws that line.

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::words::{Say, say, say_with};
use crate::{Palette, motion, size, space, style};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Did,
    /// How far along, 0 to 1, when that is known.
    Working(Option<f32>),
    Failed,
}

impl Tone {
    /// How long the note stays, in seconds. Failures wait to be read; work in progress stays put.
    pub fn stays(self) -> f64 {
        match self {
            Tone::Did => 6.0,
            Tone::Working(_) => f64::INFINITY,
            Tone::Failed => 20.0,
        }
    }
}

/// One thing the person can do from the note. `label` is already translated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action<'a> {
    pub id: &'a str,
    pub label: &'a str,
}

/// A note, with its text already translated.
#[derive(Clone, Copy, Debug)]
pub struct Note<'a> {
    pub tone: Tone,
    pub text: &'a str,
    pub actions: &'a [Action<'a>],
    /// How far above its usual place to sit, when something else is already there.
    pub lift: f32,
}

/// A note an app keeps between frames: the message, what it offers, and the document state it is
/// about. Once the document has moved on, its Undo would undo something else, so apps drop it when
/// `revision` no longer matches.
#[derive(Clone, Debug, PartialEq)]
pub struct Slip {
    pub tone: Tone,
    pub text: String,
    /// `(id, label)`, in order.
    pub actions: Vec<(String, String)>,
    pub revision: u64,
}

/// The ids of the two actions every app has.
pub const UNDO: &str = "undo";
pub const REDO: &str = "redo";

impl Slip {
    /// Something finished; offers Undo.
    pub fn did(lang: &str, text: String, revision: u64) -> Slip {
        let undo = (UNDO.to_owned(), say(lang, Say::Undo).to_owned());
        Slip {
            tone: Tone::Did,
            text,
            actions: vec![undo],
            revision,
        }
    }

    /// `step` was undone; offers Redo.
    pub fn undid(lang: &str, step: &str, revision: u64) -> Slip {
        let redo = (REDO.to_owned(), say(lang, Say::Redo).to_owned());
        Slip {
            tone: Tone::Did,
            text: say_with(lang, Say::Undid, "step", step),
            actions: vec![redo],
            revision,
        }
    }

    /// `step` was put back; offers Undo.
    pub fn redid(lang: &str, step: &str, revision: u64) -> Slip {
        Slip::did(lang, say_with(lang, Say::Redid, "step", step), revision)
    }

    /// Something to know, with nothing to do about it.
    pub fn plain(text: String, revision: u64) -> Slip {
        Slip {
            tone: Tone::Did,
            text,
            actions: Vec::new(),
            revision,
        }
    }

    /// Something went wrong. `raw` is tidied into a [`sentence`].
    pub fn failed(raw: &str, revision: u64) -> Slip {
        Slip {
            tone: Tone::Failed,
            text: sentence(raw),
            actions: Vec::new(),
            revision,
        }
    }

    /// Draw it with [`show`].
    pub fn show(&self, ctx: &egui::Context, p: &Palette, area: Rect, lift: f32) -> Shown {
        let actions: Vec<Action<'_>> = self.actions.iter().map(|(id, label)| Action { id, label }).collect();
        show(
            ctx,
            p,
            area,
            &Note {
                tone: self.tone,
                text: &self.text,
                actions: &actions,
                lift,
            },
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub rect: Rect,
    /// The [`Action::id`] that was clicked.
    pub clicked: Option<String>,
    /// The note was closed, or its time is up. The app should forget the message.
    pub gone: bool,
}

/// Remembers when a message first appeared, so apps that keep a plain status string need no
/// bookkeeping of their own. Resting the pointer on the note stops the clock.
#[derive(Clone, Debug, Default)]
struct Clock {
    text: String,
    born: f64,
    hovered: bool,
    seen: f64,
}

/// Show `note` at the bottom centre of `area`.
pub fn show(ctx: &egui::Context, p: &Palette, area: Rect, note: &Note<'_>) -> Shown {
    let id = egui::Id::new("gallery-wall.note");
    let now = ctx.input(|i| i.time);
    let mut clock: Clock = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    // A new message, or the same one again after it had gone.
    if clock.text != note.text || now - clock.seen > 1.0 {
        clock = Clock {
            text: note.text.to_owned(),
            born: now,
            hovered: false,
            seen: now,
        };
    }
    if clock.hovered {
        clock.born += now - clock.seen;
    }
    clock.seen = now;
    let age = now - clock.born;
    let left = note.tone.stays() - age;
    if left <= 0.0 {
        ctx.data_mut(|d| d.remove::<Clock>(id));
        return Shown {
            rect: Rect::NOTHING,
            clicked: None,
            gone: true,
        };
    }
    let fade = motion::settle((age as f32 / motion::SETTLE).min(left as f32 / motion::FADE));

    let mut out = Shown {
        rect: Rect::NOTHING,
        clicked: None,
        gone: false,
    };
    let wide = (area.width() - 2.0 * (space::XL + space::L)).clamp(80.0, 560.0);
    let at = area.center_bottom() - vec2(0.0, space::XL + note.lift);
    let shown = egui::Area::new(id)
        .order(egui::Order::Tooltip)
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(at)
        .show(ctx, |ui| {
            ui.set_opacity(fade);
            egui::Frame::NONE
                .fill(p.paper)
                .stroke(Stroke::new(1.0, p.edge))
                .shadow(style::lifted(p))
                .inner_margin(egui::Margin::symmetric(space::L as i8, space::M as i8))
                .show(ui, |ui| {
                    ui.set_max_width(wide);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = space::M;
                        if note.tone != Tone::Did {
                            let (dot, _) = ui.allocate_exact_size(vec2(space::S, size::BODY), Sense::hover());
                            style::mark(ui.painter(), dot.center(), 3.5, p);
                        }
                        // Leave room for the actions, so a long message wraps instead of pushing them out.
                        let actions: f32 = note
                            .actions
                            .iter()
                            .map(|a| a.label.chars().count() as f32 * 7.5 + 28.0)
                            .sum();
                        let room = (wide - actions - 72.0).max(wide.min(120.0) - 40.0);
                        let font = FontId::proportional(size::BODY);
                        let galley = ui.painter().layout(note.text.to_owned(), font.clone(), p.ink, room);
                        ui.add(egui::Label::new(galley).selectable(false));
                        if let Tone::Working(Some(f)) = note.tone {
                            let f = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
                            ui.label(
                                egui::RichText::new(format!("{:.0}%", f * 100.0))
                                    .size(size::BODY)
                                    .color(p.label),
                            );
                        }
                        for a in note.actions {
                            if link(ui, a.label, &font, p).clicked() {
                                out.clicked = Some(a.id.to_owned());
                            }
                        }
                        if !matches!(note.tone, Tone::Working(_)) && close(ui, p).clicked() {
                            out.gone = true;
                        }
                    });
                    if let Tone::Working(Some(f)) = note.tone {
                        let (bar, _) = ui.allocate_exact_size(vec2(ui.min_rect().width(), 2.0), Sense::hover());
                        let f = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
                        let shown = ui.ctx().animate_value_with_time(id.with("bar"), f, motion::SETTLE);
                        ui.painter().rect_filled(bar, 0.0, p.hairline);
                        ui.painter().rect_filled(
                            Rect::from_min_size(bar.min, vec2(bar.width() * shown, 2.0)),
                            0.0,
                            p.ink,
                        );
                    }
                });
        });
    out.rect = shown.response.rect;
    clock.hovered = shown.response.contains_pointer();
    if out.gone {
        ctx.data_mut(|d| d.remove::<Clock>(id));
    } else {
        ctx.data_mut(|d| d.insert_temp(id, clock));
    }
    // Wake up for the fades and for the moment it leaves; idle in between.
    let next = if fade < 1.0 {
        0.0
    } else {
        (left - f64::from(motion::FADE)).clamp(0.05, 1.0)
    };
    ctx.request_repaint_after(std::time::Duration::from_secs_f64(next));
    out
}

/// An action in words: ink, underlined by a hairline that darkens under the pointer.
pub fn link(ui: &mut egui::Ui, label: &str, font: &FontId, p: &Palette) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), p.ink);
    // Text is small; the place to click is not.
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x, galley.size().y.max(space::XL)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let at = Align2::LEFT_CENTER.anchor_size(rect.left_center(), galley.size());
    let line = if resp.hovered() || resp.has_focus() {
        p.ink
    } else {
        p.edge
    };
    ui.painter()
        .hline(at.x_range(), at.bottom() + 1.0, Stroke::new(1.0, line));
    ui.painter().galley(at.min, galley, p.ink);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn close(ui: &mut egui::Ui, p: &Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(space::XL), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close"));
    let c = if resp.hovered() || resp.has_focus() {
        p.ink
    } else {
        p.label
    };
    let (m, r) = (rect.center(), 4.0);
    let s = Stroke::new(1.2, c);
    ui.painter().line_segment([m - vec2(r, r), m + vec2(r, r)], s);
    ui.painter().line_segment([m + vec2(-r, r), m + vec2(r, -r)], s);
    resp
}

/// Whether a finished command deserves a note. True when it removes or bakes in something: those are
/// the ones people regret, and often the ones they cannot see happen. `command` is an engine command
/// id such as `layer.delete`.
pub fn needs_a_word(command: &str) -> bool {
    const VERBS: [&str; 17] = [
        "delete",
        "remove",
        "clear",
        "flatten",
        "merge",
        "rasterize",
        "discard",
        "crop",
        "trim",
        "ungroup",
        "reset",
        "revert",
        "replace",
        "expand",
        "ripple",
        "cut",
        "outline",
    ];
    let last = command.rsplit('.').next().unwrap_or(command);
    // `deleteLayer`, `layer_delete` and `rippleDelete` are all one word at a time.
    let mut words: Vec<String> = vec![String::new()];
    for c in last.chars() {
        if c.is_ascii_uppercase() || !c.is_ascii_alphanumeric() {
            words.push(String::new());
        }
        if let (true, Some(w)) = (c.is_ascii_alphanumeric(), words.last_mut()) {
            w.push(c.to_ascii_lowercase());
        }
    }
    words.iter().any(|w| VERBS.contains(&w.as_str()))
}

/// A plain sentence that never leaves someone with a bare error code: the first letter raised, a full
/// stop at the end, and nothing added if it already reads as a sentence.
pub fn sentence(raw: &str) -> String {
    let raw = raw.trim();
    let mut chars = raw.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    // Leave a file name or a path as it is written.
    let head = raw.split_whitespace().next().unwrap_or(raw);
    let mut s: String = if head.contains(['.', '/', '\\', '_']) {
        raw.to_owned()
    } else {
        first.to_uppercase().chain(chars).collect()
    };
    if !s.ends_with(['.', '!', '?', '…', ':', ')', '。']) {
        s.push('.');
    }
    s
}

/// Where a note's paper sits for a given size, for apps that lay it out beside other things.
pub fn place(area: Rect, size: Vec2, lift: f32) -> Rect {
    let bottom: Pos2 = area.center_bottom() - vec2(0.0, space::XL + lift);
    Rect::from_min_size(pos2(bottom.x - size.x / 2.0, bottom.y - size.y), size)
}

/// Outline for a field or row that needs attention, used with words next to it.
pub fn needs_attention(painter: &egui::Painter, rect: Rect, p: &Palette) {
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, p.mark), StrokeKind::Inside);
    painter.circle_filled(rect.left_center() - vec2(space::S, 0.0), 2.5, p.mark);
}

/// Text colour for a tone.
pub fn ink_for(tone: Tone, p: &Palette) -> Color32 {
    match tone {
        Tone::Failed | Tone::Did => p.ink,
        Tone::Working(_) => p.label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Wall;

    fn frame(ctx: &egui::Context, time: f64, note: &Note<'_>) -> Shown {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 700.0));
        let input = egui::RawInput {
            time: Some(time),
            screen_rect: Some(area),
            ..Default::default()
        };
        let mut shown = None;
        let mut out = ctx.run_ui(input, |ui| {
            shown = Some(show(ui.ctx(), &Wall::Bright.palette(), area, note))
        });
        out.textures_delta.clear();
        shown.unwrap()
    }

    #[test]
    fn a_finished_note_leaves_and_a_failure_waits() {
        let undo = [Action {
            id: "undo",
            label: "Undo",
        }];
        let did = Note {
            tone: Tone::Did,
            text: "Deleted 3 layers.",
            actions: &undo,
            lift: 0.0,
        };
        let ctx = egui::Context::default();
        assert!(!frame(&ctx, 0.0, &did).gone);
        assert!(!frame(&ctx, 0.9, &did).gone);
        let mut t = 0.9;
        let gone_at = loop {
            t += 0.5;
            if frame(&ctx, t, &did).gone {
                break t;
            }
        };
        assert!((5.9..7.0).contains(&gone_at), "{gone_at}");

        let failed = Note {
            tone: Tone::Failed,
            text: "Couldn't save fox.psd.",
            actions: &[],
            lift: 0.0,
        };
        let ctx = egui::Context::default();
        for i in 0..=20 {
            assert!(!frame(&ctx, f64::from(i) * 0.5, &failed).gone);
        }
    }

    #[test]
    fn a_new_message_starts_its_own_clock() {
        let ctx = egui::Context::default();
        let one = Note {
            tone: Tone::Did,
            text: "One.",
            actions: &[],
            lift: 0.0,
        };
        let two = Note { text: "Two.", ..one };
        for i in 0..11 {
            assert!(!frame(&ctx, f64::from(i) * 0.5, &one).gone);
        }
        for i in 11..20 {
            assert!(!frame(&ctx, f64::from(i) * 0.5, &two).gone, "{i}");
        }
    }

    #[test]
    fn a_long_message_stays_inside_the_window() {
        let ctx = egui::Context::default();
        let long = "The disk is full, so nothing was written. ".repeat(12);
        let undo = [
            Action {
                id: "retry",
                label: "Try again",
            },
            Action {
                id: "where",
                label: "Save somewhere else",
            },
        ];
        let note = Note {
            tone: Tone::Failed,
            text: &long,
            actions: &undo,
            lift: 0.0,
        };
        frame(&ctx, 0.0, &note);
        let r = frame(&ctx, 0.4, &note).rect;
        assert!(
            r.left() >= 0.0 && r.right() <= 1000.0 && r.top() >= 0.0 && r.bottom() <= 700.0,
            "{r:?}"
        );
    }

    #[test]
    fn only_what_people_regret_gets_a_note() {
        for yes in [
            "layer.delete",
            "layer.deleteLayer",
            "image.flatten",
            "timeline.rippleDelete",
            "edit.clear",
            "page_remove",
        ] {
            assert!(needs_a_word(yes), "{yes}");
        }
        for no in [
            "brush.stroke",
            "layer.setOpacity",
            "view.zoomIn",
            "object.move",
            "layer.new",
            "edit.cutout",
        ] {
            assert!(!needs_a_word(no), "{no}");
        }
    }

    #[test]
    fn errors_read_as_sentences() {
        assert_eq!(sentence("no layer is selected"), "No layer is selected.");
        assert_eq!(sentence("Couldn't open it."), "Couldn't open it.");
        assert_eq!(sentence("fox.psd: not a PSD file"), "fox.psd: not a PSD file.");
        assert_eq!(sentence("  "), "");
    }
}
