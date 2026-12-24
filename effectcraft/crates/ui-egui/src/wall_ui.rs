//! EffectCraft's side of the shared Gallery wall pieces (`gallery-wall`, `DESIGN.md`): the note that
//! says what just happened and how to take it back, and Step back (hold Tab to see only the picture).

use effectcraft_time::TICKS_PER_SECOND;
use egui::{Rect, vec2};
use gallery_wall::note::{self, Slip};
use gallery_wall::step_back::{self, Plaque, Step};
use gallery_wall::words::{self, Say};
use serde_json::json;

use crate::EffectcraftApp;

#[derive(Default)]
pub(crate) struct WallState {
    pub(crate) slip: Option<Slip>,
    /// The words of a failure while they are up in `ui.status`.
    pub(crate) failed: Option<String>,
    pub(crate) step: Step,
}

/// Say what engine command `id` did, when that is worth saying.
pub(crate) fn after(app: &mut EffectcraftApp, id: &str, before: u64) {
    let (lang, now) = (crate::i18n::language(app), app.session.revision);
    let h = &app.session.history;
    let name = |step: Option<&(String, std::sync::Arc<effectcraft_project::Project>)>| step.map(|(l, _)| l.clone()).unwrap_or_default();
    let slip = match id {
        "edit.undo" if now != before => Slip::undid(lang, &name(h.redo.last()), now),
        "edit.redo" if now != before => Slip::redid(lang, &name(h.undo.last()), now),
        "edit.undo" => Slip::plain(words::say(lang, Say::NothingToUndo).into(), now),
        "edit.redo" => Slip::plain(words::say(lang, Say::NothingToRedo).into(), now),
        _ if now != before && note::needs_a_word(id) => Slip::did(lang, words::did(lang, &name(h.undo.last())), now),
        _ => return,
    };
    app.wall.slip = Some(slip);
    app.ui.status.clear();
}

/// A command that takes something away found nothing there. Say that, and offer no Undo.
pub(crate) fn nothing_to_remove(app: &mut EffectcraftApp) {
    app.wall.slip = Some(Slip::plain(words::say(crate::i18n::language(app), Say::NothingToRemove).into(), app.session.revision));
    app.ui.status.clear();
}

/// An engine command failed: say so. Nothing left to undo is not a failure.
pub(crate) fn command_failed(app: &mut EffectcraftApp, id: &str, error: &str) {
    let empty = match id {
        "edit.undo" if app.session.history.undo.is_empty() => Some(Say::NothingToUndo),
        "edit.redo" if app.session.history.redo.is_empty() => Some(Say::NothingToRedo),
        _ => None,
    };
    match empty {
        Some(say) => app.ui.status = words::say(crate::i18n::language(app), say).to_owned(),
        None => app.failed(error),
    }
}

/// The note over the work: the app's current message, or what the last command did. `lift` keeps it
/// clear of the Importing card.
pub(crate) fn show_note(app: &mut EffectcraftApp, ctx: &egui::Context, area: Rect, lift: f32) {
    let now = app.session.revision;
    if app.wall.slip.as_ref().is_some_and(|s| s.revision != now && !s.actions.is_empty()) {
        app.wall.slip = None;
    }
    // The newest thing to say wins.
    if let Some((text, _)) = app.toast.take() {
        app.ui.status = text;
    }
    let message = (!app.ui.status.is_empty()).then(|| {
        let failed = app.wall.failed.as_ref() == Some(&app.ui.status);
        if failed { Slip::failed(&app.ui.status, now) } else { Slip::plain(note::sentence(&app.ui.status), now) }
    });
    let from_app = message.is_some();
    let Some(slip) = message.or_else(|| app.wall.slip.clone()) else { return };
    let shown = slip.show(ctx, &app.tokens.palette(), area, lift);
    // Agents read the app's own words.
    let label = if from_app { app.ui.status.clone() } else { slip.text.clone() };
    app.auto.add("toast", shown.rect, &label);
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

/// Follow the Tab key, before the shortcuts. A tap still opens the Mini-Flowchart.
pub(crate) fn follow_tab(app: &mut EffectcraftApp, ctx: &egui::Context) {
    let busy = ctx.egui_wants_keyboard_input()
        || app.dialog.is_some()
        || app.ui.start_screen
        || app.session.state.text_edit.is_some()
        || egui::Popup::is_any_open(ctx);
    app.wall.step = step_back::follow(ctx, !busy && app.session.active_comp().is_some());
    if app.wall.step.opened {
        app.ui.mini_flowchart = None;
    }
}

/// `m:ss.t`, or `h:mm:ss` from an hour on.
fn length(ticks: i64) -> String {
    let tenths = ticks.max(0) / (TICKS_PER_SECOND / 10);
    let (s, t) = (tenths / 10, tenths % 10);
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}.{t}", s / 60, s % 60) }
}

/// The composition alone on the wall, playing if it was playing. Returns false when Step back is off.
pub(crate) fn show_step_back(app: &mut EffectcraftApp, ui: &mut egui::Ui, area: Rect) -> bool {
    if !app.wall.step.open {
        return false;
    }
    let Some(comp) = app.session.active_comp() else { return false };
    let size = vec2(comp.width.max(1) as f32, comp.height.max(1) as f32);
    let mut lines = vec![length(comp.duration.0), format!("{} × {} px", comp.width, comp.height)];
    let name = app.session.active_comp_id().and_then(|id| app.session.project.item(id)).map(|i| i.name.clone());
    let lang = crate::i18n::language(app);
    if app.session.is_dirty() {
        lines.push(words::say(lang, Say::NotSaved).into());
    }
    lines.push(words::say_with(lang, Say::MadeIn, "app", "EffectCraft"));
    let plaque = Plaque { title: name.unwrap_or_default(), lines };
    let p = app.tokens.palette();
    let piece = step_back::hang(area, size);
    ui.painter().rect_filled(area, 0.0, p.hang);
    crate::panels::viewer::picture_alone(app, ui, piece);
    step_back::cover(ui.painter(), area, piece, &p, app.wall.step.shown, &plaque);
    app.auto.add("stepBack", piece, &plaque.title);
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_a_layer_offers_undo_and_undoing_offers_redo() {
        let mut app = EffectcraftApp::new(effectcraft_engine::Session::default());
        let ctx = egui::Context::default();
        let run = |app: &mut EffectcraftApp, id: &str| crate::menus::invoke(app, &ctx, id, json!({})).unwrap();
        app.session.execute("file.openDemoProject", json!({})).unwrap();
        run(&mut app, "edit.selectAll");
        run(&mut app, "edit.clear");
        assert_eq!(app.wall.slip.clone().expect("a note").actions[0].0, note::UNDO);
        run(&mut app, "edit.undo");
        assert_eq!(app.wall.slip.clone().expect("a note").actions[0].0, note::REDO);
    }

    #[test]
    fn lengths_read_like_a_clock() {
        assert_eq!(length(TICKS_PER_SECOND * 75 + TICKS_PER_SECOND / 2), "1:15.5");
        assert_eq!(length(TICKS_PER_SECOND * 3725), "1:02:05");
    }
}
