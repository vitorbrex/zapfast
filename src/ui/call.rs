//! The call surface: the screen of a live call, the prompt of one that
//! rings, and the card a call the reader stepped away from keeps at the
//! bottom of the window.
//!
//! Nothing here decides what a call is doing. The phase, the point the
//! duration counts from, the mute state and the devices all come from
//! [`crate::calls::CallUpdate`], which the worker fills from the protocol's
//! own events. This module draws them and pushes [`Action`]s.

use std::time::Instant;

use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, TextureOptions, Vec2, vec2};

use crate::app::{App, CallPerson};
use crate::calls::{CallOutcome, CallPhase, CallUpdate, PeerAudio, SilenceReason};
use crate::i18n::{Locale, gettext};
use crate::model::{Action, PickerTab};
use crate::theme::{self, Icon, Palette};
use crate::ui::widgets;

/// The area's id, so the surface keeps its place in the layer order.
const SURFACE: &str = "zapfast-call-surface";
/// Padding between the window edge and everything the surface draws.
const PADDING: f32 = 24.0;
/// The round controls along the bottom.
const CONTROL: f32 = 56.0;
/// The gap between them.
const CONTROL_GAP: f32 = 16.0;
/// The corner radius of the stage and of the chat panel beside it.
const CARD_RADIUS: u8 = 16;
/// The height of the bar under the stage: the length, the controls, the chat.
const FOOTER: f32 = 80.0;
/// The pills of the bar: 56 by 48, fully rounded, and the wider hang up.
const PILL: Vec2 = vec2(56.0, 48.0);
const PILL_HANG_UP: Vec2 = vec2(72.0, 48.0);
/// The gap between a card and the window edge, and between the two cards.
const CARD_MARGIN: f32 = 8.0;
/// The chat panel's width, as long as the window leaves it room.
const CHAT_WIDTH: f32 = 420.0;
/// The height of the one line of text in the chat's field.
const COMPOSER_LINE: f32 = 24.0;
/// The plate under words drawn over a video picture: dark in either theme,
/// because the picture is not themed.
const VIDEO_SCRIM: Color32 = Color32::from_black_alpha(150);

/// Draws the call surface over the window, when a call wants the screen.
/// A call the reader stepped away from is drawn by [`bar`] instead.
pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(call) = app.call.clone() else {
        return;
    };
    if app.call_surface_hidden {
        return;
    }
    // The chat panel belongs to a live call; a finished one starts the next
    // call with it closed and its field empty.
    if !call.phase.is_live() && (app.call_chat_open || !app.call_chat_draft.is_empty()) {
        app.call_chat_open = false;
        app.call_more_open = false;
        app.call_chat_draft.clear();
    }
    let palette = app.palette;
    let peer = app.call_name();
    let picture = app.call_avatar();
    let people = app.call_people();
    let me = app.call_self();
    let caller = app.call_caller_name();
    // The whole window, minus the strip macOS keeps for the traffic lights.
    let screen = ctx.content_rect();
    let screen = screen.with_min_y(screen.top() + theme::titlebar_inset(ctx));
    let response = egui::Area::new(egui::Id::unique(SURFACE))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            // The stage is a rounded card; with the chat open a rounded panel
            // sits beside it, 8 px from the edges and from each other.
            let chat_open = app.call_chat_open && chat_available(&call);
            let one_to_one =
                call.phase != CallPhase::Incoming && !(call.group.is_some() && !people.is_empty());
            let body = if one_to_one {
                screen.with_max_y(screen.bottom() - FOOTER)
            } else {
                screen
            };
            let split = (chat_open || one_to_one).then(|| split_cards(body, chat_open));
            let footer_rect = screen.with_min_y(body.bottom());
            // A peer's picture is letterboxed in black, as any video is.
            let remote_picture = call.video && call.remote_video && app.call_remote_frame.is_some();
            let backdrop = if remote_picture && split.is_none() {
                Color32::BLACK
            } else {
                palette.window
            };
            ui.painter().rect_filled(screen, 0.0, backdrop);
            if let Some((card, _)) = split {
                let fill = if remote_picture {
                    Color32::BLACK
                } else {
                    palette.panel
                };
                ui.painter()
                    .rect_filled(card, CornerRadius::same(CARD_RADIUS), fill);
            }
            // Clicks and scrolling stop here rather than reaching the chat
            // drawn underneath.
            ui.interact(
                screen,
                egui::Id::unique(SURFACE).with("backdrop"),
                egui::Sense::click_and_drag(),
            );
            // Where ZapFast draws the title bar, the screen's top drags the
            // window, beneath the corner's buttons.
            super::caption_drag(
                ui,
                Rect::from_min_size(screen.min, vec2(screen.width(), theme::TOP_BAR_HEIGHT)),
            );
            let inner = match split {
                Some((card, _)) => card.shrink(PADDING - CARD_MARGIN),
                None => screen.shrink(PADDING),
            };
            if let Some((_, Some(panel))) = split {
                chat_panel(ui, app, &palette, panel);
            }
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                let picture = picture.as_deref();
                let who = Who {
                    peer: &peer,
                    picture,
                    caller: caller.as_deref(),
                    people: &people,
                    me: me.as_ref(),
                };
                if call.phase == CallPhase::Incoming {
                    ringing(ui, app, &call, &who, &palette, inner);
                } else if call.group.is_some() && !people.is_empty() {
                    group_live(ui, app, &call, &who, &palette, inner);
                } else {
                    live(ui, app, &call, &peer, picture, &palette, inner, footer_rect);
                }
            });
        });
    if app.call_surface_raise {
        app.call_surface_raise = false;
        ctx.move_to_top(response.response.layer_id);
    }
}

/// Whether the call can chat: it is up, it belongs to a chat, and it is not a
/// call joined through a link, which has no chat to write to.
fn chat_available(call: &CallUpdate) -> bool {
    call.phase.is_live()
        && !call.chat.is_empty()
        && !call.group.as_ref().is_some_and(|group| group.link)
}

/// The stage's card and, with the chat open, the panel beside it: both
/// rounded and 8 px from the edges of `body` and from each other.
fn split_cards(body: Rect, chat: bool) -> (Rect, Option<Rect>) {
    let top = body.top() + CARD_MARGIN;
    let bottom = body.bottom() - CARD_MARGIN;
    let left = body.left() + CARD_MARGIN;
    let right = body.right() - CARD_MARGIN;
    if !chat {
        return (
            Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom)),
            None,
        );
    }
    let width = CHAT_WIDTH.min(body.width() * 0.62);
    let panel = Rect::from_min_max(egui::pos2(right - width, top), egui::pos2(right, bottom));
    let card = Rect::from_min_max(
        egui::pos2(left, top),
        egui::pos2(panel.left() - CARD_MARGIN, bottom),
    );
    (card, Some(panel))
}

