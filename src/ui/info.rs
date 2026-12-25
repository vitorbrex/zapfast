//! The info panel beside the open chat: a contact's, group's or channel's
//! picture, name and actions, its members, and the pictures, videos,
//! documents and links shared in it. It takes a column at the right, and
//! the conversation narrows beside it; when the chat list leaves too little
//! room, the list steps aside. In the narrow window mode it is a page of its
//! own over the chat, with Back.

pub mod business;

use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2};
use egui::{pos2, vec2};

use crate::app::{App, InfoFocus};
use crate::model::{Action, ChatMedia, Content, Dialog, InfoView, MediaTab, Message};
use crate::theme::{self, Icon};

use super::focus::{Stop, TabStop};
use super::pane::{self, Docking};
use super::widgets;

/// The panel's side margin.
const MARGIN: f32 = 14.0;
/// Space between the cells of the picture grid and strip.
const GAP: f32 = 4.0;
/// A document or link row.
const ROW_HEIGHT: f32 = 60.0;
/// The panel's Tab stops after its close button, in reading order: the
/// group photo, the rename pencil, the name editor's check, the action
/// buttons, the media row, the group's permissions row, Add members, the
/// invite link's buttons, the members' View all, the description's Read
/// more, the Members page's search field, the media view's tabs (or the
/// permission switches), Leave, and Try again; a person's groups in common
/// come last, one stop per row, then their View all.
const PHOTO_STOP: u8 = 0;
const PENCIL_STOP: u8 = 1;
const NAME_CHECK_STOP: u8 = 2;
const ACTION_STOP: u8 = 3;
/// Distance from a padded block's left edge to the axis of a member's avatar:
/// the 48 px avatar starts on the margin, like the dividers and thumbnails.
const MEMBER_AXIS: f32 = 24.0;
/// Distance from the left edge of a padded block to a member's name: the
/// avatar's edge plus 16.
const MEMBER_TEXT: f32 = 64.0;
/// The icon and text columns of a list row, from the panel's edge. They are the
/// members' own: icons share the avatars' axis and labels the names' left
/// edge, so the whole panel reads as two columns.
const LIST_AXIS: f32 = PAD + MEMBER_AXIS;
const LIST_TEXT: f32 = PAD + MEMBER_TEXT;
/// Height of the pinned footer of the media view.
const MEDIA_FOOTER: f32 = 72.0;
/// The list rows after the media row, in reading order.
const STARRED_STOP: u8 = 15;
const MUTE_STOP: u8 = 16;
const PIN_STOP: u8 = 17;
const ARCHIVE_STOP: u8 = 18;
const EXPORT_STOP: u8 = 19;
const CLEAR_STOP: u8 = 21;
const BLOCK_STOP: u8 = 22;
const DELETE_STOP: u8 = 23;

/// The widest the panel opens by itself; a drag may still go past it.
const INFO_PANE_WIDEST: f32 = 560.0;
/// The side padding of the panel's rows and text blocks.
const PAD: f32 = 24.0;
/// A list row's height, its icon, and the gap between icon and text.
const LIST_ROW: f32 = 60.0;
const LIST_ICON: f32 = 24.0;
/// A row chevron's centre, counted from the content edge. The drawn stroke is
/// 10 wide, so its tip ends on the edge the switches and counts end on.
const CHEVRON_FROM_END: f32 = 5.0;
/// The round action buttons under the name.
const DISC: f32 = 48.0;
/// The glyph in a disc: half its width, as the references draw it.
const DISC_ICON: f32 = 24.0;
/// The gap between the thumbnails of the media strip.
const STRIP_GAP: f32 = 8.0;
pub const MEDIA_ROW_STOP: u8 = 10;
const PERMISSIONS_STOP: u8 = 11;
const ADD_MEMBERS_STOP: u8 = 12;
const ADD_DESCRIPTION_STOP: u8 = 9;
const COPY_LINK_STOP: u8 = 13;
const RESET_LINK_STOP: u8 = 14;
const VIEW_MEMBERS_STOP: u8 = 15;
const READ_MORE_STOP: u8 = 16;
const MEMBER_SEARCH_STOP: u8 = 17;
const TAB_STOP: u8 = 20;
const LEAVE_STOP: u8 = 30;
const RETRY_STOP: u8 = 31;
const TIMER_STOP: u8 = 32;
const THEME_STOP: u8 = 33;
const INVITE_LINK_STOP: u8 = 24;
const INVITE_EMAIL_STOP: u8 = 25;
const SEARCH_MEMBERS_STOP: u8 = 26;
const SEND_LINK_STOP: u8 = 27;
const GROUPS_STOP: u8 = 40;
/// The members the overview lists before View all opens the Members page.
const MEMBERS_SHOWN: usize = 10;
/// The groups in common the overview lists before View all shows the rest.
const COMMON_GROUPS_SHOWN: usize = 5;
/// The lines of a group's description shown before Read more.
const DESCRIPTION_LINES: usize = 6;
/// A member's or a group in common's row.
const MEMBER_ROW: f32 = 64.0;
/// A row of the groups in common.
const GROUP_ROW: f32 = 68.0;

/// The media view's title, and the overview row that opens it.
fn media_title(app: &App) -> String {
    crate::i18n::gettext(app.locale, "Media, links and docs").into_owned()
}

/// The texture name a listed picture's preview is drawn under: the panel's
/// own, so freeing it when the panel closes leaves the bubbles' alone.
pub(crate) fn thumbnail_uri(chat: &str, id: &str) -> String {
    format!(
        "bytes://info-{}-{}",
        chat.chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>(),
        id
    )
}

/// Frees the pictures the panel no longer lists. Called on every frame,
/// the lock and login screens included, so a closed panel's pictures do
/// not wait for the chats to be drawn again.
pub fn release_thumbnails(app: &mut App, ctx: &egui::Context) {
    for uri in std::mem::take(&mut app.info_released) {
        app.info_textures.remove(&uri);
        crate::image_cache::forget(ctx, &uri);
    }
}

/// The window share of the WDS poll panel: 568 of 1268 px.
const POLL_PANE_SHARE: f32 = 568.0 / 1268.0;

/// The conversation beside the poll panel keeps room for the 336 px poll
/// bubble and its margins, so its options never break mid-word.
const POLL_CONVERSATION_MIN: f32 = 420.0;

/// Docks the panel when there is room, before the conversation is laid out.
/// Otherwise returns the conversation's rect for [`show_overlay`], drawn
/// after the conversation so it lies on top.
pub fn show(app: &mut App, ui: &mut egui::Ui) -> Option<Rect> {
    if !app.info_visible() {
        ui.ctx().data_mut(|data| data.remove::<bool>(docked_id()));
        // The thumbnails go with the panel, not with the resident window.
        for uri in std::mem::take(&mut app.info_textures) {
            crate::image_cache::forget(ui.ctx(), &uri);
        }
        return None;
    }
    // A narrow window shows the panel as a page of its own over the chat.
    if super::narrow(ui.ctx()) {
        return Some(ui.available_rect_before_wrap());
    }
    // Otherwise it takes a column beside the conversation, which narrows.
    // WDS: a poll's votes take ~45% of the window (568 of 1268 in the
    // reference, `enquete-wds.md` §3); that width is not the one saved.
    let poll = app
        .info
        .as_ref()
        .is_some_and(|info| info.view == InfoView::PollResults);
    let wanted = if poll {
        (ui.ctx().content_rect().width() * POLL_PANE_SHARE).max(app.settings.info_pane_width)
    } else if app.settings.info_pane_width == crate::settings::INFO_PANE_WIDTH {
        // Nobody dragged it: half of what is left beside the chat list, so the
        // rows breathe on a wide window and the conversation keeps its half.
        (ui.available_width() * 0.5)
            .round()
            .clamp(crate::settings::INFO_PANE_WIDTH, INFO_PANE_WIDEST)
    } else {
        app.settings.info_pane_width
    };
    match pane::docked(
        app,
        ui,
        "chat-info-pane",
        wanted,
        pane::INFO_MIN,
        if poll {
            POLL_CONVERSATION_MIN
        } else {
            pane::INFO_CONVERSATION_MIN
        },
        |app, ui| contents(app, ui, false),
    ) {
        Docking::Docked { width, wanted } => {
            // Only a drag moves the edge off the width asked for.
            if !poll && (width - wanted).abs() > 1.0 {
                app.settings.info_pane_width = width;
                app.actions.push(Action::SettingsChanged);
            }
            ui.ctx()
                .data_mut(|data| data.insert_temp(docked_id(), true));
            None
        }
        Docking::Overlay(region) => Some(region),
    }
}

/// The panel as a page over the whole conversation in a narrow window.
pub fn show_overlay(app: &mut App, ctx: &egui::Context, region: Rect) {
    let width = region.width();
    pane::overlay(app, ctx, "chat-info-overlay", width, region, |app, ui| {
        contents(app, ui, true)
    });
    ctx.data_mut(|data| data.insert_temp(docked_id(), false));
}

/// Whether the panel was docked (`true`) or laid over the chat (`false`)
/// this frame, for interaction tests.
pub fn docked_id() -> egui::Id {
    egui::Id::unique("chat-info-docked")
}

/// The panel's contents. Over a narrow conversation (`overlay`) an item
/// that goes to a message closes the panel, so the message can be seen.
fn contents(app: &mut App, ui: &mut egui::Ui, overlay: bool) {
    let (chat, view) = match &app.info {
        Some(info) => (info.chat.clone(), info.view),
        None => return,
    };
    match view {
        InfoView::Overview => overview(app, ui, &chat, overlay),
        // A locked chat's media is never drawn: the overview shows instead.
        InfoView::Media(_) if !app.info_media_allowed() => {
            app.actions.push(Action::ShowInfo(InfoView::Overview));
            overview(app, ui, &chat, overlay);
        }
        InfoView::Media(tab) => media_view(app, ui, &chat, tab, overlay),
        // Only the group's admins see its permissions.
        InfoView::Permissions
            if !app
                .chat(&chat)
                .is_some_and(crate::model::Chat::can_manage_group) =>
        {
            app.actions.push(Action::ShowInfo(InfoView::Overview));
            overview(app, ui, &chat, overlay);
        }
        InfoView::Permissions => permissions_view(app, ui, &chat),
        InfoView::PollResults => poll_results_view(app, ui, &chat),
        InfoView::MessageInfo => {
            app.in_look(Some(chat.clone()), |app| message_info_view(app, ui, &chat));
        }
        // A group we left, or a chat that is no group, has no members page.
        InfoView::Members
            if !app
                .chat(&chat)
                .is_some_and(|row| row.is_group() && !row.left && !row.participants.is_empty()) =>
        {
            app.actions.push(Action::ShowInfo(InfoView::Overview));
            overview(app, ui, &chat, overlay);
        }
        InfoView::Members => members_view(app, ui, &chat),
        InfoView::InviteLink
            if !app
                .chat(&chat)
                .is_some_and(crate::model::Chat::can_share_invite_link) =>
        {
            app.actions.push(Action::ShowInfo(InfoView::Overview));
            overview(app, ui, &chat, overlay);
        }
        InfoView::InviteLink => invite_link_view(app, ui, &chat),
        InfoView::ChatTheme => {
            // The same screens as the general themes; what they change goes
            // to this conversation alone.
            let before = app.actions.len();
            app.in_look(Some(chat.clone()), |app| {
                super::wallpaper::show_in_panel(app, ui);
            });
            let changed = app.actions.split_off(before);
            app.actions
                .extend(changed.into_iter().map(|action| action.for_chat(&chat)));
        }
    }
}

/// A poll's votes in the panel, with the pane header's X to close it
/// (`enquete-wds.md` §3).
fn message_info_view(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let Some(id) = app.info_message.clone() else {
        app.actions.push(Action::CloseInfo);
        return;
    };
    let close = crate::i18n::gettext(app.locale, "Close");
    let title = crate::i18n::gettext(app.locale, "Message info");
    let focus = app.info_focus == Some(InfoFocus::Back);
    if focus {
        app.info_focus = None;
    }
    header(app, ui, Icon::X, &close, &title, Action::CloseInfo, focus);
    super::message_info::show(app, ui, chat, &id);
}

fn poll_results_view(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let Some(id) = app.info_poll.clone() else {
        app.actions.push(Action::CloseInfo);
        return;
    };
    let locale = app.locale;
    let close = crate::i18n::gettext(locale, "Close");
    let title = crate::i18n::gettext(locale, "Poll results");
    let focus = app.info_focus == Some(InfoFocus::Back);
    if focus {
        app.info_focus = None;
    }
    header(app, ui, Icon::X, &close, &title, Action::CloseInfo, focus);
    super::polls::showcase_results_body(app, ui, chat, &id);
}

/// The pane-style header: a button at the left, then the title. `focus`
/// says whether the keyboard moves to the button this frame.
pub(super) fn header(
    app: &mut App,
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    title: &str,
    action: Action,
    focus: bool,
) {
    header_with(app, ui, (icon, label), title, action, focus, None);
}

/// [`header`] with a button at the right: its icon, label and what it does.
pub(super) fn header_with(
    app: &mut App,
    ui: &mut egui::Ui,
    (icon, label): (Icon, &str),
    title: &str,
    action: Action,
    focus: bool,
    trailing: Option<(Icon, String, Vec<Action>)>,
) {
    let palette = app.palette;
    let top = ui.cursor().top();
    let frame = Frame::new()
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            let room = pane::caption_header(ui, vec2(14.0, 8.0));
            ui.horizontal(|ui| {
                ui.set_min_height(super::conversation::HEADER_ROW);
                ui.add_space(room.left);
                let button =
                    theme::icon_button(ui, icon, 20.0, palette.secondary, palette.text, label)
                        .tab_stop(Stop::InfoClose);
                if focus {
                    button.request_focus();
                }
                if button.clicked() {
                    app.actions.push(action);
                }
                ui.add_space(6.0);
                theme::text(ui, title, theme::semibold(16.0), palette.text);
                if let Some((glyph, label, actions)) = trailing {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(room.right);
                        if theme::icon_button(
                            ui,
                            glyph,
                            20.0,
                            palette.secondary,
                            palette.text,
                            &label,
                        )
                        .clicked()
                        {
                            app.actions.extend(actions);
                        }
                    });
                }
            });
        })
        .response
        .rect;
    // The edge is the chat header's beside it, whichever of the two would be
    // taller on its own: their rows differ by a few points with some fonts.
    let chat_header = ui
        .ctx()
        .data(|data| data.get_temp::<Rect>(super::conversation::header_rect_id()));
    let bottom = chat_header
        .filter(|chat| (chat.top() - top).abs() < 1.0)
        .map_or(frame.bottom(), |chat| chat.bottom());
    ui.ctx()
        .data_mut(|data| data.insert_temp(header_edge_id(), bottom));
    let short = bottom - ui.cursor().top();
    if short > 0.0 {
        ui.add_space(short);
    }
    // A vibrant chat header has no edge (its messages scroll on under it),
    // so this one draws none either. Otherwise its hairline sits inside the
    // header, as the chat header's does, so the two meet in one line at
    // every display scale.
    if !palette.vibrant() {
        ui.painter().rect_filled(
            Rect::from_x_y_ranges(ui.max_rect().x_range(), (bottom - 1.0)..=bottom),
            0.0,
            palette.outline,
        );
    }
}

/// Where the pane header's edge was last drawn, for layout tests.
pub(crate) fn header_edge_id() -> egui::Id {
    egui::Id::unique("info-header-edge")
}

/// What the overview shows of the chat, read once per frame from the chat
/// list without copying its member list.
struct Shown {
    id: String,
    /// The name the chat list shows.
    name: String,
    /// The group's subject as the phone named it, for the rename editor.
    subject: String,
    subject_known: bool,
    has_chat: bool,
    group: bool,
    channel: bool,
    phone: Option<String>,
    members: usize,
    can_leave: bool,
    can_edit_info: bool,
    can_add: bool,
    can_share_link: bool,
    can_manage: bool,
    muted_until: Option<i64>,
    muted: bool,
    pinned: bool,
    archived: bool,
    /// A locked chat cannot be exported.
    locked: bool,
    /// A chat we have left. It stays readable but takes no new settings.
    left: bool,
    /// A group's description, when it has one.
    description: Option<String>,
    /// The disappearing-message timer line, when the timer is known.
    timer: Option<String>,
    timer_seconds: Option<u32>,
}

