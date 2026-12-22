//! DesignCraft's side of the shared Gallery wall pieces (`gallery-wall`, `DESIGN.md`): the note that
//! says what just happened and how to take it back, and Step back (hold Tab to see only the pages).

use designcraft_geom::{Point, format_measure};
use designcraft_tools::CanvasLayout;
use egui::vec2;
use gallery_wall::note::{self, Slip};
use gallery_wall::step_back::{self, Plaque, Step};
use gallery_wall::words::{self, Say};
use serde_json::json;

use crate::theme::Tokens;
use crate::{DesignApp, ScreenMode, View};

#[derive(Default)]
pub(crate) struct WallState {
    slip: Option<Slip>,
    /// The message in `ui.status` reports a failure.
    pub(crate) failed: bool,
    /// Say `ui.status` even if its words have not changed: it went wrong again.
    again: bool,
    /// The message already said.
    said: String,
    pub(crate) step: Step,
    /// Tab's quick tap hid the panels before the hold was clear; put them back when it is.
    tapped: bool,
    /// The Home button shows the first screen over the open documents.
    pub(crate) home: bool,
}

impl WallState {
    pub(crate) fn fail(&mut self) {
        (self.failed, self.again) = (true, true);
    }
}

/// The language the shared words are said in. Arabic is set by the app's own code (`rtl`), which the
/// shared pieces do not have, so they say it in English there.
fn lang(app: &DesignApp) -> &'static str {
    match app.ui.language.as_str() {
        "" | "ar" => "en",
        code => crate::i18n::LANGUAGES.iter().map(|(id, _)| *id).find(|id| *id == code).unwrap_or("en"),
    }
}

/// Which document is in front, and where its history stands. A note offers Undo only while neither
/// moves.
pub(crate) fn revision(app: &DesignApp) -> u64 {
    let Some(st) = app.session.active() else { return u64::MAX };
    (st.uid << 56) | ((st.history.undo.len() as u64) << 28) | st.history.redo.len() as u64
}

/// Say what engine command `id` did, when that is worth saying.
pub(crate) fn after(app: &mut DesignApp, id: &str, before: u64) {
    if id.starts_with("file.") {
        app.wall.home = false;
    }
    let now = revision(app);
    let lang = lang(app);
    let Some(st) = app.session.active() else { return };
    let label = |e: Option<&designcraft_engine::HistoryEntry>| e.map(|e| crate::i18n::tr(lang, &e.label).to_owned()).unwrap_or_default();
    app.wall.slip = Some(match id {
        "edit.undo" if now != before => Slip::undid(lang, &label(st.history.redo.last()), now),
        "edit.redo" if now != before => Slip::redid(lang, &label(st.history.undo.last()), now),
        "edit.undo" => Slip::plain(words::say(lang, Say::NothingToUndo).into(), now),
        "edit.redo" => Slip::plain(words::say(lang, Say::NothingToRedo).into(), now),
        _ if now != before && note::needs_a_word(id) => Slip::did(lang, words::did(lang, &label(st.history.undo.last())), now),
        _ => return,
    });
    // The newest thing to say wins.
    app.ui.status.clear();
    app.wall.failed = false;
}

/// A command that takes something away found nothing there. Say that, and offer no Undo.
pub(crate) fn nothing_to_remove(app: &mut DesignApp) {
    app.wall.slip = Some(Slip::plain(words::say(lang(app), Say::NothingToRemove).into(), revision(app)));
    app.ui.status.clear();
    app.wall.failed = false;
}

/// Command `id` failed: say so. Nothing left to undo is not a failure.
pub(crate) fn command_failed(app: &mut DesignApp, id: &str, error: &str) {
    let nothing = app.session.active().is_some_and(|st| match id {
        "edit.undo" => st.history.undo.is_empty(),
        "edit.redo" => st.history.redo.is_empty(),
        _ => false,
    });
    app.failed(error);
    app.wall.failed = !nothing;
}

/// The note at the bottom of the pasteboard: a new message from the app, or what the last command did.
pub(crate) fn show_note(app: &mut DesignApp, ctx: &egui::Context) {
    let now = revision(app);
    let again = std::mem::take(&mut app.wall.again);
    if app.ui.status.is_empty() {
        app.wall.said.clear();
    } else if again || app.ui.status != app.wall.said {
        app.wall.said.clone_from(&app.ui.status);
        let text = crate::i18n::tr(lang(app), &app.ui.status).to_owned();
        app.wall.slip = Some(if app.wall.failed { Slip::failed(&text, now) } else { Slip::plain(note::sentence(&text), now) });
    }
    if app.wall.slip.as_ref().is_some_and(|s| s.revision != now && !s.actions.is_empty()) {
        app.wall.slip = None;
    }
    let Some(slip) = app.wall.slip.clone() else { return };
    let area = app.canvas_rect.filter(|r| r.width() >= 240.0 && app.session.active().is_some()).unwrap_or_else(|| ctx.content_rect());
    let shown = slip.show(ctx, &Tokens::get(ctx).palette(), area, 0.0);
    if shown.gone {
        app.wall.slip = None;
    }
    let command = match shown.clicked.as_deref() {
        Some(note::UNDO) => "edit.undo",
        Some(note::REDO) => "edit.redo",
        _ => return,
    };
    let _ = app.run(command, json!({}));
}

