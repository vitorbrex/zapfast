//! Frames a new profile or group photo before it is set: the picture moves
//! under a round window and zooms, so the final avatar is seen while it is
//! adjusted.

use egui::{Align, Color32, CornerRadius, Layout, Margin, Rect, Sense, Stroke, Vec2, vec2};

use super::widgets;
use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, AvatarCrop};
use crate::theme::{self, Icon};

/// Widest the framing area grows, in points.
const AREA: f32 = 400.0;
/// Room between the round window and the area's edge.
const RING: f32 = 24.0;
/// The card's inner margin, the design system's dialog margin.
const MARGIN: f32 = 24.0;
/// The card's radius, the design system's dialog radius.
const RADIUS: u8 = 16;
/// Room kept between the card and the window's edge.
const WINDOW_GAP: f32 = 16.0;
/// How much one click of a zoom button scales the picture.
const ZOOM_STEP: f32 = 1.25;
/// The veil over the picture outside the round window.
const VEIL: Color32 = Color32::from_black_alpha(150);

fn modal_id() -> egui::Id {
    egui::Id::unique("avatar-crop")
}

/// Side of the framing area in a window `width` points wide.
pub(crate) fn area_side(width: f32) -> f32 {
    AREA.min(width - 2.0 * (WINDOW_GAP + MARGIN)).max(160.0)
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut crop) = app.avatar_crop.take() else {
        return;
    };
    let palette = app.palette;
    let locale = app.locale;
    let mut actions = Vec::new();
    let frame = egui::Frame::new()
        .fill(palette.overlay)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::same(MARGIN as i8));
    let response = egui::Modal::new(modal_id())
        .frame(frame)
        .backdrop_color(palette.shadow)
        .show(ctx, |ui| {
            let side = area_side(ui.ctx().content_rect().width());
            ui.set_width(side);
            ui.spacing_mut().item_spacing.y = 16.0;
            ui.horizontal(|ui| {
                let close = theme::icon_button(
                    ui,
                    Icon::X,
                    theme::button::GLYPH_SM,
                    palette.secondary,
                    palette.text,
                    &gettext(locale, "Close"),
                );
                if close.clicked() {
                    actions.push(Action::CancelAvatarCrop);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let upload = theme::soft_button(
                        ui,
                        &palette,
                        Some(Icon::RotateLeft),
                        &gettext(locale, "Upload"),
                        false,
                    );
                    if upload.clicked() {
                        actions.push(Action::ReplaceAvatarCrop);
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        theme::text(
                            ui,
                            gettext(locale, "Drag the image to adjust"),
                            theme::TextStyle::TitleSubpage.font(),
                            palette.text,
                        );
                    });
                });
            });
            framing(ui, &mut crop, side, locale, &palette);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::confirm_button(ui, &palette, &gettext(locale, "Done")).clicked() {
                    actions.push(Action::ApplyAvatarCrop);
                }
            });
        });
    if response.should_close() {
        actions.push(Action::CancelAvatarCrop);
    }
    app.avatar_crop = Some(crop);
    app.actions.extend(actions);
}