/// The chat beside the call: what the chat said last, a field to answer it,
/// and a way to close it. Closing it leaves the call as it was.
fn chat_panel(ui: &mut egui::Ui, app: &mut App, palette: &Palette, panel: Rect) {
    let locale = app.locale;
    let can_send = app.call_chat_can_send();
    let chat = app
        .call
        .as_ref()
        .map(|call| call.chat.clone())
        .unwrap_or_default();
    ui.painter()
        .rect_filled(panel, CornerRadius::same(CARD_RADIUS), palette.panel);
    let inner = panel.shrink(16.0);
    // Clear of the caption buttons ZapFast draws over the window's corners:
    // the close button sits left of them, on the title's row.
    let header = Rect::from_min_size(inner.min, vec2(inner.width(), 40.0));
    let room = super::caption_room(ui.ctx(), header, 120.0);
    let header = Rect::from_min_max(
        egui::pos2(header.left() + room.left, header.top() + room.top),
        egui::pos2(header.right() - room.right, header.bottom() + room.top),
    );
    let composer = Rect::from_min_max(egui::pos2(inner.left(), inner.bottom() - 48.0), inner.max);
    let list = Rect::from_min_max(
        egui::pos2(inner.left(), header.bottom() + 8.0),
        egui::pos2(inner.right(), composer.top() - 8.0),
    );

    ui.scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            theme::text(
                ui,
                gettext(locale, "Chat"),
                theme::TextStyle::TitleCard.font(),
                palette.text,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let close = gettext(locale, "Close").into_owned();
                if theme::icon_button(ui, Icon::X, 16.0, palette.secondary, palette.text, &close)
                    .clicked()
                {
                    app.call_chat_open = false;
                }
            });
        });
    });

    // The chat's own bubbles, in a narrow column: a picture, a sticker, a
    // voice note or a document looks and acts as in the chat itself.
    if can_send && app.open_chat.as_deref() != Some(chat.as_str()) {
        // The attach menu, the picker and a picture's viewer all act on the
        // chat that is open, so the call's chat is the open one.
        app.actions.push(Action::OpenChat(chat.clone()));
    }
    let mut asked = Vec::new();
    ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.set_width(list.width() - 16.0);
                ui.spacing_mut().item_spacing.y = 8.0;
                if can_send {
                    asked = super::conversation::call_chat_bubbles(app, ui, &chat, 40);
                }
            });
    });
    app.actions.extend(asked);

    // The field and the send button, in one row of 48.
    let send = 40.0;
    // The attach menu and the emoji, GIF and sticker panel of the chat's own
    // composer, one 40 point target each.
    let tools_rect = Rect::from_min_size(
        egui::pos2(composer.left(), composer.top() + 4.0),
        Vec2::splat(send),
    );
    let smile_rect = Rect::from_min_size(
        egui::pos2(tools_rect.right(), composer.top() + 4.0),
        Vec2::splat(send),
    );
    let attach_label = gettext(locale, "Attach").into_owned();
    let picker_label = gettext(locale, "Emoji, GIFs, and stickers").into_owned();
    let tools_open = app.composer_tools_open;
    let picker_open = app.picker.is_some();
    let tools = ui
        .scope_builder(egui::UiBuilder::new().max_rect(tools_rect), |ui| {
            ui.add_enabled_ui(can_send, |ui| {
                theme::icon_button(
                    ui,
                    Icon::Plus,
                    24.0,
                    if tools_open {
                        palette.accent
                    } else {
                        palette.secondary
                    },
                    palette.text,
                    &attach_label,
                )
            })
            .inner
        })
        .inner;
    if let Some(chat_row) = app.chat(&chat).cloned() {
        super::conversation::composer_tools_menu(app, &chat_row, &tools, true);
    }
    let smile = ui
        .scope_builder(egui::UiBuilder::new().max_rect(smile_rect), |ui| {
            ui.add_enabled_ui(can_send, |ui| {
                theme::icon_button(
                    ui,
                    Icon::Smile,
                    24.0,
                    if picker_open {
                        palette.accent
                    } else {
                        palette.secondary
                    },
                    palette.text,
                    &picker_label,
                )
            })
            .inner
        })
        .inner;
    app.picker_anchor = Some(smile.rect);
    if smile.clicked() {
        if app.composer_tools_open {
            app.actions.push(Action::SetComposerTools(false));
        }
        app.actions.push(Action::TogglePicker(PickerTab::Emoji));
    }
    let field_left = smile_rect.right();
    let field = Rect::from_min_max(
        egui::pos2(field_left, composer.top()),
        egui::pos2(composer.right() - send - 8.0, composer.bottom()),
    );
    ui.painter()
        .rect_filled(field, CornerRadius::same(24), palette.surface);
    let mut submit = false;
    // One line of text, centred on the field as the chat's own composer does:
    // the same size and a hint in the dim colour.
    let line = Rect::from_center_size(field.center(), vec2(field.width() - 20.0, COMPOSER_LINE));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(line)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().interact_size.y = 0.0;
            let response = ui.add_enabled(
                can_send,
                egui::TextEdit::singleline(&mut app.call_chat_draft)
                    .hint_text(
                        egui::RichText::new(gettext(locale, "Type a message"))
                            .color(palette.dim)
                            .font(theme::regular(15.0)),
                    )
                    .font(theme::regular(15.0))
                    .text_color(palette.text)
                    .desired_width(line.width())
                    .align(egui::Align2::LEFT_CENTER)
                    .min_size(line.size())
                    .frame(Frame::NONE),
            );
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                submit = true;
                response.request_focus();
            }
        },
    );
    let button = Rect::from_min_size(
        egui::pos2(composer.right() - send, composer.top() + 4.0),
        Vec2::splat(send),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(button), |ui| {
        let ready = can_send && !app.call_chat_draft.trim().is_empty();
        ui.add_enabled_ui(ready, |ui| {
            let tip = gettext(locale, "Send").into_owned();
            let hover = theme::blend(palette.accent, palette.on_accent, 0.12);
            if theme::circle_button(
                ui,
                Icon::Send,
                send,
                palette.accent,
                hover,
                palette.on_accent,
                &tip,
            )
            .clicked()
            {
                submit = true;
            }
        });
    });
    if submit && can_send {
        let text = app.call_chat_draft.trim().to_owned();
        if !text.is_empty() {
            app.call_chat_draft.clear();
            app.actions.push(Action::SendText {
                chat,
                text,
                quoting: None,
            });
        }
    }
}

/// The card a call the reader stepped away from keeps at the bottom of the
/// chat list's column: who is on it, how long it has been up, the controls
/// that matter, and the way back (a click on the card itself).
///
/// The list hosts it in its own column, so the chats above stay usable; where
/// the list is not on screen the window's bottom edge hosts it instead.
pub fn bar(app: &mut App, ui: &mut egui::Ui) {
    let Some(call) = app.call.clone() else {
        return;
    };
    // A call that is over has no way back, and its controls would act on nothing.
    if !app.call_surface_hidden || !call.phase.is_live() {
        return;
    }
    let palette = app.palette;
    let mini = mini_colors(&palette);
    let locale = app.locale;
    let peer = app.call_name();
    let picture = app.call_avatar();
    let live = call.phase.is_live();
    let connected = call.phase.is_connected();
    if call.phase == CallPhase::Active {
        // The length ticks once a second.
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
    }
    egui::Panel::bottom("call-bar")
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin::same(MINI_GAP as i8)))
        .show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(MINI_MAX_WIDTH));
            let card = Frame::new()
                .fill(mini.fill)
                .stroke(egui::Stroke::new(1.0, mini.edge))
                .corner_radius(CornerRadius::same(CARD_RADIUS))
                .inner_margin(Margin::same(MINI_PADDING as i8));
            // The card's click is registered before the buttons are drawn, at
            // the place the card took last frame: the buttons drawn after it
            // take their own clicks, and what is left of the card is the way
            // back.
            let back_id = egui::Id::unique("zapfast-call-bar-back");
            let last = ui.ctx().data(|data| data.get_temp::<Rect>(back_id));
            let back = last.map(|rect| ui.interact(rect, back_id, egui::Sense::click()));
            let shown = card.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                // Row 1: the picture, the name over the length, the lock.
                ui.horizontal(|ui| {
                    widgets::avatar(
                        ui,
                        &palette,
                        &peer,
                        &call.chat,
                        MINI_AVATAR,
                        picture.as_deref(),
                    );
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        theme::text(
                            ui,
                            peer.clone(),
                            theme::TextStyle::TitleCard.font(),
                            mini.text,
                        );
                        theme::text(
                            ui,
                            status(locale, &call),
                            theme::TextStyle::LabelButton.font(),
                            mini.muted,
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        theme::icon(ui, Icon::Lock, 16.0, mini.muted);
                    });
                });
                // Row 2: camera and microphone on the left, the rest on the right.
                ui.horizontal(|ui| {
                    let neutral = (mini.pill, mini.text);
                    let alert = (palette.danger_fill, Color32::WHITE);
                    let camera = call.group.is_none() || call.video;
                    if camera {
                        let (icon, tip, colors) = if !call.video {
                            (Icon::Video, gettext(locale, "Start video"), neutral)
                        } else if call.camera_on {
                            (Icon::Video, gettext(locale, "Turn the camera off"), neutral)
                        } else {
                            (Icon::VideoOff, gettext(locale, "Turn the camera on"), alert)
                        };
                        if pill(ui, MINI_PILL_SIZE, icon, colors, &tip, connected).clicked() {
                            app.actions.push(Action::SetCallCamera(!call.camera_on));
                        }
                    }
                    let (icon, tip, colors) = if call.muted {
                        (Icon::MicOff, gettext(locale, "Unmute"), alert)
                    } else {
                        (Icon::Mic, gettext(locale, "Mute"), neutral)
                    };
                    if pill(ui, MINI_PILL_SIZE, icon, colors, &tip, live).clicked() {
                        app.actions.push(Action::SetCallMuted(!call.muted));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let tip = gettext(locale, "Hang up");
                        let colors = (palette.danger_fill, Color32::WHITE);
                        if pill(ui, MINI_PILL_SIZE, Icon::PhoneOff, colors, &tip, live).clicked() {
                            app.actions.push(Action::HangupCall);
                        }
                        let tip = gettext(locale, "More");
                        let open = app.call_more_open;
                        let colors = if open {
                            (mini.text, mini.fill)
                        } else {
                            neutral
                        };
                        let response = pill(
                            ui,
                            MINI_PILL_SIZE,
                            Icon::EllipsisVertical,
                            colors,
                            &tip,
                            live,
                        );
                        if response.clicked() {
                            app.call_more_open = !open;
                        }
                        if app.call_more_open && live {
                            more_menu(ui, app, &call, &palette, response.rect);
                        }
                    });
                });
            });
            ui.ctx()
                .data_mut(|data| data.insert_temp(back_id, shown.response.rect));
            if let Some(back) = back {
                let label = gettext(locale, "Return to the call").into_owned();
                back.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                #[cfg(any(test, feature = "demo"))]
                crate::ui::focus::name_button(ui.ctx(), &label, back_id);
                if back.clicked() && !app.call_more_open {
                    app.actions.push(Action::ReturnToCall);
                }
                if back.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        });
}

/// The colours of the mini card, taken from the active theme: the raised
/// surface, a neutral pill on it, the words and the quieter words. The same
/// roles in the dark and the light theme; the hang up button keeps the
/// design system's red (`Palette::danger_fill`).
#[derive(Clone, Copy)]
pub(super) struct MiniColors {
    pub fill: Color32,
    pub edge: Color32,
    pub pill: Color32,
    pub text: Color32,
    pub muted: Color32,
    /// The ring around a hovered or pressed button.
    pub ring: Color32,
}

pub(super) fn mini_colors(palette: &Palette) -> MiniColors {
    MiniColors {
        fill: palette.overlay,
        edge: palette.outline,
        pill: palette.surface_active,
        text: palette.text,
        muted: palette.secondary,
        ring: palette.secondary,
    }
}
pub(super) const MINI_PILL_SIZE: Vec2 = vec2(48.0, 40.0);
pub(super) const MINI_AVATAR: f32 = 48.0;
/// The gap between the card and the edges of its host, and the card's padding.
const MINI_GAP: f32 = 8.0;
const MINI_PADDING: f32 = 12.0;
/// The card never grows past this, wherever the window hosts it.
const MINI_MAX_WIDTH: f32 = 420.0;

