//! FilmCraft's side of the shared Gallery wall pieces (`gallery-wall`, `DESIGN.md`): the note that
//! says what just happened and how to take it back, and Step back (hold Tab to see only the film).

use egui::{Rect, vec2};
use filmcraft_time::{TimeDisplay, format_time};
use gallery_wall::note::{self, Slip};
use gallery_wall::step_back::{self, Plaque, Step};
use gallery_wall::words::{self, Say};
use serde_json::json;

use crate::FilmcraftApp;

#[derive(Default)]
pub(crate) struct WallState {
    slip: Option<Slip>,
    /// The words of a failure while they are up in `ui.status`.
    failed: Option<String>,
    pub(crate) step: Step,
}

fn lang(app: &FilmcraftApp) -> &'static str {
    app.ui.language.code()
}

/// Say what engine command `id` did, when that is worth saying.
pub(crate) fn after(app: &mut FilmcraftApp, id: &str, before: u64) {
    let (lang, now) = (lang(app), app.session.revision);
    let h = &app.session.history;
    let name = |label: Option<&String>| label.map(|l| app.ui.language.tr(l).to_owned()).unwrap_or_default();
    let slip = match id {
        "edit.undo" if now != before => Slip::undid(lang, &name(h.redo.last().map(|e| &e.0)), now),
        "edit.redo" if now != before => Slip::redid(lang, &name(h.undo.last().map(|e| &e.0)), now),
        "edit.undo" => Slip::plain(words::say(lang, Say::NothingToUndo).into(), now),
        "edit.redo" => Slip::plain(words::say(lang, Say::NothingToRedo).into(), now),
        _ if now != before && note::needs_a_word(id) => Slip::did(lang, words::did(lang, &name(h.undo.last().map(|e| &e.0))), now),
        _ => return,
    };
    app.wall.slip = Some(slip);
    app.ui.status.clear();
}

/// A command that takes something away found nothing there. Say that, and offer no Undo.
pub(crate) fn nothing_to_remove(app: &mut FilmcraftApp) {
    app.wall.slip = Some(Slip::plain(words::say(lang(app), Say::NothingToRemove).into(), app.session.revision));
    app.ui.status.clear();
}

/// An engine command failed: say so, in a sentence.
pub(crate) fn failed(app: &mut FilmcraftApp, id: &str, error: &str) {
    let empty = match id {
        "edit.undo" if app.session.history.undo.is_empty() => Some(Say::NothingToUndo),
        "edit.redo" if app.session.history.redo.is_empty() => Some(Say::NothingToRedo),
        _ => None,
    };
    app.ui.status = empty.map_or_else(|| error.to_owned(), |say| words::say(lang(app), say).to_owned());
    app.wall.failed = empty.is_none().then(|| app.ui.status.clone());
}

/// The note over the work: the app's current message, or what the last command did.
pub(crate) fn show_note(app: &mut FilmcraftApp, ctx: &egui::Context, area: Rect) {
    let now = app.session.revision;
    if app.wall.slip.as_ref().is_some_and(|s| s.revision != now) {
        app.wall.slip = None;
    }
    // Messages from the engine used to be collected and never shown.
    if let Some((text, _)) = app.toast.take() {
        app.ui.status = text;
    }
    let message = (!app.ui.status.is_empty()).then(|| {
        let failed = app.wall.failed.as_ref() == Some(&app.ui.status);
        if failed { Slip::failed(&app.ui.status, now) } else { Slip::plain(note::sentence(&app.ui.status), now) }
    });
    let from_app = message.is_some();
    let Some(slip) = message.or_else(|| app.wall.slip.clone()) else { return };
    let shown = slip.show(ctx, &app.tokens.palette(), area, 0.0);
    app.auto.add("note", shown.rect, &slip.text);
    if shown.gone {
        if from_app {
            app.ui.status.clear();
        } else {
            app.wall.slip = None;
        }
    }
    let command = match shown.clicked.as_deref() {
        Some(note::UNDO) => "edit.undo",
        Some(note::REDO) => "edit.redo",
        _ => return,
    };
    app.wall.slip = None;
    let _ = crate::menus::invoke(app, ctx, command, json!({}));
}

/// Follow the Tab key, before the shortcuts.
pub(crate) fn follow_tab(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let busy = ctx.egui_wants_keyboard_input()
        || app.dialog.is_some()
        || app.ui.settings.is_some()
        || app.ui.mode != crate::state::Mode::Edit
        || egui::Popup::is_any_open(ctx);
    app.wall.step = step_back::follow(ctx, !busy && app.session.active_sequence().is_some());
}

/// The programme alone on the wall, playing if it was playing. Returns false when Step back is off.
pub(crate) fn show_step_back(app: &mut FilmcraftApp, ui: &mut egui::Ui, area: Rect) -> bool {
    if !app.wall.step.open {
        return false;
    }
    let Some(q) = app.session.active_sequence() else { return false };
    let set = &q.settings;
    let length = format_time(q.duration(), set.frame_rate, set.drop_frame, TimeDisplay::Timecode, i64::from(set.sample_rate));
    let size = vec2(set.width.max(1) as f32, set.height.max(1) as f32);
    let mut lines = vec![length, format!("{} × {} px", set.width, set.height)];
    let name = app.session.state.active_sequence.and_then(|id| app.session.project.item(id)).map(|i| i.name.clone());
    lines.push(words::say_with(lang(app), Say::MadeIn, "app", "FilmCraft"));
    if app.session.is_dirty() {
        lines.push(words::say(lang(app), Say::NotSaved).into());
    }
    let plaque = Plaque { title: name.unwrap_or_default(), lines };
    let p = app.tokens.palette();
    let piece = step_back::hang(area, size);
    ui.painter().rect_filled(area, 0.0, p.ground);
    ui.painter().rect_filled(piece, 0.0, egui::Color32::BLACK);
    crate::panels::monitor::picture_alone(app, ui, piece);
    step_back::cover(ui.painter(), area, piece, &p, app.wall.step.shown, &plaque);
    app.auto.add("stepBack", piece, &plaque.title);
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    true
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn clearing_clips_offers_undo_and_undoing_offers_redo() {
        let mut session = filmcraft_engine::Session::default();
        session.execute("file.openDemoProject", json!({})).unwrap();
        let mut app = FilmcraftApp::new(session);
        let ctx = egui::Context::default();
        let run = |app: &mut FilmcraftApp, id: &str| crate::menus::invoke(app, &ctx, id, json!({})).unwrap();
        run(&mut app, "edit.selectAll");
        run(&mut app, "edit.clear");
        assert_eq!(app.wall.slip.clone().expect("a note").actions[0].0, note::UNDO);
        run(&mut app, "edit.undo");
        assert_eq!(app.wall.slip.clone().expect("a note").actions[0].0, note::REDO);
    }
}