/// Follow the Tab key. Before the shortcuts, which use a quick tap to hide the panels.
pub(crate) fn follow_tab(app: &mut DesignApp, ctx: &egui::Context) {
    let busy = ctx.egui_wants_keyboard_input() || app.ui.dialog.is_some() || app.session.wants_text() || app.ui.palette.is_some();
    let allowed = !busy && app.session.active().is_some() && !app.wall.home && !egui::Popup::is_any_open(ctx);
    if allowed && ctx.input(|i| i.key_pressed(egui::Key::Tab) && i.modifiers.is_none()) {
        app.wall.tapped = true;
    }
    app.wall.step = step_back::follow(ctx, allowed);
    if app.wall.step.opened && std::mem::take(&mut app.wall.tapped) {
        let _ = app.run("window.hidePanels", json!({}));
    }
    if ctx.input(|i| i.key_released(egui::Key::Tab)) {
        app.wall.tapped = false;
    }
}

/// The current spread alone on the wall. Returns false when Step back is not on.
pub(crate) fn show_step_back(app: &mut DesignApp, ui: &mut egui::Ui) -> bool {
    if !app.wall.step.open {
        return false;
    }
    app.switch_pane(app.focus_pane);
    let Some(view) = app.view().copied() else { return false };
    let Some(st) = app.session.active() else { return false };
    let layout = CanvasLayout::new(&st.doc, st.editing_parents);
    let Some(spread) = crate::canvas::current_slot(app, &layout).and_then(|i| layout.slots.get(i)).map(|s| s.bounds) else { return false };
    let area = ui.available_rect_before_wrap();
    let (w, h) = (spread.width(), spread.height());
    let piece = step_back::hang(area, vec2(w as f32, h as f32));
    let zoom = f64::from(piece.width()) / w.max(1.0);
    let off = piece.min - area.min;
    let origin = Point::new(spread.x0 - f64::from(off.x) / zoom, spread.y0 - f64::from(off.y) / zoom);
    let unit = app.ui.units;
    let page = crate::canvas::current_page(app).unwrap_or(0);
    let title = st.title();
    let mut lines = vec![
        format!("{} / {}", app.session.page_label(page), st.doc.page_count()),
        format!("{} × {}", format_measure(w, unit), format_measure(h, unit)),
    ];
    if st.is_dirty() {
        lines.push(words::say(lang(app), Say::NotSaved).into());
    }
    lines.push(words::say_with(lang(app), Say::MadeIn, "app", "DesignCraft"));
    let stem = title.rsplit_once('.').map_or(title.as_str(), |(stem, _)| stem).into();
    let plaque = Plaque { title: stem, lines };
    // The person's own view comes back as it was when Tab is let go.
    let was = (app.ui.screen_mode, app.canvas_rect);
    app.ui.screen_mode = ScreenMode::Presentation;
    if let Some(v) = app.view_mut() {
        *v = View { zoom, origin, fitted: true, rotation: 0 };
    }
    crate::canvas::show(app, ui);
    if let Some(v) = app.view_mut() {
        *v = view;
    }
    (app.ui.screen_mode, app.canvas_rect) = was;
    let p = Tokens::get(ui.ctx()).palette();
    step_back::cover(&ui.painter().with_clip_rect(area), area, piece, &p, app.wall.step.shown, &plaque);
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> DesignApp {
        let mut app = DesignApp::new(designcraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({ "preset": "Letter" })).unwrap();
        app
    }

    #[test]
    fn removing_something_offers_undo_and_undoing_offers_redo() {
        let mut a = app();
        a.run("frame.create", json!({ "rect": [36, 36, 300, 200] })).unwrap();
        assert!(a.wall.slip.is_none(), "drawing shows for itself");
        a.run("edit.deselectAll", json!({})).unwrap();
        a.run("edit.clear", json!({})).unwrap();
        assert!(a.wall.slip.clone().expect("a note").actions.is_empty(), "nothing was selected, so there is nothing to undo");
        a.run("edit.selectAll", json!({})).unwrap();
        a.run("edit.clear", json!({})).unwrap();
        assert_eq!(a.wall.slip.clone().expect("a note").actions[0].0, note::UNDO);
        a.run("edit.undo", json!({})).unwrap();
        assert_eq!(a.wall.slip.clone().expect("a note").actions[0].0, note::REDO);
    }

    #[test]
    fn a_failure_is_marked_as_one() {
        let mut a = app();
        assert!(a.run("file.open", json!({ "path": "/no/such/file.designcraft" })).is_err());
        assert!(a.wall.failed && !a.ui.status.is_empty());
    }

    #[test]
    fn settings_from_the_old_default_say_so() {
        let old: crate::UiState = serde_json::from_str(r#"{"brightness":"MediumDark"}"#).unwrap();
        assert_eq!(old.look, 0);
    }
}