/// A call that is up, coming up, or just over.
#[allow(clippy::too_many_arguments)]
fn live(
    ui: &mut egui::Ui,
    app: &mut App,
    call: &CallUpdate,
    peer: &str,
    picture: Option<&std::path::Path>,
    palette: &Palette,
    area: Rect,
    footer: Rect,
) {
    let locale = app.locale;
    // A picture fills the rounded stage.
    let screen = area.expand(PADDING - CARD_MARGIN);
    // The peer's picture fills the window when there is one, and everything
    // else is drawn over it.
    let remote = (call.video && call.remote_video)
        .then(|| app.call_remote_frame.clone())
        .flatten();
    if let Some(image) = &remote {
        let at = fit_inside(screen, image_size(image));
        let texture = call_texture(
            ui,
            &mut app.call_remote_texture,
            "zapfast-call-remote",
            image,
        );
        egui::Image::new((texture, at.size()))
            .corner_radius(CornerRadius::same(CARD_RADIUS))
            .paint_at(ui, at);
    }
    // Our own camera sits in the stage's bottom corner at its own shape.
    own_preview(ui, app, call, palette, area);
    if remote.is_none() {
        ui.vertical_centered(|ui| {
            ui.add_space(area.height() * 0.16);
            let size = 128.0;
            if call.group.as_ref().is_some_and(|group| group.link) {
                // A call link has no chat and no face: its own sign instead.
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
                paint_link_avatar(ui, palette, rect);
            } else {
                widgets::avatar(ui, palette, peer, &call.chat, size, picture);
            }
            ui.add_space(20.0);
            theme::text(ui, peer, theme::TextStyle::TitlePage.font(), palette.text);
            ui.add_space(8.0);
            theme::text(
                ui,
                status(locale, call),
                theme::TextStyle::ListTitle.font(),
                status_color(call, palette),
            );
            if call.video_requested {
                // The camera button below answers it.
                ui.add_space(4.0);
                theme::text(
                    ui,
                    gettext(
                        locale,
                        "Wants to switch to video: turn on your camera to answer",
                    ),
                    theme::TextStyle::CaptionMedium.font(),
                    palette.accent,
                );
            }
            if call.video && call.phase == CallPhase::Active && !call.remote_video {
                ui.add_space(4.0);
                theme::text(
                    ui,
                    gettext(locale, "Their camera is off"),
                    theme::TextStyle::CaptionMedium.font(),
                    palette.secondary,
                );
            }
            notes(ui, locale, call, palette);
        });
    } else {
        // Over a picture, the name sits bottom left on a plate of its own.
        let name = ui.painter().layout_no_wrap(
            peer.to_owned(),
            theme::TextStyle::BodyStrong.font(),
            Color32::WHITE,
        );
        let plate = Rect::from_min_size(
            egui::pos2(
                screen.left() + 16.0,
                screen.bottom() - 16.0 - name.size().y - 12.0,
            ),
            name.size() + vec2(24.0, 12.0),
        );
        ui.painter()
            .rect_filled(plate, CornerRadius::same(12), VIDEO_SCRIM);
        ui.painter().galley(
            egui::pos2(plate.left() + 12.0, plate.top() + 6.0),
            name,
            Color32::WHITE,
        );
        let top = area.top() + 4.0;
        let below = Rect::from_min_max(
            egui::pos2(area.left(), top + 44.0),
            egui::pos2(area.right(), top + 100.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
            ui.vertical_centered(|ui| notes(ui, locale, call, palette));
        });
    }

    corner_buttons(ui, app, call, area, remote.is_some());

    footer_bar(ui, app, call, palette, footer);
    if app.call_devices_open && call.phase.is_live() {
        let above = area.with_max_y(area.bottom() - 8.0);
        bottom_row(ui, above, PICKER_HEIGHT, |ui| {
            devices(ui, app, call, palette)
        });
    }
}

/// Stepping back to the chat and full screen, along the top: neither ends
/// the call. Over a picture they are white, as the plate's words are.
fn corner_buttons(
    ui: &mut egui::Ui,
    app: &mut App,
    call: &CallUpdate,
    area: Rect,
    over_picture: bool,
) {
    let locale = app.locale;
    let palette = app.palette;
    let (corner_tint, corner_hover) = if over_picture {
        (Color32::from_white_alpha(200), Color32::WHITE)
    } else {
        (palette.secondary, palette.text)
    };
    let corner = Rect::from_min_size(area.min, vec2(area.width(), 40.0));
    // Clear of the caption buttons ZapFast draws over the window's corners.
    let room = super::caption_room(ui.ctx(), corner, 120.0);
    let corner = Rect::from_min_max(
        egui::pos2(corner.left() + room.left, corner.top() + room.top),
        egui::pos2(corner.right() - room.right, corner.bottom() + room.top),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(corner), |ui| {
        ui.horizontal(|ui| {
            if call.phase.is_live() {
                let back = gettext(locale, "Hide the call screen").into_owned();
                if theme::icon_button(ui, Icon::ArrowLeft, 20.0, corner_tint, corner_hover, &back)
                    .clicked()
                {
                    app.actions.push(Action::LeaveCallSurface);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (icon, tip) = if app.call_fullscreen {
                    (Icon::Minimize, gettext(locale, "Exit full screen"))
                } else {
                    (Icon::Maximize, gettext(locale, "Full screen"))
                };
                if theme::icon_button(ui, icon, 20.0, corner_tint, corner_hover, &tip).clicked() {
                    app.actions.push(Action::ToggleCallFullscreen);
                }
            });
        });
    });
}

/// Our own camera, in the stage's bottom corner at its own shape and
/// mirrored, with the microphone's state in its corner.
fn own_preview(ui: &mut egui::Ui, app: &mut App, call: &CallUpdate, palette: &Palette, area: Rect) {
    if call.video
        && call.camera_on
        && let Some(image) = app.call_local_frame.clone()
    {
        let bounds = vec2(300.0, 170.0).min(vec2(area.width(), area.height()) * 0.4);
        let size = fit_inside(Rect::from_min_size(area.min, bounds), image_size(&image)).size();
        let at = Rect::from_min_size(
            egui::pos2(area.right() - size.x, area.bottom() - size.y),
            size,
        );
        let texture = call_texture(
            ui,
            &mut app.call_local_texture,
            "zapfast-call-local",
            &image,
        );
        egui::Image::new((texture, size))
            .uv(mirrored(WHOLE_PICTURE))
            .corner_radius(CornerRadius::same(12))
            .paint_at(ui, at);
        ui.painter().rect_stroke(
            at,
            CornerRadius::same(12),
            egui::Stroke::new(1.0, palette.outline),
            egui::StrokeKind::Outside,
        );
        if call.muted {
            let center = egui::pos2(at.right() - 20.0, at.top() + 20.0);
            ui.painter().circle_filled(center, 12.0, VIDEO_SCRIM);
            Icon::MicOff
                .image(Color32::WHITE, 16.0)
                .paint_at(ui, Rect::from_center_size(center, Vec2::splat(16.0)));
        }
    }
}

/// One pill of the bar: fully rounded, 56 by 48, or the wider hang up.
pub(super) fn pill(
    ui: &mut egui::Ui,
    size: Vec2,
    icon: Icon,
    colors: (Color32, Color32),
    tooltip: &str,
    enabled: bool,
) -> egui::Response {
    pill_toward(ui, size, icon, colors, colors.1, tooltip, true, enabled)
}

/// A pill whose hover and pressed fills move toward `toward`: the icon tint
/// for a neutral pill, black for the red one, which darkens instead of
/// turning grey. `tooltip` is always the accessible name; `show_tip` says
/// whether it also shows on hover (the floating window is too short for one: it
/// would cover the neighbouring buttons).
#[allow(clippy::too_many_arguments)]
pub(super) fn pill_toward(
    ui: &mut egui::Ui,
    size: Vec2,
    icon: Icon,
    (fill, tint): (Color32, Color32),
    toward: Color32,
    tooltip: &str,
    show_tip: bool,
    enabled: bool,
) -> egui::Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    let fill = if !enabled {
        fill.gamma_multiply(0.6)
    } else if response.is_pointer_button_down_on() {
        theme::blend(fill, toward, 0.24)
    } else if response.hovered() {
        theme::blend(fill, toward, 0.12)
    } else {
        fill
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same((size.y / 2.0) as u8), fill);
    icon.image(tint, 20.0)
        .paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(20.0)));
    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    if show_tip {
        response.on_hover_text(tooltip)
    } else {
        response
    }
}