impl Shown {
    fn of(app: &App, id: &str) -> Self {
        // Group members may not have an existing chat.
        let fallback;
        let (chat, has_chat) = match app.chat(id) {
            Some(chat) => (chat, true),
            None => {
                fallback = crate::model::Chat::new(id.to_owned(), app.display_name(id));
                (&fallback, false)
            }
        };
        let ours = app.our_ids();
        Self {
            id: chat.id.clone(),
            name: app.chat_title(chat),
            subject: chat.name.clone(),
            subject_known: chat.group_subject_known,
            has_chat,
            group: chat.is_group(),
            channel: chat.is_channel(),
            phone: chat.phone().map(str::to_owned),
            members: chat.participants.len(),
            can_leave: chat.can_leave(&ours),
            can_edit_info: chat.can_edit_info(),
            can_add: chat.can_add_members(),
            can_share_link: chat.can_share_invite_link(),
            can_manage: chat.can_manage_group(),
            muted_until: chat.muted_until,
            muted: chat.muted(crate::util::now()),
            pinned: chat.pinned,
            archived: chat.archived,
            locked: chat.locked,
            left: chat.left,
            description: chat
                .group_description
                .clone()
                .filter(|text| chat.is_group() && !text.trim().is_empty()),
            timer: crate::util::disappearing_line(app.locale, chat.ephemeral_expiration),
            timer_seconds: chat.ephemeral_expiration,
        }
    }
}

/// The chat's picture, name, details, actions and members.
fn overview(app: &mut App, ui: &mut egui::Ui, id: &str, overlay: bool) {
    let shown = Shown::of(app, id);
    let is_announcements = app
        .chat(id)
        .is_some_and(|chat| app.is_community_announcements(chat));
    let title = if is_announcements {
        crate::i18n::gettext(app.locale, "Community info")
    } else if shown.group {
        crate::i18n::gettext(app.locale, "Group info")
    } else if shown.channel {
        crate::i18n::gettext(app.locale, "Channel info")
    } else {
        crate::i18n::gettext(app.locale, "Contact info")
    };
    // As a page of its own, the panel goes back to the chat it covers.
    let (icon, close) = if overlay {
        (Icon::ChevronLeft, crate::i18n::gettext(app.locale, "Back"))
    } else {
        (Icon::X, crate::i18n::gettext(app.locale, "Close"))
    };
    // Opened from a group's members, the person goes back to that group.
    let from_group = app.info_from.is_some();
    let (icon, close, leave) = if from_group {
        (
            Icon::ChevronLeft,
            crate::i18n::gettext(app.locale, "Back"),
            Action::BackToGroup,
        )
    } else {
        (icon, close, Action::CloseInfo)
    };
    // A saved contact is edited from the header, as the reference does.
    let edit = (shown.phone.is_some()
        && app.me.as_deref() != Some(id)
        && is_saved(app, id)
        && app.contact_edit.is_none())
    .then(|| {
        (
            Icon::Pencil,
            crate::i18n::gettext(app.locale, "Edit contact").into_owned(),
            vec![Action::EditContact {
                id: id.to_owned(),
                name: shown.name.trim_start_matches('~').to_owned(),
            }],
        )
    });
    header_with(app, ui, (icon, &close), &title, leave, false, edit);
    // The bar floats over the side padding. A lane of its own would push the
    // centred photo, the buttons, and the dividers off the pane's axis.
    ui.spacing_mut().scroll.floating_allocated_width = 0.0;
    egui::ScrollArea::vertical()
        .id_salt(("chat-info", id))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Rows reach both edges for their hover; text blocks pad
            // themselves with `padded`.
            ui.spacing_mut().item_spacing.y = 0.0;
            let cover = (!shown.group && !shown.channel)
                .then(|| app.business.get(id)?.cover.clone())
                .flatten();
            if let Some(cover) = cover {
                business::cover(app, ui, &cover, PHOTO);
            } else {
                ui.add_space(16.0);
            }
            identity(app, ui, &shown, overlay);
            ui.add_space(8.0);
        });
}

/// A block of the panel inset by the side padding.
fn padded<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .inner_margin(Margin::symmetric(PAD as i8, 0))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            add(ui)
        })
        .inner
}

/// A thin line between the panel's sections, inset by the side padding, with
/// 8 above and below.
fn divider(ui: &mut egui::Ui, palette: &theme::Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 17.0), Sense::hover());
    let y = (rect.top() + 8.0).round() + 0.5;
    ui.painter().hline(
        (rect.left() + PAD)..=(rect.right() - PAD),
        y,
        Stroke::new(1.0, palette.outline),
    );
}

/// How a list row looks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Normal,
    /// Red text and icon: clearing, blocking, deleting, leaving.
    Danger,
    /// Not a control, but read as normal text: it only tells something.
    Plain,
}

/// One list row: an icon in a fixed column, the label, and an optional text
/// at the end. The hover fills the row from edge to edge. The caller paints
/// anything else (a switch) over the row's end.
#[allow(clippy::too_many_arguments)]
fn list_row(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    icon: Icon,
    label: &str,
    tone: Tone,
    enabled: bool,
    trailing: Option<&str>,
    stop: u8,
) -> (Rect, egui::Response) {
    list_row_with(
        ui, palette, icon, label, None, tone, enabled, trailing, false, stop,
    )
}

/// A list row with a second, smaller line under its label (a state, or what
/// the row means).
#[allow(clippy::too_many_arguments)]
fn list_row_with(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    icon: Icon,
    label: &str,
    subtitle: Option<&str>,
    tone: Tone,
    enabled: bool,
    trailing: Option<&str>,
    chevron: bool,
    stop: u8,
) -> (Rect, egui::Response) {
    // A subtitle that wraps to two lines needs more than the standard row.
    let height = subtitle.map_or(LIST_ROW, |text| {
        let width =
            (ui.available_width() - LIST_TEXT - PAD - trailing.map_or(0.0, |_| 80.0)).max(20.0);
        let second = widgets::line(ui, text, theme::regular(13.0), palette.secondary, width, 2);
        LIST_ROW.max(second.size().y + 19.0 + 2.0 + 16.0)
    });
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), height),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let response = if enabled {
        response.tab_stop(Stop::InfoControl(stop))
    } else {
        response
    };
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, 0.0);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    paint_row(
        ui, palette, rect, &response, icon, label, subtitle, tone, enabled, trailing, chevron,
    );
    (
        rect,
        if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn paint_row(
    ui: &egui::Ui,
    palette: &theme::Palette,
    rect: Rect,
    response: &egui::Response,
    icon: Icon,
    label: &str,
    subtitle: Option<&str>,
    tone: Tone,
    enabled: bool,
    trailing: Option<&str>,
    chevron: bool,
) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    if enabled && response.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
    }
    let (ink, icon_ink) = match (tone, enabled) {
        (Tone::Plain, _) => (palette.text, palette.secondary),
        (_, false) => (palette.dim, palette.dim),
        (Tone::Danger, true) => (palette.danger, palette.danger),
        (Tone::Normal, true) => (palette.text, palette.secondary),
    };
    // The icon starts on the margin, like the dividers and the thumbnails.
    let column = Rect::from_min_size(
        pos2(
            rect.left() + LIST_AXIS - LIST_ICON / 2.0,
            rect.center().y - LIST_ICON / 2.0,
        ),
        Vec2::splat(LIST_ICON),
    );
    theme::paint_icon(ui, icon, column, LIST_ICON, icon_ink);
    let mut right = rect.right() - PAD;
    if chevron {
        // The chevron says the row leads to another view, and the label stops
        // short of it.
        let at = Rect::from_center_size(
            pos2(rect.right() - PAD - CHEVRON_FROM_END, rect.center().y),
            Vec2::splat(18.0),
        );
        theme::paint_icon(ui, Icon::ChevronRight, at, 20.0, palette.dim);
        right = at.left() - 8.0;
    }
    if let Some(text) = trailing {
        let galley =
            ui.painter()
                .layout_no_wrap(text.to_owned(), theme::regular(14.0), palette.secondary);
        let at = pos2(
            right - galley.size().x,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(at, galley.clone(), palette.secondary);
        right = at.x - 8.0;
    }
    let left = rect.left() + LIST_TEXT;
    let line = widgets::line(
        ui,
        label,
        theme::regular(16.0),
        ink,
        (right - left).max(20.0),
        1,
    );
    let second = subtitle.map(|text| {
        widgets::line(
            ui,
            text,
            theme::regular(13.0),
            palette.secondary,
            (right - left).max(20.0),
            2,
        )
    });
    // The label's capitals through the last baseline are centred on the row,
    // so the text sits level with its icon whatever the font's own box is.
    let (cap_top, baseline) = widgets::section::cap_span(ui, theme::regular(16.0));
    let sub_font = theme::regular(13.0);
    let sub_baseline = second.as_ref().map(|s| {
        let last = widgets::section::cap_span(ui, sub_font.clone()).1;
        let one = ui.fonts_mut(|fonts| fonts.row_height(&sub_font));
        s.size().y - one + last
    });
    let (top, sub_top) = widgets::section::block_tops(
        rect.center().y,
        (line.size().y, cap_top, baseline),
        sub_baseline,
        2.0,
    );
    line.paint(ui, pos2(left, top), ink);
    if let Some(second) = second {
        let ink = if enabled {
            palette.secondary
        } else {
            palette.dim
        };
        second.paint(ui, pos2(left, sub_top), ink);
    }
}

/// What the header says under a contact's name: someone typing comes first,
/// then being online, then when they were last seen. Only typing is coloured,
/// as in the chat header; being online shows as a green dot beside the word.
fn contact_status(app: &App, id: &str) -> Option<(String, Color32, bool)> {
    let palette = app.palette;
    if let Some((_, _, activity)) = app.typing_in(id).first() {
        let text = if *activity == crate::model::ChatActivity::RecordingAudio {
            crate::i18n::gettext(app.locale, "recording audio…")
        } else {
            crate::i18n::gettext(app.locale, "typing…")
        };
        return Some((text.into_owned(), palette.accent, false));
    }
    let presence = app.presence.get(id)?;
    if presence.online {
        return Some(("online".to_owned(), palette.secondary, true));
    }
    let text = crate::util::last_seen(app.locale, presence.last_seen?);
    (!text.is_empty()).then_some((text, palette.secondary, false))
}

/// A status line centred on the panel's axis. The dot of someone online and
/// the word are centred together, as the disappearing messages line is with
/// its icon.
fn status_line(ui: &mut egui::Ui, palette: &theme::Palette, text: &str, color: Color32, dot: bool) {
    const DOT: f32 = 8.0;
    const GAP: f32 = 6.0;
    let line = widgets::line(
        ui,
        text,
        theme::regular(12.5),
        color,
        ui.available_width(),
        1,
    );
    let lead = if dot { DOT + GAP } else { 0.0 };
    let size = line.size();
    let (rect, _) = ui.allocate_exact_size(vec2(size.x + lead, size.y), Sense::hover());
    if dot {
        let center = pos2(rect.left() + DOT / 2.0, rect.center().y);
        ui.painter()
            .circle_filled(center, DOT / 2.0, palette.brand());
    }
    line.paint(ui, pos2(rect.left() + lead, rect.top()), color);
}

/// Opens a profile picture in the image viewer. It belongs to no message, so
/// the viewer has no album of a chat to browse from it.
fn view_photo(picture: &std::path::Path) -> Action {
    Action::PreviewImage {
        path: picture.to_path_buf(),
        chat: String::new(),
        message: String::new(),
        card: None,
    }
}

/// The panel's profile picture: up to a portrait size.
const PHOTO: f32 = 120.0;

