//! An empty wall: what goes here, and how to put it there.
//!
//! Every list, canvas and panel with nothing in it uses this, so an empty screen always answers the
//! same two questions. A paler patch marks where something could hang.

use egui::{Align2, FontId, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::{Palette, note, size, space};

/// Text already translated.
#[derive(Clone, Copy, Debug)]
pub struct Empty<'a> {
    /// What is missing, in a few words: "Bare wall."
    pub title: &'a str,
    /// What to do about it: "Drop something here and we'll hang it."
    pub body: &'a str,
    pub actions: &'a [note::Action<'a>],
}

/// Draw it in the middle of `rect`. Returns the id of the action that was clicked.
///
/// Small places (a panel, a bin) get the words only; a whole canvas gets the patch as well.
pub fn show(ui: &mut egui::Ui, rect: Rect, p: &Palette, empty: &Empty<'_>) -> Option<String> {
    let big = rect.width() >= 420.0 && rect.height() >= 360.0;
    let painter = ui.painter_at(rect);
    let (title, body) = if big {
        (size::TITLE, size::BODY + 1.0)
    } else {
        (size::BODY, size::LABEL)
    };
    let wrap = (rect.width() - 2.0 * space::L).clamp(40.0, 420.0);
    let centred = |text: &str, font: FontId, colour| {
        let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, colour, wrap);
        job.halign = egui::Align::Center;
        painter.layout_job(job)
    };
    let t = centred(empty.title, FontId::proportional(title), p.ink);
    let b = centred(empty.body, FontId::proportional(body), p.label);
    let gap = if big { space::S } else { space::XS };
    let actions = if empty.actions.is_empty() {
        0.0
    } else {
        space::L + space::XL
    };
    let words = t.size().y + gap + b.size().y + actions;
    let patch = if big {
        (rect.height() * 0.32).clamp(96.0, 220.0)
    } else {
        0.0
    };
    let above = if big { patch + space::XXL } else { 0.0 };
    let mut y = rect.center().y - (above + words) / 2.0;
    let x = rect.center().x;
    if big {
        let r = Rect::from_min_size(pos2(x - patch * 0.4, y), vec2(patch * 0.8, patch));
        painter.rect_filled(r, 0.0, p.ground.lerp_to_gamma(p.paper, 0.55));
        painter.rect_stroke(r, 0.0, Stroke::new(1.0, p.hairline), StrokeKind::Inside);
        // The nail it would hang from.
        painter.circle_filled(pos2(x, y - space::M), 2.0, p.label);
        y += above;
    }
    // Centred galleys are placed by the middle of their top edge.
    painter.galley(pos2(x, y), t.clone(), p.ink);
    y += t.size().y + gap;
    painter.galley(pos2(x, y), b.clone(), p.label);
    y += b.size().y + space::L;
    if empty.actions.is_empty() {
        return None;
    }
    let font = FontId::proportional(size::BODY);
    let widths: Vec<f32> = empty
        .actions
        .iter()
        .map(|a| painter.layout_no_wrap(a.label.to_owned(), font.clone(), p.ink).size().x)
        .collect();
    let total = widths.iter().sum::<f32>() + space::XL * (widths.len() - 1) as f32;
    let row = Align2::CENTER_TOP.anchor_size(pos2(x, y), vec2(total, space::XL));
    let mut clicked = None;
    let mut row_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(row)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    row_ui.spacing_mut().item_spacing.x = space::XL;
    for a in empty.actions {
        if note::link(&mut row_ui, a.label, &font, p).clicked() {
            clicked = Some(a.id.to_owned());
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Wall;

    #[test]
    fn fits_a_canvas_and_a_sliver() {
        let ctx = egui::Context::default();
        for (w, h) in [(1200.0, 800.0), (240.0, 120.0), (30.0, 10.0)] {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let actions = [note::Action {
                    id: "open",
                    label: "Open a file",
                }];
                let e = Empty {
                    title: "Bare wall.",
                    body: "Drop something here and we'll hang it.",
                    actions: &actions,
                };
                let r = Rect::from_min_size(egui::Pos2::ZERO, vec2(w, h));
                assert_eq!(show(ui, r, &Wall::Dim.palette(), &e), None);
            });
            out.textures_delta.clear();
        }
    }
}