/// The bar under the stage: the length on the left, the pills in the middle
/// and the chat on the right.
fn footer_bar(ui: &mut egui::Ui, app: &mut App, call: &CallUpdate, palette: &Palette, rect: Rect) {
    let locale = app.locale;
    let live = call.phase.is_live();
    let connected = call.phase.is_connected();
    // The microphone and the camera take the alert tone when they are off.
    let neutral = (palette.surface_active, palette.text);
    let alert = (palette.danger_fill, Color32::WHITE);
    let active = (palette.text, palette.window);
    let camera = call.group.is_none() || call.video;
    let pills = 3.0 + f32::from(u8::from(camera));
    let width = pills * PILL.x + PILL_HANG_UP.x + pills * 8.0;
    let middle = Rect::from_center_size(rect.center(), vec2(width, PILL.y));
    let mut more_at = middle;

    // Left: how long the call has been up, or its state.
    let left = Rect::from_min_max(
        egui::pos2(rect.left() + 24.0, rect.top()),
        egui::pos2(
            (middle.left() - 16.0).max(rect.left() + 24.0),
            rect.bottom(),
        ),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(left)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            theme::text(
                ui,
                status(locale, call),
                theme::TextStyle::LabelButton.font(),
                status_color(call, palette),
            );
        },
    );

    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(middle)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (icon, tip, colors) = if call.muted {
                (Icon::MicOff, gettext(locale, "Unmute"), alert)
            } else {
                (Icon::Mic, gettext(locale, "Mute"), neutral)
            };
            if pill(ui, PILL, icon, colors, &tip, connected).clicked() {
                app.actions.push(Action::SetCallMuted(!call.muted));
            }
            if camera {
                let (icon, tip, colors) = if !call.video {
                    (Icon::Video, gettext(locale, "Start video"), neutral)
                } else if call.camera_on {
                    (Icon::Video, gettext(locale, "Turn the camera off"), neutral)
                } else {
                    (Icon::VideoOff, gettext(locale, "Turn the camera on"), alert)
                };
                if pill(ui, PILL, icon, colors, &tip, connected).clicked() {
                    app.actions.push(Action::SetCallCamera(!call.camera_on));
                }
            }
            let open = app.call_devices_open;
            let tip = gettext(locale, "Devices");
            // The same button says when this computer's sound is off.
            let (icon, colors) = if call.speaker_muted {
                (Icon::VolumeX, alert)
            } else if open {
                (Icon::Volume2, active)
            } else {
                (Icon::Volume2, neutral)
            };
            if pill(ui, PILL, icon, colors, &tip, live).clicked() {
                app.call_devices_open = !open;
            }
            let open = app.call_more_open;
            let tip = gettext(locale, "More");
            let colors = if open { active } else { neutral };
            let response = pill(ui, PILL, Icon::Ellipsis, colors, &tip, live);
            more_at = response.rect;
            if response.clicked() {
                app.call_more_open = !open;
            }
            let tip = gettext(locale, "Hang up");
            let colors = (palette.danger_fill, Color32::WHITE);
            if pill(ui, PILL_HANG_UP, Icon::PhoneOff, colors, &tip, live).clicked() {
                app.actions.push(Action::HangupCall);
            }
        },
    );

    // Right: the chat, beside the call.
    if chat_available(call) {
        let right = Rect::from_min_max(
            egui::pos2(middle.right() + 16.0, rect.top()),
            egui::pos2(rect.right() - 24.0, rect.bottom()),
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(right)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                let open = app.call_chat_open;
                let tint = if open { palette.accent } else { palette.text };
                let tip = gettext(locale, "Chat").into_owned();
                if theme::icon_button(ui, Icon::MessageCircle, 24.0, tint, palette.accent, &tip)
                    .clicked()
                {
                    app.call_chat_open = !open;
                }
            },
        );
    }

    if app.call_more_open && live {
        more_menu(ui, app, call, palette, more_at);
    }
}

/// The menu of more options: only what ZapFast has.
fn more_menu(ui: &mut egui::Ui, app: &mut App, call: &CallUpdate, palette: &Palette, anchor: Rect) {
    let locale = app.locale;
    let ctx = ui.ctx().clone();
    let (full_icon, full_label) = if app.call_fullscreen {
        (Icon::Minimize, gettext(locale, "Exit full screen"))
    } else {
        (Icon::Maximize, gettext(locale, "Full screen"))
    };
    let mut items = vec![
        (full_icon, full_label.into_owned(), 0),
        (Icon::Settings, gettext(locale, "Devices").into_owned(), 1),
    ];
    // Silences what this computer plays of the call, without telling the peer.
    if call.phase.is_connected() {
        let (icon, label) = if call.speaker_muted {
            (Icon::Volume2, gettext(locale, "Turn the speaker on"))
        } else {
            (Icon::VolumeX, gettext(locale, "Turn the speaker off"))
        };
        items.push((icon, label.into_owned(), 2));
    }
    let response = egui::Area::new(egui::Id::unique("zapfast-call-more"))
        .order(egui::Order::Tooltip)
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(egui::pos2(anchor.center().x, anchor.top() - 8.0))
        .show(&ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(egui::Stroke::new(1.0, palette.outline))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(200.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (icon, label, which) in items {
                        let (rect, row) = ui.allocate_exact_size(
                            vec2(ui.available_width(), 40.0),
                            egui::Sense::click(),
                        );
                        row.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, &label)
                        });
                        if row.hovered() {
                            ui.painter().rect_filled(
                                rect,
                                CornerRadius::same(8),
                                palette.surface_hover,
                            );
                        }
                        icon.image(palette.text, 20.0).paint_at(
                            ui,
                            Rect::from_center_size(
                                egui::pos2(rect.left() + 20.0, rect.center().y),
                                Vec2::splat(20.0),
                            ),
                        );
                        ui.painter().text(
                            egui::pos2(rect.left() + 44.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            theme::TextStyle::LabelButton.font(),
                            palette.text,
                        );
                        if row.clicked() {
                            if which == 0 {
                                app.actions.push(Action::ToggleCallFullscreen);
                            } else if which == 2 {
                                app.actions
                                    .push(Action::SetCallSpeakerMuted(!call.speaker_muted));
                            } else if app.call_surface_hidden {
                                // From the small card the pickers have no room:
                                // the call screen opens with them up.
                                app.call_devices_open = true;
                                app.actions.push(Action::ReturnToCall);
                            } else {
                                app.call_devices_open = !app.call_devices_open;
                            }
                            app.call_more_open = false;
                        }
                    }
                });
        })
        .response;
    // A press outside the menu and its button closes it.
    if ctx.input(|input| input.pointer.any_pressed())
        && let Some(at) = ctx.input(|input| input.pointer.interact_pos())
        && !response.rect.contains(at)
        && !anchor.contains(at)
    {
        app.call_more_open = false;
    }
}

/// Lays `add` out as a row of `height` along the bottom of `area` and
/// returns where it went. Placed by rectangle rather than by layout, so the
/// controls keep their place whatever the column above them holds.
fn bottom_row(ui: &mut egui::Ui, area: Rect, height: f32, add: impl FnOnce(&mut egui::Ui)) -> Rect {
    let rect = Rect::from_min_max(egui::pos2(area.left(), area.bottom() - height), area.max);
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
        add,
    );
    rect
}

/// The line under the peer's name, from the backend's phase and nothing else.
pub(crate) fn status(locale: Locale, call: &CallUpdate) -> String {
    match call.phase {
        // The button was pressed and the offer is still on its way out.
        CallPhase::Placing => gettext(locale, "Connecting…").into_owned(),
        // The offer is out; no device of the peer's has said it rings yet.
        CallPhase::Dialing => gettext(locale, "Calling…").into_owned(),
        // The peer's phone rings: its preaccept arrived.
        CallPhase::Ringing => gettext(locale, "Ringing…").into_owned(),
        // Answered, and the media is still coming up.
        CallPhase::Connecting | CallPhase::Accepted => gettext(locale, "Connecting…").into_owned(),
        // The length runs from when the media came up, not from the button.
        CallPhase::Active => call
            .started
            .map(elapsed)
            .unwrap_or_else(|| gettext(locale, "Connecting…").into_owned()),
        CallPhase::Ended | CallPhase::Failed => call
            .outcome
            .map(|outcome| outcome_text(locale, outcome, call.phase))
            .unwrap_or_else(|| gettext(locale, "Call ended").into_owned()),
        CallPhase::Incoming => incoming_text(locale, call, None),
    }
}

/// How a call that is over reads.
fn outcome_text(locale: Locale, outcome: CallOutcome, phase: CallPhase) -> String {
    match outcome {
        CallOutcome::Answered => gettext(locale, "Call ended").into_owned(),
        CallOutcome::Missed => gettext(locale, "Missed call").into_owned(),
        CallOutcome::Declined => gettext(locale, "Declined").into_owned(),
        CallOutcome::Busy => gettext(locale, "Busy").into_owned(),
        CallOutcome::Failed => gettext(locale, "Could not connect").into_owned(),
        CallOutcome::NoAnswer => gettext(locale, "No answer").into_owned(),
        CallOutcome::ConnectionLost if phase == CallPhase::Ended => {
            gettext(locale, "Connection lost").into_owned()
        }
        CallOutcome::ConnectionLost => gettext(locale, "Could not connect").into_owned(),
        CallOutcome::AnsweredElsewhere => {
            gettext(locale, "Answered on another device").into_owned()
        }
        CallOutcome::DeclinedElsewhere => {
            gettext(locale, "Declined on another device").into_owned()
        }
    }
}

pub(super) fn status_color(call: &CallUpdate, palette: &Palette) -> Color32 {
    match call.phase {
        CallPhase::Failed => palette.danger,
        CallPhase::Ended => palette.secondary,
        _ => palette.accent,
    }
}

/// The warning colour pulled toward the text until it reads 4.5:1 on the stage.
fn note_color(palette: &Palette) -> Color32 {
    theme::readable_on(palette.panel, palette.warning, palette.text, 4.5)
}

/// What moved under the call: a device that went away, or the peer's audio
/// not arriving, said rather than swallowed.
fn notes(ui: &mut egui::Ui, locale: Locale, call: &CallUpdate, palette: &Palette) {
    for lost in &call.lost_devices {
        ui.add_space(4.0);
        let template = match lost.kind {
            crate::calls::DeviceKind::Microphone => gettext(
                locale,
                "Microphone “{name}” is not available; using the system default",
            ),
            crate::calls::DeviceKind::Speaker => gettext(
                locale,
                "Speaker “{name}” is not available; using the system default",
            ),
            crate::calls::DeviceKind::Camera => gettext(locale, "Camera “{name}” is not available"),
        };
        theme::text(
            ui,
            template.replace("{name}", &lost.name),
            theme::TextStyle::CaptionMedium.font(),
            note_color(palette),
        );
    }
    if let Some(audio) = call.peer_audio {
        ui.add_space(4.0);
        theme::text(
            ui,
            peer_audio_text(locale, audio),
            theme::TextStyle::CaptionMedium.font(),
            note_color(palette),
        );
    }
}