/// The picture, name, details, actions and members, top to bottom.
fn identity(app: &mut App, ui: &mut egui::Ui, shown: &Shown, overlay: bool) {
    let palette = app.palette;
    let locale = app.locale;
    let id = shown.id.as_str();
    let name = shown.name.as_str();
    let photo = PHOTO;
    let picture = app.avatar_full(id).or_else(|| app.avatar(id));
    let mine = app.me.as_deref() == Some(id);
    let editable = shown.phone.is_some() && !mine;
    // Saving or cancelling leaves the editor buffer checked out.
    let mut editing = app.contact_edit.take().filter(|_| editable);
    let mut saved = None;
    let mut cancelled = false;
    // A group's name and photo, when WhatsApp lets us change them. Nothing is
    // offered while a change is on its way.
    let saving = app.group_saving.contains(id);
    let group_editable = shown.can_edit_info && !saving;
    let mut renaming = app.group_name_edit.take().filter(|_| group_editable);
    let mut group_action = None;
    // A contact's header spaces its lines by hand: name, number and status are
    // one group, and the rows below stand apart from it.
    let contact_header = !shown.group;
    let business = (contact_header && !shown.channel)
        .then(|| app.business.get(id).cloned())
        .flatten();
    let status = if contact_header && !mine {
        contact_status(app, id)
    } else {
        None
    };
    ui.vertical_centered(|ui| {
        if contact_header {
            ui.spacing_mut().item_spacing.y = 0.0;
        }
        if business.as_ref().is_some_and(|b| b.cover.is_some()) {
            business::ring(ui, palette.panel, photo);
        }
        if group_editable {
            group_action = group_photo(app, ui, name, id, photo, picture.as_deref());
        } else if let Some(picture) = picture.as_deref() {
            let label = crate::i18n::gettext(app.locale, "View photo");
            if widgets::clickable_avatar(ui, &palette, name, id, photo, Some(picture), &label)
                .tab_stop(Stop::InfoControl(PHOTO_STOP))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(label.as_ref())
                .clicked()
            {
                app.actions.push(view_photo(picture));
            }
        } else {
            widgets::avatar(ui, &palette, name, id, photo, None);
        }
        ui.add_space(16.0);
        if let Some(draft) = renaming.as_mut() {
            match group_name_field(app, ui, draft) {
                Some(true) => {
                    let typed = draft.trim();
                    // An empty or unchanged name closes the editor and sends nothing.
                    group_action = Some(if typed.is_empty() || typed == shown.subject {
                        Action::CloseGroupName
                    } else {
                        Action::SetGroupName {
                            chat: id.to_owned(),
                            name: typed.to_owned(),
                        }
                    });
                }
                Some(false) => group_action = Some(Action::CloseGroupName),
                None => {}
            }
        } else if group_editable {
            let edit = crate::i18n::gettext(app.locale, "Edit group name");
            // The name is centred on the axis; the pencil hangs beside it.
            let (_, pencil) = widgets::centered_title_with_trailing(
                ui,
                name,
                theme::TextStyle::TitleDialog.font(),
                palette.text,
                theme::TextStyle::TitleDialog.line_height(),
                |ui| {
                    theme::icon_button(
                        ui,
                        Icon::Pencil,
                        15.0,
                        palette.secondary,
                        palette.text,
                        &edit,
                    )
                    .tab_stop(Stop::InfoControl(PENCIL_STOP))
                },
            );
            {
                ui.ctx()
                    .data_mut(|data| data.insert_temp(group_name_button_id(), pencil.rect));
                if pencil.clicked() {
                    // The field appears next frame; egui keeps a focus
                    // request that long.
                    ui.memory_mut(|memory| memory.request_focus(group_name_field_id()));
                    // An unnamed group starts empty rather than from its
                    // members' summary, the title `chat_title` falls back to.
                    let unnamed = shown.subject.trim().is_empty()
                        || (shown.subject == "Group" && !shown.subject_known);
                    group_action = Some(Action::EditGroupName(if unnamed {
                        String::new()
                    } else {
                        shown.subject.clone()
                    }));
                }
            }
        } else if let Some((first, last)) = editing.as_mut() {
            let mut submit = false;
            let mut cancel = false;
            // The design system's field: no box, a floating label, a line
            // that turns accent and 2 px thick with focus. The column is as
            // wide as the rows under it: the panel's margins on both sides.
            let width = (ui.available_width() - 2.0 * PAD).max(120.0);
            ui.allocate_ui_with_layout(
                vec2(width, 0.0),
                egui::Layout::top_down(Align::Min),
                |ui| {
                    let format = egui::TextFormat::simple(theme::regular(16.0), palette.text);
                    let first_label = crate::i18n::gettext(locale, "First name");
                    let last_label = crate::i18n::gettext(locale, "Surname");
                    let first_empty = first.is_empty();
                    let last_empty = last.is_empty();
                    let first_align = if crate::bidi::base_rtl(first) {
                        Align::RIGHT
                    } else {
                        Align::LEFT
                    };
                    let last_align = if crate::bidi::base_rtl(last) {
                        Align::RIGHT
                    } else {
                        Align::LEFT
                    };
                    let first_id = egui::Id::unique("contact-first");
                    let last_id = egui::Id::unique("contact-last");
                    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, width: f32| {
                        let focused = ui.memory(|memory| memory.has_focus(first_id));
                        name_field_galley(ui, text.as_str(), &format, width, focused)
                    };
                    let first_field = widgets::form_field(
                        ui,
                        &palette,
                        widgets::Field {
                            label: first_label.as_ref(),
                            ..widgets::Field::default()
                        },
                        egui::TextEdit::singleline(first)
                            .id(first_id)
                            .align(egui::Align2([first_align, egui::Align::TOP]))
                            .layouter(&mut layouter),
                        None,
                    );
                    widgets::form_field_empty(ui, &first_field, first_empty);
                    ui.add_space(8.0);
                    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, width: f32| {
                        let focused = ui.memory(|memory| memory.has_focus(last_id));
                        name_field_galley(ui, text.as_str(), &format, width, focused)
                    };
                    let save_label = crate::i18n::gettext(locale, "Save name (Enter)");
                    let cancel_label = crate::i18n::gettext(locale, "Cancel (Escape)");
                    // The same pair as the group name's editor, at the end of
                    // the last field's row: drawn right to left, the cross last.
                    let mut buttons = |ui: &mut egui::Ui| {
                        if theme::icon_button(
                            ui,
                            Icon::X,
                            18.0,
                            palette.secondary,
                            palette.text,
                            &cancel_label,
                        )
                        .clicked()
                        {
                            cancel = true;
                        }
                        if theme::icon_button(
                            ui,
                            Icon::Check,
                            18.0,
                            palette.secondary,
                            palette.accent,
                            &save_label,
                        )
                        .tab_stop(Stop::InfoControl(NAME_CHECK_STOP))
                        .clicked()
                        {
                            submit = true;
                        }
                    };
                    let last_field = widgets::form_field(
                        ui,
                        &palette,
                        widgets::Field {
                            label: last_label.as_ref(),
                            trailing_width: 72.0,
                            ..widgets::Field::default()
                        },
                        egui::TextEdit::singleline(last)
                            .id(last_id)
                            .align(egui::Align2([last_align, egui::Align::TOP]))
                            .layouter(&mut layouter),
                        Some(&mut buttons),
                    );
                    widgets::form_field_empty(ui, &last_field, last_empty);
                    // The line keeps clear of the number under it.
                    ui.add_space(6.0);
                    if ui.memory(|memory| memory.focused().is_none()) {
                        first_field.request_focus();
                    }
                    if (first_field.lost_focus() || last_field.lost_focus())
                        && ui.input(|input| input.key_pressed(egui::Key::Enter))
                    {
                        submit = true;
                    }
                },
            );
            cancelled = cancel;
            if submit && !(first.trim().is_empty() && last.trim().is_empty()) {
                saved = Some((first.trim().to_owned(), last.trim().to_owned()));
            }
        } else {
            // A long name stops at the panel's margin, not at its edge.
            Frame::new()
                .inner_margin(Margin::symmetric(
                    if contact_header { PAD as i8 } else { 0 },
                    0,
                ))
                .show(ui, |ui| {
                    widgets::selectable_rich_text(
                        ui,
                        name,
                        theme::TextStyle::TitleDialog.font(),
                        palette.text,
                    );
                });
        }
        // A person with no saved name is titled by the number, which is not
        // said twice.
        let number_text = shown.phone.as_deref().map(crate::util::phone);
        if let Some((phone, number_text)) = shown
            .phone
            .as_ref()
            .zip(number_text)
            .filter(|(_, text)| text.as_str() != name.trim())
        {
            ui.add_space(4.0);
            // The number copies on a click, as WhatsApp Web offers it.
            let label = crate::i18n::gettext(locale, "Copy number");
            let font = theme::regular(16.0);
            let wide = ui
                .painter()
                .layout_no_wrap(number_text.to_string(), font.clone(), palette.secondary)
                .size();
            let (slot, _) = ui.allocate_exact_size(wide, Sense::hover());
            let number = widgets::copyable_text(
                ui,
                &palette,
                pos2(slot.left(), slot.center().y),
                ui.available_width(),
                &number_text,
                font,
                palette.secondary,
                &label,
            );
            if number.clicked() {
                app.actions.push(Action::CopyNumber(format!("+{phone}")));
            }
        }
        if saving {
            theme::text(
                ui,
                crate::i18n::gettext(app.locale, "Saving…"),
                theme::regular(12.5),
                palette.dim,
            );
        }
        if shown.group && shown.members > 0 {
            // "Group · N members", with the count in the brand colour.
            let template = crate::i18n::ngettext(
                app.locale,
                "Group · {} member",
                "Group · {} members",
                shown.members as u32,
            );
            let (before, after) = template.split_once("{}").unwrap_or((&template, ""));
            let font = theme::TextStyle::Body.font();
            let mut job = egui::text::LayoutJob::default();
            let plain = |color| egui::TextFormat::simple(font.clone(), color);
            job.append(before, 0.0, plain(palette.secondary));
            job.append(&shown.members.to_string(), 0.0, plain(palette.accent));
            job.append(after, 0.0, plain(palette.secondary));
            ui.add(egui::Label::new(job).selectable(false));
        }
        if let Some((text, color, dot)) = status {
            ui.add_space(4.0);
            status_line(ui, &palette, &text, color, dot);
        }
        if let Some(profile) = &business {
            business::summary(app, ui, profile);
        }
        // Keep a known timer visible even when the group's permissions make
        // it read-only. An editable chat with no known timer still offers the
        // choice without guessing "Off". Record the marker every frame so a
        // hidden row cannot leave the previous chat's value behind.
        let eligible = shown.has_chat && !shown.channel && !shown.left;
        let changeable = eligible && (!shown.group || shown.can_edit_info);
        let showable = eligible && (changeable || shown.timer.is_some());
        let label = shown.timer.clone().unwrap_or_else(|| {
            crate::i18n::gettext(app.locale, "Disappearing messages").into_owned()
        });
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                super::dialogs::disappearing_timer_id(),
                showable.then(|| super::dialogs::TimerRow {
                    text: label.clone(),
                    rect: Rect::NOTHING,
                }),
            )
        });
        if showable {
            if contact_header {
                // The timer is a setting, not part of who the person is.
                ui.add_space(16.0);
            }
            let text = label.as_str();
            // A hover highlight painted under the row: the placeholder is
            // added first and filled in once the row's rect is known.
            let painter = ui.painter().clone();
            let highlight = painter.add(egui::Shape::Noop);
            let drawn = super::dialogs::disappearing_timer_row(ui, &palette, text);
            ui.ctx().data_mut(|data| {
                data.insert_temp(super::dialogs::disappearing_timer_id(), Some(drawn.clone()))
            });
            let saving = app.timer_saving.contains(id);
            let can_change = changeable && !saving;
            let response = ui.interact(
                drawn.rect.expand2(vec2(8.0, 4.0)),
                egui::Id::unique(("disappearing-timer-control", id)),
                if can_change {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            let response = if can_change {
                response.tab_stop(Stop::InfoControl(TIMER_STOP))
            } else {
                response
            };
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, can_change, text));
            // Keyboard focus shows the same way the media row's does.
            theme::reveal_focus(&response);
            theme::focus_outline(ui, response.id, drawn.rect.expand2(vec2(8.0, 4.0)), 6.0);
            // A clickable row reads as one: the pointer changes over it and a
            // soft fill appears behind it. The placeholder was added before
            // the row, so the fill stays under its icon and text.
            if can_change && response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                painter.set(
                    highlight,
                    egui::Shape::rect_filled(
                        drawn.rect.expand2(vec2(8.0, 4.0)),
                        6.0,
                        palette.surface_hover,
                    ),
                );
            }
            // Demo/test: hold this menu open for a screenshot.
            #[cfg(any(test, feature = "demo"))]
            if can_change && app.open_timer_menu.as_deref() == Some(id) {
                egui::Popup::open_id(ui.ctx(), response.id.with("popup"));
            }
            let choices = [
                (0, crate::i18n::gettext(app.locale, "Off")),
                (86_400, crate::i18n::gettext(app.locale, "24 hours")),
                (604_800, crate::i18n::gettext(app.locale, "7 days")),
                (7_776_000, crate::i18n::gettext(app.locale, "90 days")),
            ];
            let mut selected = None;
            let menu_id = response.id.with("popup");
            if !can_change {
                egui::Popup::close_id(ui.ctx(), menu_id);
            }
            fastframe_ui::Menu::new().id(menu_id).show(&response, |ui| {
                for (seconds, label) in &choices {
                    if super::menu::check_item_enabled(
                        ui,
                        label,
                        shown.timer_seconds == Some(*seconds),
                        can_change,
                    ) {
                        selected = Some(*seconds);
                    }
                }
            });
            if let Some(seconds) = selected {
                app.actions.push(Action::SetDisappearingTimer {
                    chat: id.to_owned(),
                    seconds,
                });
            }
            // Both direct and group changes disable the row while waiting.
            if saving {
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "Saving…"),
                    theme::regular(12.5),
                    palette.dim,
                );
            }
        }
    });
    if cancelled {
        editing = None;
    }
    if let Some((first, last)) = saved {
        editing = None;
        app.actions.push(Action::SaveContact {
            id: id.to_owned(),
            first,
            last,
        });
    }
    app.contact_edit = editing;
    app.group_name_edit = renaming;
    if let Some(action) = group_action {
        app.actions.push(action);
    }
    // The rows' own spacing adds 8 above and below this gap.
    ui.add_space(12.0);
    actions(app, ui, shown, mine, editable);
    ui.add_space(8.0);
    let describing = app.group_description_edit.take().filter(|_| group_editable);
    let offer_description = describing.is_none() && group_editable && shown.description.is_none();
    padded(ui, |ui| {
        if let Some(mut draft) = describing {
            ui.add_space(8.0);
            match group_description_field(app, ui, &mut draft) {
                Some(true) => app.actions.push(Action::SetGroupDescription {
                    chat: id.to_owned(),
                    description: draft,
                }),
                Some(false) => app.actions.push(Action::CloseGroupDescription),
                None => app.group_description_edit = Some(draft),
            }
        } else if let Some(description) = shown.description.as_deref() {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "Description"),
                    theme::medium(12.5),
                    palette.secondary,
                );
                if group_editable
                    && theme::icon_button(
                        ui,
                        Icon::Pencil,
                        15.0,
                        palette.secondary,
                        palette.text,
                        &crate::i18n::gettext(app.locale, "Edit group description"),
                    )
                    .clicked()
                {
                    app.actions
                        .push(Action::EditGroupDescription(description.to_owned()));
                }
            });
            ui.add_space(4.0);
            // A long description shows its first lines and Read more, which
            // opens the rest in place, so the media and the members stay close
            // under it without a scroll of its own inside the panel's.
            let lines = (!app.info_expanded.description).then_some(DESCRIPTION_LINES);
            let (url, clamped) = linked_text(ui, &palette, description, 13.5, lines);
            if let Some(url) = url {
                app.actions.push(Action::OpenUrl(url));
            }
            if clamped {
                let label = crate::i18n::gettext(app.locale, "Read more");
                let more = text_link(ui, &palette, &label, READ_MORE_STOP);
                ui.ctx()
                    .data_mut(|data| data.insert_temp(read_more_id(), more.rect));
                if more.clicked() {
                    app.info_expanded.description = true;
                }
            }
        }
    });
    if offer_description {
        let add = crate::i18n::gettext(app.locale, "Add group description");
        let (_, response) = list_row(
            ui,
            &palette,
            Icon::Pencil,
            &add,
            Tone::Normal,
            true,
            None,
            ADD_DESCRIPTION_STOP,
        );
        if response.clicked() {
            app.actions
                .push(Action::EditGroupDescription(String::new()));
        }
    }
    // A locked chat's media stays in the locked folder: the section is not
    // there, rather than empty.
    if let Some(chat_snapshot) = app.chat(id).cloned()
        && let Some(community) = app.community_of_chat(&chat_snapshot).cloned()
    {
        let is_announcements = app.is_community_announcements(&chat_snapshot);
        padded(ui, |ui| {
            super::communities::info_section(app, ui, &community, id, is_announcements)
        });
    }
    if let Some(profile) = &business {
        business::section(app, ui, profile);
    }
    if app.info_media_allowed() {
        divider(ui, &palette);
        media_row(app, ui, id, overlay);
        ui.add_space(8.0);
    }
    if shown.has_chat {
        divider(ui, &palette);
        list_rows(app, ui, shown, overlay);
    }
    // Our own details, under either of our ids, share no groups with us.
    if !shown.group && !shown.channel && !app.our_ids().contains(&id) {
        let groups = groups_in_common(app, id);
        if !groups.is_empty() {
            divider(ui, &palette);
            padded(ui, |ui| common_groups(app, ui, &groups));
        }
    }
    if shown.can_manage {
        let label = crate::i18n::gettext(app.locale, "Group permissions");
        let (rect, response) = list_row_with(
            ui,
            &palette,
            Icon::Shield,
            &label,
            None,
            Tone::Normal,
            true,
            None,
            true,
            PERMISSIONS_STOP,
        );
        ui.ctx()
            .data_mut(|data| data.insert_temp(permissions_row_id(), rect));
        if response.clicked() {
            app.actions.push(Action::ShowInfo(InfoView::Permissions));
        }
    }
    if shown.group && shown.members > 0 {
        divider(ui, &palette);
        padded(ui, |ui| members(app, ui, shown));
    }
    if shown.has_chat {
        divider(ui, &palette);
        chat_rows(app, ui, shown);
        danger_rows(app, ui, shown);
    }
}

/// How this chat behaves: starred messages, notifications, encryption and
/// theme, each a list row.
fn list_rows(app: &mut App, ui: &mut egui::Ui, shown: &Shown, overlay: bool) {
    let palette = app.palette;
    let locale = app.locale;
    let id = shown.id.as_str();
    let text = |msgid: &'static str| crate::i18n::gettext(locale, msgid).into_owned();
    let mute_state = shown.muted_until.map(|until| {
        if until == 0 {
            text("Muted")
        } else {
            text("Muted until {}").replace("{}", &crate::util::chat_stamp(locale, until))
        }
    });
    // Starred messages open the starred list beside the chats.
    let (_, response) = list_row(
        ui,
        &palette,
        Icon::Star,
        &text("Starred messages"),
        Tone::Normal,
        true,
        None,
        STARRED_STOP,
    );
    if response.clicked() {
        app.actions.push(Action::ToggleStarred);
        if overlay {
            app.actions.push(Action::CloseInfo);
        }
    }
    let (rect, response) = list_row_with(
        ui,
        &palette,
        if shown.muted {
            Icon::Bell
        } else {
            Icon::BellOff
        },
        &text("Mute notifications"),
        mute_state.as_deref(),
        Tone::Normal,
        true,
        None,
        false,
        MUTE_STOP,
    );
    // The switch sits on the row's end margin; it and the row do the same.
    let mut on = shown.muted;
    let area = Rect::from_min_max(
        pos2(rect.right() - PAD - 56.0, rect.top()),
        pos2(rect.right() - PAD, rect.bottom()),
    );
    let switched = ui
        .scope_builder(
            egui::UiBuilder::new()
                .max_rect(area)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
            |ui| widgets::switch(ui, &mut on).clicked(),
        )
        .inner;
    if response.clicked() || switched {
        app.actions.push(Action::SetMuted(
            id.to_owned(),
            if shown.muted { None } else { Some(0) },
        ));
    }
    if shown.group {
        // What protects the messages: told, not a control.
        list_row_with(
            ui,
            &palette,
            Icon::Lock,
            &text("Encryption"),
            Some(&text("Messages are protected with end-to-end encryption.")),
            Tone::Plain,
            false,
            None,
            false,
            0,
        );
    }
    let response = list_row_with(
        ui,
        &palette,
        Icon::Palette,
        &text("Chat theme"),
        None,
        Tone::Normal,
        true,
        None,
        true,
        THEME_STOP,
    )
    .1;
    if app.info_focus == Some(InfoFocus::ThemeRow) {
        app.info_focus = None;
        response.request_focus();
    }
    if response.clicked() {
        app.actions.push(Action::ShowInfo(InfoView::ChatTheme));
    }
}

