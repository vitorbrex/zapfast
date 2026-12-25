//! Shortcuts, account, linking, contact, and chat dialogs.

use egui::{Align, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, pos2, vec2};

use crate::app::App;
use crate::model::{Action, Dialog};
use crate::theme::{self, Icon};

use super::widgets;

/// Where the central column was last drawn, for dialogs that open in the
/// conversation's place.
pub(super) fn conversation_rect_id() -> egui::Id {
    egui::Id::unique("conversation-rect")
}

/// The dialogs' `Modal`, the layer they are drawn on.
pub(crate) fn modal_id() -> egui::Id {
    egui::Id::unique("dialog")
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(dialog) = app.dialog.clone() else {
        super::media_gallery::release(app, ctx);
        return;
    };
    if dialog == Dialog::MediaGallery {
        super::media_gallery::show(app, ctx);
        return;
    }
    let palette = app.palette;
    // The new-chat flow draws in the list pane instead of a modal.
    if super::new_chat_panel::active(app) && super::new_chat_panel::drawn(ctx) {
        return;
    }
    // WDS: a poll's votes go to the side panel instead (`enquete-wds.md` §3).
    if matches!(
        dialog,
        Dialog::PollResults { .. } | Dialog::MessageInfo { .. }
    ) {
        app.dialog = None;
        app.actions.push(Action::ShowDialog(dialog));
        return;
    }
    // WDS poll composer: the panel colour, 20 px sides and a footer band
    // that runs to the bottom edge (`enquete-wds.md` §2).
    let showcase_poll = matches!(dialog, Dialog::CreatePoll(_));
    // WDS poll details: the panel colour, its rows run edge to edge
    // (`enquete-wds.md` §3).
    let showcase_results = matches!(dialog, Dialog::PollResults { .. });
    // The showcase's shortcuts and destructive confirmations: a plain card,
    // no outline and no shadow, 24 px inside, as WhatsApp Web draws them.
    let showcase_plain = plain_in_showcase(&dialog);
    // Every other dialog of the design system wears the same card: no
    // outline, no shadow, 24 px inside, the 16 px corner.
    let showcase_card = !showcase_poll && !showcase_results;
    let frame = Frame::new()
        .fill(if showcase_poll || showcase_results {
            palette.panel
        } else {
            palette.overlay
        })
        .stroke(if showcase_poll || showcase_results || showcase_card {
            Stroke::NONE
        } else {
            Stroke::new(1.0, palette.outline)
        })
        .corner_radius(CornerRadius::same(if showcase_card {
            SHOWCASE_DIALOG_RADIUS
        } else {
            theme::RADIUS + 4
        }))
        .inner_margin(if showcase_card {
            Margin::same(SHOWCASE_DIALOG_MARGIN as i8)
        } else if showcase_poll {
            let side = super::polls::SHOWCASE_CREATE_MARGIN as i8;
            Margin {
                left: side,
                right: side,
                top: 16,
                bottom: 0,
            }
        } else if showcase_results {
            Margin {
                left: 1,
                right: 1,
                top: 16,
                bottom: 12,
            }
        } else {
            Margin::same(if matches!(dialog, Dialog::Forward { .. }) {
                12
            } else {
                24
            })
        })
        .shadow(if showcase_poll || showcase_results || showcase_card {
            egui::epaint::Shadow::NONE
        } else {
            palette.modal_shadow()
        });
    let mut modal = egui::Modal::new(modal_id());
    if showcase_poll {
        let screen = ctx.content_rect();
        if let Some(column) = ctx.data(|data| data.get_temp::<Rect>(conversation_rect_id())) {
            modal = modal.area(egui::Modal::default_area(modal_id()).anchor(
                egui::Align2::CENTER_CENTER,
                column.center() - screen.center(),
            ));
        }
    }
    // What the frame adds beside the contents, so the card keeps its gap
    // to the window edge in a narrow window.
    let frame_sides = frame.inner_margin.sum().x;
    let response = modal
        .frame(frame)
        .backdrop_color(palette.shadow)
        .show(ctx, |ui| {
            let room =
                (ui.ctx().content_rect().width() - 2.0 * WINDOW_GAP - frame_sides).max(160.0);
            let width = match dialog {
                Dialog::MediaGallery => 0.0,
                Dialog::Shortcuts => shortcuts_width(ui.ctx().content_rect().width()),
                _ if showcase_plain => SHOWCASE_CLEAR_WIDTH.min(
                    (ui.ctx().content_rect().width() - 48.0 - 2.0 * SHOWCASE_DIALOG_MARGIN)
                        .max(180.0),
                ),
                Dialog::About => 380.0,
                Dialog::ConfirmUnlink => 380.0,
                Dialog::ConfirmRemoveAccount(_) => 380.0,
                Dialog::ConfirmClearMediaCache(_) => 380.0,
                Dialog::ConfirmLeaveGroup(_) => 380.0,
                Dialog::PairWithPhone => 380.0,
                Dialog::NewContact => 380.0,
                Dialog::NewChat | Dialog::AddGroupMembers(_) if app.new_group.is_some() => {
                    420.0_f32.min((ui.ctx().content_rect().width() - 48.0).max(1.0))
                }
                Dialog::NewChat => 420.0,
                Dialog::UnlockLockedChats | Dialog::ConfirmLockChat(_) => 380.0,
                Dialog::ConfirmDeleteChat(_) | Dialog::JoinGroup | Dialog::ConfirmStartOver => {
                    380.0
                }
                Dialog::ConfirmClearChat(_) => 380.0,
                Dialog::ExportChat { .. } => {
                    380.0_f32.min((ui.ctx().content_rect().width() - 48.0).max(180.0))
                }
                Dialog::ConfirmBlock { .. } => 380.0,
                Dialog::BlockedContacts => {
                    420.0_f32.min((ui.ctx().content_rect().width() - 48.0).max(180.0))
                }
                Dialog::ConfirmDeleteMessage { .. } | Dialog::ConfirmDeleteSelection { .. } => {
                    380.0
                }
                Dialog::ConfirmRemoveStickerPack { .. } => 380.0,
                Dialog::ConfirmRemoveWallpaperImage(_) => 380.0,
                Dialog::StickerPack => 420.0,
                Dialog::StickerMaker => 400.0,
                Dialog::Forward { .. } => {
                    let width = ui.ctx().content_rect().width();
                    // The design system's card stops at 560 outside, so 512
                    // inside its 24 padding: a wider one leaves the count
                    // and the button far apart.
                    let widest = if showcase_card { 512.0 } else { 760.0 };
                    (width * 0.6)
                        .clamp(420.0_f32.min(widest), widest)
                        .min((width - 48.0).max(1.0))
                }
                Dialog::CreatePoll(_) if showcase_poll => {
                    super::polls::SHOWCASE_CREATE_WIDTH - 2.0 * super::polls::SHOWCASE_CREATE_MARGIN
                }
                Dialog::CreatePoll(_) => 420.0,
                Dialog::PollResults { .. } if showcase_results => {
                    super::polls::SHOWCASE_RESULTS_WIDTH
                        .min((ui.ctx().content_rect().width() - 64.0).max(180.0))
                }
                Dialog::SendLocation(_) => 420.0,
                Dialog::PollResults { .. }
                | Dialog::InteractiveList { .. }
                | Dialog::MessageInfo { .. } => {
                    420.0_f32.min((ui.ctx().content_rect().width() - 64.0).max(180.0))
                }
                Dialog::AddGroupMembers(_) => 420.0,
                Dialog::ConfirmDeleteList(_)
                | Dialog::ConfirmUnpinMessage { .. }
                | Dialog::ConfirmResetInviteLink(_)
                | Dialog::ConfirmRemoveMember { .. }
                | Dialog::ConfirmCallWithoutProxy { .. }
                | Dialog::ConfirmJoinCallLink { .. } => 380.0,
                Dialog::InviteByEmail(_) => 420.0,
            };
            ui.set_width(width.min(room));
            ui.spacing_mut().item_spacing.y = 8.0;
            match dialog {
                Dialog::CreatePoll(chat) => super::polls::create(app, ui, &chat),
                Dialog::SendLocation(chat) => super::locations::send(app, ui, &chat),
                Dialog::PollResults { chat, message } => {
                    super::polls::results(app, ui, &chat, &message)
                }
                Dialog::InteractiveList {
                    chat,
                    message,
                    button,
                } => interactive_list(app, ui, &chat, &message, button),
                Dialog::ConfirmDeleteList(id) => confirm_delete_list(app, ui, &id),
                Dialog::ConfirmUnpinMessage { chat, message } => {
                    confirm_unpin_message(app, ui, &chat, &message);
                }
                Dialog::Shortcuts if showcase_plain => shortcuts_showcase(app, ui),
                Dialog::MediaGallery => {}
                Dialog::Shortcuts => shortcuts(app, ui),
                Dialog::About => about(app, ui),
                Dialog::ConfirmUnlink => confirm_unlink(app, ui),
                Dialog::ConfirmRemoveAccount(id) => confirm_remove(app, ui, id),
                Dialog::ConfirmClearMediaCache(id) => confirm_clear_media(app, ui, id),
                Dialog::ConfirmLeaveGroup(id) => confirm_leave_group(app, ui, &id),
                Dialog::PairWithPhone => pair_with_phone(app, ui),
                Dialog::NewContact => new_contact(app, ui),
                Dialog::NewChat => new_chat(app, ui),
                Dialog::UnlockLockedChats => unlock_locked_chats(app, ui),
                Dialog::ConfirmLockChat(id) => confirm_lock_chat(app, ui, &id),
                Dialog::ConfirmDeleteChat(id) => confirm_delete_chat(app, ui, &id),
                Dialog::ConfirmClearChat(id) if showcase_plain => {
                    confirm_clear_chat_showcase(app, ui, &id)
                }
                Dialog::ConfirmClearChat(id) => confirm_clear_chat(app, ui, &id),
                Dialog::ExportChat {
                    chat,
                    include_media,
                } => super::chat_export::show(app, ui, &chat, include_media),
                Dialog::BlockedContacts => super::blocking::list(app, ui),
                Dialog::ConfirmBlock { chat, blocked, .. } => {
                    super::blocking::confirmation(app, ui, &chat, blocked)
                }
                Dialog::ConfirmDeleteMessage {
                    chat,
                    message,
                    for_everyone,
                } => confirm_delete_message(app, ui, &chat, &message, for_everyone),
                Dialog::ConfirmRemoveStickerPack { name, dir } => {
                    confirm_remove_sticker_pack(app, ui, &name, dir)
                }
                Dialog::ConfirmRemoveWallpaperImage(path) => {
                    confirm_remove_wallpaper_image(app, ui, path)
                }
                Dialog::ConfirmDeleteSelection {
                    chat,
                    messages,
                    for_everyone,
                } => {
                    confirm_delete_messages(app, ui, &chat, &messages, for_everyone, true);
                }
                Dialog::Forward { messages, .. } => forward(app, ui, &messages),
                Dialog::JoinGroup => join_group(app, ui),
                Dialog::ConfirmStartOver => confirm_start_over(app, ui),
                Dialog::StickerPack => sticker_pack(app, ui),
                Dialog::StickerMaker => sticker_maker(app, ui),
                Dialog::MessageInfo { chat, message } => {
                    super::message_info::show(app, ui, &chat, &message)
                }
                Dialog::AddGroupMembers(_) => {
                    if app.new_group.is_some() {
                        super::new_group::show(app, ui);
                    } else {
                        app.actions.push(Action::CloseDialog);
                    }
                }
                Dialog::ConfirmResetInviteLink(chat) => confirm_reset_invite_link(app, ui, &chat),
                Dialog::InviteByEmail(chat) => invite_by_email(app, ui, &chat),
                Dialog::ConfirmRemoveMember { chat, member } => {
                    confirm_remove_member(app, ui, &chat, &member)
                }
                Dialog::ConfirmCallWithoutProxy { chat, video, proxy } => {
                    confirm_call_without_proxy(app, ui, chat, video, proxy)
                }
                Dialog::ConfirmJoinCallLink {
                    token,
                    video,
                    proxy,
                } => confirm_join_call_link(app, ui, token, video, proxy),
            }
        });
    #[cfg(any(test, feature = "demo"))]
    if matches!(app.dialog, Some(Dialog::Forward { .. })) {
        ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::unique(("forward-layout", "modal")),
                response.response.rect,
            )
        });
    }
    if response.should_close() {
        app.actions.push(Action::CloseDialog);
    }
}

fn interactive_list(app: &mut App, ui: &mut egui::Ui, chat: &str, message: &str, button: usize) {
    use super::widgets;
    use crate::model::{Content, InteractiveAction};

    let palette = app.palette;
    let row = app
        .conversations
        .get(chat)
        .and_then(|c| c.message(message))
        .cloned();
    let selected = row.as_ref().and_then(|row| match &row.content {
        Content::Interactive {
            card: Some(card), ..
        } => card.buttons.get(button),
        _ => None,
    });
    ui.horizontal(|ui| {
        let default_label = crate::i18n::gettext(app.locale, "Choose an option");
        let label = selected.map_or(default_label.as_ref(), |button| button.label.as_str());
        let heading = widgets::line(
            ui,
            label,
            theme::TextStyle::TitleHeader.font(),
            palette.text,
            (ui.available_width() - 36.0).max(1.0),
            2,
        );
        let (rect, _) = ui.allocate_exact_size(heading.size(), Sense::hover());
        heading.paint(ui, rect.min, palette.text);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(app.locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    let Some(InteractiveAction::Select(options)) = selected.map(|button| &button.action) else {
        widgets::rich_text(
            ui,
            &crate::i18n::gettext(app.locale, "This list is no longer available."),
            theme::TextStyle::Body.font(),
            palette.secondary,
        );
        return;
    };
    let available = row.as_ref().is_some_and(|row| !row.from_me && !row.edited)
        && app.chat(chat).is_some_and(|chat| chat.can_send());
    let pending = app
        .interactive_sending
        .contains(&(chat.to_owned(), message.to_owned()));
    let enabled = available && app.link.is_connected() && !pending;
    if !enabled {
        let reason = if !available {
            crate::i18n::gettext(app.locale, "This list can no longer receive replies.")
        } else if pending {
            crate::i18n::gettext(app.locale, "Sending reply…")
        } else {
            crate::i18n::gettext(app.locale, "Connect to WhatsApp to reply")
        };
        widgets::rich_text(
            ui,
            &reason,
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
    }
    ui.add_space(8.0);
    let height = (ui.ctx().content_rect().height() - 200.0).clamp(100.0, 420.0);
    egui::ScrollArea::vertical()
        .id_salt(("interactive-list", chat, message, button))
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let mut section = "";
                for (choice, option) in options.iter().enumerate() {
                    if section != option.section {
                        section = &option.section;
                        if !section.is_empty() {
                            ui.add_space(8.0);
                            widgets::rich_text(
                                ui,
                                section,
                                theme::TextStyle::CaptionStrong.font(),
                                palette.secondary,
                            );
                            ui.add_space(4.0);
                        }
                    }
                    let id = super::conversation::bubble_id(chat, message).with((
                        "interactive-option",
                        button,
                        choice,
                    ));
                    if interactive_option(ui, &palette, option, id).clicked() {
                        app.actions.push(Action::ReplyInteractive {
                            chat: chat.to_owned(),
                            message: message.to_owned(),
                            button,
                            choice: Some(choice),
                        });
                        app.actions.push(Action::CloseDialog);
                    }
                }
            });
        });
}