/// What the engine says about the peer's audio, in the reader's language.
fn peer_audio_text(locale: Locale, audio: PeerAudio) -> String {
    match audio {
        PeerAudio::Stalled => gettext(locale, "No audio is arriving from this call").into_owned(),
        PeerAudio::Silent(SilenceReason::NoDecoder) => {
            gettext(locale, "This call's audio cannot be decoded").into_owned()
        }
        PeerAudio::Silent(
            SilenceReason::AuthenticationFailing
            | SilenceReason::UnexpectedPayloadType
            | SilenceReason::CodecRejectingFrames
            | SilenceReason::CodecFlapping
            | SilenceReason::Unknown,
        ) => gettext(locale, "The other side's audio is not getting through").into_owned(),
    }
}

/// `m:ss`, or `h:mm:ss` past an hour.
fn elapsed(started: Instant) -> String {
    crate::util::call_duration(started.elapsed().as_secs())
}

/// One round control; a control that does not apply yet still reads as one.
fn control(
    ui: &mut egui::Ui,
    icon: Icon,
    fill: Color32,
    tint: Color32,
    tooltip: &str,
    enabled: bool,
) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| {
        let hover = theme::blend(fill, tint, 0.12);
        let fill = if enabled {
            fill
        } else {
            fill.gamma_multiply(0.6)
        };
        theme::circle_button(ui, icon, CONTROL, fill, hover, tint, tooltip)
    })
    .inner
}

/// Mute, the camera, the speaker, the device pickers, the chat, and hang up.
fn controls(ui: &mut egui::Ui, app: &mut App, call: &CallUpdate, palette: &Palette) {
    let locale = app.locale;
    let live = call.phase.is_live();
    // A group call takes video only when it began as a video call: the
    // library refuses to turn a group's voice call into one, so no button
    // offers it.
    let camera = call.group.is_none() || call.video;
    let chat = chat_available(call);
    let buttons = 4.0 + f32::from(u8::from(camera)) + f32::from(u8::from(chat));
    {
        ui.spacing_mut().item_spacing.x = CONTROL_GAP;
        let width = buttons * CONTROL + (buttons - 1.0) * CONTROL_GAP;
        ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));

        // The engine's own mute, which also tells the peer.
        let (icon, tip, fill, tint) = if call.muted {
            (
                Icon::MicOff,
                gettext(locale, "Unmute"),
                palette.text,
                palette.window,
            )
        } else {
            (
                Icon::Mic,
                gettext(locale, "Mute"),
                palette.surface_active,
                palette.text,
            )
        };
        if control(ui, icon, fill, tint, &tip, call.phase.is_connected()).clicked() {
            app.actions.push(Action::SetCallMuted(!call.muted));
        }

        // The camera: starts video on a voice call, and stops or starts
        // sending our picture on a video call.
        let (icon, tip, fill, tint) = if !call.video {
            (
                Icon::Video,
                gettext(locale, "Start video"),
                palette.surface_active,
                palette.text,
            )
        } else if call.camera_on {
            (
                Icon::Video,
                gettext(locale, "Turn the camera off"),
                palette.surface_active,
                palette.text,
            )
        } else {
            (
                Icon::VideoOff,
                gettext(locale, "Turn the camera on"),
                palette.text,
                palette.window,
            )
        };
        if camera && control(ui, icon, fill, tint, &tip, call.phase.is_connected()).clicked() {
            app.actions.push(Action::SetCallCamera(!call.camera_on));
        }

        // The speaker: silences what this computer plays of the call, or
        // lets it play again, without telling the peer.
        let (icon, tip, fill, tint) = if call.speaker_muted {
            (
                Icon::VolumeX,
                gettext(locale, "Turn the speaker on"),
                palette.text,
                palette.window,
            )
        } else {
            (
                Icon::Volume2,
                gettext(locale, "Turn the speaker off"),
                palette.surface_active,
                palette.text,
            )
        };
        if control(ui, icon, fill, tint, &tip, call.phase.is_connected()).clicked() {
            app.actions
                .push(Action::SetCallSpeakerMuted(!call.speaker_muted));
        }

        // The device pickers, shown above the controls.
        let open = app.call_devices_open;
        let tip = gettext(locale, "Devices");
        let (fill, tint) = if open {
            (palette.text, palette.window)
        } else {
            (palette.surface_active, palette.text)
        };
        if control(ui, Icon::Settings, fill, tint, &tip, live).clicked() {
            app.call_devices_open = !open;
        }

        // The chat beside the call: opening it leaves the call running.
        if chat {
            let open = app.call_chat_open;
            let tip = gettext(locale, "Chat");
            let (fill, tint) = if open {
                (palette.text, palette.window)
            } else {
                (palette.surface_active, palette.text)
            };
            if control(ui, Icon::MessageCircle, fill, tint, &tip, live).clicked() {
                app.call_chat_open = !open;
            }
        }

        let tip = gettext(locale, "Hang up");
        if control(
            ui,
            Icon::PhoneOff,
            palette.danger_fill,
            Color32::WHITE,
            &tip,
            live,
        )
        .clicked()
        {
            app.actions.push(Action::HangupCall);
        }
    }
}

/// The microphone and speaker pickers. Each one rebinds a live stream, so
/// what it shows is what is in use; nothing about the system changes.
fn devices(ui: &mut egui::Ui, app: &mut App, call: &CallUpdate, palette: &Palette) {
    let locale = app.locale;
    let default_label = gettext(locale, "System default").into_owned();
    let microphones: Vec<(String, String)> = app
        .call_devices
        .microphones
        .iter()
        .map(|device| (device.id.clone(), device.label.clone()))
        .collect();
    let speakers: Vec<(String, String)> = app
        .call_devices
        .speakers
        .iter()
        .map(|device| (device.id.clone(), device.label.clone()))
        .collect();
    let cameras: Vec<(String, String)> = app
        .call_devices
        .cameras
        .iter()
        .map(|device| (device.id.clone(), device.label.clone()))
        .collect();
    let mut actions = Vec::new();
    {
        let pickers = if call.video { 3.0 } else { 2.0 };
        let width = pickers * PICKER + (pickers - 1.0) * 16.0;
        ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
        Picker {
            salt: "call-microphone",
            icon: Icon::Mic,
            title: &gettext(locale, "Microphone"),
            default_label: &default_label,
            current: call.microphone.as_deref(),
            devices: &microphones,
            palette,
            force_open: app.call_picker_open.as_deref() == Some("call-microphone"),
        }
        .show(ui, &mut actions, Action::SetCallMicrophone);
        ui.add_space(16.0);
        Picker {
            salt: "call-speaker",
            icon: Icon::Volume2,
            title: &gettext(locale, "Speaker"),
            default_label: &default_label,
            current: call.speaker.as_deref(),
            devices: &speakers,
            palette,
            force_open: app.call_picker_open.as_deref() == Some("call-speaker"),
        }
        .show(ui, &mut actions, Action::SetCallSpeaker);
        if call.video {
            ui.add_space(16.0);
            Picker {
                salt: "call-camera",
                icon: Icon::Video,
                title: &gettext(locale, "Camera"),
                default_label: &gettext(locale, "First camera"),
                current: call.camera.as_deref(),
                devices: &cameras,
                palette,
                force_open: app.call_picker_open.as_deref() == Some("call-camera"),
            }
            .show(ui, &mut actions, Action::SetCallCameraDevice);
        }
    }
    app.actions.extend(actions);
}

/// The width of one device picker, and the height of the row they make.
const PICKER: f32 = 200.0;
/// The title row, its gap and the design system's dropdown button (32 px).
const PICKER_HEIGHT: f32 = 68.0;

/// The edge of a picker's box: the DS outline, pushed toward the text only as
/// far as it takes to stand 3:1 off the stage it sits on.
fn picker_border(palette: &Palette) -> Color32 {
    theme::readable_on(palette.panel, palette.outline, palette.text, 3.0)
}

/// One device picker: its title with an icon, and what the machine has.
struct Picker<'a> {
    salt: &'a str,
    icon: Icon,
    title: &'a str,
    default_label: &'a str,
    current: Option<&'a str>,
    devices: &'a [(String, String)],
    palette: &'a Palette,
    /// Demo and tests: hold the menu open.
    force_open: bool,
}

impl Picker<'_> {
    fn show(
        &self,
        ui: &mut egui::Ui,
        actions: &mut Vec<Action>,
        action: impl Fn(Option<String>) -> Action,
    ) {
        let label = self
            .current
            .and_then(|id| {
                self.devices
                    .iter()
                    .find(|(known, _)| known == id)
                    .map(|(_, label)| label.clone())
            })
            .or_else(|| self.current.map(str::to_owned))
            .unwrap_or_else(|| self.default_label.to_owned());
        ui.vertical(|ui| {
            ui.set_width(PICKER);
            ui.horizontal(|ui| {
                theme::icon(ui, self.icon, 13.0, self.palette.secondary);
                theme::text(
                    ui,
                    self.title,
                    theme::TextStyle::MetaMedium.font(),
                    self.palette.secondary,
                );
            });
            ui.add_space(4.0);
            // The default first, then what the machine has, as the system
            // lists them; the ✓ column keeps every name at one x.
            let options: Vec<(String, bool)> =
                std::iter::once((self.default_label.to_owned(), self.current.is_none()))
                    .chain(
                        self.devices
                            .iter()
                            .map(|(id, name)| (name.clone(), self.current == Some(id.as_str()))),
                    )
                    .collect();
            if let Some(widgets::DropdownPick::Option(index)) = widgets::dropdown(
                ui,
                self.palette,
                self.salt,
                self.title,
                &label,
                PICKER,
                &options,
                &[],
                widgets::DropdownPlace {
                    edge: picker_border(self.palette),
                    open_up: true,
                    force_open: self.force_open,
                },
            ) {
                let device = index
                    .checked_sub(1)
                    .and_then(|i| self.devices.get(i))
                    .map(|(id, _)| id.clone());
                actions.push(action(device));
            }
        });
    }
}