/// What the chat list lets us do with this chat: pin, archive and export.
/// They close the pane, just above the rows that cannot be undone.
fn chat_rows(app: &mut App, ui: &mut egui::Ui, shown: &Shown) {
    let palette = app.palette;
    let locale = app.locale;
    let id = shown.id.as_str();
    let text = |msgid: &'static str| crate::i18n::gettext(locale, msgid).into_owned();
    let (_, response) = list_row(
        ui,
        &palette,
        if shown.pinned {
            Icon::PinOff
        } else {
            Icon::Pin
        },
        &if shown.pinned {
            text("Unpin")
        } else {
            text("Pin")
        },
        Tone::Normal,
        true,
        None,
        PIN_STOP,
    );
    if response.clicked() {
        app.actions
            .push(Action::SetPinned(id.to_owned(), !shown.pinned));
    }
    let (_, response) = list_row(
        ui,
        &palette,
        Icon::Archive,
        &if shown.archived {
            text("Unarchive")
        } else {
            text("Archive")
        },
        Tone::Normal,
        true,
        None,
        ARCHIVE_STOP,
    );
    if response.clicked() {
        app.actions.extend([
            Action::SetArchived(id.to_owned(), !shown.archived),
            Action::CloseInfo,
        ]);
    }
    let (_, response) = list_row(
        ui,
        &palette,
        Icon::Download,
        &text("Export chat"),
        Tone::Normal,
        !shown.locked && app.chat_export.is_none(),
        None,
        EXPORT_STOP,
    );
    if response.clicked() {
        app.actions.push(Action::ShowDialog(Dialog::ExportChat {
            chat: id.to_owned(),
            include_media: false,
        }));
    }
}

/// Clearing, blocking, deleting and leaving, in the danger tone.
fn danger_rows(app: &mut App, ui: &mut egui::Ui, shown: &Shown) {
    let palette = app.palette;
    let locale = app.locale;
    let id = shown.id.as_str();
    let connected = app.is_connected();
    let (_, response) = list_row(
        ui,
        &palette,
        Icon::Eraser,
        &crate::i18n::gettext(locale, "Clear chat"),
        Tone::Danger,
        connected,
        None,
        CLEAR_STOP,
    );
    if response.clicked() {
        app.actions
            .push(Action::ShowDialog(Dialog::ConfirmClearChat(id.to_owned())));
    }
    if let Some((label, enabled, action)) = super::blocking::row_parts(app, id, &shown.name) {
        let (_, response) = list_row(
            ui,
            &palette,
            Icon::Ban,
            &label,
            Tone::Danger,
            enabled,
            None,
            BLOCK_STOP,
        );
        if response.clicked() {
            app.actions.push(action);
        }
    }
    let (_, response) = list_row(
        ui,
        &palette,
        Icon::Trash,
        &crate::i18n::gettext(locale, "Delete chat"),
        Tone::Danger,
        connected,
        None,
        DELETE_STOP,
    );
    if response.clicked() {
        app.actions
            .push(Action::ShowDialog(Dialog::ConfirmDeleteChat(id.to_owned())));
    }
    if shown.can_leave {
        let label = if shown.channel {
            crate::i18n::gettext(locale, "Leave channel")
        } else {
            crate::i18n::gettext(locale, "Leave group")
        };
        let (_, response) = list_row(
            ui,
            &palette,
            Icon::LogOut,
            &label,
            Tone::Danger,
            true,
            None,
            LEAVE_STOP,
        );
        if response.clicked() {
            app.actions
                .push(Action::ShowDialog(Dialog::ConfirmLeaveGroup(id.to_owned())));
        }
    }
}

/// A round control under the name in the contact panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Message,
    Call,
    Video,
    Add,
    Search,
    /// Adds people to a group; dimmed when the member may not.
    AddMembers,
}

/// What decides which controls the panel offers.
struct ActionContext {
    group: bool,
    /// The panel is our own.
    mine: bool,
    /// The panel of the chat that is open: its own window.
    own_conversation: bool,
    /// The person has a number we can save or rename.
    editable: bool,
    /// The number is saved under a name.
    saved: bool,
    callable: bool,
}

/// The controls for each context, in order. "Message" opens the private
/// conversation, so it is offered only from somewhere else (a group's member);
/// "Add" only for a number not saved; "Search" covers the open chat. The
/// number is copied by clicking it, so it has no control of its own. No
/// context yields an empty control.
fn contact_actions(context: &ActionContext) -> Vec<Control> {
    let mut controls = Vec::new();
    if !context.group && !context.mine {
        if !context.own_conversation {
            controls.push(Control::Message);
        }
        if context.callable {
            controls.push(Control::Call);
            controls.push(Control::Video);
        }
    }
    if context.own_conversation {
        if context.group {
            controls.push(Control::AddMembers);
        }
        controls.push(Control::Search);
    }
    // A saved contact is renamed from the header's pencil.
    if context.editable && !context.saved {
        controls.push(Control::Add);
    }
    controls
}

/// Whether the account's contacts name this person.
fn is_saved(app: &App, id: &str) -> bool {
    app.contacts
        .get(id)
        .and_then(|contact| contact.full_name.as_deref())
        .is_some_and(|full| !full.is_empty())
}

/// The actions the chat offers, as many per row as fit, centred.
fn actions(app: &mut App, ui: &mut egui::Ui, shown: &Shown, mine: bool, editable: bool) {
    let palette = app.palette;
    let locale = app.locale;
    let id = shown.id.as_str();
    let own_conversation = shown.has_chat && app.open_chat.as_deref() == Some(id);
    let saved = is_saved(app, id);
    let callable = app
        .chat(id)
        .is_some_and(|chat| super::conversation::callable(chat, app.me.as_deref()));
    let controls = contact_actions(&ActionContext {
        group: shown.group,
        mine,
        own_conversation,
        editable,
        saved,
        callable,
    });
    let mut buttons: Vec<(Icon, String, Vec<Action>)> = Vec::new();
    let mut enabled: Vec<bool> = Vec::new();
    for control in controls {
        enabled.push(control != Control::AddMembers || shown.can_add);
        buttons.push(match control {
            Control::Message => (
                Icon::MessageCircle,
                crate::i18n::gettext(locale, "Message").into_owned(),
                vec![
                    Action::StartChat {
                        id: id.to_owned(),
                        name: shown.name.clone(),
                        // The panel is not a dialog: whatever dialog is up stays.
                        dismiss_dialog: false,
                    },
                    Action::CloseInfo,
                ],
            ),
            Control::Call => (
                Icon::Phone,
                crate::i18n::gettext(locale, "Voice call").into_owned(),
                vec![Action::StartCall(id.to_owned())],
            ),
            Control::Video => (
                Icon::Video,
                crate::i18n::gettext(locale, "Video call").into_owned(),
                vec![Action::StartVideoCall(id.to_owned())],
            ),
            Control::Add => (
                Icon::User,
                crate::i18n::gettext(locale, "Add to contacts").into_owned(),
                vec![Action::EditContact {
                    id: id.to_owned(),
                    name: shown.name.trim_start_matches('~').to_owned(),
                }],
            ),
            Control::Search => (
                Icon::Search,
                crate::i18n::gettext(locale, "Search").into_owned(),
                vec![Action::OpenChatSearch],
            ),
            Control::AddMembers => (
                Icon::UserPlus,
                crate::i18n::gettext(locale, "Add").into_owned(),
                vec![Action::ShowDialog(Dialog::AddGroupMembers(id.to_owned()))],
            ),
        });
    }
    // One row, always: the pills stay grouped in the middle, 76 apart, however
    // wide the pane is. A label longer than its cell is cut with an ellipsis,
    // so the row never grows a second line.
    const GAP: f32 = 8.0;
    const CELL_MAX: f32 = 68.0;
    let available = ui.available_width();
    let short_of = |label: &str| -> String {
        if label == crate::i18n::gettext(locale, "Add to contacts") {
            crate::i18n::gettext(locale, "Add").into_owned()
        } else if label == crate::i18n::gettext(locale, "Voice call") {
            crate::i18n::gettext(locale, "Call").into_owned()
        } else if label == crate::i18n::gettext(locale, "Video call") {
            crate::i18n::gettext(locale, "Video").into_owned()
        } else {
            label.to_owned()
        }
    };
    let count = buttons.len().max(1) as f32;
    let cell = ((available - (count - 1.0) * GAP) / count)
        .min(CELL_MAX)
        .floor()
        .max(
            widgets::PILL_ACTION
                .x
                .min(available / count - GAP)
                .max(40.0),
        );
    let total = cell * count + (count - 1.0) * GAP;
    let mut fired: Option<Vec<Action>> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        ui.add_space((available - total).max(0.0) / 2.0);
        for (index, (icon, label, actions)) in buttons.iter().enumerate() {
            let short = short_of(label);
            if widgets::pill_action(ui, &palette, *icon, &short, label, cell, enabled[index])
                .tab_stop(Stop::InfoControl(ACTION_STOP + index as u8))
                .clicked()
            {
                fired = Some(actions.clone());
            }
        }
    });
    ui.add_space(8.0);
    if let Some(actions) = fired {
        app.actions.extend(actions);
    }
}

/// The group in the info panel. Dropping its sorted rows also drops the
/// search results that index them, even if the query stays the same.
pub(crate) struct MemberList {
    chat: String,
    rows: Vec<(String, String)>,
    query: String,
    /// None shows every row directly. An empty vector means no matches.
    matches: Option<Vec<usize>>,
}

impl MemberList {
    pub(crate) fn new(chat: &str, rows: Vec<(String, String)>) -> Self {
        Self {
            chat: chat.to_owned(),
            rows,
            query: String::new(),
            matches: None,
        }
    }

    /// Scrolling and repainting need only the rows in view, not another
    /// pass over every name and number in the group.
    fn filter(&mut self, query: &str) {
        let typed = query.trim();
        if self.query == typed {
            return;
        }
        self.query = typed.to_owned();
        let needle = crate::util::search_key(typed);
        if needle.is_empty() {
            self.matches = None;
            return;
        }
        let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
        let matches = self.matches.get_or_insert_with(Vec::new);
        matches.clear();
        matches.extend(
            self.rows
                .iter()
                .enumerate()
                .filter(|(_, (id, name))| member_matches(id, name, &needle, &digits))
                .map(|(index, _)| index),
        );
    }

    fn shown(&self) -> usize {
        self.matches.as_ref().map_or(self.rows.len(), Vec::len)
    }

    fn row(&self, position: usize) -> &(String, String) {
        let index = self
            .matches
            .as_ref()
            .map_or(position, |rows| rows[position]);
        &self.rows[index]
    }
}

/// Take the list for the frame rather than clone it. The member rows only
/// push actions; put the list back in `app.info_members` after drawing.
fn take_members(app: &mut App, id: &str) -> MemberList {
    if let Some(list) = app.info_members.take()
        && list.chat == id
    {
        return list;
    }
    let rows = app
        .chat(id)
        .map(|chat| app.participant_list(chat))
        .unwrap_or_default();
    MemberList::new(id, rows)
}

/// What the member rows of a frame asked for: a member's panel, or a change
/// from a member's menu.
#[derive(Default)]
struct MemberPicks {
    open: Option<String>,
    change: Option<(String, crate::group_admin::MemberChange)>,
    copy: Option<String>,
    /// The person to chat with, by id and name.
    message: Option<(String, String)>,
}

/// What a member's menu asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemberChoice {
    Change(crate::group_admin::MemberChange),
    Info,
    Message,
    Copy,
}

impl MemberPicks {
    /// Pushes the actions asked for in the group `chat`.
    fn apply(self, app: &mut App, chat: &str) {
        if let Some((member, change)) = self.change {
            app.actions.push(match change {
                crate::group_admin::MemberChange::Remove => {
                    Action::ShowDialog(Dialog::ConfirmRemoveMember {
                        chat: chat.to_owned(),
                        member,
                    })
                }
                change => Action::ChangeGroupMember {
                    chat: chat.to_owned(),
                    member,
                    change,
                },
            });
        }
        if let Some(text) = self.copy {
            app.actions.push(Action::CopyText(text));
        }
        if let Some((id, name)) = self.message {
            app.actions.push(Action::StartChat {
                id,
                name,
                dismiss_dialog: false,
            });
        }
        if let Some(member) = self.open
            && Some(member.as_str()) != app.me.as_deref()
        {
            app.actions.push(Action::OpenMember(member));
        }
    }
}

/// What every member row of a group shares: who its admins are and which of
/// the ids are ours, read once per frame.
struct MemberRoles {
    roles: crate::group_admin::Roles,
    ours: Vec<String>,
}

impl MemberRoles {
    fn of(app: &App, chat: &str) -> Self {
        Self {
            roles: app
                .chat(chat)
                .map(crate::group_admin::Roles::of)
                .unwrap_or_default(),
            ours: app.our_ids().into_iter().map(str::to_owned).collect(),
        }
    }
}

