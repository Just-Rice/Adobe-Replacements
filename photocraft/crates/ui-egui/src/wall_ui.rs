//! PhotoCraft's side of the shared Gallery wall pieces (`gallery-wall`, `DESIGN.md`): the note that
//! says what just happened, and Step back (hold Tab to see only the picture).

use gallery_wall::note::{self, Slip};
use gallery_wall::step_back::{self, Plaque, Step};
use gallery_wall::words::{self, Say};
use serde_json::json;

use crate::PhotocraftApp;
use crate::state::View;
use crate::theme::Tokens;

/// The document a command starts from, for the note about what it did.
#[derive(Clone, Copy)]
pub(crate) struct Before {
    doc: photocraft_doc::DocId,
    layers: usize,
    revision: u64,
}

#[derive(Default)]
pub(crate) struct WallState {
    slip: Option<Slip>,
    pub(crate) step: Step,
    /// Tab's quick tap hid the panels before the hold was clear; put them back when it is.
    tapped: bool,
}

fn lang() -> &'static str {
    crate::i18n::current().code()
}

/// Call before running a command, and pass the result to [`after`].
pub(crate) fn before(app: &PhotocraftApp) -> Option<Before> {
    let st = app.session.active()?;
    Some(Before { doc: st.doc.id, layers: st.doc.layer_count(), revision: st.revision })
}

/// Say what command `id` did, when that is worth saying. Undo and Redo always answer, also when
/// there was nothing left to undo.
pub(crate) fn after(app: &mut PhotocraftApp, id: &str, before: Option<Before>) {
    let (Some(b), Some(st)) = (before, app.session.active()) else { return };
    if st.doc.id != b.doc {
        app.wall.slip = None;
        return;
    }
    let (rev, moved) = (st.revision, st.revision != b.revision);
    let step = |label: Option<&str>| label.map(|l| tl!(l).to_owned()).unwrap_or_default();
    let slip = match id {
        "edit.undo" if moved => Slip::undid(lang(), &step(st.history.redo_label()), rev),
        "edit.redo" if moved => Slip::redid(lang(), &step(st.history.undo_label()), rev),
        "edit.undo" => Slip::plain(words::say(lang(), Say::NothingToUndo).into(), rev),
        "edit.redo" => Slip::plain(words::say(lang(), Say::NothingToRedo).into(), rev),
        _ if moved && note::needs_a_word(id) => {
            let now = st.doc.layer_count();
            let text = match id.rsplit('.').next().unwrap_or(id) {
                "delete" if id.starts_with("layer.") && now < b.layers => words::say_count(lang(), Say::Deleted, b.layers - now),
                last if now < b.layers && (last.starts_with("merge") || last.starts_with("flatten")) => {
                    words::say_count(lang(), Say::Joined, b.layers - now + 1)
                }
                _ => words::did(lang(), &step(st.history.undo_label())),
            };
            Slip::did(lang(), text, rev)
        }
        _ => return,
    };
    app.wall.slip = Some(slip);
}