/// Who a call is with, as the surface names them: the chat (a group's own
/// name for a group call), and for a group call who rang and who is on it.
struct Who<'a> {
    peer: &'a str,
    picture: Option<&'a std::path::Path>,
    caller: Option<&'a str>,
    people: &'a [CallPerson],
    /// Ourselves, as our own tile on a group call shows us.
    me: Option<&'a CallPerson>,
}

/// What a ringing call says it is: a one-to-one call its kind, a group call
/// also who is calling, as WhatsApp's own prompt does. The desktop
/// notification says the same.
pub(crate) fn incoming_text(locale: Locale, call: &CallUpdate, caller: Option<&str>) -> String {
    match (call.group.is_some(), caller, call.video) {
        (false, _, false) => gettext(locale, "Incoming voice call").into_owned(),
        (false, _, true) => gettext(locale, "Incoming video call").into_owned(),
        (true, Some(name), false) => {
            gettext(locale, "Group voice call from {name}").replace("{name}", name)
        }
        (true, Some(name), true) => {
            gettext(locale, "Group video call from {name}").replace("{name}", name)
        }
        (true, None, false) => gettext(locale, "Incoming group voice call").into_owned(),
        (true, None, true) => gettext(locale, "Incoming group video call").into_owned(),
    }
}

/// A call that rings: who it is, and the two answers.
fn ringing(
    ui: &mut egui::Ui,
    app: &mut App,
    call: &CallUpdate,
    who: &Who<'_>,
    palette: &Palette,
    area: Rect,
) {
    let locale = app.locale;
    if let Some(proxy) = app.call_proxy_confirmation() {
        confirm_answer_without_proxy(ui, app, call.generation, proxy, palette, area);
        return;
    }
    let proxy_note = app
        .call_proxy_to_confirm()
        .map(|_| super::dialogs::proxy_skipped_by_calls(locale));
    // Everything above the answers stays above them: in a short window it
    // scrolls rather than running into Accept and Decline.
    let above = Rect::from_min_max(
        area.min,
        egui::pos2(area.right(), area.bottom() - CONTROL - 26.0 - CONTROL_GAP),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(above), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("ringing")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    // In a short window the picture and the space above it
                    // give way first, so the name and the note stay in view.
                    let note = proxy_note.as_ref().map_or(0.0, |note| {
                        let width = ui.available_width();
                        10.0 + ui.fonts_mut(|fonts| {
                            fonts
                                .layout(
                                    note.clone(),
                                    theme::TextStyle::Compact.font(),
                                    palette.secondary,
                                    width,
                                )
                                .size()
                                .y
                        })
                    });
                    let pictures = if who.people.iter().any(|person| person.joined) {
                        16.0 + FACE
                    } else {
                        0.0
                    };
                    // The name, the call line, and the gaps egui keeps between them.
                    let words = 120.0 + note + pictures;
                    let room = (above.height() - words).max(0.0);
                    let size = (area.height() * 0.24).clamp(96.0, 160.0).min(room);
                    ui.add_space((area.height() * 0.18).min(room - size));
                    // Too short even for a small picture: the words matter more.
                    if size >= 40.0 {
                        widgets::avatar(ui, palette, who.peer, &call.chat, size, who.picture);
                        ui.add_space(20.0);
                    }
                    theme::text(
                        ui,
                        who.peer,
                        theme::TextStyle::TitlePage.font(),
                        palette.text,
                    );
                    ui.add_space(8.0);
                    theme::text(
                        ui,
                        incoming_text(locale, call, who.caller),
                        theme::TextStyle::ListTitle.font(),
                        palette.secondary,
                    );
                    // Answering would go around the proxy, so the prompt
                    // says so first.
                    if let Some(note) = proxy_note {
                        ui.add_space(12.0);
                        theme::paragraph(
                            ui,
                            note,
                            theme::TextStyle::Compact.font(),
                            palette.secondary,
                        );
                    }
                    // Who is on the group call already, by their pictures.
                    let joined: Vec<&CallPerson> =
                        who.people.iter().filter(|person| person.joined).collect();
                    if !joined.is_empty() {
                        ui.add_space(16.0);
                        faces(ui, palette, &joined);
                    }
                });
            });
    });
    bottom_row(ui, area, CONTROL + 26.0, |ui| {
        let gap = 72.0;
        ui.spacing_mut().item_spacing.x = gap;
        let width = 2.0 * CONTROL + gap;
        ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
        let decline = gettext(locale, "Decline");
        if answer(
            ui,
            Icon::PhoneOff,
            palette.danger_fill,
            Color32::WHITE,
            &decline,
            palette,
            true,
        )
        .clicked()
        {
            app.actions.push(Action::DeclineCall);
        }
        let accept = gettext(locale, "Accept");
        if answer(
            ui,
            Icon::Phone,
            palette.accent,
            palette.on_accent,
            &accept,
            palette,
            // Keep Accept disabled while the answer is pending.
            !app.call_being_answered(),
        )
        .clicked()
        {
            app.actions.push(Action::AnswerCall);
        }
    });
}

/// The warning comes before the explicit answer in the same scroll area.
fn confirm_answer_without_proxy(
    ui: &mut egui::Ui,
    app: &mut App,
    generation: u64,
    proxy: crate::proxy::CallProxyKey,
    palette: &Palette,
    area: Rect,
) {
    let locale = app.locale;
    let width = area.width().min(380.0);
    let content = Rect::from_center_size(area.center(), vec2(width, area.height()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(("answer-without-proxy", generation))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                theme::paragraph(
                    ui,
                    gettext(locale, "Answer without the proxy?"),
                    theme::TextStyle::TitleCard.font(),
                    palette.text,
                );
                ui.add_space(8.0);
                theme::paragraph(
                    ui,
                    super::dialogs::proxy_skipped_by_calls(locale),
                    theme::TextStyle::Compact.font(),
                    palette.text,
                );
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    let decline = gettext(locale, "Decline");
                    if widgets::text_pill(ui, palette, &decline, false).clicked() {
                        app.actions.push(Action::DeclineCall);
                    }
                    let answer = gettext(locale, "Answer anyway");
                    let enabled = !app.call_being_answered();
                    let response = ui
                        .add_enabled_ui(enabled, |ui| {
                            widgets::text_pill(ui, palette, &answer, true)
                        })
                        .inner;
                    if response.clicked() {
                        app.actions
                            .push(Action::AnswerCallWithoutProxy(generation, proxy));
                    }
                });
            });
    });
}

/// How many faces the ringing prompt shows before it counts the rest.
const FACES: usize = 5;
/// The size of one of them.
const FACE: f32 = 36.0;

/// A row of the pictures of the people on a group call, overlapping as
/// WhatsApp draws them, and "+N" for those past the first few.
fn faces(ui: &mut egui::Ui, palette: &Palette, people: &[&CallPerson]) {
    let shown = people.len().min(FACES);
    let extra = people.len() - shown;
    let step = FACE * 0.72;
    let count = shown + usize::from(extra > 0);
    let width = FACE + step * (count.saturating_sub(1)) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(width, FACE), egui::Sense::hover());
    for (index, person) in people.iter().take(shown).enumerate() {
        let at = Rect::from_min_size(
            egui::pos2(rect.left() + step * index as f32, rect.top()),
            Vec2::splat(FACE),
        );
        // A ring of the window's colour keeps overlapping faces apart.
        ui.painter()
            .circle_filled(at.center(), FACE / 2.0 + 2.0, palette.window);
        widgets::paint_avatar(
            ui,
            palette,
            at,
            &person.name,
            &person.id,
            person.picture.as_deref(),
        );
    }
    if extra > 0 {
        let at = Rect::from_min_size(
            egui::pos2(rect.left() + step * shown as f32, rect.top()),
            Vec2::splat(FACE),
        );
        ui.painter()
            .circle_filled(at.center(), FACE / 2.0 + 2.0, palette.window);
        ui.painter()
            .circle_filled(at.center(), FACE / 2.0, palette.surface_active);
        ui.painter().text(
            at.center(),
            egui::Align2::CENTER_CENTER,
            format!("+{extra}"),
            theme::TextStyle::SecondaryStrong.font(),
            palette.text,
        );
    }
}

/// The most tiles a group call lays out; the rest are counted on the last.
const MAX_TILES: usize = 12;
/// The gap between tiles.
const TILE_GAP: f32 = 12.0;
/// The narrowest and the widest a tile may be. A tile fills its cell between
/// the two, and each picture covers its tile from its middle: a phone's
/// upright picture and a computer's wide one both fit, and the grid no longer
/// leaves most of the room empty around 4:3 tiles, as a three-person call did.
const TILE_ASPECT_MIN: f32 = 3.0 / 4.0;
const TILE_ASPECT_MAX: f32 = 16.0 / 9.0;