/// One member's row: their picture, name and number, the Group admin tag,
/// and the menu of changes we may make to them (and to copy their number),
/// from its button or a right-click. A click opens their own panel. It is a
/// pointer and accessibility target, like a chat row, not a Tab stop.
fn member_row(
    app: &mut App,
    ui: &mut egui::Ui,
    shared: &MemberRoles,
    member: &str,
    name: &str,
    picks: &mut MemberPicks,
) {
    let palette = app.palette;
    let locale = app.locale;
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), MEMBER_ROW), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let admin = shared.roles.is_admin(member);
    let ours: Vec<&str> = shared.ours.iter().map(String::as_str).collect();
    let changes = shared.roles.changes(member, &ours);
    let ours_row = ours.contains(&member);
    // A member's number, as the person's own panel shows it.
    let number = member
        .strip_suffix("@s.whatsapp.net")
        .map(crate::util::phone)
        .filter(|number| !number.is_empty());
    let copyable = number.clone().filter(|_| !ours_row);
    // The menu's button sits at the row's end, over the row.
    let more = (!ours_row).then(|| {
        let spot = Rect::from_center_size(
            pos2(rect.right() - 16.0, rect.center().y),
            Vec2::splat(32.0),
        );
        let more = ui
            .interact(
                spot,
                ui.scope_id().with(("member-menu", member)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let label = crate::i18n::gettext(locale, "Options for {name}").replace("{name}", name);
        more.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
        #[cfg(any(test, feature = "demo"))]
        {
            ui.ctx()
                .data_mut(|data| data.insert_temp(member_menu_id(member), spot));
            if app.open_member_menu.as_deref() == Some(member) {
                egui::Popup::open_id(ui.ctx(), more.id.with("popup"));
            }
        }
        more
    });
    #[cfg(any(test, feature = "demo"))]
    ui.ctx()
        .data_mut(|data| data.insert_temp(member_row_id(member), rect));
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 6.0, palette.surface_hover);
        }
        let picture = app.avatar(member);
        let avatar = egui::Rect::from_center_size(
            egui::pos2(rect.left() + MEMBER_AXIS, rect.center().y),
            egui::Vec2::splat(widgets::avatar_size::LG),
        );
        widgets::paint_avatar(
            ui,
            &palette,
            avatar,
            name.trim_start_matches('~'),
            member,
            picture.as_deref(),
        );
        // The arrow shows on the row under the pointer, or while its menu is
        // open; its place is always kept, also on our own row that has no menu,
        // so nothing moves and every admin tag ends on one line.
        let end = rect.right() - 36.0;
        if let Some(more) = &more {
            let open = egui::Popup::is_id_open(ui.ctx(), more.id.with("popup"));
            if more.hovered() || open {
                ui.painter()
                    .circle_filled(more.rect.center(), 16.0, palette.surface_active);
            }
            if more.hovered() || response.hovered() || open {
                theme::paint_icon(ui, Icon::ChevronDown, more.rect, 20.0, palette.secondary);
            }
        }
        let tag = admin.then(|| {
            widgets::line(
                ui,
                &crate::i18n::gettext(locale, "Group admin"),
                theme::regular(12.0),
                palette.text,
                130.0,
                1,
            )
        });
        let tag_width = tag.as_ref().map_or(0.0, |tag| tag.size().x + 12.0 + 8.0);
        // Our own row reads "You"; the others show their number under the name.
        let title = if ours_row {
            crate::i18n::gettext(locale, "You").into_owned()
        } else {
            name.to_owned()
        };
        let width = (end - rect.left() - MEMBER_TEXT).max(20.0);
        let title_width = (width - tag_width).max(20.0);
        let line = widgets::line(
            ui,
            &title,
            theme::regular(16.0),
            palette.text,
            title_width,
            1,
        );
        let sub = if ours_row {
            None
        } else {
            number
                .as_ref()
                .filter(|number| number.as_str() != name)
                .map(|number| {
                    widgets::line(
                        ui,
                        number,
                        theme::regular(13.0),
                        palette.secondary,
                        width,
                        1,
                    )
                })
        };
        // The name's capitals through the number's baseline, not the boxes of
        // the text, are centred on the avatar.
        let (cap_top, baseline) = widgets::section::cap_span(ui, theme::regular(16.0));
        let sub_baseline = sub
            .as_ref()
            .map(|_| widgets::section::cap_span(ui, theme::regular(13.0)).1);
        let (top, sub_top) = widgets::section::block_tops(
            rect.center().y,
            (line.size().y, cap_top, baseline),
            sub_baseline,
            4.0,
        );
        line.paint(ui, pos2(rect.left() + MEMBER_TEXT, top), palette.text);
        // The admin tag is on the name's line: its capitals share the name's
        // centre, and its pill the capitals'.
        if let Some(tag) = tag {
            let middle = top + (cap_top + baseline) / 2.0;
            let (tag_top, tag_bottom) = widgets::section::cap_span(ui, theme::regular(12.0));
            let pill = Rect::from_min_max(
                pos2(end - tag.size().x - 12.0, middle - 10.0),
                pos2(end, middle + 10.0),
            );
            ui.painter().rect_filled(pill, 6.0, palette.surface_active);
            tag.paint(
                ui,
                pos2(pill.left() + 6.0, middle - (tag_top + tag_bottom) / 2.0),
                palette.text,
            );
        }
        if let Some(sub) = sub {
            sub.paint(
                ui,
                pos2(rect.left() + MEMBER_TEXT, sub_top),
                palette.secondary,
            );
        }
    }
    // The menu opens from its button or a right-click on the row.
    if let Some(more) = &more {
        let can_copy = copyable.is_some();
        let pick =
            |ui: &mut fastframe_ui::MenuUi<'_>| member_menu(ui, locale, name, &changes, can_copy);
        let from_button = fastframe_ui::Menu::new()
            .id(more.id.with("popup"))
            .show(more, pick)
            .flatten();
        let from_row = fastframe_ui::Menu::new()
            .show_context(&response, pick)
            .flatten();
        match from_button.or(from_row) {
            Some(MemberChoice::Change(change)) => {
                picks.change = Some((member.to_owned(), change));
            }
            Some(MemberChoice::Info) => picks.open = Some(member.to_owned()),
            Some(MemberChoice::Message) => {
                picks.message = Some((member.to_owned(), name.trim_start_matches('~').to_owned()));
            }
            Some(MemberChoice::Copy) => {
                picks.copy = member
                    .strip_suffix("@s.whatsapp.net")
                    .map(|digits| format!("+{digits}"));
            }
            None => {}
        }
    }
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        picks.open = Some(member.to_owned());
    }
}
/// The group's members: Add members and the invite link, then the first
/// [`MEMBERS_SHOWN`] in the panel's own scroll, each opening their own panel,
/// and View all for the Members page when there are more.
fn members(app: &mut App, ui: &mut egui::Ui, shown: &Shown) {
    let palette = app.palette;
    let id = shown.id.as_str();
    let members = take_members(app, id);
    members_heading(app, ui, members.rows.len());
    if shown.can_add {
        let label = crate::i18n::gettext(app.locale, "Add members");
        let response = member_action_row(ui, &palette, Icon::UserPlus, &label, ADD_MEMBERS_STOP);
        ui.ctx()
            .data_mut(|data| data.insert_temp(add_members_row_id(), response.rect));
        if response.clicked() {
            app.actions
                .push(Action::ShowDialog(Dialog::AddGroupMembers(id.to_owned())));
        }
    }
    if shown.can_share_link {
        let label = crate::i18n::gettext(app.locale, "Invite via link");
        let response = member_action_row(ui, &palette, Icon::Link, &label, INVITE_LINK_STOP);
        ui.ctx()
            .data_mut(|data| data.insert_temp(invite_row_id(), response.rect));
        if app.info_focus == Some(InfoFocus::InviteRow) {
            app.info_focus = None;
            response.request_focus();
        }
        if response.clicked() {
            app.actions.push(Action::ShowInfo(InfoView::InviteLink));
        }
        let label = crate::i18n::gettext(app.locale, "Invite to group via email");
        if member_action_row(ui, &palette, Icon::Mail, &label, INVITE_EMAIL_STOP).clicked() {
            app.actions
                .push(Action::ShowDialog(Dialog::InviteByEmail(id.to_owned())));
        }
    }
    let shared = MemberRoles::of(app, id);
    let mut picks = MemberPicks::default();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (member, name) in members.rows.iter().take(MEMBERS_SHOWN) {
            member_row(app, ui, &shared, member, name, &mut picks);
        }
    });
    let more = members.rows.len().saturating_sub(MEMBERS_SHOWN);
    app.info_members = Some(members);
    if more > 0 {
        ui.add_space(4.0);
        let label = crate::i18n::ngettext(
            app.locale,
            "View all ({} more)",
            "View all ({} more)",
            more as u32,
        )
        .replace("{}", &more.to_string());
        let response = nav_row(app, ui, Icon::Users, &label, VIEW_MEMBERS_STOP);
        if app.info_focus == Some(InfoFocus::MembersRow) {
            app.info_focus = None;
            response.request_focus();
        }
        ui.ctx()
            .data_mut(|data| data.insert_temp(view_members_id(), response.rect));
        if response.clicked() {
            app.actions.push(Action::ShowInfo(InfoView::Members));
        }
    }
    picks.apply(app, id);
}

/// Whether the member `id` named `name` matches `needle`, the `search_key` of
/// what was typed: by name, or by the digits of their number.
fn member_matches(id: &str, name: &str, needle: &str, digits: &str) -> bool {
    crate::util::search_matches(&crate::util::search_key(name), needle)
        || (!digits.is_empty()
            && crate::model::phone_of(id).is_some_and(|phone| phone.contains(digits)))
}

/// Every member of a group, as WhatsApp's own "View all" lists them: a
/// search over their names and numbers, then the list, which fills the
/// panel and draws only the rows in view.
fn members_view(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let locale = app.locale;
    let back = crate::i18n::gettext(locale, "Back");
    let title = crate::i18n::gettext(locale, "Search members");
    let focus_back = app.info_focus == Some(InfoFocus::Back);
    if focus_back {
        app.info_focus = None;
    }
    header(
        app,
        ui,
        Icon::ChevronLeft,
        &back,
        &title,
        Action::ShowInfo(InfoView::Overview),
        false,
    );
    let mut members = take_members(app, chat);
    let shared = MemberRoles::of(app, chat);
    let mut picks = MemberPicks::default();
    Frame::new()
        .inner_margin(Margin {
            left: MARGIN as i8,
            right: MARGIN as i8,
            top: 12,
            bottom: 0,
        })
        .show(ui, |ui| {
            let hint = crate::i18n::gettext(locale, "Search name or number");
            let width = ui.available_width();
            let mut search = std::mem::take(&mut app.info_member_search);
            let field = widgets::search_field(
                ui,
                locale,
                &palette,
                member_search_id(),
                &mut search,
                &hint,
                width,
            )
            .tab_stop(Stop::InfoControl(MEMBER_SEARCH_STOP));
            // The page is for searching, so typing starts right away.
            if focus_back {
                field.request_focus();
            }
            app.info_member_search = search;
        });
    ui.add_space(8.0);
    members.filter(&app.info_member_search);
    let shown = members.shown();
    #[cfg(any(test, feature = "demo"))]
    ui.ctx()
        .data_mut(|data| data.insert_temp(member_matches_id(), shown));
    if shown == 0 {
        Frame::new()
            .inner_margin(Margin::symmetric(MARGIN as i8, 4))
            .show(ui, |ui| {
                theme::text(
                    ui,
                    crate::i18n::gettext(locale, "No matching contacts"),
                    theme::regular(13.0),
                    palette.secondary,
                );
            });
    } else {
        // `show_rows` reads the spacing from outside its closure.
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .id_salt(("group-members", chat))
            .auto_shrink([false, false])
            .show_rows(ui, MEMBER_ROW, shown, |ui, range| {
                Frame::new()
                    .inner_margin(Margin::symmetric(MARGIN as i8, 0))
                    .show(ui, |ui| {
                        for position in range {
                            let (member, name) = members.row(position);
                            member_row(app, ui, &shared, member, name, &mut picks);
                        }
                    });
            });
    }
    app.info_members = Some(members);
    picks.apply(app, chat);
}

/// The groups `person` shares with us, by name, as `(id, name)`: those whose
/// member list includes them and us. Groups we left are not shared any more,
/// and a locked group stays in the locked folder rather than showing here.
fn groups_in_common(app: &App, person: &str) -> Vec<(String, String)> {
    let ours = app.our_ids();
    let mut groups: Vec<(String, String)> = app
        .chats
        .iter()
        .filter(|chat| chat.is_group() && !chat.left && !chat.locked)
        // A member list without us is a group we are out of, however we got
        // out of it.
        .filter(|chat| {
            let has = |id: &str| chat.participants.iter().any(|member| member == id);
            has(person) && ours.iter().copied().any(has)
        })
        .map(|chat| (chat.id.clone(), app.chat_title(chat)))
        .collect();
    groups.sort_by_key(|(_, name)| name.to_lowercase());
    groups
}

/// Who is in `group`, as one line of names. Only the first few are read: the
/// line is cut to the pane anyway.
fn group_people(app: &App, group: &str) -> String {
    const NAMED: usize = 12;
    app.chat(group)
        .map(|chat| {
            chat.participants
                .iter()
                .take(NAMED)
                .map(|person| app.display_name(person))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
}

/// The groups in common with `person`, each opening its chat: the first
/// [`COMMON_GROUPS_SHOWN`] in the panel's own scroll, and View all, which
/// shows the rest in place.
fn common_groups(app: &mut App, ui: &mut egui::Ui, groups: &[(String, String)]) {
    let palette = app.palette;
    theme::text(
        ui,
        crate::i18n::ngettext(
            app.locale,
            "{} group in common",
            "{} groups in common",
            groups.len() as u32,
        )
        .replace("{}", &groups.len().to_string()),
        theme::TextStyle::LabelButton.font(),
        palette.secondary,
    );
    ui.add_space(4.0);
    let expanded = app.info_expanded.common_groups;
    let listed = if expanded {
        groups.len()
    } else {
        groups.len().min(COMMON_GROUPS_SHOWN)
    };
    let mut open = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (index, (group, name)) in groups.iter().take(listed).enumerate() {
            // The id comes from the group alone, not its place in the list,
            // so focus stays with the group when the list reorders.
            let size = egui::vec2(ui.available_width(), GROUP_ROW);
            let (_, rect) = ui.allocate_space(size);
            let id = ui.make_persistent_id(group);
            let response = ui.interact(rect, id, egui::Sense::click());
            let slot = u8::try_from(index).unwrap_or(u8::MAX);
            let stop = Stop::InfoControl(GROUPS_STOP.saturating_add(slot));
            let response = response.tab_stop(stop);
            if app.info_focus == Some(InfoFocus::CommonGroup(index)) {
                app.info_focus = None;
                response.request_focus();
            }
            theme::reveal_focus(&response);
            theme::focus_outline(ui, response.id, rect, 6.0);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
            if ui.is_rect_visible(rect) {
                if response.hovered() {
                    ui.painter().rect_filled(rect, 6.0, palette.surface_hover);
                }
                let picture = app.avatar(group);
                let avatar = egui::Rect::from_center_size(
                    egui::pos2(rect.left() + MEMBER_AXIS, rect.center().y),
                    egui::Vec2::splat(widgets::avatar_size::LG),
                );
                widgets::paint_avatar(ui, &palette, avatar, name, group, picture.as_deref());
                let width = (rect.width() - MEMBER_TEXT - 4.0).max(20.0);
                let left = rect.left() + MEMBER_TEXT;
                let line = widgets::line(ui, name, theme::regular(16.0), palette.text, width, 1);
                let people = group_people(app, group);
                let sub_font = theme::TextStyle::Secondary.font();
                let sub = (!people.is_empty()).then(|| {
                    widgets::line(ui, &people, sub_font.clone(), palette.secondary, width, 1)
                });
                let (cap_top, baseline) = widgets::section::cap_span(ui, theme::regular(16.0));
                let sub_baseline = sub
                    .as_ref()
                    .map(|_| widgets::section::cap_span(ui, sub_font).1);
                let (top, sub_top) = widgets::section::block_tops(
                    rect.center().y,
                    (line.size().y, cap_top, baseline),
                    sub_baseline,
                    2.0,
                );
                line.paint(ui, egui::pos2(left, top), palette.text);
                if let Some(sub) = sub {
                    sub.paint(ui, egui::pos2(left, sub_top), palette.secondary);
                }
            }
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                open = Some(group.clone());
            }
        }
    });
    let more = groups.len() - listed;
    if more > 0 {
        ui.add_space(4.0);
        let label = crate::i18n::ngettext(
            app.locale,
            "View all ({} more)",
            "View all ({} more)",
            more as u32,
        )
        .replace("{}", &more.to_string());
        let slot = u8::try_from(listed).unwrap_or(u8::MAX);
        let response = nav_row(
            app,
            ui,
            Icon::Users,
            &label,
            GROUPS_STOP.saturating_add(slot),
        );
        ui.ctx()
            .data_mut(|data| data.insert_temp(view_common_groups_id(), response.rect));
        if response.clicked() {
            app.info_expanded.common_groups = true;
            // The keyboard moves on to the first group it brought in.
            if response.has_focus() {
                app.info_focus = Some(InfoFocus::CommonGroup(listed));
            }
        }
    }
    if let Some(group) = open {
        app.actions
            .extend([Action::OpenChat(group), Action::CloseInfo]);
    }
}

/// The "Media, links and docs" row: its count once the listing is in, a
/// chevron, and the newest pictures under it. The row opens the media view;
/// a picture goes to its message.
fn media_row(app: &mut App, ui: &mut egui::Ui, chat: &str, overlay: bool) {
    let palette = app.palette;
    // Taken for the frame rather than cloned: the cells only push actions.
    let listing = app.info_media.take();
    let uris = std::mem::take(&mut app.info_uris);
    let shown = listing.as_ref().filter(|media| media.chat == chat);
    let count = shown.map(|media| {
        (
            media.media.len() + media.docs.len() + media.links.len(),
            media.truncated(),
        )
    });
    let title = media_title(app);
    // A "+" says the lists were cut, so the count is a floor.
    let count_text = count.map(|(count, cut)| {
        if cut {
            crate::i18n::gettext(app.locale, "{}+").replace("{}", &count.to_string())
        } else {
            count.to_string()
        }
    });
    let (rect, response) = list_row(
        ui,
        &palette,
        Icon::Image,
        &title,
        Tone::Normal,
        true,
        count_text.as_deref(),
        MEDIA_ROW_STOP,
    );
    if app.info_focus == Some(InfoFocus::MediaRow) {
        app.info_focus = None;
        response.request_focus();
    }
    let _ = rect;
    if response.clicked() {
        app.actions
            .push(Action::ShowInfo(InfoView::Media(MediaTab::Media)));
    }
    if app.info_media_failed {
        failure_line(app, ui);
    }
    if let Some(media) = shown
        && !media.media.is_empty()
    {
        // The strip fills the text width: three across, four on a wide panel.
        let across = if ui.available_width() >= 480.0 { 4 } else { 3 };
        let gaps = (across - 1) as f32 * STRIP_GAP;
        let cell = (ui.available_width() - 2.0 * PAD - gaps) / across as f32;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = STRIP_GAP;
            ui.add_space(PAD);
            for (index, message) in media.media.iter().take(across).enumerate() {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(cell), Sense::click());
                media_cell(
                    app,
                    ui,
                    rect,
                    response,
                    message,
                    uris.get(index).map(String::as_str),
                    overlay,
                );
            }
        });
    }
    app.info_uris = uris;
    app.info_media = listing;
}

/// Says the listing could not be made, with a button that asks again.
fn failure_line(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.horizontal_wrapped(|ui| {
        theme::text(
            ui,
            crate::i18n::gettext(app.locale, "Could not list the media."),
            theme::regular(12.5),
            palette.dim,
        );
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::Refresh),
            &crate::i18n::gettext(app.locale, "Try again"),
            false,
        )
        .tab_stop(Stop::InfoControl(RETRY_STOP))
        .clicked()
        {
            app.actions.push(Action::RetryInfoMedia);
        }
    });
}