/// List choices preserve emoji and wrap their descriptions without clipping.
fn interactive_option(
    ui: &mut egui::Ui,
    palette: &crate::theme::Palette,
    option: &crate::model::InteractiveOption,
    id: egui::Id,
) -> egui::Response {
    let width = ui.available_width().max(1.0);
    let title = super::widgets::line(
        ui,
        &option.title,
        theme::TextStyle::LabelButton.font(),
        palette.text,
        (width - 52.0).max(1.0),
        2,
    );
    let description = (!option.description.is_empty()).then(|| {
        super::widgets::line(
            ui,
            &option.description,
            theme::TextStyle::Caption.font(),
            palette.secondary,
            (width - 52.0).max(1.0),
            3,
        )
    });
    let height =
        (title.size().y + description.as_ref().map_or(0.0, |line| line.size().y + 4.0) + 20.0)
            .max(60.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let sense = if ui.is_enabled() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &option.title)
    });
    ui.ctx().data_mut(|data| data.insert_temp(id, rect));
    if ui.is_enabled() && (response.hovered() || response.has_focus()) {
        ui.painter().rect_filled(
            rect,
            8.0,
            palette
                .text
                .gamma_multiply(if response.is_pointer_button_down_on() {
                    0.10
                } else {
                    0.06
                }),
        );
    }
    ui.painter().circle_stroke(
        egui::pos2(rect.right() - 18.0, rect.center().y),
        7.0,
        Stroke::new(1.5, palette.secondary),
    );
    theme::reveal_focus(&response);
    let pos = rect.min + vec2(10.0, 10.0);
    title.paint(ui, pos, palette.text);
    if let Some(description) = description {
        description.paint(ui, pos + vec2(0.0, title.size().y + 4.0), palette.secondary);
    }
    if ui.is_enabled() {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

fn unlock_locked_chats(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let setup = app.settings.chat_lock_code_hash.is_none();
    let title_text = if setup {
        crate::i18n::gettext(app.locale, "Set up locked chats")
    } else {
        crate::i18n::gettext(app.locale, "Locked chats")
    };
    title(ui, app, &title_text);
    let desc_text = if setup {
        crate::i18n::gettext(
            app.locale,
            "Choose a local code to open the Locked tab. It is separate from your phone's code. This hides chats in ZapFast, it does not add another encryption layer.",
        )
    } else {
        crate::i18n::gettext(
            app.locale,
            "Enter your local ZapFast code. Leaving the Locked tab or closing the window locks it again.",
        )
    };
    theme::paragraph(
        ui,
        desc_text,
        theme::TextStyle::Secondary.font(),
        palette.secondary,
    );
    let entry_id = ui.make_persistent_id("locked-code");
    let confirm_id = ui.make_persistent_id("locked-code-confirm");
    // TextEdit consumes Enter while surrendering focus. Capture and consume
    // it before drawing either editor instead of looking for it afterwards.
    let mut submit = ui
        .memory(|memory| memory.has_focus(entry_id) || (setup && memory.has_focus(confirm_id)))
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
    let local_code_hint = crate::i18n::gettext(app.locale, "Local code");
    let mismatch = crate::i18n::gettext(app.locale, "That code did not match. Try again.");
    ui.add_space(8.0);
    let entry_empty = app.chat_lock_entry.is_empty();
    let entry = widgets::form_field(
        ui,
        &palette,
        widgets::Field {
            label: &local_code_hint,
            error: (app.chat_lock_error && !setup).then_some(mismatch.as_ref()),
            ..widgets::Field::default()
        },
        egui::TextEdit::singleline(&mut app.chat_lock_entry)
            .id(entry_id)
            .password(true),
        None,
    );
    widgets::form_field_empty(ui, &entry, entry_empty);
    if ui.memory(|memory| memory.focused().is_none()) {
        entry.request_focus();
    }
    if setup {
        let confirm_code_hint = crate::i18n::gettext(app.locale, "Confirm code");
        ui.add_space(widgets::FIELD_GAP);
        let confirm_empty = app.chat_lock_confirm.is_empty();
        let confirm = widgets::form_field(
            ui,
            &palette,
            widgets::Field {
                label: &confirm_code_hint,
                error: app.chat_lock_error.then_some(mismatch.as_ref()),
                ..widgets::Field::default()
            },
            egui::TextEdit::singleline(&mut app.chat_lock_confirm)
                .id(confirm_id)
                .password(true),
            None,
        );
        widgets::form_field_empty(ui, &confirm, confirm_empty);
    }
    let ready = !app.chat_lock_entry.trim().is_empty()
        && (!setup || app.chat_lock_entry.trim() == app.chat_lock_confirm.trim());
    ui.add_space(widgets::FIELD_GAP);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let button_label = if setup {
                crate::i18n::gettext(app.locale, "Set code and open")
            } else {
                crate::i18n::gettext(app.locale, "Open locked chats")
            };
            submit |= ui
                .add_enabled_ui(ready, |ui| {
                    widgets::text_pill(ui, &palette, &button_label, true)
                })
                .inner
                .clicked();
            if widgets::text_pill(
                ui,
                &palette,
                &crate::i18n::gettext(app.locale, "Cancel"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    if submit && ready {
        let code = std::mem::take(&mut app.chat_lock_entry);
        app.actions.push(if setup {
            Action::CreateChatLockCode(code)
        } else {
            Action::UnlockLockedFolder(code)
        });
    }
}

fn confirm_lock_chat(app: &mut App, ui: &mut egui::Ui, id: &str) {
    let palette = app.palette;
    title(
        ui,
        app,
        &crate::i18n::gettext(app.locale, "Lock this chat?"),
    );
    theme::paragraph(
        ui,
        crate::i18n::gettext(
            app.locale,
            "This moves the chat to the Locked tab, hiding it from the normal chat list, search, unread badges, and notifications. The lock status also syncs to your phone. Open Locked with a separate local ZapFast code to read it.",
        ),
        theme::TextStyle::Secondary.font(),
        palette.secondary,
    );
    ui.add_space(12.0);
    // The design system's footer: Cancel, then Lock chat at the right edge.
    let cancel = crate::i18n::gettext(app.locale, "Cancel");
    let lock = crate::i18n::gettext(app.locale, "Lock chat");
    let press = widgets::dialog_footer(
        ui,
        &palette,
        Some(&cancel),
        Some((&lock, widgets::FooterAction::Primary)),
        true,
    );
    if press.confirm {
        app.actions.push(Action::SetLocked(id.to_owned(), true));
        app.actions.push(Action::CloseDialog);
        if app.settings.chat_lock_code_hash.is_none() {
            app.actions.push(Action::OpenLockedFolder);
        }
    }
    if press.cancel {
        app.actions.push(Action::CloseDialog);
    }
}

fn new_chat(app: &mut App, ui: &mut egui::Ui) {
    // Making a group turns the same dialog into its steps.
    if app.new_group.is_some() {
        super::new_group::show(app, ui);
        return;
    }
    if app.new_chat_dial.is_some() {
        super::dial::window(app, ui);
        return;
    }
    let palette = app.palette;
    title(ui, app, &crate::i18n::gettext(app.locale, "New chat"));
    let width = ui.available_width();
    let search_hint = crate::i18n::gettext(app.locale, "Search contacts");
    let field = egui::Id::unique("new-chat-search");
    // Enter opens the first match the list highlights. It is taken before
    // the field reads the key, so the field does not lose focus first. The
    // matches are worked out after the field, so they include this frame's
    // typing.
    let open_first = !app.new_chat_search.trim().is_empty()
        && ui.memory(|memory| memory.has_focus(field))
        && ui.input_mut(|input| super::keys::take_plain(input, egui::Key::Enter));
    let search = super::widgets::search_field(
        ui,
        app.locale,
        &palette,
        field,
        &mut app.new_chat_search,
        &search_hint,
        width,
    );
    if ui.memory(|memory| memory.focused().is_none()) {
        search.request_focus();
    }
    ui.add_space(4.0);
    super::new_group::saved_chips(app, ui);
    ui.add_space(4.0);
    let needle = crate::util::search_key(app.new_chat_search.trim());
    let mut contacts = contact_choices(app, &needle);
    // Asked of everyone: a chip never offers a known number as a new one.
    let typed = super::new_chat_panel::typed_number(app, &contacts);
    super::new_group::keep_saved(app, &mut contacts);
    let offer_self = app.offers_self(&needle);
    if open_first
        && contacts.is_empty()
        && let Some(phone) = &typed
    {
        super::dial::start(app, phone);
    }
    if let Some(id) = contacts
        .first()
        .filter(|_| open_first && !needle.is_empty())
    {
        let name = app.display_name(id);
        app.actions.push(Action::StartChat {
            id: id.clone(),
            name,
            dismiss_dialog: true,
        });
    }
    // The list is as tall as its rows, up to the space the dialog has, so a
    // search with few matches gives a short list and many give a full one.
    // Its height comes from this frame's rows, not last frame's size.
    let none = contacts.is_empty() && !offer_self && typed.is_none();
    let listed = if none {
        1
    } else {
        contacts.len() + usize::from(offer_self)
    };
    let rows = 3 + listed;
    let spacing = ui.spacing().item_spacing.y;
    let content_height = rows as f32 * theme::ROW_HEIGHT
        + (rows - 1) as f32 * spacing
        + typed
            .as_ref()
            .map_or(0.0, |phone| super::dial::height(app, phone) + spacing);
    let room = (ui.ctx().content_rect().height() - 328.0).clamp(100.0, 420.0);
    let list_height = content_height.min(room);
    egui::ScrollArea::vertical()
        .id_salt("new-chat-contacts")
        .max_height(list_height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            // New group and Add contact head the list, then "Message
            // yourself", as on the phone.
            let new_group = crate::i18n::gettext(app.locale, "New group");
            if super::chats::action_row(app, ui, Icon::Users, &new_group).clicked() {
                app.actions.push(Action::StartNewGroup);
            }
            let add_contact = crate::i18n::gettext(app.locale, "Add contact");
            if super::chats::action_row(app, ui, Icon::Plus, &add_contact).clicked() {
                app.new_contact_from_list = true;
                app.actions.push(Action::ShowDialog(Dialog::NewContact));
            }
            let dial = crate::i18n::gettext(app.locale, "Phone number");
            if super::chats::action_row(app, ui, Icon::Dialpad, &dial).clicked() {
                app.actions.push(Action::DialNumber);
            }
            if offer_self {
                super::chats::self_row(app, ui);
            }
            if let Some(phone) = &typed {
                let pointer = super::new_chat_panel::pointer_inside(ui);
                super::dial::bleed(ui, |ui| {
                    super::dial::number_row(app, ui, phone, pointer);
                });
            }
            if none {
                // No row is drawn to forget the one scrolled into view last.
                ui.ctx()
                    .data_mut(|data| data.remove::<String>(super::chats::revealed_row_id()));
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "No matching contacts"),
                    theme::TextStyle::Secondary.font(),
                    palette.secondary,
                );
            }
            // Rows a list's height or more away from view only take their
            // room: drawing hundreds of unseen contacts each frame stalled
            // the dialog. Those near it stay, for Tab to reach the next.
            let near = ui.clip_rect().expand2(vec2(0.0, list_height));
            for (index, id) in contacts.into_iter().enumerate() {
                let selected = index == 0 && !needle.is_empty();
                let row = Rect::from_min_size(
                    ui.cursor().min,
                    vec2(ui.available_width(), theme::ROW_HEIGHT),
                );
                if !selected && !near.intersects(row) {
                    // A skipped row still lets go of the scroll it was given
                    // as the first match, as a drawn one does, so the same
                    // search again brings it back into view.
                    let revealed = super::chats::revealed_row_id();
                    if ui
                        .ctx()
                        .data(|data| data.get_temp::<String>(revealed))
                        .as_deref()
                        == Some(id.as_str())
                    {
                        ui.ctx().data_mut(|data| data.remove::<String>(revealed));
                    }
                    ui.allocate_space(row.size());
                    continue;
                }
                ui.push_id(&id, |ui| super::chats::contact_row(app, ui, &id, selected));
            }
        });
}

/// The people New chat and New call offer, by name: the contacts and the
/// one-to-one chats, without ourselves or a locked chat, matching `needle`
/// (a `search_key`) by name or number.
pub(crate) fn contact_choices(app: &App, needle: &str) -> Vec<String> {
    use std::collections::HashMap;

    let me = app.me.as_deref();
    let chats: HashMap<&str, &crate::model::Chat> = app
        .chats
        .iter()
        .map(|chat| (chat.id.as_str(), chat))
        .collect();
    let mut choices: Vec<(String, String)> = Vec::new();
    let mut consider =
        |id: &str, contact: Option<&crate::model::Contact>, chat: Option<&crate::model::Chat>| {
            if crate::model::phone_of(id).is_none() || me == Some(id) {
                return;
            }
            if chat.is_some_and(|chat| chat.locked) {
                return;
            }
            let display = contact
                .and_then(|contact| contact.full_name.as_deref())
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .or_else(|| {
                    contact
                        .and_then(|contact| contact.push_name.as_deref())
                        .filter(|name| !name.is_empty())
                        .map(|name| format!("~{name}"))
                })
                .or_else(|| {
                    chat.filter(|chat| {
                        !chat.name.is_empty() && !crate::model::is_number_only(&chat.name)
                    })
                    .map(|chat| chat.name.clone())
                });
            let phone = crate::model::phone_of(id).unwrap_or_default();
            let key = match &display {
                Some(name) => app.folded_key(name),
                None => format!("+{phone}"),
            };
            if !needle.is_empty() {
                let named = display
                    .as_ref()
                    .is_some_and(|_| crate::util::search_matches(&key, needle));
                let matched_phone = if display.is_some() {
                    phone.contains(needle)
                } else {
                    phone_fallback_matches(app, phone, needle)
                };
                if !named && !matched_phone {
                    return;
                }
            }
            choices.push((key, id.to_owned()));
        };
    for contact in app.contacts.values() {
        consider(
            &contact.id,
            Some(contact),
            chats.get(contact.id.as_str()).copied(),
        );
    }
    for chat in &app.chats {
        if chat.kind == crate::model::ChatKind::Direct && !app.contacts.contains_key(&chat.id) {
            consider(&chat.id, None, Some(chat));
        }
    }
    choices.sort_by(|a, b| a.0.cmp(&b.0));
    choices.into_iter().map(|(_, id)| id).collect()
}