/// Lays out `count` tiles in `area`, as large as they fit: each fills its
/// cell within [`TILE_ASPECT_MIN`] and [`TILE_ASPECT_MAX`], the column count
/// that leaves the biggest tile wins, the grid sits in the middle, and a short
/// last row is centred under the others.
pub(crate) fn tile_grid(count: usize, area: Rect, gap: f32) -> Vec<Rect> {
    if count == 0 || area.width() <= 0.0 || area.height() <= 0.0 {
        return Vec::new();
    }
    let mut best: Option<(usize, Vec2)> = None;
    for columns in 1..=count {
        let rows = count.div_ceil(columns);
        let cell = vec2(
            (area.width() - gap * (columns - 1) as f32) / columns as f32,
            (area.height() - gap * (rows - 1) as f32) / rows as f32,
        );
        if cell.x <= 0.0 || cell.y <= 0.0 {
            continue;
        }
        let aspect = cell.x / cell.y;
        let tile = if aspect > TILE_ASPECT_MAX {
            vec2(cell.y * TILE_ASPECT_MAX, cell.y)
        } else if aspect < TILE_ASPECT_MIN {
            vec2(cell.x, cell.x / TILE_ASPECT_MIN)
        } else {
            cell
        };
        if best.is_none_or(|(_, size)| tile.x * tile.y > size.x * size.y) {
            best = Some((columns, tile));
        }
    }
    let Some((columns, tile)) = best else {
        return Vec::new();
    };
    let rows = count.div_ceil(columns);
    let height = rows as f32 * tile.y + gap * (rows - 1) as f32;
    let top = area.center().y - height / 2.0;
    (0..count)
        .map(|index| {
            let (row, column) = (index / columns, index % columns);
            let in_row = if row == rows - 1 {
                count - row * columns
            } else {
                columns
            };
            let width = in_row as f32 * tile.x + gap * (in_row - 1) as f32;
            let left = area.center().x - width / 2.0;
            Rect::from_min_size(
                egui::pos2(
                    left + column as f32 * (tile.x + gap),
                    top + row as f32 * (tile.y + gap),
                ),
                tile,
            )
        })
        .collect()
}

/// A group call that is up, coming up, or just over: the group's name and
/// the call's length on top, a tile for each person on it, and the controls.
fn group_live(
    ui: &mut egui::Ui,
    app: &mut App,
    call: &CallUpdate,
    who: &Who<'_>,
    palette: &Palette,
    area: Rect,
) {
    let locale = app.locale;
    // The group's name and how the call is going, over the tiles.
    // Inset past the corner buttons on either side.
    let header = Rect::from_min_size(area.min, vec2(area.width(), 52.0)).shrink2(vec2(56.0, 0.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
        ui.vertical_centered(|ui| {
            theme::text(
                ui,
                who.peer,
                theme::TextStyle::TitleSection.font(),
                palette.text,
            );
            ui.add_space(2.0);
            theme::text(
                ui,
                status(locale, call),
                theme::TextStyle::CompactMedium.font(),
                status_color(call, palette),
            );
        });
    });
    corner_buttons(ui, app, call, area, false);

    let controls_row = bottom_row(ui, area, CONTROL, |ui| controls(ui, app, call, palette));
    let mut bottom = controls_row.top() - 20.0;
    if app.call_devices_open && call.phase.is_live() {
        let above = area.with_max_y(controls_row.top() - 20.0);
        let pickers = bottom_row(ui, above, PICKER_HEIGHT, |ui| {
            devices(ui, app, call, palette)
        });
        bottom = pickers.top() - 16.0;
    }
    // What moved under the call, between the tiles and the controls.
    let notes_height = notes_height(call);
    if notes_height > 0.0 {
        let room = Rect::from_min_max(
            egui::pos2(area.left(), bottom - notes_height),
            egui::pos2(area.right(), bottom),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
            ui.vertical_centered(|ui| notes(ui, locale, call, palette));
        });
        bottom -= notes_height + 8.0;
    }

    // Those in the call first, then our own camera while it runs, then those
    // only asked to it; past the most a grid holds, the last tile counts the
    // rest.
    let camera = (call.video && call.camera_on)
        .then(|| app.call_local_frame.clone())
        .flatten();
    let mut tiles: Vec<Tile<'_>> = who
        .people
        .iter()
        .filter(|person| person.joined)
        .map(Tile::Person)
        .collect();
    // Our own tile, in a voice call as in a video one: our camera while it
    // runs, else our photo.
    match (camera, who.me) {
        (Some(image), _) => tiles.push(Tile::Me(image)),
        (None, Some(me)) => tiles.push(Tile::MyPhoto(me)),
        (None, None) => {}
    }
    tiles.extend(
        who.people
            .iter()
            .filter(|person| !person.joined)
            .map(Tile::Person),
    );
    if tiles.len() > MAX_TILES {
        let rest = tiles.len() - (MAX_TILES - 1);
        tiles.truncate(MAX_TILES - 1);
        tiles.push(Tile::More(rest));
    }
    let grid = Rect::from_min_max(
        egui::pos2(area.left(), header.bottom() + 12.0),
        egui::pos2(area.right(), bottom.max(header.bottom() + 60.0)),
    );
    let rects = tile_grid(tiles.len(), grid, TILE_GAP);
    let you = gettext(locale, "You").into_owned();
    for (tile, rect) in tiles.into_iter().zip(rects) {
        match tile {
            // A member whose camera is on fills their tile with it; anyone
            // else keeps their photo, so nobody leaves the grid by turning it
            // off.
            Tile::Person(person) => match person
                .video
                .then(|| app.call_member_frames.get(&person.id).cloned())
                .flatten()
            {
                Some(image) => {
                    let mut kept = app.call_member_textures.remove(&person.id);
                    let texture = call_texture(ui, &mut kept, "zapfast-call-member", &image);
                    if let Some(kept) = kept {
                        app.call_member_textures.insert(person.id.clone(), kept);
                    }
                    let uv = cover_uv(image_size(&image), rect.size());
                    video_tile(ui, &person.name, texture, uv, rect);
                }
                None => person_tile(ui, locale, palette, person, rect),
            },
            // Our own camera takes a tile of its own beside the others rather
            // than floating over one of them.
            Tile::Me(image) => {
                let texture = call_texture(
                    ui,
                    &mut app.call_local_texture,
                    "zapfast-call-local",
                    &image,
                );
                let uv = mirrored(cover_uv(image_size(&image), rect.size()));
                video_tile(ui, &you, texture, uv, rect);
                if call.muted {
                    muted_badge(ui, palette, rect);
                }
            }
            Tile::MyPhoto(me) => {
                person_tile(ui, locale, palette, me, rect);
                if call.muted {
                    muted_badge(ui, palette, rect);
                }
            }
            Tile::More(rest) => {
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(14), tile_fill(palette));
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("+{rest}"),
                    theme::TextStyle::TitlePage.font(),
                    palette.secondary,
                );
            }
        }
    }
}

/// One tile of a group call's grid.
enum Tile<'a> {
    Person(&'a CallPerson),
    /// Our own camera's picture.
    Me(std::sync::Arc<egui::ColorImage>),
    /// Ourselves while our camera is off, or on a voice call.
    MyPhoto(&'a CallPerson),
    /// How many more are on the call than the grid holds.
    More(usize),
}

/// The sign a muted microphone wears in the corner of our own tile: only
/// ours, since the library says nothing of anyone else's.
fn muted_badge(ui: &egui::Ui, palette: &Palette, tile: Rect) {
    let size = 30.0;
    let at = Rect::from_min_size(
        egui::pos2(tile.right() - size - 10.0, tile.top() + 10.0),
        Vec2::splat(size),
    );
    ui.painter()
        .circle_filled(at.center(), size / 2.0, palette.danger_fill);
    theme::paint_icon(ui, Icon::MicOff, at, 16.0, Color32::WHITE);
}

/// A call link's picture: a link on a plain disc, where a chat would have
/// its photo.
pub(crate) fn paint_link_avatar(ui: &egui::Ui, palette: &Palette, rect: Rect) {
    ui.painter()
        .circle_filled(rect.center(), rect.width() / 2.0, palette.surface_active);
    theme::paint_icon(ui, Icon::Link, rect, rect.width() * 0.45, palette.text);
}

/// A tile's ground: a shade off the window in either theme, where a light
/// theme's surface is the window's own colour.
fn tile_fill(palette: &Palette) -> Color32 {
    theme::blend(
        palette.window,
        palette.text,
        if palette.dark { 0.08 } else { 0.06 },
    )
}

/// The room the notes under a call take, so a group call's tiles leave it.
fn notes_height(call: &CallUpdate) -> f32 {
    let lines = call.lost_devices.len() + usize::from(call.peer_audio.is_some());
    lines as f32 * 22.0
}

/// A member's tile while their camera is on: the part of the picture `uv`
/// names fills it, cropped to its shape as WhatsApp's grid does, with their
/// name on a plate in the corner.
fn video_tile(ui: &mut egui::Ui, name: &str, texture: egui::TextureId, uv: Rect, rect: Rect) {
    egui::Image::new((texture, rect.size()))
        .uv(uv)
        .corner_radius(CornerRadius::same(14))
        .paint_at(ui, rect);
    let label = ui.painter().layout_no_wrap(
        name.to_owned(),
        theme::TextStyle::SecondaryStrong.font(),
        Color32::WHITE,
    );
    let width = label.size().x.min(rect.width() - 36.0).max(0.0);
    let plate = Rect::from_min_size(
        egui::pos2(
            rect.left() + 10.0,
            rect.bottom() - 10.0 - label.size().y - 8.0,
        ),
        vec2(width + 16.0, label.size().y + 8.0),
    );
    ui.painter()
        .rect_filled(plate, CornerRadius::same(8), VIDEO_SCRIM);
    let clip = ui.painter().with_clip_rect(plate.shrink2(vec2(8.0, 0.0)));
    clip.galley(
        egui::pos2(plate.left() + 8.0, plate.top() + 4.0),
        label,
        Color32::WHITE,
    );
}

/// The texture coordinates of a picture shown whole.
pub(super) const WHOLE_PICTURE: Rect =
    Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

/// `uv` with its left and right swapped: our own camera shows us as a mirror
/// does, so moving to one side moves the picture to that side. Only what we
/// see turns; the video sent to the others is never mirrored.
pub(super) fn mirrored(uv: Rect) -> Rect {
    Rect::from_min_max(
        egui::pos2(uv.right(), uv.top()),
        egui::pos2(uv.left(), uv.bottom()),
    )
}

/// The part of a picture of `image` size that covers a tile of `tile` size:
/// the middle of it, cut down on whichever side is too long.
pub(super) fn cover_uv(image: Vec2, tile: Vec2) -> Rect {
    if image.x <= 0.0 || image.y <= 0.0 || tile.x <= 0.0 || tile.y <= 0.0 {
        return WHOLE_PICTURE;
    }
    let (picture, frame) = (image.x / image.y, tile.x / tile.y);
    if picture > frame {
        let keep = frame / picture;
        Rect::from_min_max(
            egui::pos2((1.0 - keep) / 2.0, 0.0),
            egui::pos2((1.0 + keep) / 2.0, 1.0),
        )
    } else {
        let keep = picture / frame;
        Rect::from_min_max(
            egui::pos2(0.0, (1.0 - keep) / 2.0),
            egui::pos2(1.0, (1.0 + keep) / 2.0),
        )
    }
}

/// One person's tile on a group call: their picture and name, dimmed while
/// they are only asked to the call rather than in it.
fn person_tile(
    ui: &mut egui::Ui,
    locale: Locale,
    palette: &Palette,
    person: &CallPerson,
    rect: Rect,
) {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(14), tile_fill(palette));
    let label_height = if person.joined { 22.0 } else { 40.0 };
    let size = (rect.height() - label_height - 24.0)
        .min(rect.width() * 0.5)
        .clamp(28.0, 120.0);
    let block = size + 8.0 + label_height;
    let top = rect.center().y - block / 2.0;
    let face = Rect::from_center_size(
        egui::pos2(rect.center().x, top + size / 2.0),
        Vec2::splat(size),
    );
    widgets::paint_avatar(
        ui,
        palette,
        face,
        &person.name,
        &person.id,
        person.picture.as_deref(),
    );
    if !person.joined {
        // Asked, not in yet: the face waits behind a veil.
        ui.painter().circle_filled(
            face.center(),
            size / 2.0,
            tile_fill(palette).gamma_multiply(0.55),
        );
    }
    let label = Rect::from_min_size(
        egui::pos2(rect.left() + 10.0, face.bottom() + 8.0),
        vec2(rect.width() - 20.0, label_height),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(label), |ui| {
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let color = if person.joined {
                palette.text
            } else {
                palette.secondary
            };
            theme::text(ui, &person.name, theme::TextStyle::BodyStrong.font(), color);
            if !person.joined {
                theme::text(
                    ui,
                    gettext(locale, "Invited"),
                    theme::TextStyle::MetaMedium.font(),
                    palette.dim,
                );
            }
        });
    });
}