/// The media view: a back header, the three tabs, and the tab's list.
fn media_view(app: &mut App, ui: &mut egui::Ui, chat: &str, tab: MediaTab, overlay: bool) {
    let palette = app.palette;
    let back = crate::i18n::gettext(app.locale, "Back");
    let title = media_title(app);
    let focus_back = app.info_focus == Some(InfoFocus::Back);
    if focus_back {
        app.info_focus = None;
    }
    header(
        app,
        ui,
        Icon::ChevronLeft,
        &back,
        &title,
        Action::ShowInfo(InfoView::Overview),
        focus_back,
    );
    // Taken for the frame rather than cloned: the rows only push actions.
    let listing = app.info_media.take();
    let uris = std::mem::take(&mut app.info_uris);
    let shown = listing.as_ref().filter(|media| media.chat == chat);
    Frame::new()
        .inner_margin(Margin::symmetric(MARGIN as i8, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (index, choice) in [MediaTab::Media, MediaTab::Docs, MediaTab::Links]
                    .into_iter()
                    .enumerate()
                {
                    let count = shown.map_or(0, |media| match choice {
                        MediaTab::Media => media.media.len(),
                        MediaTab::Docs => media.docs.len(),
                        MediaTab::Links => media.links.len(),
                    });
                    let label = tab_label(app, choice);
                    if widgets::filter_chip(ui, &palette, &label, count, choice == tab)
                        .tab_stop(Stop::InfoControl(TAB_STOP + index as u8))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        app.actions.push(Action::ShowInfo(InfoView::Media(choice)));
                    }
                }
            });
        });
    ui.painter().hline(
        ui.max_rect().x_range(),
        ui.cursor().top(),
        Stroke::new(1.0, palette.outline),
    );
    // The footer is pinned under the list: the gallery of every chat.
    let below = ui.available_rect_before_wrap();
    let footer = Rect::from_min_max(
        pos2(
            below.left(),
            (below.bottom() - MEDIA_FOOTER).max(below.top()),
        ),
        below.max,
    );
    let content = Rect::from_min_max(below.min, pos2(below.right(), footer.top()));
    let mut all_chats = false;
    ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| match shown {
        Some(media) => {
            let cut = match tab {
                MediaTab::Media => media.media_truncated,
                MediaTab::Docs => media.docs_truncated,
                MediaTab::Links => media.links_truncated,
            };
            if cut {
                truncated_note(app, ui);
            }
            match tab {
                MediaTab::Media => media_grid(app, ui, media, &uris, overlay),
                MediaTab::Docs => docs_list(app, ui, media, overlay),
                MediaTab::Links => links_list(app, ui, media),
            }
        }
        None if app.info_media_failed => {
            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.add_space(MARGIN);
                failure_line(app, ui);
            });
        }
        None if app.info_media_pending => {
            ui.add_space(32.0);
            ui.vertical_centered(|ui| theme::spinner(ui, 22.0, palette.secondary));
        }
        None => {}
    });
    ui.painter().hline(
        footer.x_range(),
        footer.top(),
        Stroke::new(1.0, palette.outline),
    );
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(footer.shrink2(vec2(PAD, 16.0))),
        |ui| {
            let label = crate::i18n::gettext(app.locale, "View media from all chats");
            all_chats = widgets::ds_primary_button_wide(ui, &palette, &label).clicked();
        },
    );
    if all_chats {
        crate::ui::media_gallery::open(
            app,
            match tab {
                MediaTab::Media => crate::ui::media_gallery::Tab::Media,
                MediaTab::Docs => crate::ui::media_gallery::Tab::Docs,
                MediaTab::Links => crate::ui::media_gallery::Tab::Links,
            },
        );
    }
    app.info_uris = uris;
    app.info_media = listing;
}

/// The chat's pictures and videos, newest first, in square cells as wide as
/// the panel allows. Only the rows on screen are laid out, so only their
/// thumbnails are decoded.
fn media_grid(
    app: &mut App,
    ui: &mut egui::Ui,
    listing: &ChatMedia,
    uris: &[String],
    overlay: bool,
) {
    let palette = app.palette;
    if listing.media.is_empty() {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Image,
            &crate::i18n::gettext(app.locale, "No media"),
            &crate::i18n::gettext(
                app.locale,
                "Photos and videos shared in this chat will show here.",
            ),
        );
        return;
    }
    let width = ui.available_width() - 2.0 * MARGIN;
    let columns = if width >= 4.0 * 84.0 + 3.0 * GAP {
        4
    } else {
        3
    };
    let cell = (width - (columns - 1) as f32 * GAP) / columns as f32;
    let rows = listing.media.len().div_ceil(columns);
    ui.add_space(6.0);
    // `show_rows` reads the spacing from outside its closure.
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    egui::ScrollArea::vertical()
        .id_salt(("info-media-grid", listing.chat.as_str()))
        .auto_shrink([false, false])
        .show_rows(ui, cell + GAP, rows, |ui, range| {
            for row in range {
                ui.horizontal(|ui| {
                    ui.add_space(MARGIN);
                    for column in 0..columns {
                        let index = row * columns + column;
                        let Some(message) = listing.media.get(index) else {
                            break;
                        };
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(cell), Sense::click());
                        media_cell(
                            app,
                            ui,
                            rect,
                            response,
                            message,
                            uris.get(index).map(String::as_str),
                            overlay,
                        );
                    }
                });
            }
        });
}

/// One square picture or video: its preview cropped to the square, with a
/// play mark and the length on a video. Clicking it goes to the message.
fn media_cell(
    app: &mut App,
    ui: &mut egui::Ui,
    rect: Rect,
    response: egui::Response,
    message: &Message,
    uri: Option<&str>,
    overlay: bool,
) {
    let palette = app.palette;
    let video = matches!(message.content, Content::Video { .. });
    let seconds = match &message.content {
        Content::Video { seconds, .. } => *seconds,
        _ => None,
    };
    let stamp = crate::util::chat_stamp(app.locale, message.timestamp);
    response.widget_info(|| {
        let what = if video {
            crate::i18n::gettext(app.locale, "Video")
        } else {
            crate::i18n::gettext(app.locale, "Photo")
        };
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{what}, {stamp}"))
    });
    if ui.is_rect_visible(rect) {
        if !thumbnail(ui, &palette, rect, message, uri) {
            ui.painter().rect_filled(rect, 6.0, palette.surface);
            let icon = if video { Icon::Video } else { Icon::Image };
            theme::paint_icon(ui, icon, rect, 22.0, palette.dim);
        }
        if video {
            let disc = Rect::from_center_size(rect.center(), Vec2::splat(30.0));
            ui.painter()
                .circle_filled(disc.center(), 15.0, Color32::from_black_alpha(140));
            theme::paint_icon(ui, Icon::Play, disc, 16.0, Color32::WHITE);
            if let Some(seconds) = seconds {
                let galley = ui.painter().layout_no_wrap(
                    crate::util::duration(seconds),
                    theme::medium(11.0),
                    Color32::WHITE,
                );
                let pad = vec2(4.0, 2.0);
                let label = Rect::from_min_max(
                    rect.max - galley.size() - pad * 2.0 - Vec2::splat(4.0),
                    rect.max - Vec2::splat(4.0),
                );
                ui.painter()
                    .rect_filled(label, 3.0, Color32::from_black_alpha(140));
                ui.painter().galley(label.min + pad, galley, Color32::WHITE);
            }
        }
        if response.hovered() {
            ui.painter()
                .rect_filled(rect, 6.0, Color32::from_white_alpha(24));
        }
    }
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        go_to(app, message, overlay);
    }
}

/// Goes to a listed message. Over a narrow chat the panel would hide it,
/// so the panel closes, as the search pane folds.
fn go_to(app: &mut App, message: &Message, overlay: bool) {
    app.actions.push(Action::OpenMessage {
        chat: message.chat.clone(),
        message: message.id.clone(),
    });
    if overlay {
        app.actions.push(Action::CloseInfo);
    }
}

/// Paints the message's preview cropped to fill `rect`, and reports whether
/// there was one. The archived JPEG preview needs no download; a downloaded
/// picture without one goes through egui's file loader, as in the bubble. A
/// video without one keeps its placeholder: its file is not a picture.
fn thumbnail(
    ui: &egui::Ui,
    palette: &theme::Palette,
    rect: Rect,
    message: &Message,
    uri: Option<&str>,
) -> bool {
    let image = match (&message.thumbnail, uri, &message.content) {
        (Some(bytes), Some(uri), _) => {
            crate::image_cache::include(ui.ctx(), uri, bytes);
            egui::Image::new(uri.to_owned())
        }
        (_, _, Content::Image { media, .. }) if media.path.is_some() => {
            let path = media.path.as_deref().expect("checked");
            widgets::file_image(ui, path)
        }
        _ => return false,
    };
    // The texture's shape is known once it is decoded; until then the cell
    // is a plain surface rather than a stretched placeholder.
    let Ok(egui::load::TexturePoll::Ready { texture }) = image.load_for_size(ui.ctx(), rect.size())
    else {
        ui.painter().rect_filled(rect, 8.0, palette.surface);
        return true;
    };
    // Cover the square: the longer side is cropped at both ends.
    let (width, height) = (texture.size.x.max(1.0), texture.size.y.max(1.0));
    let uv = if width > height {
        let cut = (1.0 - height / width) / 2.0;
        Rect::from_min_max(pos2(cut, 0.0), pos2(1.0 - cut, 1.0))
    } else {
        let cut = (1.0 - width / height) / 2.0;
        Rect::from_min_max(pos2(0.0, cut), pos2(1.0, 1.0 - cut))
    };
    image.uv(uv).corner_radius(8.0).paint_at(ui, rect);
    true
}

/// The chat's documents, newest first: a file icon, the name, and its
/// pages, size and day. A row goes to its message.
fn docs_list(app: &mut App, ui: &mut egui::Ui, listing: &ChatMedia, overlay: bool) {
    let palette = app.palette;
    if listing.docs.is_empty() {
        widgets::empty_state(
            ui,
            &palette,
            Icon::FileText,
            &crate::i18n::gettext(app.locale, "No documents"),
            &crate::i18n::gettext(app.locale, "Files shared in this chat will show here."),
        );
        return;
    }
    // `show_rows` reads the spacing from outside its closure.
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .id_salt(("info-docs", listing.chat.as_str()))
        .auto_shrink([false, false])
        .show_rows(ui, ROW_HEIGHT, listing.docs.len(), |ui, range| {
            for message in &listing.docs[range] {
                let Content::Document {
                    media,
                    file_name,
                    pages,
                    ..
                } = &message.content
                else {
                    continue;
                };
                let mut detail = Vec::new();
                detail.extend(super::conversation::page_count(app.locale, *pages));
                detail.push(crate::util::bytes(media.size));
                detail.push(crate::util::chat_stamp(app.locale, message.timestamp));
                if item_row(app, ui, Icon::FileText, file_name, &detail.join(" · ")).clicked() {
                    go_to(app, message, overlay);
                }
            }
        });
}

/// The web links written in the chat, newest first: the preview's title or
/// the address, and the site. A row opens the address in the browser.
fn links_list(app: &mut App, ui: &mut egui::Ui, listing: &ChatMedia) {
    let palette = app.palette;
    if listing.links.is_empty() {
        widgets::empty_state(
            ui,
            &palette,
            Icon::ExternalLink,
            &crate::i18n::gettext(app.locale, "No links"),
            &crate::i18n::gettext(app.locale, "Links shared in this chat will show here."),
        );
        return;
    }
    // `show_rows` reads the spacing from outside its closure.
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .id_salt(("info-links", listing.chat.as_str()))
        .auto_shrink([false, false])
        .show_rows(ui, ROW_HEIGHT, listing.links.len(), |ui, range| {
            for link in &listing.links[range] {
                let title = link.title.as_deref().unwrap_or(&link.url);
                let detail = format!(
                    "{} · {}",
                    domain(&link.url),
                    crate::util::chat_stamp(app.locale, link.timestamp)
                );
                if item_row(app, ui, Icon::ExternalLink, title, &detail).clicked() {
                    app.actions.push(Action::OpenUrl(link.url.clone()));
                }
            }
        });
}

/// One document or link row: an icon in a tile, a title, and a detail line.
/// A pointer and accessibility target, like a chat row, not a Tab stop.
fn item_row(
    app: &mut App,
    ui: &mut egui::Ui,
    icon: Icon,
    title: &str,
    detail: &str,
) -> egui::Response {
    let palette = app.palette;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{title}, {detail}"))
    });
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let tile = Rect::from_center_size(
            pos2(rect.left() + MARGIN + 20.0, rect.center().y),
            Vec2::splat(40.0),
        );
        ui.painter().rect_filled(tile, 8.0, palette.surface);
        theme::paint_icon(ui, icon, tile, 20.0, palette.secondary);
        let left = tile.right() + 12.0;
        let width = rect.right() - MARGIN - left;
        let name = widgets::line(ui, title, theme::medium(13.5), palette.text, width, 1);
        name.paint(ui, pos2(left, rect.top() + 12.0), palette.text);
        let line = widgets::line(ui, detail, theme::regular(12.0), palette.dim, width, 1);
        line.paint(ui, pos2(left, rect.top() + 33.0), palette.dim);
        ui.painter().hline(
            left..=rect.right() - MARGIN,
            rect.bottom() - 0.5,
            Stroke::new(1.0, palette.outline),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Says the open tab's list was cut, above it, when the archive held more
/// than it carries.
fn truncated_note(app: &App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(MARGIN);
        let line = widgets::line(
            ui,
            &crate::i18n::gettext(app.locale, "Only the newest items are listed."),
            theme::regular(12.0),
            palette.dim,
            ui.available_width() - MARGIN,
            2,
        );
        let (rect, _) = ui.allocate_exact_size(line.size(), Sense::hover());
        line.paint(ui, rect.min, palette.dim);
    });
    ui.add_space(4.0);
}

/// A tab's label. The words are short, so each carries the context that
/// tells a translator where it sits.
pub fn tab_label(app: &App, tab: MediaTab) -> String {
    match tab {
        MediaTab::Media => crate::i18n::pgettext(app.locale, "info tab", "Media"),
        MediaTab::Docs => crate::i18n::pgettext(app.locale, "info tab", "Docs"),
        MediaTab::Links => crate::i18n::pgettext(app.locale, "info tab", "Links"),
    }
    .into_owned()
}

/// The host an address opens, without a leading `www.`. It is parsed, not
/// sliced, so userinfo such as `bank.example@` cannot pose as the site.
pub fn domain(url: &str) -> String {
    let parsed = reqwest::Url::parse(url)
        .or_else(|_| reqwest::Url::parse(&format!("https://{url}")))
        .ok();
    match parsed.as_ref().and_then(reqwest::Url::host_str) {
        Some(host) => host.trim_start_matches("www.").to_owned(),
        None => url.to_owned(),
    }
}

/// A link-coloured line of text that does something in the panel, such as
/// the description's Read more.
fn text_link(ui: &mut egui::Ui, palette: &theme::Palette, label: &str, stop: u8) -> egui::Response {
    let line = widgets::line(
        ui,
        label,
        theme::medium(13.0),
        palette.link,
        ui.available_width(),
        1,
    );
    let (rect, response) = ui.allocate_exact_size(line.size(), Sense::click());
    let response = response.tab_stop(Stop::InfoControl(stop));
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect.expand(2.0), 4.0);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, label));
    if ui.is_rect_visible(rect) {
        line.paint(ui, rect.min, palette.link);
        if response.hovered() {
            let y = rect.bottom() - 1.0;
            ui.painter()
                .hline(rect.x_range(), y, Stroke::new(1.0, palette.link));
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A row that leads somewhere: an icon in a round tile, a label, and a
/// chevron, as the panel's "Group permissions" and "Add members".
fn nav_row(app: &mut App, ui: &mut egui::Ui, icon: Icon, label: &str, stop: u8) -> egui::Response {
    let palette = app.palette;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let response = response.tab_stop(Stop::InfoControl(stop));
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, 6.0);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter()
                .rect_filled(rect.expand2(vec2(6.0, 0.0)), 6.0, palette.surface_hover);
        }
        let tile = Rect::from_center_size(
            pos2(rect.left() + MEMBER_AXIS, rect.center().y),
            Vec2::splat(32.0),
        );
        ui.painter()
            .circle_filled(tile.center(), 16.0, palette.accent.gamma_multiply(0.16));
        theme::paint_icon(ui, icon, tile, 17.0, palette.accent);
        let text_x = rect.left() + MEMBER_TEXT;
        let line = widgets::line(
            ui,
            label,
            theme::medium(13.5),
            palette.text,
            (rect.right() - 36.0 - text_x).max(20.0),
            1,
        );
        line.paint(
            ui,
            pos2(text_x, rect.center().y - line.size().y / 2.0),
            palette.text,
        );
        let chevron = Rect::from_center_size(
            pos2(rect.right() - CHEVRON_FROM_END, rect.center().y),
            Vec2::splat(18.0),
        );
        theme::paint_icon(ui, Icon::ChevronRight, chevron, 20.0, palette.dim);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// How many people are in the group, and the way to search them.
fn members_heading(app: &mut App, ui: &mut egui::Ui, count: usize) {
    let palette = app.palette;
    let heading = crate::i18n::ngettext(app.locale, "{} member", "{} members", count as u32)
        .replace("{}", &count.to_string());
    let label = crate::i18n::gettext(app.locale, "Search members");
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), egui::Sense::hover());
    let font = theme::medium(14.0);
    let line = widgets::line(
        ui,
        &heading,
        font.clone(),
        palette.secondary,
        rect.width() - 48.0,
        1,
    );
    let (cap_top, baseline) = widgets::section::cap_span(ui, font);
    let top = rect.center().y - (cap_top + baseline) / 2.0;
    line.paint(ui, egui::pos2(rect.left(), top), palette.secondary);
    // The icon ends where the admin tags below it end.
    let side = 20.0 + theme::ICON_BUTTON_PAD;
    let button = egui::Rect::from_center_size(
        egui::pos2(rect.right() - 10.0, rect.center().y),
        Vec2::splat(side),
    );
    // A child of its own: the button reaches past the column on the right, and
    // a scope would hand that width to the pane, which would then grow.
    let mut corner = ui.new_child(egui::UiBuilder::new().max_rect(button));
    let response = theme::icon_button(
        &mut corner,
        Icon::Search,
        20.0,
        palette.secondary,
        palette.text,
        &label,
    )
    .tab_stop(Stop::InfoControl(SEARCH_MEMBERS_STOP));
    if app.info_focus == Some(InfoFocus::MembersRow) && count <= MEMBERS_SHOWN {
        app.info_focus = None;
        response.request_focus();
    }
    if response.clicked() {
        app.actions.push(Action::ShowInfo(InfoView::Members));
    }
}