/// Whether an unnamed phone contact matches `needle` by its displayed number.
/// Digit queries need no formatting; a formatted query formats only numbers
/// whose raw digits contain its digit words in order.
fn phone_fallback_matches(app: &App, phone: &str, needle: &str) -> bool {
    if phone.contains(needle) || needle == "+" {
        return true;
    }
    if !needle
        .chars()
        .all(|c| c.is_ascii_digit() || c.is_whitespace() || c.is_ascii_punctuation())
    {
        return false;
    }
    let mut rest = phone;
    for part in needle.split(|c: char| c.is_whitespace() || c.is_ascii_punctuation()) {
        if part.is_empty() {
            continue;
        }
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    let formatted = crate::util::phone(phone);
    app.name_matches(&formatted, needle)
}

/// Draws recipient selection or, for two or more recipients, their
/// confirmation. A single recipient is forwarded to without one.
fn forward(app: &mut App, ui: &mut egui::Ui, messages: &[String]) {
    let palette = app.palette;
    ui.spacing_mut().item_spacing.y = 4.0;
    let height = ui.ctx().content_rect().height();
    ui.set_height(
        (height * 0.8)
            .clamp(300.0, 800.0)
            .min((height - 48.0).max(1.0)),
    );
    let heading = if messages.is_empty() {
        crate::i18n::gettext(app.locale, "Send invite link").into_owned()
    } else if messages.len() == 1 {
        crate::i18n::gettext(app.locale, "Forward message").into_owned()
    } else {
        crate::i18n::ngettext(
            app.locale,
            "Forward {count} message",
            "Forward {count} messages",
            messages.len() as u32,
        )
        .replace("{count}", &messages.len().to_string())
    };
    title(ui, app, &heading);
    // Lay out the real footer first, upwards from the bottom. Wrapped notes
    // and translated buttons then leave exactly their measured room for the
    // list, rather than relying on a guessed header/footer height.
    let mut footer = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("forward-footer")
            .max_rect(ui.available_rect_before_wrap())
            .layout(Layout::bottom_up(Align::Min)),
    );
    forward_footer(app, &mut footer, messages.is_empty());
    let footer_rect = footer.min_rect();
    #[cfg(any(test, feature = "demo"))]
    ui.ctx().data_mut(|data| {
        data.insert_temp(egui::Id::unique(("forward-layout", "footer")), footer_rect)
    });
    if app.forward_reviewing {
        theme::text(
            ui,
            if messages.is_empty() {
                crate::i18n::gettext(app.locale, "Send to these chats?")
            } else {
                crate::i18n::gettext(app.locale, "Forward to these chats?")
            },
            theme::TextStyle::LabelButton.font(),
            palette.text,
        );
        ui.add_space(8.0);
        let list = egui::ScrollArea::vertical()
            .id_salt("forward-review")
            .max_height((footer_rect.top() - ui.cursor().top() - 8.0).max(1.0))
            .min_scrolled_height(0.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for id in &app.forward_recipients {
                    if let Some(chat) = app.chat(id) {
                        theme::text(
                            ui,
                            app.chat_title(chat),
                            theme::TextStyle::Body.font(),
                            palette.text,
                        );
                    }
                }
            });
        #[cfg(any(test, feature = "demo"))]
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::unique(("forward-layout", "list")),
                list.inner_rect,
            )
        });
        #[cfg(not(any(test, feature = "demo")))]
        let _ = list;
        return;
    }
    let width = ui.available_width();
    let search = super::widgets::search_field(
        ui,
        app.locale,
        &palette,
        egui::Id::unique("forward-search"),
        &mut app.forward_search,
        crate::i18n::gettext(app.locale, "Search chats").as_ref(),
        width,
    );
    if ui.memory(|memory| memory.focused().is_none()) {
        search.request_focus();
    }
    ui.add_space(4.0);

    let needle = crate::util::search_key(app.forward_search.trim());
    // Keep indices so only rows on screen copy the participant lists.
    let mut chats: Vec<usize> = (0..app.chats.len())
        .filter(|&index| {
            let chat = &app.chats[index];
            if !forwardable(chat) || app.blocklist.contains(&chat.id) {
                return false;
            }
            needle.is_empty() || forward_matches(app, chat, &forward_title(app, chat), &needle)
        })
        .collect();
    chats.sort_by_key(|&index| std::cmp::Reverse(app.chats[index].last_activity));

    let row_height = 52.0;
    let max_height = (footer_rect.top() - ui.cursor().top() - 8.0).max(1.0);
    // With room for one recipient a click swaps it; otherwise a full list
    // takes no more.
    let full = app.forward_limit > 1 && app.forward_recipients.len() >= app.forward_limit;

    let list = egui::ScrollArea::vertical()
        .id_salt("forward-chats")
        .max_height(max_height)
        .min_scrolled_height(0.0)
        .auto_shrink([false, false])
        .show_rows(ui, row_height, chats.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for &index in &chats[range] {
                let chat = &app.chats[index];
                let title = forward_title(app, chat);
                let id = chat.id.clone();
                let (_, rect) = ui.allocate_space(vec2(ui.available_width(), row_height));
                let response = ui.interact(
                    rect,
                    ui.scope_id().with(("forward-row", &id)),
                    Sense::click(),
                );
                theme::reveal_focus(&response);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::Button,
                        ui.is_enabled(),
                        app.forward_recipients.contains(&id),
                        &title,
                    )
                });
                #[cfg(any(test, feature = "demo"))]
                ui.ctx().data_mut(|data| {
                    data.insert_temp(egui::Id::unique(("forward-recipient", &id)), rect)
                });
                let selected = app.forward_recipients.contains(&id);
                let blocked = full && !selected;
                if ui.is_rect_visible(rect) {
                    if (response.hovered() && !blocked) || selected {
                        super::widgets::dialog_row_highlight(ui, rect, palette.surface_hover);
                    }
                    let check = egui::Rect::from_center_size(
                        pos2(rect.right() - 18.0, rect.center().y),
                        egui::Vec2::splat(20.0),
                    );
                    if super::widgets::round_check(
                        ui, &palette, check, &id, selected, !blocked, &title,
                    ) {
                        app.actions.push(Action::ToggleForwardRecipient(id.clone()));
                    }
                    let avatar = egui::Rect::from_center_size(
                        pos2(rect.left() + 23.0, rect.center().y),
                        egui::Vec2::splat(38.0),
                    );
                    let picture = app.avatar(&id);
                    super::widgets::paint_avatar(
                        ui,
                        &palette,
                        avatar,
                        &title,
                        &id,
                        picture.as_deref(),
                    );
                    let line = super::widgets::line(
                        ui,
                        &title,
                        theme::TextStyle::LabelButton.font(),
                        palette.text,
                        rect.width() - 90.0,
                        1,
                    );
                    let colour = if blocked {
                        palette.secondary
                    } else {
                        palette.text
                    };
                    line.paint(
                        ui,
                        pos2(rect.left() + 50.0, rect.center().y - line.size().y / 2.0),
                        colour,
                    );
                }
                let response = if blocked {
                    response
                } else {
                    response.on_hover_cursor(egui::CursorIcon::PointingHand)
                };
                if response.clicked() && !blocked {
                    app.actions.push(Action::ToggleForwardRecipient(id));
                }
            }
            if chats.is_empty() {
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "No writable chats found"),
                    theme::TextStyle::Compact.font(),
                    palette.secondary,
                );
            }
        });
    #[cfg(any(test, feature = "demo"))]
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            egui::Id::unique(("forward-layout", "list")),
            list.inner_rect,
        )
    });
    #[cfg(not(any(test, feature = "demo")))]
    let _ = list;
}

fn forward_footer(app: &mut App, ui: &mut egui::Ui, sending: bool) {
    let palette = app.palette;
    if app.forward_reviewing {
        let press = widgets::dialog_footer(
            ui,
            &palette,
            Some(&crate::i18n::gettext(app.locale, "Back")),
            Some((
                &(if sending {
                    crate::i18n::gettext(app.locale, "Send")
                } else {
                    crate::i18n::gettext(app.locale, "Forward")
                }),
                widgets::FooterAction::Primary,
            )),
            true,
        );
        if press.cancel {
            app.actions.push(Action::BackToForwardSelection);
        }
        if press.confirm {
            app.actions.push(Action::ConfirmForward);
        }
        return;
    }
    let count = app.forward_recipients.len();
    let (label, action) = if count > 1 {
        (
            crate::i18n::gettext(app.locale, "Review recipients"),
            Action::ReviewForward,
        )
    } else {
        (
            (if sending {
                crate::i18n::gettext(app.locale, "Send")
            } else {
                crate::i18n::gettext(app.locale, "Forward")
            }),
            Action::ConfirmForward,
        )
    };
    // The count on the left, the action on the right edge, as every
    // dialog footer; a long translated count truncates, the action never.
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), widgets::PILL_HEIGHT),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            let button = ui
                .add_enabled_ui(count > 0, |ui| {
                    widgets::text_pill(ui, &palette, &label, true)
                })
                .inner;
            if button.clicked() {
                app.actions.push(action);
            }
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                theme::text(
                    ui,
                    crate::i18n::ngettext(
                        app.locale,
                        "{count} recipient selected",
                        "{count} recipients selected",
                        count as u32,
                    )
                    .replace("{count}", &count.to_string()),
                    theme::TextStyle::Body.font(),
                    palette.secondary,
                );
            });
        },
    );
    // This UI lays out bottom-up: the note sits above the action row.
    let full = app.forward_limit > 1 && app.forward_recipients.len() >= app.forward_limit;
    let limit = if app.forward_limit == 1 {
        Some(
            crate::i18n::gettext(
                app.locale,
                "Messages forwarded many times can be sent to one chat at a time",
            )
            .into_owned(),
        )
    } else if full {
        Some(
            crate::i18n::ngettext(
                app.locale,
                "You can forward to up to {count} chat",
                "You can forward to up to {count} chats",
                app.forward_limit as u32,
            )
            .replace("{count}", &app.forward_limit.to_string()),
        )
    } else {
        None
    };
    if let Some(limit) = limit {
        ui.add(
            egui::Label::new(
                egui::RichText::new(limit)
                    .font(theme::TextStyle::Secondary.font())
                    .color(palette.secondary),
            )
            .wrap(),
        );
    }
}

fn forward_title(app: &App, chat: &crate::model::Chat) -> String {
    if let Some(title) = app.forward_titles.borrow().get(&chat.id) {
        return title.clone();
    }
    let title = app.chat_title(chat);
    app.forward_titles
        .borrow_mut()
        .insert(chat.id.clone(), title.clone());
    title
}

/// Whether the forward search `needle` (a `search_key`) finds a chat by the
/// already-built `title`, ignoring case and accents, or by its number.
fn forward_matches(app: &App, chat: &crate::model::Chat, title: &str, needle: &str) -> bool {
    needle.is_empty()
        || app.text_matches(title, needle)
        || chat.phone().is_some_and(|phone| phone.contains(needle))
}

/// Uses the model's send permissions to reject unavailable forwarding
/// destinations. Locked chats stay out of the picker, which would otherwise
/// list them outside the locked folder.
pub(crate) fn forwardable(chat: &crate::model::Chat) -> bool {
    chat.can_send() && !chat.locked
}

/// The addresses in `typed`, split at commas, or none while one of them
/// does not read as an address.
fn email_addresses(typed: &str) -> Option<Vec<String>> {
    let addresses: Vec<String> = typed
        .split([',', ';'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    let plain = |part: &str, extra: &str| {
        !part.is_empty()
            && !part.starts_with('.')
            && !part.ends_with('.')
            && part
                .chars()
                .all(|c| c.is_alphanumeric() || extra.contains(c))
    };
    let valid = addresses.iter().all(|address| {
        address.split_once('@').is_some_and(|(user, host)| {
            plain(user, "._+-'") && plain(host, ".-") && host.contains('.')
        })
    });
    (valid && !addresses.is_empty()).then_some(addresses)
}

/// The page that starts an email with the invite: Gmail's in the browser,
/// or the computer's own email app. Nothing is sent from here.
fn invite_email_url(gmail: bool, to: &[String], subject: &str, body: &str) -> Option<String> {
    let to = to.join(",");
    let mut url = if gmail {
        reqwest::Url::parse("https://mail.google.com/mail/").ok()?
    } else {
        reqwest::Url::parse(&format!("mailto:{to}")).ok()?
    };
    if gmail {
        url.query_pairs_mut()
            .append_pair("view", "cm")
            .append_pair("fs", "1")
            .append_pair("to", &to)
            .append_pair("su", subject)
            .append_pair("body", body);
    } else {
        url.query_pairs_mut()
            .append_pair("subject", subject)
            .append_pair("body", body);
    }
    // Email apps read a plus as a plus; one that was typed is %2B by now.
    let (base, query) = url.as_str().split_once('?')?;
    Some(format!("{base}?{}", query.replace('+', "%20")))
}

/// Writes an email with a group's invite link, or copies the link.
fn invite_by_email(app: &mut App, ui: &mut egui::Ui, id: &str) {
    use crate::group_admin::LinkState;
    let palette = app.palette;
    let locale = app.locale;
    let l = |text: &'static str| crate::i18n::gettext(locale, text);
    title(ui, app, &l("Invite to group via email"));
    let name = app
        .chat(id)
        .map(|chat| chat.name.clone())
        .unwrap_or_default();
    let state = app
        .info_invite
        .as_ref()
        .filter(|(chat, _)| chat == id)
        .map(|(_, state)| state.clone());
    if state.is_none() {
        app.actions.push(Action::FetchInviteLink(id.to_owned()));
    }
    let link = match &state {
        Some(LinkState::Known(link)) => Some(link.as_str().to_owned()),
        _ => None,
    };
    ui.spacing_mut().item_spacing.y = 0.0;
    theme::paragraph(
        ui,
        l("Send a link to join the group “{group}”.").replace("{group}", &name),
        theme::TextStyle::Body.font(),
        palette.secondary,
    );
    ui.add_space(16.0);
    let mut typed = std::mem::take(&mut app.invite_emails);
    let was_empty = typed.is_empty();
    let addresses = email_addresses(&typed);
    let label = l("Email address");
    let help = l("Enter one or more email addresses, separated by commas.");
    let entry = widgets::form_field(
        ui,
        &palette,
        widgets::Field {
            label: &label,
            icon: Some(Icon::Mail),
            help: Some(&help),
            ..widgets::Field::default()
        },
        egui::TextEdit::singleline(&mut typed).id(invite_emails_id()),
        None,
    );
    widgets::form_field_empty(ui, &entry, was_empty);
    if ui.memory(|memory| memory.focused().is_none()) {
        entry.request_focus();
    }
    app.invite_emails = typed;
    ui.add_space(16.0);
    let ready = addresses.zip(link.clone());
    let mut start = None;
    ui.add_enabled_ui(ready.is_some(), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            if widgets::ds_primary_button(ui, &palette, &l("Send with Gmail")).clicked() {
                start = Some(true);
            }
            if widgets::ds_secondary_button(ui, &palette, &l("Open email app")).clicked() {
                start = Some(false);
            }
        });
    });
    if let (Some(gmail), Some((to, link))) = (start, ready) {
        let subject = l("Join the group “{group}” on WhatsApp").replace("{group}", &name);
        let body = l("Open this link to join the WhatsApp group “{group}”: {link}")
            .replace("{link}", &link)
            .replace("{group}", &name);
        if let Some(url) = invite_email_url(gmail, &to, &subject, &body) {
            app.actions.push(Action::OpenUrl(url));
        }
    }
    ui.add_space(24.0);
    theme::text(
        ui,
        l("Or copy the group's invite link:"),
        theme::TextStyle::Body.font(),
        palette.secondary,
    );
    ui.add_space(8.0);
    let picture = app.avatar(id);
    egui::Frame::new()
        .fill(palette.surface)
        .corner_radius(12.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let side = 40.0;
                let width = ui.available_width() - widgets::avatar_size::LG - side - 24.0;
                widgets::avatar(
                    ui,
                    &palette,
                    &name,
                    id,
                    widgets::avatar_size::LG,
                    picture.as_deref(),
                );
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    widgets::line(
                        ui,
                        &name,
                        theme::TextStyle::LabelButton.font(),
                        palette.text,
                        width,
                        1,
                    )
                    .show(ui, palette.text);
                    let shown = match (&link, &state) {
                        (Some(link), _) => link.clone(),
                        (None, Some(LinkState::Failed(failure))) => {
                            failure.link_message(locale).to_string()
                        }
                        _ => l("Getting the link…").into_owned(),
                    };
                    widgets::line(
                        ui,
                        &shown,
                        theme::TextStyle::Secondary.font(),
                        palette.secondary,
                        width,
                        2,
                    )
                    .show(ui, palette.secondary);
                });
                let copied = ui
                    .add_enabled_ui(link.is_some(), |ui| {
                        theme::icon_button_sized(
                            ui,
                            Icon::Copy,
                            side,
                            20.0,
                            palette.link,
                            palette.text,
                            &l("Copy link"),
                        )
                    })
                    .inner;
                if copied.clicked() {
                    app.actions.push(Action::CopyInviteLink(id.to_owned()));
                }
            });
        });
}

/// The invite's email address field, for tests.
pub fn invite_emails_id() -> egui::Id {
    egui::Id::unique("invite_emails")
}

fn title(ui: &mut egui::Ui, app: &mut App, label: &str) {
    let palette = app.palette;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            label,
            theme::TextStyle::TitleSection.font(),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let close = theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(app.locale, "Close"),
            );
            #[cfg(any(test, feature = "demo"))]
            if matches!(app.dialog, Some(Dialog::Forward { .. })) {
                ui.ctx().data_mut(|data| {
                    data.insert_temp(egui::Id::unique(("forward-layout", "close")), close.rect)
                });
            }
            if close.clicked() {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    ui.add_space(4.0);
}

