//! VectorCraft's side of the shared Gallery wall pieces (`gallery-wall`, `DESIGN.md`): the note that
//! says what just happened and how to take it back, and Step back (hold Tab to see only the artwork).

use egui::vec2;
use gallery_wall::note::{self, Slip};
use gallery_wall::step_back::{self, Plaque, Step};
use gallery_wall::words::{self, Say};
use serde_json::json;
use vectorcraft_geom::Point;

use crate::VectorcraftApp;
use crate::state::View;
use crate::theme::Tokens;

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
}

impl WallState {
    pub(crate) fn fail(&mut self) {
        (self.failed, self.again) = (true, true);
    }
}

fn lang() -> &'static str {
    crate::i18n::current().code()
}

/// Which document is in front, and where its history stands. A note offers Undo only while neither
/// moves.
pub(crate) fn revision(app: &VectorcraftApp) -> u64 {
    let Some(st) = app.session.active() else { return u64::MAX };
    let tab = app.session.active_index().unwrap_or(0) as u64;
    (tab << 56) | ((st.history.undo.len() as u64) << 28) | st.history.redo.len() as u64
}

/// Say what engine command `id` did, when that is worth saying.
pub(crate) fn after(app: &mut VectorcraftApp, id: &str, before: u64) {
    let now = revision(app);
    let Some(st) = app.session.active() else { return };
    let label = |e: Option<&vectorcraft_engine::HistoryEntry>| e.map(|e| tl!(e.label.as_str()).to_owned()).unwrap_or_default();
    app.wall.slip = Some(match id {
        "edit.undo" if now != before => Slip::undid(lang(), &label(st.history.redo.last()), now),
        "edit.redo" if now != before => Slip::redid(lang(), &label(st.history.undo.last()), now),
        "edit.undo" => Slip::plain(words::say(lang(), Say::NothingToUndo).into(), now),
        "edit.redo" => Slip::plain(words::say(lang(), Say::NothingToRedo).into(), now),
        _ if now != before && note::needs_a_word(id) => Slip::did(lang(), words::did(lang(), &label(st.history.undo.last())), now),
        _ => return,
    });
    // The newest thing to say wins.
    app.ui.status.clear();
    app.wall.failed = false;
}

/// Command `id` failed: say so. Nothing left to undo is not a failure.
pub(crate) fn command_failed(app: &mut VectorcraftApp, id: &str, error: &str) {
    let nothing = app.session.active().is_some_and(|st| match id {
        "edit.undo" => st.history.undo.is_empty(),
        "edit.redo" => st.history.redo.is_empty(),
        _ => false,
    });
    app.failed(error);
    app.wall.failed = !nothing;
}

/// The note at the bottom of the canvas: a new message from the app, or what the last command did.
pub(crate) fn show_note(app: &mut VectorcraftApp, ctx: &egui::Context) {
    let now = revision(app);
    let again = std::mem::take(&mut app.wall.again);
    if app.ui.status.is_empty() {
        app.wall.said.clear();
    } else if again || app.ui.status != app.wall.said {
        app.wall.said.clone_from(&app.ui.status);
        // The message stays English in `ui.status` (agents and tests read it).
        let text = crate::i18n::msg(&app.ui.status);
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
pub(crate) fn follow_tab(app: &mut VectorcraftApp, ctx: &egui::Context) {
    let busy = ctx.egui_wants_keyboard_input() || app.ui.dialog.is_some() || app.session.tool_wants_text() || app.ui.palette_open;
    let allowed = !busy && app.session.active().is_some() && !crate::menus::home_showing(app) && !egui::Popup::is_any_open(ctx);
    if allowed && ctx.input(|i| i.key_pressed(egui::Key::Tab) && i.modifiers.is_none()) {
        app.wall.tapped = true;
    }
    app.wall.step = step_back::follow(ctx, allowed);
    if app.wall.step.opened && std::mem::take(&mut app.wall.tapped) {
        let _ = app.run("window.dock", json!({}));
    }
    if ctx.input(|i| i.key_released(egui::Key::Tab)) {
        app.wall.tapped = false;
    }
}

/// The current artboard alone on the wall. Returns false when Step back is not on.
pub(crate) fn show_step_back(app: &mut VectorcraftApp, ui: &mut egui::Ui) -> bool {
    if !app.wall.step.open {
        return false;
    }
    let Some(view) = app.view().copied() else { return false };
    let Some(st) = app.session.active() else { return false };
    let Some(board) = st.doc.artboards.get(view.artboard).or(st.doc.artboards.first()) else { return false };
    let area = ui.available_rect_before_wrap();
    let (w, h) = (board.rect.width(), board.rect.height());
    let piece = step_back::hang(area, vec2(w as f32, h as f32));
    let zoom = f64::from(piece.width()) / w.max(1.0);
    let off = area.center() - piece.center();
    let middle = board.rect.center();
    let center = Point::new(middle.x + f64::from(off.x) / zoom, middle.y + f64::from(off.y) / zoom);
    let unit = app.session.general_unit();
    let title = st.title();
    let mut lines = vec![board.name.clone(), format!("{} × {}", unit.readout(w), unit.readout(h))];
    if st.is_dirty() {
        lines.push(words::say(lang(), Say::NotSaved).into());
    }
    lines.push(words::say_with(lang(), Say::MadeIn, "app", "VectorCraft"));
    let plaque = Plaque { title: title.rsplit_once('.').map_or(title.as_str(), |(stem, _)| stem).into(), lines };
    // The person's own view comes back as it was when Tab is let go.
    let was = (app.ui.view.clone(), app.ui.screen_mode, app.canvas_rect);
    app.ui.screen_mode = 3;
    let v = &mut app.ui.view;
    (v.rulers, v.grid, v.guides, v.edges, v.outline, v.pixel_preview, v.hidden_chars) = (false, false, false, false, false, false, false);
    if let Some(v) = app.view_mut() {
        *v = View { zoom, center, fitted: true, rotation: 0.0, artboard: view.artboard };
    }
    crate::canvas::show(app, ui);
    if let Some(v) = app.view_mut() {
        *v = view;
    }
    (app.ui.view, app.ui.screen_mode, app.canvas_rect) = was;
    let p = Tokens::get(ui.ctx()).palette();
    step_back::cover(&ui.painter().with_clip_rect(area), area, piece, &p, app.wall.step.shown, &plaque);
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> VectorcraftApp {
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({ "preset": "A4" })).unwrap();
        app
    }

    #[test]
    fn removing_something_offers_undo_and_undoing_offers_redo() {
        let mut a = app();
        a.run("shape.rectangle", json!({ "x": 10, "y": 10, "width": 50, "height": 50 })).unwrap();
        assert!(a.wall.slip.is_none(), "drawing shows for itself");
        a.run("select.all", json!({})).unwrap();
        a.run("edit.clear", json!({})).unwrap();
        assert_eq!(a.wall.slip.clone().expect("a note").actions[0].0, note::UNDO);
        a.run("edit.undo", json!({})).unwrap();
        assert_eq!(a.wall.slip.clone().expect("a note").actions[0].0, note::REDO);
    }

    #[test]
    fn a_failure_is_marked_as_one() {
        let mut a = app();
        assert!(a.run("file.open", json!({ "path": "/no/such/file.svg" })).is_err());
        assert!(a.wall.failed && !a.ui.status.is_empty());
    }
}
