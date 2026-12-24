//! The first screen of every app: one title, one thing to do, and the way back to earlier work.
//!
//! With recent files the title is "Where you left off". Without any it is a bare wall. Either way
//! the same two actions sit in the same place.

use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, FontId, Rect, Sense, pos2, vec2};

use crate::words::{Say, say};
use crate::{Palette, note, size, space};

/// Text already translated.
#[derive(Clone, Copy, Debug)]
pub struct Start<'a> {
    /// The language the shared words are said in.
    pub lang: &'a str,
    /// The app's own name.
    pub app: &'a str,
    /// Earlier files, newest first: `(name, folder)`.
    pub recent: &'a [(String, String)],
    /// The shortcut for a new document, as the menus show it. Empty for none.
    pub new_keys: &'a str,
    /// The shortcut for Open.
    pub open_keys: &'a str,
    /// Replaces "Drop something here…" where that is not possible.
    pub drop_hint: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    New,
    Open,
    /// The index into [`Start::recent`].
    Recent(usize),
}

/// Width of the column everything is set in.
pub const COLUMN: f32 = 460.0;
const ROW: f32 = 36.0;

/// Draw it in the middle of `rect`. Returns what was picked, and where the column ended so an app can
/// add its own small print underneath.
pub fn show(ui: &mut egui::Ui, rect: Rect, p: &Palette, start: &Start<'_>) -> (Option<Picked>, Rect) {
    let width = COLUMN.min(rect.width() - 2.0 * space::XL).max(80.0);
    // As many earlier files as fit; the actions always do.
    let fixed = 190.0;
    let room = ((rect.height() - fixed - 2.0 * space::XL) / ROW).max(0.0) as usize;
    let recent = &start.recent[..start.recent.len().min(room)];
    let list = if recent.is_empty() {
        0.0
    } else {
        recent.len() as f32 * ROW + space::L
    };
    let column = Align2::CENTER_CENTER.anchor_size(rect.center(), vec2(width, fixed + list));
    let mut picked = None;
    let mut y = column.top();
    let text = |ui: &egui::Ui, y: f32, s: &str, pt: f32, c| {
        let mut job = LayoutJob::simple(s.to_owned(), FontId::proportional(pt), c, width);
        job.wrap = TextWrapping {
            max_width: width,
            max_rows: 2,
            ..Default::default()
        };
        let g = ui.painter().layout_job(job);
        let h = g.size().y;
        ui.painter().galley(pos2(column.left(), y), g, c);
        y + h
    };
    y = text(ui, y, start.app, size::BODY, p.label) + space::S;
    let title = if recent.is_empty() { Say::BareWall } else { Say::LeftOff };
    y = text(ui, y, say(start.lang, title), size::VALUE, p.ink) + space::S;
    if recent.is_empty() {
        let hint = start.drop_hint.unwrap_or(say(start.lang, Say::DropHere));
        y = text(ui, y, hint, size::HEADING, p.label) + space::XL;
    } else {
        y += space::S;
        for (i, (name, folder)) in recent.iter().enumerate() {
            let row = Rect::from_min_size(pos2(column.left(), y), vec2(width, ROW));
            if row_of(ui, row, p, name, folder).clicked() {
                picked = Some(Picked::Recent(i));
            }
            y += ROW;
        }
        y += space::XL;
    }
    let row = Rect::from_min_size(pos2(column.left(), y), vec2(width, 36.0));
    let mut actions = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(row)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    actions.spacing_mut().item_spacing.x = space::XL;
    if main_button(&mut actions, p, say(start.lang, Say::HangNew), start.new_keys).clicked() {
        picked = Some(Picked::New);
    }
    let font = FontId::proportional(size::BODY);
    if note::link(&mut actions, say(start.lang, Say::OpenFile), &font, p).clicked() {
        picked = Some(Picked::Open);
    }
    if !start.open_keys.is_empty() {
        actions.spacing_mut().item_spacing.x = space::S;
        actions.add_space(-space::L);
        actions.label(egui::RichText::new(start.open_keys).size(size::LABEL).color(p.label));
    }
    y = row.bottom() + space::L;
    y = text(ui, y, say(start.lang, Say::StepBack), size::LABEL, p.label);
    (picked, Rect::from_min_max(column.min, pos2(column.right(), y)))
}