/// The note at the bottom of the window: a message from the app if there is one, or what the last
/// command did.
pub(crate) fn show_note(app: &mut PhotocraftApp, ctx: &egui::Context) {
    if app.wall.step.open {
        return;
    }
    let revision = app.session.active().map(|st| st.revision);
    if app.wall.slip.as_ref().is_some_and(|s| Some(s.revision) != revision) {
        app.wall.slip = None;
    }
    let message = (!app.ui.status.is_empty()).then(|| {
        let failed = app.ui.status_error || app.ui.status.starts_with("Couldn");
        if failed { Slip::failed(&app.ui.status, 0) } else { Slip::plain(note::sentence(&app.ui.status), 0) }
    });
    let from_app = message.is_some();
    let Some(slip) = message.or_else(|| app.wall.slip.clone()) else { return };
    let p = Tokens::get(ctx).palette();
    // Over the canvas, clear of the status bar and the panels beside it.
    let area = if app.session.active().is_some() { app.last_canvas_rect } else { ctx.content_rect() };
    let area = if area.width() >= 240.0 { area } else { ctx.content_rect() };
    let shown = slip.show(ctx, &p, area, 0.0);
    if shown.gone {
        if from_app {
            app.ui.status.clear();
            app.ui.status_error = false;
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

/// Follow the Tab key. Before the shortcuts, which use a quick tap to hide the panels.
pub(crate) fn follow_tab(app: &mut PhotocraftApp, ctx: &egui::Context) {
    let busy = ctx.text_edit_focused()
        || app.ui.text_edit.is_some()
        || !app.ui.dialogs.is_empty()
        || app.discard.is_some()
        || app.distort.active()
        || crate::menu_nav::is_open(ctx);
    let home = app.ui.chrome.shows_home(app.session.documents().len(), app.session.prefs().general.auto_show_home_screen);
    let allowed = !busy && !home && app.session.active().is_some();
    if allowed && ctx.input(|i| i.key_pressed(egui::Key::Tab) && i.modifiers.is_none()) {
        app.wall.tapped = true;
    }
    app.wall.step = step_back::follow(ctx, allowed);
    if app.wall.step.opened && std::mem::take(&mut app.wall.tapped) {
        let _ = crate::menus::invoke(app, ctx, "window.togglePanels", json!({}));
    }
    if ctx.input(|i| i.key_released(egui::Key::Tab)) {
        app.wall.tapped = false;
    }
}

/// The active document alone on the wall. Returns false when Step back is not on.
pub(crate) fn show_step_back(app: &mut PhotocraftApp, ui: &mut egui::Ui) -> bool {
    if !app.wall.step.open {
        return false;
    }
    let Some(idx) = app.session.active_index() else { return false };
    let Some(st) = app.session.active() else { return false };
    let area = ui.available_rect_before_wrap();
    let size = egui::vec2(st.doc.size.width as f32, st.doc.size.height as f32);
    let plaque = plaque(st);
    let piece = step_back::hang(area, size);
    let zoom = piece.width() / size.x.max(1.0);
    let off = (area.center() - piece.center()) / zoom.max(1e-4);
    // The person's own view is untouched: this one is made for the moment and thrown away.
    let view = View {
        zoom,
        center: [size.x / 2.0 + off.x, size.y / 2.0 + off.y],
        fit_pending: false,
        fill_pending: false,
        doc_size: [st.doc.size.width, st.doc.size.height],
        rotation: 0.0,
    };
    let extras = std::mem::replace(&mut app.ui.view.extras, false);
    crate::canvas::canvas_view(app, ui, idx, area, view, false);
    app.ui.view.extras = extras;
    let p = Tokens::get(ui.ctx()).palette();
    // Over the canvas, in the same layer: nothing else is drawn while it is open.
    step_back::cover(ui.painter(), area, piece, &p, app.wall.step.shown, &plaque);
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    true
}

fn plaque(st: &photocraft_engine::DocState) -> Plaque {
    let name = &st.doc.name;
    let title = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
    let mut lines = vec![
        words::say_count(lang(), Say::Layers, st.doc.layer_count()),
        format!("{} × {} px", st.doc.size.width, st.doc.size.height),
        words::say_with(lang(), Say::MadeIn, "app", "PhotoCraft"),
    ];
    if st.is_dirty() {
        lines.push(words::say(lang(), Say::NotSaved).into());
    }
    Plaque { title: title.into(), lines }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> PhotocraftApp {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({"width": 64, "height": 48, "background": "white"})).unwrap();
        app
    }

    fn says(app: &PhotocraftApp) -> (String, Vec<String>) {
        let s = app.wall.slip.as_ref().expect("a note");
        (s.text.clone(), s.actions.iter().map(|(id, _)| id.clone()).collect())
    }

    #[test]
    fn deleting_says_what_went_and_how_to_get_it_back() {
        let mut a = app();
        a.run("layer.new", json!({})).unwrap();
        assert!(a.wall.slip.is_none(), "adding a layer shows for itself");
        a.run("layer.delete", json!({})).unwrap();
        assert_eq!(says(&a), ("Deleted 1 layer.".into(), vec!["undo".into()]));
        a.run("edit.undo", json!({})).unwrap();
        let (text, actions) = says(&a);
        assert!(text.starts_with("Undid: "), "{text}");
        assert_eq!(actions, ["redo"]);
    }

    #[test]
    fn flattening_counts_the_layers() {
        let mut a = app();
        for _ in 0..3 {
            a.run("layer.new", json!({})).unwrap();
        }
        a.run("layer.flatten", json!({})).or_else(|_| a.run("image.flatten", json!({}))).unwrap();
        assert_eq!(says(&a).0, "Joined 4 layers into one.");
    }

    #[test]
    fn undo_with_nothing_left_still_answers() {
        let mut a = app();
        let _ = a.run("edit.undo", json!({}));
        let said = a.wall.slip.as_ref().map(|s| s.text.clone()).unwrap_or_else(|| a.ui.status.clone());
        assert!(!said.is_empty());
    }
}
