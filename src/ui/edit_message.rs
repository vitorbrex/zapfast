//! The window that edits a sent message: a live preview of the bubble on the
//! chat's own wallpaper, over the field that changes it.

use egui::{Align, CornerRadius, Frame, Layout, Margin, Stroke};

use crate::app::App;
use crate::model::Action;
use crate::theme::{self, Icon};

/// The window's width, its margins included, when the app has the room.
const WIDTH: f32 = 550.0;
const MARGIN: i8 = 20;
const WINDOW_GAP: f32 = 16.0;
/// The empty edge of the cross inside its own glyph box.
const CROSS_INSET: f32 = 1.0;

pub(crate) fn modal_id() -> egui::Id {
    egui::Id::unique("edit-message")
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(id) = app.editing.clone() else {
        return;
    };
    // A dialog raised meanwhile takes the front alone.
    if app.dialog.is_some() {
        return;
    }
    let Some(chat) = app
        .open_chat
        .as_deref()
        .and_then(|id| app.chat(id))
        .cloned()
    else {
        return;
    };
    let message = app
        .conversations
        .get(&chat.id)
        .and_then(|conversation| conversation.message(&id))
        .or_else(|| {
            app.starred
                .iter()
                .map(|entry| &entry.message)
                .find(|message| message.chat == chat.id && message.id == id)
        })
        .cloned();
    let palette = app.palette;
    let sides = 2.0 * f32::from(MARGIN);
    let title = crate::i18n::gettext(app.locale, "Edit message");
    // A press outside an open emoji panel or menu closes only that.
    let covered = app.picker.is_some() || egui::Popup::is_any_open(ctx);
    let frame = Frame::new()
        .fill(palette.overlay)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(super::dialogs::SHOWCASE_DIALOG_RADIUS))
        .inner_margin(Margin::same(MARGIN));
    let modal = egui::Modal::new(modal_id())
        .frame(frame)
        .backdrop_color(palette.shadow)
        .show(ctx, |ui| {
            let room = ui.ctx().content_rect().width() - 2.0 * WINDOW_GAP;
            ui.set_width((WIDTH.min(room) - sides).max(160.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.ctx()
                .accesskit_node_builder(ui.scope_id(), |node| node.set_label(title.as_ref()));
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), theme::button::ICON_MD),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    // The cross, not its hover circle, starts at the margin,
                    // in line with the preview and the text below it.
                    let side = theme::button::ICON_MD;
                    let shift = (side - theme::button::GLYPH_LG) / 2.0 + CROSS_INSET;
                    let (slot, _) = ui
                        .allocate_exact_size(egui::vec2(side - shift, side), egui::Sense::hover());
                    let button = egui::Rect::from_min_size(
                        slot.min - egui::vec2(shift, 0.0),
                        egui::Vec2::splat(side),
                    );
                    let close = ui
                        .new_child(egui::UiBuilder::new().max_rect(button))
                        .scope(|ui| {
                            theme::icon_button_sized(
                                ui,
                                Icon::X,
                                side,
                                theme::button::GLYPH_LG,
                                palette.secondary,
                                palette.text,
                                crate::i18n::gettext(app.locale, "Stop editing (Esc)").as_ref(),
                            )
                        })
                        .inner;
                    if close.clicked() {
                        app.actions.push(Action::CancelEdit);
                    }
                    ui.add_space(8.0);
                    theme::text(
                        ui,
                        title.as_ref(),
                        theme::TextStyle::TitleCard.font(),
                        palette.text,
                    );
                },
            );
            ui.add_space(12.0);
            super::conversation::edit_body(app, ui, &chat, message.as_ref());
        });
    if modal.backdrop_response.clicked() && !covered {
        app.actions.push(Action::CancelEdit);
    }
}
