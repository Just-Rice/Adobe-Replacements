//! Home tab: recent files (local only, never another app's list) and Open, then pinned folders,
//! recommended tools and the community links.

use egui::{Align2, Rect, Sense, Stroke, vec2};
use gallery_wall::words::{Say, say};
use pdfcraft_engine::catalog;

use crate::theme::{self, Tokens};
use crate::{LeftPanel, PdfCraftApp, icons, panels::human_size, widgets};

const RECOMMENDED: [&str; 5] = ["organize", "comment", "form", "edit", "protect"];

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    // On the wall the sections hang straight on it, without cards.
    let wall = t.kind.wall().is_some();
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::NONE.inner_margin(egui::Margin { left: 36, right: 36, top: 28, bottom: 28 }).show(ui, |ui| {
            // One job: get back to a file, or open one. Tools and links come after.
            let title = if app.recent.is_empty() { Say::BareWall } else { Say::LeftOff };
            ui.label(egui::RichText::new(tl!("Welcome to PdfCraft")).color(t.text_muted));
            ui.label(egui::RichText::new(say(crate::i18n::Lang::from_pref(&app.language).code(), title)).font(theme::semibold(24.0)));
            ui.add_space(12.0);
            if widgets::icon_pill(ui, "folder-open", tl!("Open file"), true).clicked() {
                app.open_dialog();
            }
            ui.add_space(22.0);
            ui.label(egui::RichText::new(tl!("Recent")).font(theme::semibold(17.0)));
            ui.add_space(8.0);
            if app.recent.is_empty() {
                ui.label(egui::RichText::new(tl!("Files you open in PdfCraft appear here. Drop a PDF anywhere to open it.")).color(t.text_muted));
            }
            let mut open = None;
            for r in &app.recent {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &r.name));
                if resp.hovered() {
                    ui.painter().rect_filled(rect, t.round(8), t.hover);
                }
                icons::paint(
                    ui,
                    Rect::from_min_size(rect.min + vec2(10.0, 11.0), vec2(24.0, 24.0)),
                    "file-text",
                    22.0,
                    t.hue([0xE0, 0x3E, 0x3E]),
                );
                ui.painter().text(rect.min + vec2(46.0, 15.0), Align2::LEFT_CENTER, crate::bidi::visual(&r.name), theme::medium(13.5), t.text);
                ui.painter().text(rect.min + vec2(46.0, 32.0), Align2::LEFT_CENTER, crate::bidi::visual(&r.path), theme::regular(11.0), t.text_faint);
                ui.painter().text(
                    rect.right_center() - vec2(12.0, 0.0),
                    Align2::RIGHT_CENTER,
                    format!("{} {}  ·  {}", r.pages, tl!("pages"), human_size(r.size)),
                    theme::regular(12.0),
                    t.text_muted,
                );
                if resp.clicked() {
                    open = Some(r.path.clone());
                }
            }
            if let Some(p) = open {
                app.open_recent(&p);
            }

            #[cfg(not(target_arch = "wasm32"))]
            {
                ui.add_space(26.0);
                crate::folders_ui::section(app, ui);
            }

            ui.add_space(26.0);
            egui::Frame::NONE
                .fill(if wall { egui::Color32::TRANSPARENT } else { t.card })
                .stroke(if wall { Stroke::NONE } else { Stroke::new(1.0, t.border) })
                .corner_radius(t.round(12))
                .inner_margin(egui::Margin::same(if wall { 0 } else { 18 }))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(egui::RichText::new(tl!("Recommended tools")).font(theme::semibold(15.0)));
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
                        for id in RECOMMENDED {
                            let Some(g) = catalog::group(id) else { continue };
                            let (rect, resp) = ui.allocate_exact_size(vec2(190.0, 104.0), Sense::click());
                            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tl!(g.label)));
                            let fill = if resp.hovered() { t.hover } else { t.card };
                            ui.painter().rect(rect, t.round(10), fill, Stroke::new(1.0, t.divider), egui::StrokeKind::Inside);
                            let color = t.hue(g.hue);
                            icons::paint(ui, Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(22.0, 22.0)), g.icon, 21.0, color);
                            ui.painter().text(rect.min + vec2(44.0, 25.0), Align2::LEFT_CENTER, tl!(g.label), theme::semibold(13.5), t.text);
                            let blurb = g
                                .sections
                                .first()
                                .map(|s| s.items.iter().take(3).map(|i| tl!(i.label)).collect::<Vec<_>>().join(" · "))
                                .unwrap_or_default();
                            let galley = ui.fonts_mut(|f| f.layout(blurb, theme::regular(11.5), t.text_muted, rect.width() - 28.0));
                            ui.painter().galley(rect.min + vec2(14.0, 46.0), galley, t.text_muted);
                            ui.painter().text(
                                rect.left_bottom() + vec2(14.0, -14.0),
                                Align2::LEFT_CENTER,
                                tl!("Use now"),
                                theme::medium(12.0),
                                t.accent_text,
                            );
                            if resp.clicked() {
                                app.left = LeftPanel::Tool(g.id);
                                app.left_open = true;
                            }
                        }
                    });
                });
            ui.add_space(22.0);
            egui::Frame::NONE
                .fill(if wall { egui::Color32::TRANSPARENT } else { t.card })
                .stroke(if wall { Stroke::NONE } else { Stroke::new(1.0, t.border) })
                .corner_radius(t.round(12))
                .inner_margin(egui::Margin::same(if wall { 0 } else { 14 }))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if !wall {
                            widgets::artcraft_mark(ui, 28.0);
                        }
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(tl!("Join the ArtCraft community")).font(theme::semibold(15.0)));
                            ui.label(egui::RichText::new(tl!("Get help, share feedback and follow development on Discord.")).color(t.text_muted));
                        });
                    });
                    ui.add_space(8.0);
                    if let Some(cmd) = widgets::community_links(ui) {
                        app.execute(cmd);
                    }
                });
            ui.add_space(20.0);
            widgets::section_title(ui, tl!("Privacy"));
            ui.label(
                egui::RichText::new(tl!("PdfCraft works offline. No telemetry, no account, and no cloud processing unless you add a provider."))
                    .color(t.text_muted),
            );
        });
    });
}
