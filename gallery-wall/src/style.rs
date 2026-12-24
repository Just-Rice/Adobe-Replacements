//! egui visuals for a wall: hairlines and space instead of boxes, square corners, no decoration.

use egui::{Color32, CornerRadius, Stroke, Visuals, epaint::Shadow, vec2};

use crate::{Palette, motion, space};

/// egui visuals for `p`. Apps add their own text styles and row heights.
pub fn visuals(p: &Palette) -> Visuals {
    let mut v = if p.is_dim() { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.ground;
    v.window_fill = p.paper;
    v.extreme_bg_color = p.paper;
    v.faint_bg_color = p.hover;
    v.code_bg_color = p.hover;
    v.override_text_color = Some(p.ink);
    v.hyperlink_color = p.ink;
    v.warn_fg_color = p.caution;
    v.error_fg_color = p.mark;
    v.selection.bg_fill = p.text_selection;
    v.selection.stroke = Stroke::new(1.0, p.ink);
    v.window_stroke = Stroke::new(1.0, p.edge);
    v.window_corner_radius = CornerRadius::ZERO;
    v.menu_corner_radius = CornerRadius::ZERO;
    v.window_shadow = lifted(p);
    v.popup_shadow = lifted(p);
    v.button_frame = true;
    v.collapsing_header_frame = false;
    v.indent_has_left_vline = false;
    v.striped = false;
    let w = &mut v.widgets;
    for (wv, fill, edge) in [
        (&mut w.noninteractive, p.ground, p.hairline),
        (&mut w.inactive, p.paper, p.edge),
        (&mut w.hovered, p.hover, p.label),
        (&mut w.active, p.pressed, p.ink),
        (&mut w.open, p.hover, p.label),
    ] {
        wv.bg_fill = fill;
        wv.weak_bg_fill = fill;
        wv.bg_stroke = Stroke::new(1.0, edge);
        wv.fg_stroke = Stroke::new(1.0, p.ink);
        wv.corner_radius = CornerRadius::ZERO;
        // Nothing grows under the pointer.
        wv.expansion = 0.0;
    }
    v
}

/// Apply [`visuals`] and the timings. Call before setting the app's own text styles.
pub fn apply(ctx: &egui::Context, p: &Palette) {
    ctx.set_visuals(visuals(p));
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(space::S, space::XS);
        s.spacing.button_padding = vec2(space::S, space::XS);
        s.spacing.menu_margin = egui::Margin::same(space::XS as i8);
        s.spacing.window_margin = egui::Margin::same(space::XL as i8);
        s.animation_time = motion::FADE;
    });
}

/// Paper lifted off the wall: menus, dialogs and notes.
pub fn lifted(p: &Palette) -> Shadow {
    Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: p.shadow,
    }
}

/// The soft shadow under the work itself.
pub fn hung(p: &Palette) -> Shadow {
    Shadow {
        offset: [0, 10],
        blur: 40,
        spread: 0,
        color: p.shadow,
    }
}

/// The red dot that marks what is selected or live, `r` points across its radius.
pub fn mark(painter: &egui::Painter, at: egui::Pos2, r: f32, p: &Palette) {
    painter.circle_filled(at, r, p.mark);
}

/// `c` faded to `a` (0 to 1).
pub fn faded(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Wall;

    #[test]
    fn everything_is_square_and_nothing_swells() {
        for wall in Wall::ALL {
            let v = visuals(&wall.palette());
            assert_eq!(v.dark_mode, wall == Wall::Dim);
            assert_eq!(
                (v.window_corner_radius, v.menu_corner_radius),
                (CornerRadius::ZERO, CornerRadius::ZERO)
            );
            for w in [
                &v.widgets.noninteractive,
                &v.widgets.inactive,
                &v.widgets.hovered,
                &v.widgets.active,
                &v.widgets.open,
            ] {
                assert_eq!((w.corner_radius, w.expansion), (CornerRadius::ZERO, 0.0));
            }
        }
    }
}