/// One thing to do with the group's members, on the same columns as the
/// people under it: a solid disc where they have their photo.
fn member_action_row(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    icon: Icon,
    label: &str,
    stop: u8,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), MEMBER_ROW),
        egui::Sense::click(),
    );
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .tab_stop(Stop::InfoControl(stop));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    theme::reveal_focus(&response);
    if response.hovered() {
        ui.painter().rect_filled(
            rect.expand2(Vec2::new(6.0, 0.0)),
            6.0,
            palette.surface_hover,
        );
    }
    let disc = egui::Rect::from_center_size(
        egui::pos2(rect.left() + MEMBER_AXIS, rect.center().y),
        Vec2::splat(DISC),
    );
    ui.painter()
        .circle_filled(disc.center(), DISC / 2.0, palette.text);
    theme::paint_icon(ui, icon, disc, DISC_ICON, palette.panel);
    let font = theme::regular(16.0);
    let line = widgets::line(
        ui,
        label,
        font.clone(),
        palette.text,
        rect.width() - MEMBER_TEXT,
        1,
    );
    let (cap_top, baseline) = widgets::section::cap_span(ui, font);
    let top = rect.center().y - (cap_top + baseline) / 2.0;
    line.paint(ui, egui::pos2(rect.left() + MEMBER_TEXT, top), palette.text);
    theme::focus_outline(ui, response.id, rect, 6.0);
    response
}

/// The group's invite link and the ways to hand it over. Resetting it is
/// for admins, last and in red.
fn invite_link_view(app: &mut App, ui: &mut egui::Ui, id: &str) {
    use crate::group_admin::LinkState;
    let palette = app.palette;
    let locale = app.locale;
    let l = |text: &'static str| crate::i18n::gettext(locale, text);
    let focus_back = app.info_focus == Some(InfoFocus::Back);
    if focus_back {
        app.info_focus = None;
    }
    header(
        app,
        ui,
        Icon::ChevronLeft,
        &l("Back"),
        &l("Invite via link"),
        Action::ShowInfo(InfoView::Overview),
        focus_back,
    );
    let state = app
        .info_invite
        .as_ref()
        .filter(|(chat, _)| chat == id)
        .map(|(_, state)| state.clone());
    if state.is_none() {
        app.actions.push(Action::FetchInviteLink(id.to_owned()));
    }
    let state = state.unwrap_or(LinkState::Loading);
    let known = matches!(state, LinkState::Known(_));
    let Some((name, can_manage, approval)) = app.chat(id).map(|chat| {
        (
            chat.name.clone(),
            chat.can_manage_group(),
            chat.group_settings
                .as_ref()
                .map(|settings| settings.approval),
        )
    }) else {
        return;
    };
    let picture = app.avatar(id);
    egui::ScrollArea::vertical()
        .id_salt("invite_link")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            padded(ui, |ui| {
                ui.add_space(16.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    widgets::avatar(
                        ui,
                        &palette,
                        &name,
                        id,
                        widgets::avatar_size::LG,
                        picture.as_deref(),
                    );
                    let shown = ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.set_width(ui.available_width());
                        widgets::line(
                            ui,
                            &name,
                            theme::regular(16.0),
                            palette.text,
                            ui.available_width(),
                            1,
                        )
                        .show(ui, palette.text);
                        match &state {
                            LinkState::Known(link) => {
                                theme::selectable_text(
                                    ui,
                                    link.as_str(),
                                    theme::regular(14.0),
                                    palette.link,
                                );
                            }
                            LinkState::Loading => {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    let (spin, _) = ui.allocate_exact_size(
                                        Vec2::splat(16.0),
                                        egui::Sense::hover(),
                                    );
                                    theme::paint_spinner(ui, spin, 12.0, palette.secondary);
                                    theme::text(
                                        ui,
                                        l("Getting the link…"),
                                        theme::regular(14.0),
                                        palette.secondary,
                                    );
                                });
                            }
                            LinkState::Failed(failure) => {
                                theme::paragraph(
                                    ui,
                                    failure.link_message(locale),
                                    theme::regular(14.0),
                                    palette.secondary,
                                );
                                ui.add_space(4.0);
                                if theme::soft_button(
                                    ui,
                                    &palette,
                                    Some(Icon::Refresh),
                                    &l("Try again"),
                                    false,
                                )
                                .tab_stop(Stop::InfoControl(RETRY_STOP))
                                .clicked()
                                {
                                    app.actions.push(Action::FetchInviteLink(id.to_owned()));
                                }
                            }
                        }
                    });
                    ui.ctx().data_mut(|data| {
                        data.insert_temp(invite_link_id(), shown.response.rect);
                    });
                });
                if let Some(approval) = approval {
                    ui.add_space(12.0);
                    let note = if approval {
                        l("An admin must approve people who open this link. To change this, open the group permissions.")
                    } else {
                        l("People can join with this link without an admin's approval. To change this, open the group permissions.")
                    };
                    let line = widgets::line(
                        ui,
                        &note,
                        theme::regular(14.0),
                        palette.secondary,
                        ui.available_width() - 64.0,
                        8,
                    );
                    let (rect, response) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), line.size().y.max(24.0)),
                        egui::Sense::hover(),
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Label, true, note.as_ref())
                    });
                    let (cap_top, baseline) =
                        widgets::section::cap_span(ui, theme::regular(14.0));
                    // The icon sits on the first line of the note.
                    let slot = egui::Rect::from_center_size(
                        egui::pos2(
                            rect.left() + widgets::avatar_size::LG / 2.0,
                            rect.top() + (cap_top + baseline) / 2.0,
                        ),
                        Vec2::splat(20.0),
                    );
                    theme::paint_icon(ui, Icon::UserClock, slot, 20.0, palette.secondary);
                    line.paint(
                        ui,
                        egui::pos2(rect.left() + 64.0, rect.top()),
                        palette.secondary,
                    );
                }
            });
            ui.add_space(8.0);
            divider(ui, &palette);
            let (_, send) = list_row(
                ui,
                &palette,
                Icon::MessageCircle,
                &l("Send link via WhatsApp"),
                Tone::Plain,
                known,
                None,
                SEND_LINK_STOP,
            );
            if send.clicked() {
                app.actions.push(Action::ShowDialog(Dialog::Forward {
                    chat: id.to_owned(),
                    messages: Vec::new(),
                }));
            }
            let (_, email) = list_row(
                ui,
                &palette,
                Icon::Mail,
                &l("Invite via email"),
                Tone::Plain,
                known,
                None,
                INVITE_EMAIL_STOP,
            );
            if email.clicked() {
                app.actions
                    .push(Action::ShowDialog(Dialog::InviteByEmail(id.to_owned())));
            }
            let (rect, copy) = list_row(
                ui,
                &palette,
                Icon::Copy,
                &l("Copy link"),
                Tone::Plain,
                known,
                None,
                COPY_LINK_STOP,
            );
            ui.ctx()
                .data_mut(|data| data.insert_temp(copy_link_id(), rect));
            if copy.clicked() {
                app.actions.push(Action::CopyInviteLink(id.to_owned()));
            }
            if can_manage {
                let (rect, reset) = list_row(
                    ui,
                    &palette,
                    Icon::CircleMinus,
                    &l("Reset link"),
                    Tone::Danger,
                    !matches!(state, LinkState::Loading),
                    None,
                    RESET_LINK_STOP,
                );
                ui.ctx()
                    .data_mut(|data| data.insert_temp(reset_link_id(), rect));
                if reset.clicked() {
                    app.actions
                        .push(Action::ShowDialog(Dialog::ConfirmResetInviteLink(
                            id.to_owned(),
                        )));
                }
            }
            ui.add_space(16.0);
        });
}

/// The member menu: the changes we may make to them, then their panel, their
/// chat, and their number. Returns what was picked.
fn member_menu(
    ui: &mut fastframe_ui::MenuUi<'_>,
    locale: crate::i18n::Locale,
    name: &str,
    changes: &[crate::group_admin::MemberChange],
    copyable: bool,
) -> Option<MemberChoice> {
    let mut picked = None;
    for change in changes {
        let (icon, label) = member_menu_item(locale, *change);
        if super::menu::item(ui, Some(icon), &label) {
            picked = Some(MemberChoice::Change(*change));
        }
    }
    let label = crate::i18n::gettext(locale, "Contact info");
    if super::menu::item(ui, Some(Icon::Info), &label) {
        picked = Some(MemberChoice::Info);
    }
    let short: String = name.trim_start_matches('~').chars().take(24).collect();
    let label = crate::i18n::gettext(locale, "Chat with {name}").replace("{name}", &short);
    if super::menu::item(ui, Some(Icon::MessageCircle), &label) {
        picked = Some(MemberChoice::Message);
    }
    if copyable {
        let label = crate::i18n::gettext(locale, "Copy number");
        if super::menu::item(ui, Some(Icon::Copy), &label) {
            picked = Some(MemberChoice::Copy);
        }
    }
    picked
}

fn member_menu_item(
    locale: crate::i18n::Locale,
    change: crate::group_admin::MemberChange,
) -> (Icon, String) {
    use crate::group_admin::MemberChange;
    match change {
        MemberChange::Promote => (
            Icon::Shield,
            crate::i18n::gettext(locale, "Make group admin").into_owned(),
        ),
        MemberChange::Demote => (
            Icon::ShieldOff,
            crate::i18n::gettext(locale, "Dismiss as admin").into_owned(),
        ),
        MemberChange::Remove => (
            Icon::UserMinus,
            crate::i18n::gettext(locale, "Remove from group").into_owned(),
        ),
    }
}

/// The group's permissions, for its admins: what members may do, as
/// WhatsApp's own "Group permissions" lists it. A switch moves once
/// WhatsApp accepts the change.
fn permissions_view(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    use crate::group_admin::Permission;
    let palette = app.palette;
    let locale = app.locale;
    let back = crate::i18n::gettext(locale, "Back");
    let title = crate::i18n::gettext(locale, "Group permissions");
    let focus_back = app.info_focus == Some(InfoFocus::Back);
    if focus_back {
        app.info_focus = None;
    }
    header(
        app,
        ui,
        Icon::ChevronLeft,
        &back,
        &title,
        Action::ShowInfo(InfoView::Overview),
        focus_back,
    );
    let values: Vec<(Permission, Option<bool>)> = app
        .chat(chat)
        .map(|row| {
            Permission::ALL
                .iter()
                .map(|permission| (*permission, permission.value(row)))
                .collect()
        })
        .unwrap_or_default();
    let saving = app.group_saving.contains(chat);
    let mut changed = None;
    egui::ScrollArea::vertical()
        .id_salt(("group-permissions", chat))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin::symmetric(MARGIN as i8, 12))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for (index, (permission, value)) in values.iter().enumerate() {
                        if index == 0 || *permission == Permission::ApproveMembers {
                            if index > 0 {
                                ui.add_space(8.0);
                            }
                            let heading = if *permission == Permission::ApproveMembers {
                                crate::i18n::gettext(locale, "Admins can:")
                            } else {
                                crate::i18n::gettext(locale, "Members can:")
                            };
                            theme::text(ui, heading, theme::medium(12.5), palette.secondary);
                        }
                        let stop = TAB_STOP + index as u8;
                        if let Some(members) =
                            permission_row(app, ui, *permission, *value, !saving, stop)
                        {
                            changed = Some((*permission, members));
                        }
                    }
                    if saving {
                        theme::text(
                            ui,
                            crate::i18n::gettext(locale, "Saving…"),
                            theme::regular(12.5),
                            palette.dim,
                        );
                    }
                });
        });
    if let Some((permission, members)) = changed {
        app.actions.push(Action::SetGroupPermission {
            chat: chat.to_owned(),
            permission,
            members,
        });
    }
}

/// One permission: its label and line, and a switch. Returns the value
/// asked for when the switch is turned.
fn permission_row(
    app: &App,
    ui: &mut egui::Ui,
    permission: crate::group_admin::Permission,
    value: Option<bool>,
    enabled: bool,
    stop: u8,
) -> Option<bool> {
    let palette = app.palette;
    let label = permission.label(app.locale);
    let description = permission.description(app.locale);
    let mut turned = None;
    let row = ui.horizontal(|ui| {
        let switch_room = 52.0;
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - switch_room).max(80.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            let width = ui.available_width();
            let title = widgets::line(ui, &label, theme::medium(14.0), palette.text, width, 2);
            let (spot, _) = ui.allocate_exact_size(title.size(), Sense::hover());
            title.paint(ui, spot.min, palette.text);
            let line = widgets::line(
                ui,
                &description,
                theme::regular(12.5),
                palette.secondary,
                width,
                usize::MAX,
            );
            let (spot, _) = ui.allocate_exact_size(line.size(), Sense::hover());
            line.paint(ui, spot.min, palette.secondary);
        });
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let mut on = value.unwrap_or(false);
            let response = ui
                .add_enabled_ui(enabled && value.is_some(), |ui| {
                    widgets::switch(ui, &mut on).tab_stop(Stop::InfoControl(stop))
                })
                .inner;
            theme::reveal_focus(&response);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), on, &label)
            });
            ui.ctx()
                .data_mut(|data| data.insert_temp(permission_switch_id(permission), response.rect));
            if response.changed() {
                turned = Some(on);
            }
        });
    });
    let _ = row;
    ui.add_space(4.0);
    turned
}

/// Where the "Group permissions" row was drawn, for interaction tests.
pub fn permissions_row_id() -> egui::Id {
    egui::Id::unique("group-permissions-row")
}

/// Where the "Add members" row was drawn, for interaction tests.
pub fn add_members_row_id() -> egui::Id {
    egui::Id::unique("group-add-members-row")
}

/// Where the Invite via link row was drawn, for tests.
pub fn invite_row_id() -> egui::Id {
    egui::Id::unique("info_invite_row")
}

/// Where the invite link block was drawn, for interaction tests.
pub fn invite_link_id() -> egui::Id {
    egui::Id::unique("group-invite-link")
}

/// Where Copy link was drawn, for interaction tests.
pub fn copy_link_id() -> egui::Id {
    egui::Id::unique("group-copy-link")
}

/// Where Reset link was drawn, for interaction tests.
pub fn reset_link_id() -> egui::Id {
    egui::Id::unique("group-reset-link")
}

/// Where a permission's switch was drawn, for interaction tests.
pub fn permission_switch_id(permission: crate::group_admin::Permission) -> egui::Id {
    egui::Id::unique(("group-permission", permission))
}

/// Where the members' View all row was drawn, for layout tests.
pub fn view_members_id() -> egui::Id {
    egui::Id::unique("info-view-members")
}

/// Where the groups in common's View all row was drawn, for layout tests.
pub fn view_common_groups_id() -> egui::Id {
    egui::Id::unique("info-view-common-groups")
}

/// Where the description's Read more was drawn, for layout tests.
pub fn read_more_id() -> egui::Id {
    egui::Id::unique("info-read-more")
}

/// The Members page's search field.
pub fn member_search_id() -> egui::Id {
    egui::Id::unique("info-member-search")
}

/// Where a member's row was drawn, for layout tests.
#[cfg(any(test, feature = "demo"))]
pub fn member_row_id(member: &str) -> egui::Id {
    egui::Id::unique(("info-member-row", member))
}

/// How many members the Members page lists for its search, for tests.
#[cfg(any(test, feature = "demo"))]
pub fn member_matches_id() -> egui::Id {
    egui::Id::unique("info-member-matches")
}

