//! LightCraft's side of the shared Gallery wall pieces (`gallery-wall`, `DESIGN.md`): the note that
//! says what just happened and how to take it back, and Step back (hold Tab to see only the photo).

use egui::{Rect, vec2};
use gallery_wall::note::{self, Slip};
use gallery_wall::step_back::{self, Plaque, Step};
use gallery_wall::words::{self, Say};
use serde_json::json;

use crate::LightcraftApp;
use crate::state::{BeforeAfter, Zoom};
use crate::theme::Tokens;

#[derive(Default)]
pub(crate) struct WallState {
    pub(crate) slip: Option<Slip>,
    /// The words of a message that reports a failure, while it is up.
    pub(crate) failed: Option<String>,
    pub(crate) step: Step,
}

fn lang() -> &'static str {
    crate::i18n::language().code()
}

/// Where the undo history stands. A note offers Undo only while this has not moved.
pub(crate) fn revision(app: &LightcraftApp) -> u64 {
    ((app.session.undo.len() as u64) << 32) | app.session.redo.len() as u64
}

/// Say what engine command `id` did, when that is worth saying.
pub(crate) fn after(app: &mut LightcraftApp, id: &str, before: u64) {
    let now = revision(app);
    let label = |e: Option<&lightcraft_engine::UndoEntry>| e.map(|e| crate::i18n::tr(&e.label).to_owned()).unwrap_or_default();
    app.wall.slip = Some(match id {
        "edit.undo" => Slip::undid(lang(), &label(app.session.redo.last()), now),
        "edit.redo" => Slip::redid(lang(), &label(app.session.undo.last()), now),
        _ if now != before && note::needs_a_word(id) => Slip::did(lang(), words::did(lang(), &label(app.session.undo.last())), now),
        _ => return,
    });
    // The newest thing to say wins.
    app.ui.toast = None;
}

/// An engine command failed: say so, in a sentence.
pub(crate) fn failed(app: &mut LightcraftApp, id: &str, error: &str) {
    let now = revision(app);
    app.wall.slip = Some(match id {
        "edit.undo" if app.session.undo.is_empty() => Slip::plain(words::say(lang(), Say::NothingToUndo).into(), now),
        "edit.redo" if app.session.redo.is_empty() => Slip::plain(words::say(lang(), Say::NothingToRedo).into(), now),
        _ => Slip::failed(error, now),
    });
}

/// The note over the photos: the app's current message, or what the last command did.
pub(crate) fn show_note(app: &mut LightcraftApp, ctx: &egui::Context) {
    let now = revision(app);
    if app.wall.slip.as_ref().is_some_and(|s| s.revision != now) {
        app.wall.slip = None;
    }
    let Some(area) = app.canvas_rect else { return };
    let message = app.ui.toast.as_ref().map(|(text, _, _)| {
        let failed = app.wall.failed.as_ref() == Some(text);
        if failed { Slip::failed(text, now) } else { Slip::plain(note::sentence(text), now) }
    });
    let from_app = message.is_some();
    let Some(slip) = message.or_else(|| app.wall.slip.clone()) else { return };
    let shown = slip.show(ctx, &Tokens::get(ctx).palette(), area, 0.0);
    crate::widgets::register(ctx, "note", shown.rect);
    if shown.gone {
        if from_app {
            app.ui.toast = None;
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
    let _ = app.run(command, json!({}));
}

/// Follow the Tab key, before the shortcuts.
pub(crate) fn follow_tab(app: &mut LightcraftApp, ctx: &egui::Context) {
    let busy = ctx.egui_wants_keyboard_input()
        || app.ui.dialog.is_some()
        || app.ui.fullscreen
        || app.ui.name_edit.is_some()
        || app.recording_shortcut.is_some()
        || app.library_problem.is_some()
        || egui::Popup::is_any_open(ctx);
    app.wall.step = step_back::follow(ctx, !busy && app.session.active().is_some());
}

/// The active photo alone on the wall. Returns false when Step back is not on.
pub(crate) fn show_step_back(app: &mut LightcraftApp, ui: &mut egui::Ui) -> bool {
    if !app.wall.step.open {
        return false;
    }
    let Some(photo) = app.session.active().and_then(|id| app.session.catalog.photo(id)).cloned() else { return false };
    let area = ui.available_rect_before_wrap();
    let [w, h] = crate::panels::detail::finished_px(&photo);
    let piece = step_back::hang(area, vec2(w as f32, h as f32));
    // The loupe draws the photo, whole and without its tools. The view the person had comes back as
    // it was when Tab is let go.
    let was = (app.ui.fullscreen, app.ui.zoom, app.ui.before_after, app.canvas_rect, app.image_rect);
    (app.ui.fullscreen, app.ui.zoom, app.ui.before_after) = (true, Zoom::Fit, BeforeAfter::Off);
    ui.scope_builder(egui::UiBuilder::new().max_rect(piece).id_salt("step-back"), |ui| crate::panels::detail::show(app, ui));
    (app.ui.fullscreen, app.ui.zoom, app.ui.before_after, app.canvas_rect, app.image_rect) = was;
    let title = photo.meta.title.trim();
    let title = if title.is_empty() { photo.file_name.as_str() } else { title };
    let mut lines = vec![format!("{w} × {h} px")];
    if let Some(day) = photo.captured.as_deref().and_then(|c| c.get(..10)) {
        lines.push(crate::i18n::date_group_label(day, false));
    }
    if !photo.meta.camera.trim().is_empty() {
        lines.push(photo.meta.camera.trim().to_owned());
    }
    lines.push(words::say_with(lang(), Say::MadeIn, "app", "LightCraft"));
    let plaque = Plaque { title: title.into(), lines };
    let p = Tokens::get(ui.ctx()).palette();
    step_back::cover(&ui.painter().with_clip_rect(area), area, piece, &p, app.wall.step.shown, &plaque);
    crate::widgets::register(ui.ctx(), "stepBack", Rect::from_min_max(piece.min, piece.max));
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    true
}