/// The shortcuts dialog's width with its two columns, and with one.
const SHORTCUTS_WIDE: f32 = 920.0;
const SHORTCUTS_NARROW: f32 = 540.0;
/// The space between the two columns.
const SHORTCUTS_GUTTER: f32 = 32.0;

/// How wide the shortcuts dialog is in a window `window` wide: two columns
/// where they fit, one otherwise, and never wider than the window.
fn shortcuts_width(window: f32) -> f32 {
    let room = window - 64.0;
    if room >= SHORTCUTS_WIDE {
        SHORTCUTS_WIDE
    } else {
        SHORTCUTS_NARROW.min(room).max(180.0)
    }
}

/// One shortcut: its keys in a column `keys_width` wide, then what it does,
/// wrapped in the room that is left.
fn shortcut_row(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    keys_width: f32,
    keys: &str,
    what: &str,
) {
    ui.horizontal_top(|ui| {
        let rest = (ui.available_width() - keys_width - ui.spacing().item_spacing.x).max(60.0);
        ui.allocate_ui_with_layout(vec2(keys_width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(keys_width);
            theme::text(
                ui,
                super::keys::label(keys),
                theme::TextStyle::SecondaryStrong.font(),
                palette.text,
            );
        });
        ui.allocate_ui_with_layout(vec2(rest, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(rest);
            theme::paragraph(
                ui,
                what,
                theme::TextStyle::Secondary.font(),
                palette.secondary,
            );
        });
    });
}

/// Shows `area` with the scroll bar's lane in the dialog's right margin
/// (24 px, wider than [`theme::SCROLL_LANE`]), so the rows still end under
/// the title's close button and the bar never lies over them. `add` gets
/// the width the rows may use.
fn lane_in_margin<R>(
    ui: &mut egui::Ui,
    area: egui::ScrollArea,
    add: impl FnOnce(&mut egui::Ui, f32) -> R,
) -> R {
    let width = ui.available_width();
    let mut rect = ui.available_rect_before_wrap();
    rect.max.x += theme::SCROLL_LANE;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(*ui.layout()));
    let inner = area
        .show(&mut child, |ui| {
            let inner_width = ui.available_width().min(width);
            add(ui, inner_width)
        })
        .inner;
    ui.allocate_space(vec2(width, child.min_rect().height()));
    inner
}

fn shortcuts(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    title(
        ui,
        app,
        &crate::i18n::gettext(app.locale, "Keyboard shortcuts"),
    );
    // Reserve enough width for the longest shortcut before laying out the rows.
    let keys_width = super::keys::SHORTCUTS
        .iter()
        .map(|(keys, _)| {
            ui.painter()
                .layout_no_wrap(
                    super::keys::label(keys),
                    theme::TextStyle::SecondaryStrong.font(),
                    egui::Color32::WHITE,
                )
                .size()
                .x
        })
        .fold(0.0, f32::max)
        .ceil();
    // Two columns in a window wide enough for them; whatever the window
    // still cannot show scrolls, so the title and the close button stay.
    let width = ui.available_width();
    let columns = if width >= SHORTCUTS_WIDE { 2 } else { 1 };
    let per_column = super::keys::SHORTCUTS.len().div_ceil(columns);
    let height = (ui.ctx().content_rect().height() - 190.0).max(120.0);
    let area = egui::ScrollArea::vertical()
        .id_salt("shortcuts")
        .max_height(height)
        .auto_shrink([false, true]);
    lane_in_margin(ui, area, |ui, inner_width| {
        let column = (inner_width - SHORTCUTS_GUTTER * (columns - 1) as f32) / columns as f32;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SHORTCUTS_GUTTER;
            for rows in super::keys::SHORTCUTS.chunks(per_column) {
                ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(column);
                    ui.spacing_mut().item_spacing = vec2(20.0, 8.0);
                    for (keys, what) in rows {
                        shortcut_row(
                            ui,
                            &palette,
                            keys_width,
                            keys,
                            &super::keys::does(locale, what),
                        );
                    }
                });
            }
        });
    });
    ui.add_space(12.0);
    // The hint bar's × hides it; this brings it back.
    let mut hints = app.settings.show_shortcut_hints;
    if ui
        .checkbox(
            &mut hints,
            crate::i18n::gettext(app.locale, "Show shortcut hints under the message box"),
        )
        .changed()
    {
        app.actions.push(Action::SetShortcutHints(hints));
    }
}

fn about(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    title(ui, app, &crate::i18n::gettext(app.locale, "About"));
    ui.horizontal(|ui| {
        let (logo, _) = ui.allocate_exact_size(egui::Vec2::splat(44.0), egui::Sense::hover());
        theme::mark(ui, logo.center(), 44.0);
        ui.vertical(|ui| {
            theme::text(
                ui,
                "ZapFast",
                theme::TextStyle::TitleSection.font(),
                palette.text,
            );
            let version_label = crate::i18n::gettext(app.locale, "Version {version}")
                .replace("{version}", crate::updates::VERSION);
            theme::text(
                ui,
                version_label,
                theme::TextStyle::Secondary.font(),
                palette.secondary,
            );
        });
    });
    ui.add_space(8.0);
    theme::paragraph(
        ui,
        crate::i18n::gettext(
            app.locale,
            "A native WhatsApp client built with Rust, egui, fastframe and whatsapp-rust. Messages are end-to-end encrypted on this device.",
        ),
        theme::TextStyle::Secondary.font(),
        palette.text,
    );
    theme::paragraph(
        ui,
        crate::i18n::gettext(
            app.locale,
            "This is an unofficial client. Using it may be against WhatsApp's terms of service and could get an account suspended.",
        ),
        theme::TextStyle::Caption.font(),
        palette.secondary,
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if theme::link(
            ui,
            crate::i18n::gettext(app.locale, "Source code"),
            theme::TextStyle::SecondaryMedium.font(),
            palette.link,
        )
        .clicked()
        {
            app.actions
                .push(Action::OpenUrl(env!("CARGO_PKG_REPOSITORY").to_owned()));
        }
        theme::text(ui, "·", theme::TextStyle::Secondary.font(), palette.dim);
        if theme::link(
            ui,
            "fastframe",
            theme::TextStyle::SecondaryMedium.font(),
            palette.link,
        )
        .clicked()
        {
            app.actions
                .push(Action::OpenUrl("https://fastframe.dev".to_owned()));
        }
        theme::text(ui, "·", theme::TextStyle::Secondary.font(), palette.dim);
        if theme::link(
            ui,
            "whatsapp-rust",
            theme::TextStyle::SecondaryMedium.font(),
            palette.link,
        )
        .clicked()
        {
            app.actions.push(Action::OpenUrl(
                "https://github.com/oxidezap/whatsapp-rust".to_owned(),
            ));
        }
    });
    ui.add_space(4.0);
    if let Some(url) = super::widgets::credit(ui, &palette, app.locale) {
        app.actions.push(Action::OpenUrl(url.to_owned()));
    }
}

/// Formats the localized singular or plural selected-message count.
fn selected_message_count(locale: crate::i18n::Locale, count: usize) -> String {
    crate::i18n::ngettext(
        locale,
        "{count} selected message",
        "{count} selected messages",
        count as u32,
    )
    .replace("{count}", &count.to_string())
}

fn confirm_delete_chat(app: &mut App, ui: &mut egui::Ui, id: &str) {
    let locale = app.locale;
    let name = app.chat(id).map_or_else(
        || crate::i18n::gettext(locale, "this chat").into_owned(),
        |chat| chat.name.clone(),
    );
    let body = crate::i18n::gettext(
        locale,
        "This deletes your chat with {name}, including all messages, on this computer and on your phone. It cannot be undone.",
    )
    .replace("{name}", &name);
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Delete chat?"),
        &[&body],
        &crate::i18n::gettext(locale, "Delete"),
        [Action::DeleteChat(id.to_owned())],
    );
}

fn confirm_clear_chat(app: &mut App, ui: &mut egui::Ui, id: &str) {
    let locale = app.locale;
    let name = clear_chat_subject(app, id)
        .unwrap_or_else(|| crate::i18n::gettext(locale, "this chat").into_owned());
    let body = crate::i18n::gettext(
        locale,
        "This clears every message in your chat with {name}, including downloaded media, on this computer and on your phone. The chat itself stays. It cannot be undone.",
    )
    .replace("{name}", &name);
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Clear chat?"),
        &[&body],
        &crate::i18n::gettext(locale, "Clear chat"),
        [Action::ClearChat(id.to_owned())],
    );
}

/// Who a clear-chat dialog names: a group by its title; a person by the
/// name saved in the address book, or else by their phone number, never
/// by the name they gave their own profile. `None` for a chat not loaded.
pub(crate) fn clear_chat_subject(app: &App, id: &str) -> Option<String> {
    let chat = app.chat(id)?;
    if chat.is_group() || app.me.as_deref() == Some(id) {
        return Some(app.chat_title(chat));
    }
    let contact = app.contacts.get(id);
    if let Some(saved) = contact
        .and_then(|contact| contact.full_name.as_deref())
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        return Some(saved.to_owned());
    }
    // A chat filed under a name with no contact behind it carries the name
    // the phone's address book gave it; a known contact without a saved
    // name is not in the address book.
    if contact.is_none()
        && !chat.name.trim().is_empty()
        && !crate::model::is_number_only(&chat.name)
    {
        return Some(chat.name.clone());
    }
    Some(match crate::model::phone_of(id) {
        Some(digits) => crate::util::phone(digits),
        None => app.chat_title(chat),
    })
}

/// The radius, inner margin and width of the showcase's plain dialogs.
pub(super) const SHOWCASE_DIALOG_RADIUS: u8 = 16;
pub(super) const SHOWCASE_DIALOG_MARGIN: f32 = 24.0;
/// The least room between a dialog card and the window edge.
pub(super) const WINDOW_GAP: f32 = 16.0;
pub(super) const SHOWCASE_CLEAR_WIDTH: f32 = 432.0;

/// The dialogs the showcase draws as a plain card: the shortcuts and every
/// destructive confirmation.
fn plain_in_showcase(dialog: &Dialog) -> bool {
    matches!(
        dialog,
        Dialog::Shortcuts
            | Dialog::ConfirmClearChat(_)
            | Dialog::ConfirmDeleteChat(_)
            | Dialog::ConfirmBlock { .. }
            | Dialog::ConfirmUnlink
            | Dialog::ConfirmRemoveAccount(_)
            | Dialog::ConfirmClearMediaCache(_)
            | Dialog::ConfirmLeaveGroup(_)
            | Dialog::ConfirmDeleteMessage { .. }
            | Dialog::ConfirmDeleteSelection { .. }
            | Dialog::ConfirmRemoveStickerPack { .. }
            | Dialog::ConfirmRemoveWallpaperImage(_)
            | Dialog::ConfirmStartOver
            | Dialog::ConfirmDeleteList(_)
            | Dialog::ConfirmUnpinMessage { .. }
            | Dialog::ConfirmResetInviteLink(_)
            | Dialog::ConfirmRemoveMember { .. }
            | Dialog::ConfirmJoinCallLink { .. }
    )
}

/// The showcase's heading and quiet paragraphs over a confirmation's
/// buttons, as WhatsApp Web asks before something it cannot undo.
fn showcase_question(ui: &mut egui::Ui, palette: &theme::Palette, heading: &str, body: &[&str]) {
    ui.spacing_mut().item_spacing.y = 0.0;
    theme::paragraph(
        ui,
        heading,
        theme::TextStyle::TitleDialog.font(),
        palette.text,
    );
    ui.add_space(16.0);
    for (index, paragraph) in body.iter().enumerate() {
        if index > 0 {
            ui.add_space(8.0);
        }
        theme::paragraph(
            ui,
            *paragraph,
            theme::TextStyle::Body.font(),
            palette.secondary,
        );
    }
    ui.add_space(32.0);
}

/// The showcase's foot: Cancel and the red button at the right edge. True
/// when the red one is clicked; Cancel closes the dialog itself.
fn showcase_confirm_row(app: &mut App, ui: &mut egui::Ui, button: &str, enabled: bool) -> bool {
    showcase_confirm_row_as(app, ui, button, enabled, true)
}

/// [`showcase_confirm_row`] whose last button is the red one when the
/// action destroys something, and the primary one when it does not.
fn showcase_confirm_row_as(
    app: &mut App,
    ui: &mut egui::Ui,
    button: &str,
    enabled: bool,
    danger: bool,
) -> bool {
    let palette = app.palette;
    let cancel = crate::i18n::gettext(app.locale, "Cancel");
    // The design system's footer: one 40 px row. A bare `with_layout` here
    // took all the height left, so the card grew to the window's.
    let kind = if danger {
        widgets::FooterAction::Danger
    } else {
        widgets::FooterAction::Primary
    };
    let press = widgets::dialog_footer(ui, &palette, Some(&cancel), Some((button, kind)), enabled);
    if press.cancel {
        app.actions.push(Action::CloseDialog);
    }
    press.confirm
}

/// The showcase's clear-chat confirmation, as WhatsApp Web asks it: the
/// person or group in the title, one quiet paragraph, and the two buttons
/// at the foot's right edge.
fn confirm_clear_chat_showcase(app: &mut App, ui: &mut egui::Ui, id: &str) {
    let palette = app.palette;
    let locale = app.locale;
    let name = clear_chat_subject(app, id)
        .unwrap_or_else(|| crate::i18n::gettext(locale, "this chat").into_owned());
    let heading = crate::i18n::gettext(locale, "Clear chat with {name}?").replace("{name}", &name);
    let body = crate::i18n::gettext(
        locale,
        "Every message, including downloaded media, is removed from this computer and your phone. The chat itself stays. This cannot be undone.",
    );
    showcase_question(ui, &palette, &heading, &[&body]);
    let clear = crate::i18n::gettext(locale, "Clear chat");
    if showcase_confirm_row(app, ui, &clear, true) {
        app.actions.push(Action::ClearChat(id.to_owned()));
        app.actions.push(Action::CloseDialog);
    }
}

/// One piece of a shortcut's keys: a key in its own pill, or the word
/// between two ways to press it ("/") or two steps of one (",").
#[derive(Debug, PartialEq, Eq)]
enum KeyPart {
    Key(String),
    Or,
    Then,
}

/// Splits a shortcut as `keys::SHORTCUTS` writes it into its pills:
/// `Ctrl+Shift+[ / ]` is Ctrl, Shift, [, or ]; `Ctrl++` is Ctrl and +.
fn key_parts(label: &str) -> Vec<KeyPart> {
    let mut parts = Vec::new();
    for (index, alternative) in label.split(" / ").enumerate() {
        if index > 0 {
            parts.push(KeyPart::Or);
        }
        for (step, chord) in alternative.split(", ").enumerate() {
            if step > 0 {
                parts.push(KeyPart::Then);
            }
            parts.extend(chord_keys(chord).into_iter().map(KeyPart::Key));
        }
    }
    parts
}

/// The keys of one chord, split at each `+` that joins two of them; a key
/// that is itself `+` stays one.
fn chord_keys(chord: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut rest = chord.trim();
    loop {
        let first = rest.chars().next().map_or(0, char::len_utf8);
        match rest[first..].find('+').map(|index| index + first) {
            Some(index) => {
                keys.push(rest[..index].to_owned());
                rest = &rest[index + 1..];
            }
            None => {
                if !rest.is_empty() {
                    keys.push(rest.to_owned());
                }
                break;
            }
        }
    }
    keys
}

/// The height of a showcase shortcut row with one line of text.
const SHOWCASE_SHORTCUT_ROW: f32 = 40.0;

