//! PdfCraft's side of the shared Gallery wall pieces (`gallery-wall`, `DESIGN.md`): the note that
//! says what just happened and how to take it back, and Step back (hold Tab to see only the page).

use egui::{Color32, vec2};
use gallery_wall::note::{self, Slip};
use gallery_wall::step_back::{self, Plaque, Step};
use gallery_wall::words::{self, Say};

use crate::PdfCraftApp;
use crate::theme::Tokens;

#[derive(Default)]
pub(crate) struct WallState {
    /// What the last edit did, with its Undo. The app's own messages are in `toast`.
    pub(crate) slip: Option<Slip>,
    /// The message in `toast` reports a failure: it waits to be read.
    pub(crate) failed: bool,
    step: Step,
}

fn lang(app: &PdfCraftApp) -> &'static str {
    crate::i18n::Lang::from_pref(&app.language).code()
}

/// Which document is in front, and which version of it. A note offers Undo only while neither moves.
fn revision(app: &PdfCraftApp) -> u64 {
    let Some((i, id)) = app.active_ids() else { return u64::MAX };
    let edits = app.session.get(id).map_or(0, pdfcraft_engine::Document::edit_generation);
    ((i as u64) << 48) ^ edits
}

/// An edit was made. Say so when it took something away.
pub(crate) fn after_edit(app: &mut PdfCraftApp, label: &str) {
    // The edit's name in English, as an id: "Delete 3 pages" removes, "Add text" does not.
    let undoable = app.active_ids().and_then(|(_, id)| app.session.get(id)).is_some_and(|d| d.can_undo().is_some());
    if !undoable || !note::needs_a_word(label) {
        return;
    }
    let text = words::did(lang(app), &crate::i18n::action_label(label));
    let slip = Slip::did(lang(app), text, revision(app));
    app.toast = None;
    app.wall.slip = Some(slip);
}

/// Undo or Redo moved the document by one step.
pub(crate) fn after_history_step(app: &mut PdfCraftApp, label: &str, undo: bool) {
    let (lang, now) = (lang(app), revision(app));
    app.toast = None;
    app.wall.slip = Some(if undo { Slip::undid(lang, label, now) } else { Slip::redid(lang, label, now) });
}

/// The note over the page: the app's current message, or what the last edit did.
pub(crate) fn show_note(app: &mut PdfCraftApp, ctx: &egui::Context) {
    let now = revision(app);
    if app.wall.slip.as_ref().is_some_and(|s| s.revision != now) {
        app.wall.slip = None;
    }
    let message = app.toast.as_ref().map(|(text, _)| if app.wall.failed { Slip::failed(text, now) } else { Slip::plain(note::sentence(text), now) });
    let from_app = message.is_some();
    let Some(slip) = message.or_else(|| app.wall.slip.clone()) else { return };
    // Above the progress notice while a job runs.
    let lift = if app.progress_notice.is_some() {
        ctx.data(|d| d.get_temp::<f32>(egui::Id::new(crate::widgets::PROGRESS_HEIGHT))).map_or(0.0, |h| h + gallery_wall::space::M)
    } else {
        0.0
    };
    let shown = slip.show(ctx, &Tokens::get(ctx).palette(), ctx.content_rect(), lift);
    if shown.gone {
        if from_app {
            app.toast = None;
        } else {
            app.wall.slip = None;
        }
    }
    match shown.clicked.as_deref() {
        Some(note::UNDO) => app.execute("edit.undo"),
        Some(note::REDO) => app.execute("edit.redo"),
        _ => return,
    };
}

/// Follow the Tab key, before the shortcuts. Tab still moves between the fields of a form.
pub(crate) fn follow_tab(app: &mut PdfCraftApp, ctx: &egui::Context) {
    let page = app.active.and_then(|i| app.views.get(i)).is_some_and(|v| v.forms.focus.is_none() && !v.organize);
    let busy =
        ctx.egui_wants_keyboard_input() || app.dialog.is_some() || app.close_request.is_some() || app.palette_open || egui::Popup::is_any_open(ctx);
    app.wall.step = step_back::follow(ctx, page && !busy);
}

/// The current page alone on the wall. Returns false when Step back is not on.
pub(crate) fn show_step_back(app: &mut PdfCraftApp, ui: &mut egui::Ui) -> bool {
    if !app.wall.step.open {
        return false;
    }
    let lang = lang(app);
    let Some(view) = app.active.and_then(|i| app.views.get_mut(i)) else { return false };
    let Some(doc) = app.session.get(view.id) else { return false };
    let page = view.current.min(doc.info.pages.len().saturating_sub(1));
    let Some(size) = doc.info.pages.get(page).map(|p| view.display_size(p)) else { return false };
    let t = Tokens::get(ui.ctx());
    let area = ui.max_rect();
    let piece = step_back::hang(area, vec2(size.0, size.1));
    ui.painter().rect_filled(piece, 0.0, Color32::WHITE);
    view.page_alone(&doc.info, &doc.renderer, page, piece, ui);
    let mut lines = vec![format!("{} / {}", page + 1, doc.info.pages.len()), paper(size.0, size.1)];
    if doc.dirty {
        lines.push(words::say(lang, Say::NotSaved).into());
    }
    lines.push(words::say_with(lang, Say::MadeIn, "app", "PdfCraft"));
    let plaque = Plaque { title: doc.display_name(), lines };
    step_back::cover(&ui.painter().with_clip_rect(area), area, piece, &t.palette(), app.wall.step.shown, &plaque);
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    true
}

/// A page size as people say it: "A4", or millimetres.
fn paper(w: f32, h: f32) -> String {
    let (short, long) = (w.min(h), w.max(h));
    let known = [("A3", 842.0, 1191.0), ("A4", 595.0, 842.0), ("A5", 420.0, 595.0), ("Letter", 612.0, 792.0), ("Legal", 612.0, 1008.0)];
    if let Some((name, ..)) = known.iter().find(|(_, a, b)| (short - a).abs() < 2.0 && (long - b).abs() < 2.0) {
        return (*name).into();
    }
    let mm = |pt: f32| pt / 72.0 * 25.4;
    format!("{:.0} × {:.0} mm", mm(w), mm(h))
}

/// Where the page would hang in `area`, for tests.
#[cfg(test)]
fn piece(area: egui::Rect, w: f32, h: f32) -> egui::Rect {
    step_back::hang(area, vec2(w, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Rect;

    #[test]
    fn page_sizes_are_said_plainly() {
        assert_eq!(paper(595.3, 841.9), "A4");
        assert_eq!(paper(841.9, 595.3), "A4");
        assert_eq!(paper(612.0, 792.0), "Letter");
        assert_eq!(paper(283.5, 141.7), "100 × 50 mm");
    }

    #[test]
    fn a_page_keeps_its_shape_on_the_wall() {
        let r = piece(Rect::from_min_size(egui::Pos2::ZERO, vec2(1440.0, 900.0)), 595.0, 842.0);
        assert!((r.width() / r.height() - 595.0 / 842.0).abs() < 0.01, "{r:?}");
    }
}