/// The one ink button on a screen.
pub fn main_button(ui: &mut egui::Ui, p: &Palette, label: &str, keys: &str) -> egui::Response {
    let (fill, ink) = p.primary();
    let text = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(size::BODY), ink);
    let keys = (!keys.is_empty()).then(|| {
        ui.painter().layout_no_wrap(
            keys.to_owned(),
            FontId::proportional(size::LABEL),
            ink.gamma_multiply(0.72),
        )
    });
    let extra = keys.as_ref().map_or(0.0, |k| k.size().x + space::M);
    let (r, resp) = ui.allocate_exact_size(vec2(text.size().x + extra + 2.0 * space::L, 36.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let down = resp.is_pointer_button_down_on();
    let fill = if down || resp.hovered() {
        fill.gamma_multiply(if down { 0.78 } else { 0.88 })
    } else {
        fill
    };
    ui.painter().rect_filled(r, 0.0, fill);
    if resp.has_focus() {
        let line = egui::Stroke::new(1.5, p.ink);
        ui.painter()
            .rect_stroke(r.expand(2.0), 0.0, line, egui::StrokeKind::Outside);
    }
    let x = r.left() + space::L;
    let w = text.size().x;
    ui.painter()
        .galley(pos2(x, r.center().y - text.size().y / 2.0), text, ink);
    if let Some(k) = keys {
        ui.painter()
            .galley(pos2(x + w + space::M, r.center().y - k.size().y / 2.0), k, ink);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn row_of(ui: &mut egui::Ui, row: Rect, p: &Palette, name: &str, folder: &str) -> egui::Response {
    let resp = ui.allocate_rect(row, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(row.expand2(vec2(space::S, 0.0)), 0.0, p.hover);
    }
    ui.painter()
        .hline(row.x_range(), row.bottom(), egui::Stroke::new(1.0, p.hairline));
    let line = |ui: &egui::Ui, s: &str, pt, c, w: f32| {
        let mut job = LayoutJob::simple_singleline(s.to_owned(), FontId::proportional(pt), c);
        job.wrap = TextWrapping::truncate_at_width(w.max(1.0));
        ui.painter().layout_job(job)
    };
    let n = line(ui, name, size::HEADING, p.ink, row.width() * 0.62);
    let left = row.width() - n.size().x - space::XL;
    ui.painter()
        .galley(pos2(row.left(), row.center().y - n.size().y / 2.0), n, p.ink);
    if left > 40.0 && !folder.is_empty() {
        let f = line(ui, folder, size::LABEL, p.label, left);
        ui.painter().galley(
            pos2(row.right() - f.size().x, row.center().y - f.size().y / 2.0),
            f,
            p.label,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Wall;

    fn pick(recent: &[(String, String)], size: egui::Vec2, at: impl Fn(Rect) -> egui::Pos2) -> Option<Picked> {
        let ctx = egui::Context::default();
        let mut got = None;
        let mut target = egui::Pos2::ZERO;
        for step in 0..4 {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            if step > 0 {
                input.events.push(egui::Event::PointerMoved(target));
            }
            if step >= 2 {
                input.events.push(egui::Event::PointerButton {
                    pos: target,
                    button: egui::PointerButton::Primary,
                    pressed: step == 2,
                    modifiers: Default::default(),
                });
            }
            let mut out = ctx.run_ui(input, |ui| {
                let start = Start {
                    lang: "en",
                    app: "App",
                    recent,
                    new_keys: "Ctrl+N",
                    open_keys: "",
                    drop_hint: None,
                };
                let rect = ui.max_rect();
                let (p, col) = show(ui, rect, &Wall::Bright.palette(), &start);
                target = at(col);
                got = p.or(got);
            });
            out.textures_delta.clear();
        }
        got
    }

    #[test]
    fn a_recent_file_opens_from_its_row_and_new_from_the_button() {
        let files = [
            ("a.psd".to_owned(), "/x".to_owned()),
            ("b.psd".to_owned(), String::new()),
        ];
        let new = |col: Rect| pos2(col.left() + 30.0, col.bottom() - 14.0 - space::L - 18.0);
        assert_eq!(pick(&files, vec2(1200.0, 800.0), new), Some(Picked::New));
        assert_eq!(pick(&[], vec2(1200.0, 800.0), new), Some(Picked::New));
        let second = |col: Rect| new(col) - vec2(0.0, 18.0 + space::XL + ROW / 2.0);
        assert_eq!(pick(&files, vec2(1200.0, 800.0), second), Some(Picked::Recent(1)));
    }

    #[test]
    fn a_short_window_drops_files_before_it_drops_the_button() {
        let files: Vec<_> = (0..20).map(|i| (format!("{i}"), String::new())).collect();
        let new = |col: Rect| pos2(col.left() + 30.0, col.bottom() - 14.0 - space::L - 18.0);
        assert_eq!(pick(&files, vec2(500.0, 330.0), new), Some(Picked::New));
    }
}