/// One showcase shortcut, `width` wide: what it does on the left, wrapped
/// when it must, and its keys as pills on the right.
fn shortcut_pill_row(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    width: f32,
    keys: &str,
    what: &str,
    min_height: f32,
) {
    let painter = ui.painter().clone();
    let key_font = theme::TextStyle::MetaMedium.font();
    let label = super::keys::label(keys);
    // Each piece with whether it is a key, which gets a pill.
    let parts: Vec<(bool, std::sync::Arc<egui::Galley>)> = key_parts(&label)
        .into_iter()
        .map(|part| match part {
            KeyPart::Key(key) => (
                true,
                painter.layout_no_wrap(key, key_font.clone(), palette.text),
            ),
            KeyPart::Or => (
                false,
                painter.layout_no_wrap("/".to_owned(), key_font.clone(), palette.secondary),
            ),
            KeyPart::Then => (
                false,
                painter.layout_no_wrap(",".to_owned(), key_font.clone(), palette.secondary),
            ),
        })
        .collect();
    let pill = |galley: &egui::Galley| (galley.size().x + 16.0).max(24.0);
    let gap = 4.0;
    let keys_width = parts
        .iter()
        .map(|(key, galley)| if *key { pill(galley) } else { galley.size().x })
        .sum::<f32>()
        + gap * parts.len().saturating_sub(1) as f32;
    let text_width = (width - keys_width - 16.0).max(60.0);
    let text = painter.layout(
        what.to_owned(),
        theme::TextStyle::Body.font(),
        palette.text,
        text_width,
    );
    let height = min_height.max(shortcut_row_height(&text));
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let spoken = format!("{what}: {label}");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &spoken));
    if !ui.is_rect_visible(rect) {
        return;
    }
    painter.galley(
        pos2(rect.left(), rect.center().y - text.size().y / 2.0),
        text,
        palette.text,
    );
    let mut x = rect.right() - keys_width;
    for (key, galley) in parts {
        if key {
            let size = vec2(pill(&galley), 24.0);
            let pill_rect = Rect::from_min_size(pos2(x, rect.center().y - 12.0), size);
            painter.rect_filled(pill_rect, 12.0, palette.surface);
            painter.galley(
                pill_rect.center() - galley.size() / 2.0,
                galley,
                palette.text,
            );
            x += size.x + gap;
        } else {
            let size = galley.size();
            painter.galley(
                pos2(x, rect.center().y - size.y / 2.0),
                galley,
                palette.secondary,
            );
            x += size.x + gap;
        }
    }
}

/// The height a shortcut row needs for its wrapped description.
fn shortcut_row_height(text: &egui::Galley) -> f32 {
    SHOWCASE_SHORTCUT_ROW.max(text.size().y + 16.0)
}

/// Measures the row [`shortcut_pill_row`] draws for `keys`, so the cells of
/// one line can share the tallest height.
fn measure_shortcut_row(ui: &egui::Ui, width: f32, keys: &str, what: &str) -> f32 {
    let painter = ui.painter();
    let key_font = theme::TextStyle::MetaMedium.font();
    let keys_width = key_parts(&super::keys::label(keys))
        .into_iter()
        .map(|part| {
            let text = match part {
                KeyPart::Key(key) => key,
                KeyPart::Or => "/".to_owned(),
                KeyPart::Then => ",".to_owned(),
            };
            let is_key = !matches!(text.as_str(), "/" | ",");
            let size = painter
                .layout_no_wrap(text, key_font.clone(), egui::Color32::PLACEHOLDER)
                .size()
                .x;
            if is_key {
                (size + 16.0).max(24.0)
            } else {
                size
            }
        })
        .collect::<Vec<_>>();
    let total = keys_width.iter().sum::<f32>() + 4.0 * keys_width.len().saturating_sub(1) as f32;
    let text = painter.layout(
        what.to_owned(),
        theme::TextStyle::Body.font(),
        egui::Color32::PLACEHOLDER,
        (width - total - 16.0).max(60.0),
    );
    shortcut_row_height(&text)
}

/// The showcase's keyboard shortcuts, as WhatsApp Web lists them: a 20 px
/// title with the close button, then two columns of rows whose keys sit in
/// pills on the right.
fn shortcuts_showcase(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Keyboard shortcuts"),
            theme::TextStyle::TitleDialog.font(),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                20.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    ui.add_space(16.0);
    let width = ui.available_width();
    let columns = if width >= SHORTCUTS_WIDE { 2 } else { 1 };
    let rows = super::keys::SHORTCUTS.len().div_ceil(columns);
    // End the visible part halfway through a row, so a list that goes on
    // shows it does.
    let room = (ui.ctx().content_rect().height() - 220.0).max(120.0);
    let height = ((room / SHOWCASE_SHORTCUT_ROW).floor() - 0.5) * SHOWCASE_SHORTCUT_ROW;
    let area = egui::ScrollArea::vertical()
        .id_salt("shortcuts")
        .max_height(height)
        .auto_shrink([false, true])
        .min_scrolled_height(height)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible);
    lane_in_margin(ui, area, |ui, inner_width| {
        let column = (inner_width - SHORTCUTS_GUTTER * (columns - 1) as f32) / columns as f32;
        ui.spacing_mut().item_spacing = vec2(SHORTCUTS_GUTTER, 0.0);
        // Read left to right, line by line, so the list keeps its order
        // while it scrolls; both cells of a line share the taller height.
        for row in 0..rows {
            let line: Vec<(&str, String)> = (0..columns)
                .filter_map(|column| super::keys::SHORTCUTS.get(row * columns + column))
                .map(|(keys, what)| (*keys, super::keys::does(locale, what).into_owned()))
                .collect();
            let height = line
                .iter()
                .map(|(keys, what)| measure_shortcut_row(ui, column, keys, what))
                .fold(0.0, f32::max);
            ui.horizontal_top(|ui| {
                for (keys, what) in &line {
                    shortcut_pill_row(ui, &palette, column, keys, what, height);
                }
            });
        }
    });
}

fn join_group(app: &mut App, ui: &mut egui::Ui) {
    use crate::model::InviteState;
    let palette = app.palette;
    let Some(invite) = app.invite.clone() else {
        app.actions.push(Action::CloseDialog);
        return;
    };
    let (info, joining) = match &invite.state {
        InviteState::Loading => {
            title(ui, app, &crate::i18n::gettext(app.locale, "Group invite"));
            ui.horizontal(|ui| {
                theme::spinner(ui, 16.0, palette.accent);
                ui.label(
                    egui::RichText::new(crate::i18n::gettext(app.locale, "Looking up the group…"))
                        .color(palette.secondary),
                );
            });
            cancel_row(app, ui);
            return;
        }
        InviteState::Failed(error) => {
            title(ui, app, &crate::i18n::gettext(app.locale, "Group invite"));
            theme::paragraph(ui, error, theme::TextStyle::Compact.font(), palette.text);
            cancel_row(app, ui);
            return;
        }
        InviteState::Ready(info) => (info, false),
        InviteState::Joining(info) => (info, true),
    };
    super::widgets::rich_text(
        ui,
        &info.subject,
        theme::TextStyle::TitleHeader.font(),
        palette.text,
    );
    let members = crate::i18n::ngettext(app.locale, "{} member", "{} members", info.members as u32)
        .replace("{}", &info.members.to_string());
    ui.label(egui::RichText::new(members).color(palette.secondary));
    if let Some(description) = &info.description {
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .max_height(140.0)
            .show(ui, |ui| {
                super::widgets::rich_text(
                    ui,
                    description,
                    theme::TextStyle::Compact.font(),
                    palette.text,
                );
            });
    }
    let member = app.chats.iter().any(|chat| chat.id == info.id);
    if info.approval && !member {
        ui.add_space(4.0);
        theme::paragraph(
            ui,
            crate::i18n::gettext(
                app.locale,
                "An admin must approve your request before you join.",
            ),
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
    }
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = match (member, info.approval) {
                (true, _) => crate::i18n::gettext(app.locale, "Open chat"),
                (false, true) => crate::i18n::gettext(app.locale, "Request to join"),
                (false, false) => crate::i18n::gettext(app.locale, "Join group"),
            };
            let button_text = if joining {
                crate::i18n::gettext(app.locale, "Joining…")
            } else {
                label
            };
            let join = ui.add_enabled_ui(!joining, |ui| {
                widgets::text_pill(ui, &palette, &button_text, true)
            });
            if join.inner.clicked() {
                app.actions.push(Action::JoinGroup);
            }
            if widgets::text_pill(
                ui,
                &palette,
                &crate::i18n::gettext(app.locale, "Cancel"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
}

fn cancel_row(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::text_pill(
                ui,
                &palette,
                &crate::i18n::gettext(app.locale, "Close"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
}

/// A sticker pack shared in a chat: its stickers, and a button to add it.
fn sticker_pack(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let Some((pack, publisher)) = app.sticker_preview.clone() else {
        title(ui, app, &crate::i18n::gettext(locale, "Sticker pack"));
        ui.horizontal(|ui| {
            theme::spinner(ui, 16.0, palette.accent);
            theme::text(
                ui,
                crate::i18n::gettext(locale, "Downloading the pack…"),
                theme::TextStyle::Secondary.font(),
                palette.secondary,
            );
        });
        cancel_row(app, ui);
        return;
    };
    title(ui, app, &pack.name);
    if !publisher.trim().is_empty() {
        theme::text(
            ui,
            &publisher,
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
    }
    egui::ScrollArea::vertical()
        .max_height(320.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            super::picker::sticker_preview_grid(ui, &palette, &pack.stickers, app.window_focused);
        });
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::text_pill(
                ui,
                &palette,
                &crate::i18n::gettext(locale, "Add to my stickers"),
                true,
            )
            .clicked()
            {
                app.actions.push(Action::AddStickerPack);
            }
            if widgets::text_pill(ui, &palette, &crate::i18n::gettext(locale, "Close"), false)
                .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
}

/// Height of the sticker maker's picture area.
const MAKER_VIEW: f32 = 300.0;

/// Crops a chosen picture into a sticker: drag the square to move it, use the
/// slider to size it, and tag it with emojis before adding or sending it.
fn sticker_maker(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    title(ui, app, &crate::i18n::gettext(locale, "Make a sticker"));
    let Some(mut draft) = app.sticker_draft.clone() else {
        cancel_row(app, ui);
        return;
    };
    let (area, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), MAKER_VIEW), Sense::drag());
    let scale = (area.width() / draft.width as f32).min(area.height() / draft.height as f32);
    let picture = egui::Rect::from_center_size(
        area.center(),
        vec2(draft.width as f32 * scale, draft.height as f32 * scale),
    );
    if response.dragged() && scale > 0.0 {
        let delta = response.drag_delta() / scale;
        draft.crop = draft.crop.moved(
            delta.x.round() as i64,
            delta.y.round() as i64,
            draft.width,
            draft.height,
        );
    }
    if ui.is_rect_visible(area) {
        ui.painter()
            .rect_filled(area, CornerRadius::same(theme::RADIUS), palette.surface);
        super::widgets::file_image(ui, &draft.source)
            .fit_to_exact_size(picture.size())
            .paint_at(ui, picture);
        let crop = egui::Rect::from_min_size(
            picture.min + vec2(draft.crop.x as f32, draft.crop.y as f32) * scale,
            egui::Vec2::splat(draft.crop.side as f32 * scale),
        );
        // Dim what the sticker leaves out.
        let shade = palette.shadow.gamma_multiply(1.6);
        for outside in [
            egui::Rect::from_min_max(picture.min, pos2(picture.max.x, crop.min.y)),
            egui::Rect::from_min_max(pos2(picture.min.x, crop.max.y), picture.max),
            egui::Rect::from_min_max(
                pos2(picture.min.x, crop.min.y),
                pos2(crop.min.x, crop.max.y),
            ),
            egui::Rect::from_min_max(
                pos2(crop.max.x, crop.min.y),
                pos2(picture.max.x, crop.max.y),
            ),
        ] {
            if outside.is_positive() {
                ui.painter().rect_filled(outside, 0.0, shade);
            }
        }
        ui.painter().rect_stroke(
            crop,
            0.0,
            Stroke::new(2.0, egui::Color32::WHITE),
            egui::StrokeKind::Inside,
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::Grab);
    let _ = response;
    let largest = draft.width.min(draft.height).max(1);
    let smallest = (largest / 8).max(1);
    let mut side = draft.crop.side;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Size"),
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
        ui.spacing_mut().slider_width = ui.available_width() - 8.0;
        ui.add(egui::Slider::new(&mut side, smallest..=largest).show_value(false));
    });
    if side != draft.crop.side {
        draft.crop = draft.crop.resized(side, draft.width, draft.height);
    }
    if draft.transparent {
        ui.horizontal(|ui| {
            super::widgets::switch(ui, &mut draft.keep_transparent);
            theme::text(
                ui,
                crate::i18n::gettext(locale, "Keep the transparent background"),
                theme::TextStyle::Secondary.font(),
                palette.text,
            );
        });
    }
    let emojis_label = crate::i18n::gettext(locale, "Emojis that describe it, like 😂 or ❤️");
    let empty = draft.emojis.is_empty();
    let field = widgets::form_field(
        ui,
        &palette,
        widgets::Field {
            label: emojis_label.as_ref(),
            ..widgets::Field::default()
        },
        egui::TextEdit::singleline(&mut draft.emojis).id(egui::Id::unique("sticker-maker-emojis")),
        None,
    );
    widgets::form_field_empty(ui, &field, empty);
    app.sticker_draft = Some(draft);
    ui.add_space(12.0);
    let can_send = app.open_chat.is_some();
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if can_send
                && widgets::text_pill(ui, &palette, &crate::i18n::gettext(locale, "Send"), true)
                    .clicked()
            {
                app.actions.push(Action::MakeSticker { send: true });
            }
            if widgets::text_pill(
                ui,
                &palette,
                &crate::i18n::gettext(locale, "Add to favorites"),
                !can_send,
            )
            .clicked()
            {
                app.actions.push(Action::MakeSticker { send: false });
            }
            if widgets::text_pill(ui, &palette, &crate::i18n::gettext(locale, "Cancel"), false)
                .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
}

fn confirm_start_over(app: &mut App, ui: &mut egui::Ui) {
    let locale = app.locale;
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Start over?"),
        &[
            &crate::i18n::gettext(
                locale,
                "ZapFast keeps your unreadable archive as a separate file, creates a new one, and asks you to link again. Linking again brings back recent history from your phone. Afterwards, remove the old ZapFast entry under Linked devices on your phone.",
            ),
            &crate::i18n::gettext(
                locale,
                "If you can restore the original keyring instead, choose Cancel and Try again: nothing is lost that way.",
            ),
        ],
        &crate::i18n::gettext(locale, "Start over"),
        [Action::StartOverArchive],
    );
}

/// Formats localized deletion guidance for direct or selected messages and the chosen scope.
fn deletion_body(locale: crate::i18n::Locale, for_everyone: bool, count: Option<usize>) -> String {
    match (for_everyone, count) {
        (false, None) => crate::i18n::gettext(locale, "This removes the message from your phone and linked devices. Other people keep their copy. Connect to WhatsApp to delete it. This cannot be undone.").into_owned(),
        (true, None) => crate::i18n::gettext(locale, "Everyone in this chat will see \"This message was deleted\" instead. It cannot be undone.").into_owned(),
        (false, Some(_)) => crate::i18n::gettext(locale, "This removes these messages from your phone and linked devices. Other people keep their copy. Connect to WhatsApp to delete them. This cannot be undone.").into_owned(),
        (true, Some(count)) => crate::i18n::ngettext(locale, "Everyone in this chat will see \"This message was deleted\" in place of the selected message. This cannot be undone.", "Everyone in this chat will see \"This message was deleted\" in place of the selected messages. This cannot be undone.", count as u32).into_owned(),
    }
}

/// Confirms deleting one message. Enter is deliberately not bound here: a
/// stray keypress must not destroy a message.
fn confirm_delete_message(
    app: &mut App,
    ui: &mut egui::Ui,
    chat: &str,
    id: &str,
    for_everyone: bool,
) {
    confirm_delete_messages(app, ui, chat, &[id.to_owned()], for_everyone, false);
}

/// Confirms deleting messages, one or the whole selection, and queues one
/// deletion per message in the chosen scope. A confirmed selection ends.
fn confirm_delete_messages(
    app: &mut App,
    ui: &mut egui::Ui,
    chat: &str,
    ids: &[String],
    for_everyone: bool,
    selection: bool,
) {
    let locale = app.locale;
    let heading = if for_everyone {
        crate::i18n::gettext(locale, "Delete for everyone?")
    } else {
        crate::i18n::gettext(locale, "Delete for me?")
    };
    let body = deletion_body(locale, for_everyone, selection.then_some(ids.len()));
    let count = selected_message_count(locale, ids.len());
    let paragraphs: Vec<&str> = if selection && !ids.is_empty() {
        vec![&count, &body]
    } else {
        vec![&body]
    };
    let mut actions: Vec<Action> = ids
        .iter()
        .map(|id| {
            let (chat, id) = (chat.to_owned(), id.clone());
            if for_everyone {
                Action::DeleteForEveryone { chat, id }
            } else {
                Action::DeleteForMe { chat, id }
            }
        })
        .collect();
    if selection {
        actions.push(Action::CancelSelection);
    }
    confirm_destructive(
        app,
        ui,
        &heading,
        &paragraphs,
        &crate::i18n::gettext(locale, "Delete"),
        actions,
    );
}

fn confirm_remove_sticker_pack(
    app: &mut App,
    ui: &mut egui::Ui,
    name: &str,
    dir: std::path::PathBuf,
) {
    let locale = app.locale;
    let body = crate::i18n::gettext(
        locale,
        "This deletes \"{name}\" and its stickers from this computer. To use it again, import it again.",
    )
    .replace("{name}", name);
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Remove sticker pack?"),
        &[&body],
        &crate::i18n::gettext(locale, "Remove"),
        [Action::DeleteStickerPack(dir)],
    );
}