/// One of a ringing call's two answers, its word under it.
fn answer(
    ui: &mut egui::Ui,
    icon: Icon,
    fill: Color32,
    tint: Color32,
    label: &str,
    palette: &Palette,
    enabled: bool,
) -> egui::Response {
    ui.allocate_ui_with_layout(
        vec2(CONTROL, CONTROL + 26.0),
        Layout::top_down(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let response = control(ui, icon, fill, tint, label, enabled);
            theme::text(
                ui,
                label,
                theme::TextStyle::SecondaryMedium.font(),
                palette.secondary,
            );
            response
        },
    )
    .inner
}

/// A picture's size as a vector.
pub(super) fn image_size(image: &egui::ColorImage) -> Vec2 {
    vec2(image.width() as f32, image.height() as f32)
}

/// The largest rect with `size`'s shape that fits inside `area`, centred.
pub(crate) fn fit_inside(area: Rect, size: Vec2) -> Rect {
    if size.x <= 0.0 || size.y <= 0.0 {
        return area;
    }
    let scale = (area.width() / size.x).min(area.height() / size.y);
    Rect::from_center_size(area.center(), size * scale)
}

/// Draws `image` through the kept texture, uploaded only when a new frame
/// arrived and then in place: the surface also repaints for its timer, and a
/// texture per repaint would churn GPU memory.
pub(crate) fn call_texture(
    ui: &egui::Ui,
    kept: &mut Option<crate::app::CallTexture>,
    name: &str,
    image: &std::sync::Arc<egui::ColorImage>,
) -> egui::TextureId {
    match kept {
        Some(kept) if std::sync::Arc::ptr_eq(&kept.frame, image) => kept.texture.id(),
        Some(kept) => {
            kept.texture
                .set(std::sync::Arc::clone(image), TextureOptions::LINEAR);
            kept.frame = std::sync::Arc::clone(image);
            kept.texture.id()
        }
        None => {
            let texture =
                ui.ctx()
                    .load_texture(name, std::sync::Arc::clone(image), TextureOptions::LINEAR);
            let id = texture.id();
            *kept = Some(crate::app::CallTexture {
                texture,
                frame: std::sync::Arc::clone(image),
            });
            id
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mini_call_card_keeps_its_contrast_in_both_themes() {
        use crate::theme::contrast;
        for (name, palette) in [("dark", Palette::dark()), ("light", Palette::light())] {
            let mini = mini_colors(&palette);
            for (what, ink, ground, floor) in [
                ("text on card", mini.text, mini.fill, 4.5),
                ("text on button", mini.text, mini.pill, 4.5),
                ("secondary on card", mini.muted, mini.fill, 4.5),
                ("icon on button", mini.text, mini.pill, 3.0),
                ("hang up icon", Color32::WHITE, palette.danger_fill, 4.5),
                ("icon on hover", mini.text, palette.surface_hover, 3.0),
                ("icon pressed", mini.text, palette.surface_active, 3.0),
                ("hover ring on card", mini.ring, mini.fill, 3.0),
                ("hover ring on button", mini.ring, mini.pill, 3.0),
                (
                    "hover ring on hover fill",
                    mini.ring,
                    palette.surface_hover,
                    3.0,
                ),
            ] {
                let ratio = contrast(ink, ground);
                assert!(ratio >= floor, "{name} {what}: {ratio:.2} < {floor}");
            }
            // The red button darkens under the mouse and keeps its white icon.
            let red = palette.danger_fill;
            let hovered = theme::blend(red, Color32::BLACK, 0.12);
            let pressed = theme::blend(red, Color32::BLACK, 0.24);
            assert!(contrast(Color32::WHITE, hovered) >= contrast(Color32::WHITE, red));
            assert!(contrast(Color32::WHITE, pressed) >= contrast(Color32::WHITE, hovered));
            assert!(
                contrast(Color32::WHITE, pressed) >= 4.5,
                "{name} hang up pressed"
            );
        }
    }

    #[test]
    fn tiles_fill_the_room_without_overlapping() {
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(1200.0, 600.0));
        for count in 1..=MAX_TILES {
            let tiles = tile_grid(count, area, TILE_GAP);
            assert_eq!(tiles.len(), count);
            for (index, tile) in tiles.iter().enumerate() {
                assert!(
                    area.expand(0.5).contains_rect(*tile),
                    "{count} tiles: {tile:?} leaves the room"
                );
                let aspect = tile.width() / tile.height();
                assert!((TILE_ASPECT_MIN - 0.01..=TILE_ASPECT_MAX + 0.01).contains(&aspect));
                for other in &tiles[index + 1..] {
                    assert!(
                        !tile.shrink(0.5).intersects(other.shrink(0.5)),
                        "{count} tiles overlap"
                    );
                }
            }
        }
        // Two people on a wide window sit side by side, as large as fits.
        let two = tile_grid(2, area, TILE_GAP);
        assert!((two[0].center().y - two[1].center().y).abs() < 0.5);
        // Five are three over two, the short row centred.
        let five = tile_grid(5, area, TILE_GAP);
        let middle = (five[3].left() + five[4].right()) / 2.0;
        assert!((middle - area.center().x).abs() < 0.5);
        assert!(tile_grid(0, area, TILE_GAP).is_empty());
    }

    /// Three people in a call screen beside the chat list: the tiles take the
    /// room's height instead of shrinking to 4:3 strips across its middle.
    #[test]
    fn three_tiles_use_most_of_the_room() {
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(800.0, 700.0));
        let tiles = tile_grid(3, area, TILE_GAP);
        let used: f32 = tiles.iter().map(|tile| tile.area()).sum();
        assert!(used > area.area() * 0.7, "{used} of {}", area.area());
    }

    #[test]
    fn a_members_picture_covers_their_tile_from_its_middle() {
        // A wide picture in a 4:3 tile loses its sides.
        let wide = cover_uv(vec2(1600.0, 900.0), vec2(400.0, 300.0));
        assert!((wide.top() - 0.0).abs() < 1e-6 && (wide.bottom() - 1.0).abs() < 1e-6);
        assert!((wide.center().x - 0.5).abs() < 1e-6);
        assert!((wide.width() - (4.0 / 3.0) / (16.0 / 9.0)).abs() < 1e-4);
        // A portrait one loses its top and bottom.
        let tall = cover_uv(vec2(720.0, 1280.0), vec2(400.0, 300.0));
        assert!((tall.width() - 1.0).abs() < 1e-6);
        assert!((tall.center().y - 0.5).abs() < 1e-6);
        assert!(tall.height() < 1.0);
    }

    #[test]
    fn a_call_note_reads_at_four_and_a_half_to_one_on_the_stage() {
        for palette in [Palette::dark(), Palette::light()] {
            let ratio = theme::contrast(note_color(&palette), palette.panel);
            eprintln!(
                "note vs stage: {ratio:.2}, raw warning {:.2} (dark: {})",
                theme::contrast(palette.warning, palette.panel),
                palette.dark
            );
            assert!(ratio >= 4.5, "{ratio}");
        }
    }

    #[test]
    fn a_picker_box_stands_three_to_one_off_the_stage() {
        for palette in [Palette::dark(), Palette::light()] {
            let ratio = theme::contrast(picker_border(&palette), palette.panel);
            eprintln!(
                "picker border vs stage: {ratio:.2} (dark: {})",
                palette.dark
            );
            assert!(ratio >= 3.0, "{ratio}");
        }
    }
}