/// Where a member's menu button was drawn, for interaction tests.
#[cfg(any(test, feature = "demo"))]
pub fn member_menu_id(member: &str) -> egui::Id {
    egui::Id::unique(("group-member-menu", member))
}

/// Where the pencil that renames a group was drawn, for interaction tests.
pub fn group_name_button_id() -> egui::Id {
    egui::Id::unique("group-name-edit")
}

/// Where the group photo that opens its menu was drawn, for interaction tests.
pub fn group_photo_id() -> egui::Id {
    egui::Id::unique("group-photo")
}

/// The group's big photo, which opens a menu to change or remove it.
fn group_photo(
    app: &App,
    ui: &mut egui::Ui,
    name: &str,
    id: &str,
    size: f32,
    picture: Option<&std::path::Path>,
) -> Option<Action> {
    let palette = app.palette;
    // A photo that is there opens full size, as anyone's does; changing or
    // removing it moves to the right-click menu. With no photo yet, a click
    // offers to add one.
    let label = crate::i18n::gettext(
        app.locale,
        if picture.is_some() {
            "View photo"
        } else {
            "Change group photo"
        },
    );
    let response = widgets::clickable_avatar(ui, &palette, name, id, size, picture, &label)
        .tab_stop(Stop::InfoControl(PHOTO_STOP))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label.as_ref());
    ui.ctx()
        .data_mut(|data| data.insert_temp(group_photo_id(), response.rect));
    let change = crate::i18n::gettext(app.locale, "Change photo");
    let remove = crate::i18n::gettext(app.locale, "Remove photo");
    let mut chosen = None;
    let items = |ui: &mut fastframe_ui::MenuUi<'_>, chosen: &mut Option<Action>| {
        if super::menu::item(ui, Some(Icon::Image), &change) {
            *chosen = Some(Action::PickGroupPicture(id.to_owned()));
        }
        // Only a photo that is there can be removed.
        if picture.is_some() && super::menu::item(ui, Some(Icon::Trash), &remove) {
            *chosen = Some(Action::RemoveGroupPicture(id.to_owned()));
        }
    };
    if let Some(picture) = picture {
        if response.clicked() {
            chosen = Some(view_photo(picture));
        }
        fastframe_ui::Menu::new().show_context(&response, |ui| items(ui, &mut chosen));
    } else {
        fastframe_ui::Menu::new().show(&response, |ui| items(ui, &mut chosen));
    }
    chosen
}

/// Selectable text with WhatsApp's markup whose web addresses open when
/// clicked, as they do in a message: the clicked address, if any, and
/// whether the text was cut short at `lines` lines.
fn linked_text(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    text: &str,
    size: f32,
    lines: Option<usize>,
) -> (Option<String>, bool) {
    let mut clamped = false;
    let url = linked_text_inner(ui, palette, text, size, lines, &mut clamped);
    (url, clamped)
}

fn linked_text_inner(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    text: &str,
    size: f32,
    lines: Option<usize>,
    clamped: &mut bool,
) -> Option<String> {
    let style = crate::markup::Style {
        size,
        color: palette.text,
        secondary: palette.secondary,
        link: palette.link,
        mention: palette.accent,
    };
    let laid = crate::markup::layout(ui, text, &[], &style, ui.available_width());
    // Cut short, the text keeps its whole layout and only the first lines
    // show: markup and emoji stay as they are, and copying a selection that
    // runs past the fold still gets the original text.
    let mut size = laid.galley.size();
    if let Some(lines) = lines
        && laid.galley.rows.len() > lines
        && let Some(row) = laid.galley.rows.get(lines.saturating_sub(1))
    {
        size.y = row.rect().max.y;
        *clamped = true;
    }
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    // Register the emoji placements so a copy restores the original sequences.
    if let Some(rows) = ui.ctx().data(|data| {
        data.get_temp::<std::sync::Arc<std::sync::Mutex<Vec<crate::transcript::Row>>>>(
            egui::Id::unique("copy-rows"),
        )
    }) {
        rows.lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(crate::transcript::Row {
                body: laid.galley.text().to_owned(),
                placements: laid.placements().to_vec(),
                ..Default::default()
            });
    }
    let visible = ui.is_rect_visible(rect);
    ui.scope(|ui| {
        ui.shrink_clip_rect(rect);
        crate::markup::paint_selectable(ui, &laid, &response, rect.min, palette.text, visible);
    });
    let pos = response.hover_pos()?;
    // Past a line's end the nearest character would be its last one.
    laid.galley
        .rows
        .iter()
        .any(|row| Rect::from_min_size(rect.min + row.pos.to_vec2(), row.row.size).contains(pos))
        .then_some(())?;
    let cursor = laid.galley.cursor_from_pos(pos - rect.min);
    let url = laid.link_at(cursor.index.0)?;
    if url.starts_with("tel:") {
        return None;
    }
    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    response.clicked().then(|| url.to_owned())
}

/// The description's editor: `Some(true)` to save and `Some(false)` to cancel.
/// Enter starts a new line, as a description may have several.
fn group_description_field(app: &App, ui: &mut egui::Ui, draft: &mut String) -> Option<bool> {
    let palette = app.palette;
    let hint = crate::i18n::gettext(app.locale, "Group description");
    let field = Frame::new()
        .fill(palette.surface)
        .corner_radius(CornerRadius::same(theme::RADIUS))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(draft)
                    .id(group_description_field_id())
                    .hint_text(
                        egui::RichText::new(hint.as_ref())
                            .color(palette.dim)
                            .font(theme::regular(13.5)),
                    )
                    .font(theme::regular(13.5))
                    .text_color(palette.text)
                    .frame(Frame::NONE)
                    .char_limit(crate::model::GROUP_DESCRIPTION_LIMIT)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            )
        });
    theme::focus_outline(
        ui,
        field.inner.id,
        field.response.rect,
        f32::from(theme::RADIUS),
    );
    if ui.memory(|memory| memory.focused().is_none()) {
        field.inner.request_focus();
    }
    let mut outcome = None;
    ui.horizontal(|ui| {
        if theme::icon_button(
            ui,
            Icon::Check,
            18.0,
            palette.secondary,
            palette.accent,
            &crate::i18n::gettext(app.locale, "Save description"),
        )
        .clicked()
        {
            outcome = Some(true);
        }
        if theme::icon_button(
            ui,
            Icon::X,
            18.0,
            palette.secondary,
            palette.text,
            &crate::i18n::gettext(app.locale, "Cancel"),
        )
        .clicked()
        {
            outcome = Some(false);
        }
    });
    outcome
}

fn group_description_field_id() -> egui::Id {
    egui::Id::unique("group-description-field")
}

/// A name field's text. At rest it is one line that ends in an ellipsis where
/// the field ends; with focus it is the whole text, which scrolls to the caret.
fn name_field_galley(
    ui: &egui::Ui,
    text: &str,
    format: &egui::TextFormat,
    width: f32,
    focused: bool,
) -> std::sync::Arc<egui::Galley> {
    if focused || !width.is_finite() {
        return crate::bidi::layout_field(ui, text, format);
    }
    let mut format = format.clone();
    format.line_height = Some(ui.fonts_mut(|fonts| fonts.row_height(&format.font_id)));
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    job.break_on_newline = false;
    crate::bidi::layout_job(ui, job)
}

/// The group name being typed. Returns `Some(true)` when Enter or the check
/// submits it, `Some(false)` when the cross cancels it.
fn group_name_field(app: &App, ui: &mut egui::Ui, draft: &mut String) -> Option<bool> {
    let palette = app.palette;
    let mut outcome = None;
    // The design system's field, as wide as the rows under it: the panel's
    // margins on both sides. The check and the cross sit inside it, at the
    // end of the text's row, as in the contact's editor.
    let width = (ui.available_width() - 2.0 * PAD).max(120.0);
    ui.allocate_ui_with_layout(vec2(width, 0.0), egui::Layout::top_down(Align::Min), |ui| {
        let format = egui::TextFormat::simple(theme::regular(16.0), palette.text);
        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, width: f32| {
            let focused = ui.memory(|memory| memory.has_focus(group_name_field_id()));
            name_field_galley(ui, text.as_str(), &format, width, focused)
        };
        let align = if crate::bidi::base_rtl(draft) {
            Align::RIGHT
        } else {
            Align::LEFT
        };
        let label = crate::i18n::gettext(app.locale, "Group name");
        let save = crate::i18n::gettext(app.locale, "Save name (Enter)");
        let cancel = crate::i18n::gettext(app.locale, "Cancel (Escape)");
        let empty = draft.is_empty();
        let mut confirm = false;
        let mut dismiss = false;
        let mut buttons = |ui: &mut egui::Ui| {
            // Drawn right to left: the cross is last on the line.
            if theme::icon_button(ui, Icon::X, 18.0, palette.secondary, palette.text, &cancel)
                .clicked()
            {
                dismiss = true;
            }
            if theme::icon_button(
                ui,
                Icon::Check,
                18.0,
                palette.secondary,
                palette.accent,
                &save,
            )
            .clicked()
            {
                confirm = true;
            }
        };
        let field = super::widgets::form_field(
            ui,
            &palette,
            super::widgets::Field {
                label: label.as_ref(),
                trailing_width: 72.0,
                ..super::widgets::Field::default()
            },
            egui::TextEdit::singleline(draft)
                .id(group_name_field_id())
                // WhatsApp refuses longer names.
                .char_limit(crate::model::GROUP_NAME_LIMIT)
                .align(egui::Align2([align, egui::Align::TOP]))
                .layouter(&mut layouter),
            Some(&mut buttons),
        );
        super::widgets::form_field_empty(ui, &field, empty);
        // The line keeps clear of what sits under the field.
        ui.add_space(6.0);
        if confirm {
            outcome = Some(true);
        } else if dismiss {
            outcome = Some(false);
        } else if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            // Read before focus is requested again below: egui answers
            // `lost_focus` from the current focus, not from this frame's input.
            outcome = Some(true);
        } else if ui.memory(|memory| memory.focused().is_none()) {
            field.request_focus();
        }
    });
    outcome
}

/// The group name editor's text field.
pub fn group_name_field_id() -> egui::Id {
    egui::Id::unique("group-name-field")
}

#[cfg(test)]
mod tests {
    /// The picture opens the viewer on its own, not a chat's album (#640).
    #[test]
    fn a_profile_picture_opens_alone_in_the_viewer() {
        let path = std::path::Path::new("/fixture/1_s_whatsapp_net-full.jpg");
        assert!(crate::image_preview::can_view(path));
        let crate::model::Action::PreviewImage {
            path: shown,
            chat,
            message,
            card,
        } = super::view_photo(path)
        else {
            panic!("the viewer");
        };
        assert_eq!(shown, path);
        assert!(chat.is_empty() && message.is_empty() && card.is_none());
    }

    use super::domain;

    #[test]
    fn a_links_site_drops_the_scheme_the_www_and_the_path() {
        assert_eq!(domain("https://spotifast.rocks/"), "spotifast.rocks");
        assert_eq!(
            domain("https://www.rust-lang.org/learn?x=1"),
            "rust-lang.org"
        );
        assert_eq!(domain("engine.rocks#top"), "engine.rocks");
    }

    #[test]
    fn a_links_site_is_the_host_the_browser_opens_not_its_userinfo() {
        assert_eq!(
            domain("https://bank.example@attacker.example/path"),
            "attacker.example"
        );
        assert_eq!(
            domain("https://user:pass@www.attacker.example:8080/"),
            "attacker.example"
        );
    }

    #[test]
    fn a_search_does_not_carry_a_previous_groups_rows() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) = crate::app::App::headless(
            crate::paths::AppDirs::under(directory.path()),
            crate::settings::Settings::default(),
        );
        let mut first = super::MemberList::new(
            "1@g.us",
            vec![
                ("11@s.whatsapp.net".into(), "Ana".into()),
                ("22@s.whatsapp.net".into(), "Ben".into()),
            ],
        );
        first.filter("22");
        assert_eq!(first.row(0).0, "22@s.whatsapp.net");
        app.info_members = Some(first);
        let mut other = crate::model::Chat::new("2@g.us".into(), "Other".into());
        other.participants.push("221@s.whatsapp.net".into());
        app.chats.push(other);
        let mut list = super::take_members(&mut app, "2@g.us");
        list.filter("22");
        assert_eq!(list.shown(), 1);
        assert_eq!(list.row(0).0, "221@s.whatsapp.net");
    }

    #[test]
    fn member_search_keeps_display_order_and_clears_back_to_every_row() {
        let mut list = super::MemberList::new(
            "1@g.us",
            vec![
                ("11@s.whatsapp.net".into(), "Ana".into()),
                ("22@s.whatsapp.net".into(), "Ben".into()),
                ("33@s.whatsapp.net".into(), "Dána".into()),
            ],
        );
        assert_eq!(list.shown(), 3);
        for query in ["ana", " ana "] {
            list.filter(query);
            assert_eq!(list.shown(), 2);
            assert_eq!(list.row(0).1, "Ana");
            assert_eq!(list.row(1).1, "Dána");
        }
        list.filter("Zoe");
        assert_eq!(list.shown(), 0);
        list.filter("+2 2");
        assert_eq!(list.shown(), 1);
        assert_eq!(list.row(0).1, "Ben");
        list.filter(" ");
        assert_eq!(list.shown(), 3);
        assert_eq!(list.row(2).1, "Dána");
        assert!(list.matches.is_none());
    }

    #[test]
    fn groups_in_common_are_the_groups_we_still_share_by_name() {
        use crate::model::Chat;
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) = crate::app::App::headless(
            crate::paths::AppDirs::under(directory.path()),
            crate::settings::Settings::default(),
        );
        let me = "15550001111@s.whatsapp.net";
        app.me = Some(me.to_owned());
        let ada = "1@s.whatsapp.net";
        let group = |id: &str, name: &str, members: &[&str]| {
            let mut chat = Chat::new(id.into(), name.into());
            chat.group_subject_known = true;
            chat.participants = members.iter().map(|member| (*member).to_owned()).collect();
            chat
        };
        let mut left = group("3@g.us", "Left", &[ada, me]);
        left.left = true;
        let mut locked = group("4@g.us", "Locked", &[ada, me]);
        locked.locked = true;
        app.chats = vec![
            group("1@g.us", "Zeta", &[ada, "2@s.whatsapp.net", me]),
            group("2@g.us", "alpha", &[ada, me]),
            group("5@g.us", "Without Ada", &["2@s.whatsapp.net", me]),
            // A member list without us: Ada is still in it, we are not.
            group("6@g.us", "Removed", &[ada]),
            left,
            locked,
            Chat::new(ada.into(), "Ada".into()),
        ];
        let names: Vec<String> = super::groups_in_common(&app, ada)
            .into_iter()
            .map(|(_, name)| name)
            .collect();
        assert_eq!(names, ["alpha", "Zeta"]);
        assert!(super::groups_in_common(&app, "9@s.whatsapp.net").is_empty());
    }
}

#[cfg(test)]
mod contact_action_tests {
    use super::*;

    fn person() -> ActionContext {
        ActionContext {
            group: false,
            mine: false,
            own_conversation: false,
            editable: true,
            saved: true,
            callable: true,
        }
    }

    /// The person's own conversation is already open: no "Message".
    #[test]
    fn a_private_conversation_offers_no_message() {
        let controls = contact_actions(&ActionContext {
            own_conversation: true,
            ..person()
        });
        assert!(!controls.contains(&Control::Message), "{controls:?}");
        assert_eq!(controls, [Control::Call, Control::Video, Control::Search]);
    }

    /// A member opened from a group has no conversation open: "Message".
    #[test]
    fn a_group_member_offers_message_first() {
        let controls = contact_actions(&person());
        assert_eq!(controls.first(), Some(&Control::Message), "{controls:?}");
        assert!(!controls.contains(&Control::Search), "{controls:?}");
    }

    /// A saved contact is renamed; only an unsaved number is added.
    #[test]
    fn add_is_offered_only_for_an_unsaved_number() {
        let saved = contact_actions(&person());
        assert!(!saved.contains(&Control::Add), "{saved:?}");
        let unsaved = contact_actions(&ActionContext {
            saved: false,
            ..person()
        });
        assert!(unsaved.contains(&Control::Add), "{unsaved:?}");
    }

    /// A group in its own window: add people and search; our own panel: none.
    #[test]
    fn groups_and_our_own_panel_offer_only_what_applies() {
        let group = contact_actions(&ActionContext {
            group: true,
            own_conversation: true,
            editable: false,
            ..person()
        });
        assert_eq!(group, [Control::AddMembers, Control::Search]);
        let mine = contact_actions(&ActionContext {
            mine: true,
            editable: false,
            ..person()
        });
        assert!(mine.is_empty(), "{mine:?}");
    }
}