fn confirm_remove_wallpaper_image(app: &mut App, ui: &mut egui::Ui, path: std::path::PathBuf) {
    let locale = app.locale;
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Remove image?"),
        &[&crate::i18n::gettext(
            locale,
            "It leaves your list of wallpapers.",
        )],
        &crate::i18n::gettext(locale, "Remove"),
        [Action::RemoveWallpaperImage(path)],
    );
}

fn confirm_unlink(app: &mut App, ui: &mut egui::Ui) {
    let locale = app.locale;
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Unlink this computer?"),
        &[&crate::i18n::gettext(
            locale,
            "This removes the device from WhatsApp and deletes the chats stored here. You can link again with a new code.",
        )],
        &crate::i18n::gettext(locale, "Unlink"),
        [Action::Unlink],
    );
}

fn confirm_clear_media(app: &mut App, ui: &mut egui::Ui, id: crate::model::AccountId) {
    let locale = app.locale;
    let account = app
        .accounts
        .iter()
        .find(|account| account.id == id)
        .map(|account| account.display_label(locale))
        .unwrap_or_default();
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Clear the media cache?"),
        &[
            &crate::i18n::gettext(
                locale,
                "This deletes the photos, videos, stickers and files {account} downloaded to this computer. Messages stay, and attachments download again when you open them, while WhatsApp still has them.",
            )
            .replace("{account}", &account),
            &crate::i18n::gettext(
                locale,
                "Files in a download folder you chose are kept.",
            ),
        ],
        &crate::i18n::gettext(locale, "Clear"),
        [Action::ClearMediaCache(id)],
    );
}

fn confirm_remove(app: &mut App, ui: &mut egui::Ui, id: crate::model::AccountId) {
    let locale = app.locale;
    confirm_destructive(
        app,
        ui,
        &crate::i18n::gettext(locale, "Remove this account?"),
        &[&crate::i18n::gettext(
            locale,
            "This unlinks the number on this computer and deletes its local chats. Other accounts stay.",
        )],
        &crate::i18n::gettext(locale, "Remove"),
        [Action::RemoveAccount(id)],
    );
}

/// A confirmation for a destructive or sensitive action: the question, its
/// consequences (the first paragraph in the text colour, any after it as a smaller
/// note), then Cancel and a red button that queues `action` and closes the
/// dialog. Callers pass translated text. Enter is deliberately not bound: a
/// stray keypress must not destroy anything.
pub(super) fn confirm_destructive(
    app: &mut App,
    ui: &mut egui::Ui,
    heading: &str,
    body: &[&str],
    button: &str,
    actions: impl IntoIterator<Item = Action>,
) {
    let palette = app.palette;
    let enabled = !matches!(app.dialog, Some(Dialog::ConfirmBlock { .. }))
        || (app.is_connected() && app.blocklist.editable());
    showcase_question(ui, &palette, heading, body);
    if showcase_confirm_row(app, ui, button, enabled) {
        app.actions.extend(actions);
        app.actions.push(Action::CloseDialog);
    }
}

/// Asks before revoking a group's invite link: everyone holding the old
/// one loses the way in.
/// Asks before a list is deleted. The chats keep everything but the list.
fn confirm_delete_list(app: &mut App, ui: &mut egui::Ui, id: &str) {
    let locale = app.locale;
    let name = app
        .labels
        .iter()
        .find(|label| label.id == id)
        .map(|label| label.name.clone())
        .unwrap_or_default();
    let heading = crate::i18n::gettext(locale, "Delete this list?");
    let shared = app.settings.sync_whatsapp_lists
        && app
            .labels
            .iter()
            .any(|label| label.id == id && label.synced);
    let body = if shared {
        crate::i18n::gettext(
            locale,
            "The list \"{name}\" goes away here and in WhatsApp on your phone. Its chats stay where they are.",
        )
    } else {
        crate::i18n::gettext(
            locale,
            "The list \"{name}\" goes away. Its chats stay where they are.",
        )
    }
    .replace("{name}", &name);
    let button = crate::i18n::gettext(locale, "Delete list");
    confirm_destructive(
        app,
        ui,
        &heading,
        &[&body],
        &button,
        [Action::DeleteLabel(id.to_owned())],
    );
}

/// Asks before a message leaves the chat's pinned list. The message itself
/// stays in the chat; only its pin goes.
fn confirm_unpin_message(app: &mut App, ui: &mut egui::Ui, chat: &str, message: &str) {
    let locale = app.locale;
    let heading = crate::i18n::gettext(locale, "Unpin this message?");
    let body = crate::i18n::gettext(
        locale,
        "It leaves the pinned messages of this chat for everyone. The message stays in the chat.",
    );
    let button = crate::i18n::gettext(locale, "Unpin");
    confirm_destructive(
        app,
        ui,
        &heading,
        &[&body],
        &button,
        [Action::SetMessagePinned {
            chat: chat.to_owned(),
            message: message.to_owned(),
            pinned: false,
            secs: 0,
        }],
    );
}

fn confirm_reset_invite_link(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let locale = app.locale;
    let heading = crate::i18n::gettext(locale, "Reset the invite link?");
    let body = crate::i18n::gettext(
        locale,
        "The current link will stop working, and nobody can join with it any more. A new link replaces it.",
    );
    showcase_question(ui, &palette, &heading, &[&body]);
    let reset = crate::i18n::gettext(locale, "Reset link");
    if showcase_confirm_row(app, ui, &reset, true) {
        app.actions.push(Action::ResetInviteLink(chat.to_owned()));
    }
}

/// What a call says while a proxy is set, before it is placed, before a
/// call link is joined, and while it rings. The literal stays inside
/// `gettext` so the catalogs pick it up.
pub(crate) fn proxy_skipped_by_calls(locale: crate::i18n::Locale) -> String {
    crate::i18n::gettext(
        locale,
        "Calls don't use your proxy. WhatsApp's call servers will see this computer's address.",
    )
    .into_owned()
}

/// Asks before a call while a proxy is set: the call's audio and video go
/// around it, straight to WhatsApp's call servers.
fn confirm_call_without_proxy(
    app: &mut App,
    ui: &mut egui::Ui,
    chat: crate::model::ChatId,
    video: bool,
    proxy: crate::proxy::CallProxyKey,
) {
    let palette = app.palette;
    let locale = app.locale;
    let heading = crate::i18n::gettext(locale, "Call without the proxy?");
    let call = crate::i18n::gettext(locale, "Call anyway");
    let around = proxy_skipped_by_calls(locale);
    // Calling destroys nothing: the primary button, not the red one.
    showcase_question(ui, &palette, &heading, &[&around]);
    if showcase_confirm_row_as(app, ui, &call, true, false) {
        app.actions
            .push(Action::CallWithoutProxy { chat, video, proxy });
    }
}

/// Asks before joining a call link: the message, button or preview that
/// held it may have said anything, and joining turns on the microphone.
/// While a proxy is set it says the call goes around it too, so a link
/// asks once.
fn confirm_join_call_link(
    app: &mut App,
    ui: &mut egui::Ui,
    token: String,
    video: bool,
    proxy: Option<crate::proxy::CallProxyKey>,
) {
    let palette = app.palette;
    let locale = app.locale;
    let said = if video {
        crate::i18n::gettext(
            locale,
            "This link joins a video call. Your microphone and camera turn on as you join.",
        )
    } else {
        crate::i18n::gettext(
            locale,
            "This link joins a voice call. Your microphone turns on as you join.",
        )
    };
    let heading = crate::i18n::gettext(locale, "Join the call?");
    let join = crate::i18n::gettext(locale, "Join");
    // Joining destroys nothing: the primary button, not the red one.
    let mut body: Vec<&str> = vec![&said];
    let around = proxy_skipped_by_calls(locale);
    if proxy.is_some() {
        body.push(&around);
    }
    showcase_question(ui, &palette, &heading, &body);
    if showcase_confirm_row_as(app, ui, &join, true, false) {
        app.actions.push(Action::JoinCallLink {
            token,
            video,
            proxy,
        });
    }
}

/// Asks before removing someone from a group.
fn confirm_remove_member(app: &mut App, ui: &mut egui::Ui, chat: &str, member: &str) {
    let palette = app.palette;
    let locale = app.locale;
    let name = app.display_name(member);
    let group = app
        .chat(chat)
        .map(|chat| app.chat_title(chat))
        .unwrap_or_default();
    let heading = crate::i18n::gettext(locale, "Remove from the group?");
    let body = crate::i18n::gettext(
        locale,
        "{name} will no longer receive messages from {group}. You can add them again later.",
    )
    .replace("{name}", &name)
    .replace("{group}", &group);
    showcase_question(ui, &palette, &heading, &[&body]);
    let remove = crate::i18n::gettext(locale, "Remove");
    if showcase_confirm_row(app, ui, &remove, true) {
        app.actions.push(Action::ChangeGroupMember {
            chat: chat.to_owned(),
            member: member.to_owned(),
            change: crate::group_admin::MemberChange::Remove,
        });
    }
}

fn confirm_leave_group(app: &mut App, ui: &mut egui::Ui, id: &str) {
    let chat = app.chat(id);
    let archived = chat.is_some_and(|chat| chat.archived);
    let channel = chat.is_some_and(crate::model::Chat::is_channel);
    let locale = app.locale;
    let question = if channel {
        crate::i18n::gettext(locale, "Leave this channel?")
    } else {
        crate::i18n::gettext(locale, "Leave this group?")
    };
    leave_group_showcase(app, ui, id, question.as_ref(), archived, channel);
}

/// The leave confirmation's foot: "Also archive" as a check box when the
/// chat is not archived yet, then Cancel and the red Leave at the right
/// edge. Two actions, never a third text-only button (WhatsApp asks the
/// same with a check box).
fn leave_group_choice(app: &mut App, ui: &mut egui::Ui, id: &str, archived: bool, channel: bool) {
    let palette = app.palette;
    let locale = app.locale;
    let key = egui::Id::unique(("leave-group-archive", id));
    let mut archive = !archived && ui.data(|data| data.get_temp(key).unwrap_or(false));
    if !archived {
        let label = if channel {
            crate::i18n::gettext(locale, "Also archive this channel")
        } else {
            crate::i18n::gettext(locale, "Also archive this group")
        };
        if widgets::check_row(ui, &palette, "leave-group-archive", &label, &mut archive) {
            ui.data_mut(|data| data.insert_temp(key, archive));
        }
        ui.add_space(16.0);
    }
    let leave = if channel {
        crate::i18n::gettext(locale, "Leave channel")
    } else {
        crate::i18n::gettext(locale, "Leave group")
    };
    let cancel = crate::i18n::gettext(locale, "Cancel");
    let press = widgets::dialog_footer(
        ui,
        &palette,
        Some(&cancel),
        Some((&leave, widgets::FooterAction::Danger)),
        true,
    );
    if press.cancel {
        app.actions.push(Action::CloseDialog);
    }
    if press.confirm {
        app.actions.push(Action::LeaveGroup {
            chat: id.to_owned(),
            archive,
        });
    }
}
/// The showcase's leave confirmation: the plain card's heading and
/// paragraph, then [`leave_group_choice`].
fn leave_group_showcase(
    app: &mut App,
    ui: &mut egui::Ui,
    id: &str,
    question: &str,
    archived: bool,
    channel: bool,
) {
    let palette = app.palette;
    let body = crate::i18n::gettext(
        app.locale,
        "You will not receive new messages. The local history stays on this computer.",
    );
    showcase_question(ui, &palette, question, &[&body]);
    leave_group_choice(app, ui, id, archived, channel);
}