/// The picture under its window, with the zoom buttons on the right.
fn framing(
    ui: &mut egui::Ui,
    crop: &mut AvatarCrop,
    side: f32,
    locale: crate::i18n::Locale,
    palette: &theme::Palette,
) {
    let (area, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::drag());
    let window = side - 2.0 * RING;
    if response.dragged() {
        let delta = response.drag_delta();
        crop.drag([delta.x, delta.y], window);
    }
    if response.hovered() {
        let scroll = ui.input(|input| input.smooth_scroll_delta.y);
        if scroll != 0.0 {
            crop.zoom_by((scroll * 0.002).exp());
        }
    }
    let painter = ui.painter_at(area);
    painter.rect_filled(area, CornerRadius::same(8), Color32::BLACK);
    let scale = window / crop.frame()[0];
    let size = vec2(crop.width as f32, crop.height as f32) * scale;
    let origin = area.center() - vec2(crop.centre[0], crop.centre[1]) * scale;
    let picture = Rect::from_min_size(origin, size);
    let image = widgets::file_image(ui, &crop.path);
    match image.load_for_size(ui.ctx(), size) {
        Ok(egui::load::TexturePoll::Ready { texture }) => {
            painter.image(
                texture.id,
                picture,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        // Drawn again once the picture is decoded.
        Ok(egui::load::TexturePoll::Pending { .. }) => ui.ctx().request_repaint(),
        Err(_) => {}
    }
    if crop.target == crate::model::AvatarTarget::Cover {
        let kept = Rect::from_center_size(area.center(), vec2(window, window / crop.aspect()));
        for band in wide_veil(area, kept) {
            painter.rect_filled(band, CornerRadius::ZERO, VEIL);
        }
    } else {
        painter.add(veil(area.center(), window / 2.0, side));
    }
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(if response.dragged() {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::Grab
        });
    }
    zoom_buttons(ui, crop, area, locale, palette);
}

/// The veil's four bands around a cover's window: above, below and beside.
fn wide_veil(area: Rect, kept: Rect) -> [Rect; 4] {
    let beside =
        |left, right| Rect::from_x_y_ranges(egui::Rangef::new(left, right), kept.y_range());
    [
        Rect::from_min_max(area.min, egui::pos2(area.right(), kept.top())),
        Rect::from_min_max(egui::pos2(area.left(), kept.bottom()), area.max),
        beside(area.left(), kept.left()),
        beside(kept.right(), area.right()),
    ]
}

/// The veil over the picture outside a round window of `radius` around
/// `centre`: a band of quads from the circle out past the area's corners,
/// which the area's clip cuts back to its square.
fn veil(centre: egui::Pos2, radius: f32, side: f32) -> egui::Mesh {
    const SEGMENTS: u32 = 96;
    let outer = side;
    let mut mesh = egui::Mesh::default();
    for step in 0..=SEGMENTS {
        let angle = step as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let direction = vec2(angle.cos(), angle.sin());
        mesh.colored_vertex(centre + direction * radius, VEIL);
        mesh.colored_vertex(centre + direction * outer, VEIL);
    }
    for step in 0..SEGMENTS {
        let inner = 2 * step;
        mesh.add_triangle(inner, inner + 1, inner + 3);
        mesh.add_triangle(inner, inner + 3, inner + 2);
    }
    mesh
}

/// The column of zoom buttons on the area's right edge.
fn zoom_buttons(
    ui: &mut egui::Ui,
    crop: &mut AvatarCrop,
    area: Rect,
    locale: crate::i18n::Locale,
    palette: &theme::Palette,
) {
    let button = theme::button::ICON_SM;
    let pad = 4.0;
    let column = Rect::from_center_size(
        egui::pos2(area.right() - 8.0 - button / 2.0 - pad, area.center().y),
        vec2(button + 2.0 * pad, 2.0 * button + 2.0 * pad),
    );
    // Concentric: the buttons' radius plus the padding around them.
    ui.painter().rect_filled(
        column,
        CornerRadius::same((button / 2.0 + pad) as u8),
        palette.overlay,
    );
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(column.shrink(pad))
            .layout(Layout::top_down(Align::Center)),
    );
    inner.spacing_mut().item_spacing.y = 0.0;
    for (icon, label, factor) in [
        (Icon::Plus, "Zoom in", ZOOM_STEP),
        (Icon::Minus, "Zoom out", 1.0 / ZOOM_STEP),
    ] {
        let response = inner
            .allocate_ui(Vec2::splat(button), |ui| {
                ui.centered_and_justified(|ui| {
                    theme::icon_button(
                        ui,
                        icon,
                        theme::button::GLYPH_SM,
                        palette.secondary,
                        palette.text,
                        &gettext(locale, label),
                    )
                })
                .inner
            })
            .inner;
        if response.clicked() {
            crop.zoom_by(factor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_crop_area_fits_a_narrow_window() {
        assert_eq!(area_side(1280.0), AREA);
        let narrow = area_side(360.0);
        assert!(narrow + 2.0 * (WINDOW_GAP + MARGIN) <= 360.0);
    }

    #[test]
    fn avatar_crop_veil_leaves_the_round_window_clear() {
        let centre = egui::pos2(200.0, 200.0);
        let mesh = veil(centre, 176.0, 400.0);
        // Every vertex sits on the circle or beyond the area's corners.
        for vertex in &mesh.vertices {
            let distance = vertex.pos.distance(centre);
            assert!((distance - 176.0).abs() < 0.01 || distance >= 400.0 * 0.71);
        }
    }
}