fn pair_with_phone(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    title(
        ui,
        app,
        &crate::i18n::gettext(app.locale, "Link with a phone number"),
    );
    theme::paragraph(
        ui,
        crate::i18n::gettext(
            app.locale,
            "Enter the WhatsApp phone number with its country code. Do not include a plus sign or leading zero. You will get a code to enter on the phone.",
        ),
        theme::TextStyle::Secondary.font(),
        palette.secondary,
    );
    ui.add_space(4.0);
    let id = egui::Id::unique("pair-phone");
    let submit = ui.memory(|memory| memory.has_focus(id))
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
    let phone_label = crate::i18n::gettext(app.locale, "Phone");
    let empty = app.pair_phone.is_empty();
    let field = widgets::form_field(
        ui,
        &palette,
        widgets::Field {
            label: phone_label.as_ref(),
            icon: Some(Icon::Phone),
            ..widgets::Field::default()
        },
        egui::TextEdit::singleline(&mut app.pair_phone).id(id),
        None,
    );
    widgets::form_field_empty(ui, &field, empty);
    if !field.has_focus() && empty {
        field.request_focus();
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let ready = app.pair_phone.chars().filter(char::is_ascii_digit).count() >= 7;
            // Stay the main action, but look and read as unavailable until
            // the number is long enough.
            let hint = crate::i18n::gettext(
                app.locale,
                "Enter the whole number, starting with the country code",
            );
            let get_code = ui
                .add_enabled_ui(ready, |ui| {
                    widgets::text_pill(
                        ui,
                        &palette,
                        &crate::i18n::gettext(app.locale, "Get a code"),
                        true,
                    )
                    .on_disabled_hover_text(hint)
                })
                .inner;
            if (get_code.clicked() || submit) && ready {
                app.actions
                    .push(Action::PairWithPhone(app.pair_phone.clone()));
            }
            if widgets::text_pill(
                ui,
                &palette,
                &crate::i18n::gettext(app.locale, "Cancel"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
}

/// The showcase's "New contact", as WhatsApp Web's: underlined fields with
/// a leading icon on the first, the surname lined up under it, a phone row
/// (country selector and digits), a switch row and a round confirm. The
/// "Message" pill messages the number without saving it.
pub(super) fn new_contact_showcase(app: &mut App, ui: &mut egui::Ui, in_panel: bool) {
    use super::widgets::{Field, form_field, form_field_empty};
    use crate::countries;
    let palette = app.palette;
    if !in_panel {
        title(ui, app, &crate::i18n::gettext(app.locale, "New contact"));
        ui.add_space(16.0);
    }
    let popup_id = egui::Id::unique("new-contact-country");
    #[cfg(any(test, feature = "demo"))]
    if std::mem::take(&mut app.open_country_menu) {
        egui::Popup::open_id(ui.ctx(), popup_id);
    }
    let popup_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    if !popup_open {
        app.new_contact_country_search.clear();
        ui.data_mut(|data| data.remove::<bool>(popup_id.with("seen")));
    }
    let format = egui::TextFormat::simple(theme::TextStyle::BodyLarge.font(), palette.text);
    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| {
        crate::bidi::layout_field(ui, text.as_str(), &format)
    };
    let first_label = crate::i18n::gettext(app.locale, "First name");
    let first_empty = app.new_contact_name.is_empty();
    let first_align = if crate::bidi::base_rtl(&app.new_contact_name) {
        Align::RIGHT
    } else {
        Align::LEFT
    };
    let first_field = form_field(
        ui,
        &palette,
        Field {
            label: first_label.as_ref(),
            icon: Some(Icon::User),
            ..Field::default()
        },
        egui::TextEdit::singleline(&mut app.new_contact_name)
            .id(egui::Id::unique("new-contact-first"))
            .align(egui::Align2([first_align, egui::Align::TOP]))
            .layouter(&mut layouter),
        None,
    );
    form_field_empty(ui, &first_field, first_empty);
    if !first_field.has_focus()
        && first_empty
        && !popup_open
        && ui.memory(|memory| memory.focused().is_none())
    {
        first_field.request_focus();
    }
    ui.add_space(super::widgets::FIELD_GAP);
    let last_label = crate::i18n::gettext(app.locale, "Surname");
    let last_empty = app.new_contact_last.is_empty();
    let last_align = if crate::bidi::base_rtl(&app.new_contact_last) {
        Align::RIGHT
    } else {
        Align::LEFT
    };
    // No icon of its own: the surname, and the phone row, line up under the
    // first name.
    let indent = super::widgets::FIELD_ICON + super::widgets::FIELD_ICON_GAP;
    let last_field = ui
        .horizontal(|ui| {
            ui.add_space(indent);
            ui.vertical(|ui| {
                let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| {
                    crate::bidi::layout_field(ui, text.as_str(), &format)
                };
                form_field(
                    ui,
                    &palette,
                    Field {
                        label: last_label.as_ref(),
                        ..Field::default()
                    },
                    egui::TextEdit::singleline(&mut app.new_contact_last)
                        .id(egui::Id::unique("new-contact-last"))
                        .align(egui::Align2([last_align, egui::Align::TOP]))
                        .layouter(&mut layouter),
                    None,
                )
            })
            .inner
        })
        .inner;
    form_field_empty(ui, &last_field, last_empty);
    ui.add_space(super::widgets::FIELD_GAP);

    // The phone row: the country, then the digits.
    let country = countries::lookup(app.new_contact_country);
    let phone_id = egui::Id::unique("new-contact-phone");
    let phone_label = crate::i18n::gettext(app.locale, "Phone");
    let phone_empty = app.new_contact_phone.is_empty();
    let valid = countries::valid(country, &countries::digits_only(&app.new_contact_phone));
    let phone_error = (app.new_contact_phone_touched && !valid)
        .then(|| crate::i18n::gettext(app.locale, "Enter a valid phone number"));
    // Icons need 3:1 against the column, so the red is pulled toward the text
    // colour only as far as that takes.
    let clear_color = theme::readable_on(palette.panel, palette.danger, palette.text, 3.0);
    let clear_tip = crate::i18n::gettext(app.locale, "Clear");
    let mut cleared = false;
    let (selector, phone_field) = ui
        .horizontal_top(|ui| {
            ui.add_space(indent);
            ui.spacing_mut().item_spacing.x = 12.0;
            let selector = widgets::field_selector(
                ui,
                &palette,
                &crate::i18n::gettext(app.locale, "Country"),
                &countries::flag(country.iso),
                &format!("+{}", country.ddi),
                COUNTRY_SELECTOR_WIDTH,
                popup_open,
            );
            let mut trailing = |ui: &mut egui::Ui| {
                if theme::icon_button_sized(
                    ui,
                    Icon::CircleX,
                    24.0,
                    16.0,
                    clear_color,
                    clear_color,
                    clear_tip.as_ref(),
                )
                .clicked()
                {
                    cleared = true;
                }
            };
            let phone_field = ui
                .vertical(|ui| {
                    form_field(
                        ui,
                        &palette,
                        Field {
                            label: phone_label.as_ref(),
                            error: phone_error.as_deref(),
                            trailing_width: if phone_empty { 0.0 } else { 24.0 },
                            ..Field::default()
                        },
                        egui::TextEdit::singleline(&mut app.new_contact_phone).id(phone_id),
                        if phone_empty {
                            None
                        } else {
                            Some(&mut trailing)
                        },
                    )
                })
                .inner;
            (selector, phone_field)
        })
        .inner;
    form_field_empty(ui, &phone_field, phone_empty);
    country_menu(app, &selector, popup_id, phone_id, ui.available_width());
    // Only digits are kept. A number pasted with its plus and calling code
    // moves the country instead.
    if let Some((pasted, rest)) = countries::from_paste(&app.new_contact_phone) {
        app.new_contact_country = pasted.iso;
        app.new_contact_phone = rest;
        ui.ctx().request_repaint();
    } else {
        let digits = countries::digits_only(&app.new_contact_phone);
        if digits != app.new_contact_phone {
            app.new_contact_phone = digits;
            ui.ctx().request_repaint();
        }
    }
    if cleared {
        app.new_contact_phone.clear();
        phone_field.request_focus();
    }
    let country = countries::lookup(app.new_contact_country);
    let digits = countries::digits_only(&app.new_contact_phone);
    let ready = countries::valid(country, &digits) && !app.new_contact_pending;
    let named = !app.new_contact_name.trim().is_empty() || !app.new_contact_last.trim().is_empty();
    let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
    let submitted =
        (phone_field.lost_focus() || first_field.lost_focus() || last_field.lost_focus()) && enter;
    // The number may complain once it was left (not for the country list) or
    // a save was tried.
    if (phone_field.lost_focus() && !selector.clicked() && !popup_open) || (submitted && !ready) {
        app.new_contact_phone_touched = true;
    }
    ui.add_space(super::widgets::FIELD_GAP);
    super::widgets::form_switch_row(
        ui,
        &palette,
        indent,
        &crate::i18n::gettext(app.locale, "Sync contact to phone"),
        named,
        &mut app.new_contact_to_phone,
    );
    let to_phone = Some(app.new_contact_to_phone);
    ui.add_space(24.0);
    let hint = if app.new_contact_pending {
        crate::i18n::gettext(app.locale, "Checking the number…")
    } else {
        crate::i18n::gettext(app.locale, "Enter a valid phone number")
    };
    let message = ui
        .add_enabled_ui(ready, |ui| {
            super::widgets::secondary_pill(
                ui,
                &palette,
                Some(Icon::MessageCircle),
                &crate::i18n::gettext(app.locale, "Message"),
            )
            .on_disabled_hover_text(hint.as_ref())
            .clicked()
        })
        .inner;
    ui.add_space(24.0);
    let mut save = false;
    ui.horizontal(|ui| {
        if app.new_contact_pending {
            theme::spinner(ui, 16.0, palette.accent);
            theme::text(
                ui,
                hint.as_ref(),
                theme::TextStyle::Caption.font(),
                palette.secondary,
            );
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            save = ui
                .add_enabled_ui(ready && named, |ui| {
                    super::widgets::confirm_button(
                        ui,
                        &palette,
                        &crate::i18n::gettext(app.locale, "Save contact"),
                    )
                    .on_disabled_hover_text(hint.as_ref())
                    .clicked()
                })
                .inner;
            if !in_panel {
                ui.add_space(8.0);
                if widgets::text_pill(
                    ui,
                    &palette,
                    &crate::i18n::gettext(app.locale, "Cancel"),
                    false,
                )
                .clicked()
                {
                    app.actions.push(Action::CloseDialog);
                }
            }
        });
    });
    if ready && (save || (submitted && named)) {
        app.actions.push(Action::NewContact {
            phone: countries::international(country, &digits),
            first: app.new_contact_name.trim().to_owned(),
            last: app.new_contact_last.trim().to_owned(),
            to_phone,
        });
    } else if ready && (message || submitted) {
        app.actions.push(Action::NewContact {
            phone: countries::international(country, &digits),
            first: String::new(),
            last: String::new(),
            to_phone: None,
        });
    }
}

/// Width of the country selector beside the number.
const COUNTRY_SELECTOR_WIDTH: f32 = 112.0;
/// Tallest the country list grows before it scrolls.
const COUNTRY_LIST_HEIGHT: f32 = 320.0;

/// The country list under the selector: a search, then the countries that
/// match, the chosen one marked. It closes on a click outside, on Escape and
/// on a choice, which sends the keyboard on to the number.
fn country_menu(
    app: &mut App,
    selector: &egui::Response,
    popup_id: egui::Id,
    phone_id: egui::Id,
    room: f32,
) {
    use crate::countries;
    let palette = app.palette;
    let width = room.clamp(240.0, 320.0);
    egui::Popup::menu(selector)
        .id(popup_id)
        .width(width)
        .frame(widgets::menu_frame(&palette))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let hint = crate::i18n::gettext(app.locale, "Search country");
            let search = widgets::search_field(
                ui,
                app.locale,
                &palette,
                popup_id.with("search"),
                &mut app.new_contact_country_search,
                hint.as_ref(),
                ui.available_width(),
            );
            let seen = popup_id.with("seen");
            if !ui.data(|data| data.get_temp::<bool>(seen)).unwrap_or(false) {
                search.request_focus();
                ui.data_mut(|data| data.insert_temp(seen, true));
            }
            ui.add_space(4.0);
            let found = countries::search(app.locale, &app.new_contact_country_search);
            if found.is_empty() {
                ui.add_space(8.0);
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "No country found"),
                    theme::TextStyle::Body.font(),
                    palette.secondary,
                );
                ui.add_space(8.0);
            }
            // Keep the list inside the window: what is left under the selector,
            // less the search field, the frame and a 16 margin.
            let list_height = (ui.ctx().content_rect().bottom() - ui.cursor().top() - 32.0)
                .clamp(96.0, COUNTRY_LIST_HEIGHT);
            let mut picked = None;
            egui::ScrollArea::vertical()
                .id_salt("new-contact-countries")
                .max_height(list_height)
                .auto_shrink([false, true])
                .show_rows(ui, 48.0, found.len(), |ui, range| {
                    for country in &found[range] {
                        let name = countries::name(app.locale, country.iso);
                        let native = (countries::fold(country.native) != countries::fold(&name))
                            .then_some(country.native);
                        let row = widgets::country_row(
                            ui,
                            &palette,
                            &countries::flag(country.iso),
                            &name,
                            native,
                            &format!("+{}", country.ddi),
                            country.iso == app.new_contact_country,
                        );
                        if row.clicked() {
                            picked = Some(country.iso);
                        }
                    }
                });
            if let Some(iso) = picked {
                app.new_contact_country = iso;
                app.new_contact_phone_touched = false;
                ui.memory_mut(|memory| memory.request_focus(phone_id));
                ui.close();
            }
        });
}

fn new_contact(app: &mut App, ui: &mut egui::Ui) {
    new_contact_showcase(app, ui, false);
}

/// The disappearing-message timer line, centred under a chat's photo with the
/// same timer icon as the chat list badge, and what it drew.
///
/// The row is measured and centred by hand: a nested centred container claims
/// the column's whole height in egui. The text is cut to what is left beside
/// the icon, so a long translation cannot widen the dialog, and the horizontal
/// item spacing is cleared because egui adds it on top of `gap`, which would
/// otherwise make the row wider than the budget it was measured against.
pub(super) fn disappearing_timer_row(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    text: &str,
) -> TimerRow {
    const ICON: f32 = 12.0;
    const GAP: f32 = 4.0;
    let font = theme::TextStyle::Caption.font();
    let line = super::widgets::line(
        ui,
        text,
        font,
        palette.secondary,
        (ui.available_width() - ICON - GAP).max(0.0),
        1,
    );
    let height = line.size().y;
    let mut drawn = TimerRow {
        text: text.to_owned(),
        rect: Rect::NOTHING,
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(((ui.available_width() - ICON - GAP - line.size().x) / 2.0).max(0.0));
        let (slot, _) = ui.allocate_exact_size(vec2(ICON, height), Sense::hover());
        let icon = Rect::from_center_size(slot.center(), vec2(ICON, ICON));
        theme::paint_icon(ui, Icon::Timer, icon, ICON, palette.secondary);
        ui.add_space(GAP);
        let (slot, _) = ui.allocate_exact_size(line.size(), Sense::hover());
        line.paint(ui, slot.min, palette.secondary);
        drawn.rect = icon.union(slot);
    });
    drawn
}

/// Where the disappearing-message timer row was drawn, for tests: what it
/// said and where it landed, and nothing at all when no row was drawn.
pub fn disappearing_timer_id() -> egui::Id {
    egui::Id::unique("disappearing-timer")
}

/// The timer row as drawn, for tests.
#[derive(Clone, Debug)]
pub struct TimerRow {
    pub text: String,
    pub rect: egui::Rect,
}

/// A filled button for a destructive action: the design system's
/// [`widgets::danger_pill`].
pub(super) fn danger_button(ui: &mut egui::Ui, app: &mut App, label: &str) -> egui::Response {
    widgets::danger_pill(ui, &app.palette, label)
}

#[cfg(test)]
mod tests {
    #[test]
    fn invite_emails_are_checked_before_an_email_opens() {
        use super::{email_addresses, invite_email_url};
        assert_eq!(
            email_addresses(" ana@example.com, bo+x@mail.example.org ;"),
            Some(vec![
                "ana@example.com".to_owned(),
                "bo+x@mail.example.org".to_owned()
            ])
        );
        for typed in [
            "",
            " , ",
            "ana",
            "ana@",
            "@example.com",
            "ana@example",
            "a b@example.com",
            "ana@example.com?bcc=x@example.com",
        ] {
            assert_eq!(email_addresses(typed), None, "{typed:?}");
        }
        let to = ["bo+x@example.com".to_owned()];
        let gmail = invite_email_url(true, &to, "Join us", "a & b").unwrap();
        assert!(
            gmail.starts_with("https://mail.google.com/mail/?"),
            "{gmail}"
        );
        assert!(gmail.contains("bo%2Bx%40example.com"), "{gmail}");
        assert!(
            gmail.contains("Join%20us") && gmail.contains("a%20%26%20b"),
            "{gmail}"
        );
        let mail = invite_email_url(false, &to, "Join us", "a & b").unwrap();
        assert!(
            mail.starts_with("mailto:bo+x@example.com?subject=Join%20us&"),
            "{mail}"
        );
    }

    /// An app over a temporary home the caller keeps alive for the test.
    fn forward_app() -> (tempfile::TempDir, crate::app::App) {
        let root = tempfile::tempdir().unwrap();
        let app = crate::app::App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        )
        .0;
        (root, app)
    }

    #[test]
    fn forward_search_reuses_unsaved_phone_titles() {
        let (_root, app) = forward_app();
        let chat = crate::model::Chat::new("5511999990000@s.whatsapp.net".into(), String::new());
        // An empty query matches without building the title.
        assert!(super::forward_matches(&app, &chat, "", ""));
        assert!(app.forward_titles.borrow().is_empty());
        // The first search builds the title once and keeps it.
        let title = super::forward_title(&app, &chat);
        assert!(!super::forward_matches(&app, &chat, &title, "alice"));
        assert_eq!(app.forward_titles.borrow()[&chat.id], app.chat_title(&chat));
        // The number alone still finds the chat.
        assert!(super::forward_matches(&app, &chat, &title, "5511"));
    }

    /// Frame cost of the forward dialog over an account the size of a busy
    /// phone: `cargo test --release forward_dialog_frame_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark"]
    fn forward_dialog_frame_cost() {
        use crate::model::{Chat, Dialog};
        let (_root, mut app) = forward_app();
        let named = 1500;
        for index in 0..named {
            let mut chat = Chat::new(
                format!("5527{index:09}@s.whatsapp.net"),
                format!("Contato Simões {index}"),
            );
            chat.last_activity = index;
            app.chats.push(chat);
        }
        // The two newest named chats, the rows the warm phase hovers and
        // selects between.
        let row_ids = [named - 1, named - 2].map(|index| format!("5527{index:09}@s.whatsapp.net"));
        // More unsaved numbers than util::phone can cache.
        for index in 0..5000 {
            app.chats.push(Chat::new(
                format!("55119{index:08}@s.whatsapp.net"),
                String::new(),
            ));
        }
        for index in 0..500 {
            let name = if index % 5 == 0 {
                String::new()
            } else {
                format!("Grupo 🚗 {index}")
            };
            let mut chat = Chat::new(format!("1203630{index:09}@g.us"), name);
            chat.participants = (0..256)
                .map(|member| format!("5511{:09}@s.whatsapp.net", index * 1000 + member))
                .collect();
            chat.last_activity = 2000 + index;
            app.chats.push(chat);
        }
        app.dialog = Some(Dialog::Forward {
            chat: "source".into(),
            messages: vec!["m".into()],
        });
        let ctx = egui::Context::default();
        for search in ["", "sim", "simo"] {
            app.forward_search = search.into();
            let mut times = Vec::new();
            while times.len() < 30 {
                // The warm search phase hovers the drawn rows and keeps one of
                // them selected every few frames, as a reader picking
                // recipients does.
                let mut events = Vec::new();
                if search == "simo" {
                    let id = &row_ids[times.len() % row_ids.len()];
                    let rect = ctx
                        .data(|data| {
                            data.get_temp::<egui::Rect>(egui::Id::unique(("forward-recipient", id)))
                        })
                        .expect("the hovered forward row is drawn");
                    events.push(egui::Event::PointerMoved(rect.center()));
                    if times.len() % 4 == 0 {
                        if times.len() % 8 == 0 {
                            app.forward_recipients.clear();
                        } else {
                            app.forward_recipients.push(row_ids[0].clone());
                        }
                    }
                }
                let start = std::time::Instant::now();
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1400.0, 900.0),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ui| super::show(&mut app, ui.ctx()),
                );
                output.textures_delta.clear();
                times.push(start.elapsed());
            }
            let first = times[0];
            times.sort();
            println!(
                "forward frame search={search:?} first={first:?} median={:?} min={:?} max={:?} ({} frames), {} cached titles",
                times[times.len() / 2],
                times[0],
                times.last().unwrap(),
                times.len(),
                app.forward_titles.borrow().len()
            );
        }
    }

    /// New chat's people come filtered by the search key worked out once per
    /// name, and sorted by it: case and accents neither hide nor reorder.
    #[test]
    fn new_chat_choices_match_and_sort_by_their_search_key() {
        let root = tempfile::tempdir().unwrap();
        let mut app = crate::app::App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        )
        .0;
        for (number, name) in [
            ("491500000001", "Zoe"),
            ("491500000002", "émile"),
            ("491500000003", "Ada"),
            ("491500000004", "Eva"),
        ] {
            let id = format!("{number}@s.whatsapp.net");
            app.contacts.insert(
                id.clone(),
                crate::model::Contact {
                    id,
                    full_name: Some(name.into()),
                    ..Default::default()
                },
            );
        }
        let names = |needle: &str| -> Vec<String> {
            super::contact_choices(&app, &crate::util::search_key(needle))
                .into_iter()
                .filter_map(|id| app.contacts[&id].full_name.clone())
                .collect()
        };
        assert_eq!(names(""), ["Ada", "émile", "Eva", "Zoe"]);
        assert_eq!(names("E"), ["émile", "Eva", "Zoe"]);
        assert_eq!(names("EMI"), ["émile"]);
        assert_eq!(names("4915000000"), ["Ada", "émile", "Eva", "Zoe"]);
    }

    #[test]
    fn forward_search_ignores_case_and_accents() {
        let (_root, app) = forward_app();
        let debora = crate::model::Chat::new("1@g.us".into(), "Débora".into());
        let decomposed = crate::model::Chat::new("2@g.us".into(), "De\u{301}bora".into());
        let ada = crate::model::Chat::new("5511999990000@s.whatsapp.net".into(), "Ada".into());
        for query in ["debora", "DÉB", "De\u{301}bora"] {
            let needle = crate::util::search_key(query);
            assert!(
                super::forward_matches(&app, &debora, &debora.name, &needle),
                "{query}"
            );
            assert!(
                super::forward_matches(&app, &decomposed, &decomposed.name, &needle),
                "{query}"
            );
        }
        let needle = crate::util::search_key("5511");
        assert!(super::forward_matches(&app, &ada, &ada.name, &needle));
        assert!(!super::forward_matches(
            &app,
            &ada,
            &ada.name,
            &crate::util::search_key("bob")
        ));
    }

    #[test]
    fn chinese_delete_body_is_neutral_for_one_or_multiple_selected_messages() {
        for count in [1, 2] {
            let body =
                super::deletion_body(crate::i18n::Locale::ChineseSimplified, false, Some(count));
            assert!(body.contains("手机和关联设备"), "{body}");
            assert!(body.contains("所选消息"), "{body}");
            assert!(!body.contains("这些消息"), "{body}");
        }
    }
    use crate::model::{Chat, ChatKind};
    use crate::theme;

    #[test]
    fn contact_choices_list_named_chats_and_contacts_once_without_locked_ones() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) = crate::app::App::headless(
            crate::paths::AppDirs::under(directory.path()),
            crate::settings::Settings::default(),
        );
        app.me = Some("490000000000@s.whatsapp.net".into());
        let ada = "491700000001@s.whatsapp.net";
        app.contacts.insert(
            ada.into(),
            crate::model::Contact {
                id: ada.into(),
                full_name: Some("Débora".into()),
                ..Default::default()
            },
        );
        let chat = "491700000003@s.whatsapp.net";
        app.chats.push(Chat::new(chat.into(), "Chat Name".into()));
        let mut locked = Chat::new("491700000002@s.whatsapp.net".into(), "Locked".into());
        locked.locked = true;
        app.chats.push(locked);
        let phone = "5511999999999@s.whatsapp.net";
        app.chats.push(Chat::new(phone.into(), String::new()));

        let search = |app: &crate::app::App, query: &str| {
            super::contact_choices(app, &crate::util::search_key(query))
        };
        assert_eq!(search(&app, ""), [phone, chat, ada]);
        assert_eq!(search(&app, "chat"), [chat]);
        assert_eq!(search(&app, "debora"), [ada]);
        assert_eq!(search(&app, "55119999"), [phone]);
        let italian = "393331234567@s.whatsapp.net";
        app.contacts.insert(
            italian.into(),
            crate::model::Contact {
                id: italian.into(),
                ..Default::default()
            },
        );
        assert_eq!(search(&app, "333 123"), [italian]);
        assert_eq!(search(&app, "333.123"), [italian]);
    }

    /// Frame cost of the member picker's contact list over a busy account:
    /// `cargo test --release contact_choices_frame_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark"]
    fn contact_choices_frame_cost() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) = crate::app::App::headless(
            crate::paths::AppDirs::under(directory.path()),
            crate::settings::Settings::default(),
        );
        for index in 0..3_000 {
            let id = format!("5527{index:09}@s.whatsapp.net");
            app.contacts.insert(
                id.clone(),
                crate::model::Contact {
                    id,
                    full_name: Some(format!("Contato Simões {index}")),
                    ..Default::default()
                },
            );
        }
        for index in 0..3_000 {
            app.chats.push(Chat::new(
                format!("55119{index:08}@s.whatsapp.net"),
                format!("Chat {index}"),
            ));
        }
        let mut times = Vec::new();
        for _ in 0..10 {
            let start = std::time::Instant::now();
            let choices = super::contact_choices(&app, "simo");
            std::hint::black_box(choices);
            times.push(start.elapsed());
        }
        eprintln!("contact choices frames: {times:?}");
    }

    /// The timer line stays inside the chat info dialog's own width whatever it
    /// has to say: a label longer than the dialog is cut, not laid out wider,
    /// and a short one is centred on it.
    #[test]
    fn the_timer_row_fits_the_dialog_however_long_its_label() {
        let width = 360.0_f32;
        for label in [
            "Disappearing messages: 24 hours",
            "Disappearing messages: 90 days",
            &"Disappearing messages: a translation far longer than any chat info dialog can be "
                .repeat(4),
        ] {
            let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 400.0));
            let ctx = egui::Context::default();
            let slot = std::cell::RefCell::new(None);
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(bounds),
                    ..Default::default()
                },
                |ui| {
                    let mut row_ui = egui::Ui::new(
                        ui.ctx().clone(),
                        egui::Id::unique("timer-row-test"),
                        egui::UiBuilder::new().max_rect(bounds),
                    );
                    *slot.borrow_mut() = Some(super::disappearing_timer_row(
                        &mut row_ui,
                        &theme::Palette::dark(),
                        label,
                    ));
                },
            );
            // Headless tests must apply font-atlas updates themselves.
            output.textures_delta.clear();
            let drawn = slot.into_inner().expect("a drawn row");
            assert!(
                drawn.rect.left() >= bounds.left() - 0.5,
                "{label:?}: {} starts left of the dialog",
                drawn.rect.left()
            );
            assert!(
                drawn.rect.right() <= bounds.right() + 0.5,
                "{label:?}: {} runs past the dialog",
                drawn.rect.right()
            );
            assert!(
                (drawn.rect.center().x - bounds.center().x).abs() < 1.0,
                "{label:?}: off centre by {}",
                drawn.rect.center().x - bounds.center().x
            );
        }
    }

    #[test]
    fn locked_chats_are_not_forward_destinations() {
        let mut chat = Chat::new("1@s.whatsapp.net".into(), "Ada".into());
        chat.locked = true;

        assert!(!super::forwardable(&chat));

        chat.locked = false;
        assert!(super::forwardable(&chat));

        chat.kind = ChatKind::Broadcast;
        assert!(!super::forwardable(&chat));
    }
}

#[cfg(test)]
mod deletion_count_tests {
    #[test]
    fn confirmation_counts_include_a_single_selected_message() {
        assert_eq!(
            super::selected_message_count(crate::i18n::Locale::English, 1),
            "1 selected message"
        );
        assert_eq!(
            super::selected_message_count(crate::i18n::Locale::English, 2),
            "2 selected messages"
        );
        for (count, expected) in [
            (1, "1 сообщение выбрано"),
            (2, "2 сообщения выбрано"),
            (5, "5 сообщений выбрано"),
        ] {
            assert_eq!(
                super::selected_message_count(crate::i18n::Locale::Russian, count),
                expected
            );
        }
    }
}

#[cfg(test)]
mod showcase_dialog_tests {
    use super::{KeyPart, clear_chat_subject, key_parts};
    use crate::app::App;
    use crate::model::{Chat, Contact};
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    fn app() -> App {
        let root = std::env::temp_dir().join(format!("zapfast-dialogs-{}", std::process::id()));
        App::headless(AppDirs::under(&root), Settings::default()).0
    }

    fn contact(id: &str, full: Option<&str>, push: Option<&str>) -> Contact {
        Contact {
            id: id.into(),
            full_name: full.map(Into::into),
            first_name: None,
            push_name: push.map(Into::into),
            saved: false,
        }
    }

    #[test]
    fn clear_chat_names_a_saved_contact_and_numbers_anyone_else() {
        let mut app = app();
        let saved = "393331234567@s.whatsapp.net";
        let unsaved = "441632960123@s.whatsapp.net";
        let group = "120363000000000001@g.us";
        let bare = "77777@lid";
        app.chats.push(Chat::new(saved.into(), "Ada L.".into()));
        app.chats.push(Chat::new(unsaved.into(), String::new()));
        app.chats.push(Chat::new(group.into(), "Book club".into()));
        app.chats.push(Chat::new(bare.into(), "Someone".into()));
        app.contacts
            .insert(saved.into(), contact(saved, Some("Ada Lovelace"), None));
        app.contacts
            .insert(unsaved.into(), contact(unsaved, None, Some("Grace")));
        app.contacts
            .insert(bare.into(), contact(bare, None, Some("Someone")));
        assert_eq!(
            clear_chat_subject(&app, saved).as_deref(),
            Some("Ada Lovelace")
        );
        assert_eq!(
            clear_chat_subject(&app, unsaved),
            Some(crate::util::phone("441632960123"))
        );
        assert_eq!(
            clear_chat_subject(&app, group).as_deref(),
            Some("Book club")
        );
        // No number to show: the title the chat list gives it.
        let chat = app.chat(bare).unwrap().clone();
        assert_eq!(clear_chat_subject(&app, bare), Some(app.chat_title(&chat)));
        assert_eq!(clear_chat_subject(&app, "nobody@s.whatsapp.net"), None);
    }

    #[test]
    fn clear_chat_keeps_a_long_name_or_number_whole() {
        let mut app = app();
        let long = "A name long enough to wrap across the dialog's title twice over";
        let id = "393331234567@s.whatsapp.net";
        app.chats.push(Chat::new(id.into(), String::new()));
        app.contacts
            .insert(id.into(), contact(id, Some(long), None));
        assert_eq!(clear_chat_subject(&app, id).as_deref(), Some(long));
        let number = "999999999999999";
        let id = format!("{number}@s.whatsapp.net");
        app.chats.push(Chat::new(id.clone(), number.into()));
        assert_eq!(
            clear_chat_subject(&app, &id),
            Some(crate::util::phone(number))
        );
    }

    fn keys(label: &str) -> Vec<String> {
        key_parts(label)
            .into_iter()
            .map(|part| match part {
                KeyPart::Key(key) => key,
                KeyPart::Or => "/".into(),
                KeyPart::Then => ",".into(),
            })
            .collect()
    }

    #[test]
    fn shortcut_keys_split_into_pills() {
        assert_eq!(keys("Ctrl++ / Ctrl+-"), ["Ctrl", "+", "/", "Ctrl", "-"]);
        assert_eq!(keys("? / Ctrl+/"), ["?", "/", "Ctrl", "/"]);
        assert_eq!(keys("Ctrl+Shift+[ / ]"), ["Ctrl", "Shift", "[", "/", "]"]);
        assert_eq!(keys("↑ / ↓, Enter"), ["↑", "/", "↓", ",", "Enter"]);
        assert_eq!(keys("Ctrl+1..9"), ["Ctrl", "1..9"]);
        assert_eq!(keys("Ctrl+,"), ["Ctrl", ","]);
    }

    #[test]
    fn every_shortcut_has_pills_and_no_loose_separator() {
        for (label, _) in crate::ui::keys::SHORTCUTS {
            let parts = key_parts(&crate::ui::keys::label(label));
            assert!(matches!(parts.first(), Some(KeyPart::Key(_))), "{label}");
            assert!(matches!(parts.last(), Some(KeyPart::Key(_))), "{label}");
            for pair in parts.windows(2) {
                assert!(
                    matches!(pair[0], KeyPart::Key(_)) || matches!(pair[1], KeyPart::Key(_)),
                    "{label}"
                );
            }
            for part in &parts {
                if let KeyPart::Key(key) = part {
                    assert!(!key.trim().is_empty(), "{label}");
                }
            }
        }
    }
}
