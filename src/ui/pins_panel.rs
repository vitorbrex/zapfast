//! The chat's pinned-messages list: a panel beside the conversation, in the
//! info panel's place, so it never covers the messages. One item per pin with
//! the sender, the time, the message's words and its attachment. A click on an
//! item goes to its message; the unpin button asks first. An attachment has a
//! download button that uses the ordinary save flow. A photo or a clip shows
//! its thumbnail and opens the chat's viewer; a voice note or an audio file
//! has a play button that drives the chat's player.

use std::path::Path;

use eframe::egui::{self, Color32, Rect, Sense, Vec2, pos2, vec2};

use crate::archive::Pinned;
use crate::model::{Action, Chat, Content, Dialog, MediaState};
use crate::theme::{self, Icon, Palette};

use super::pane::{self, Docking};
use super::widgets;
use crate::app::App;

/// Card padding and the avatar's column.
const CARD_PAD: f32 = 16.0;
const CARD_AVATAR: f32 = widgets::avatar_size::MD;
const CARD_TEXT_LEFT: f32 = CARD_PAD + CARD_AVATAR + 12.0;
/// The list's inset, which is also the highlight's from the panel's edges.
const LIST_PAD: f32 = 8.0;
const CARD_RADIUS: u8 = 12;
/// The card's first row, with the name and the time.
const HEAD_HEIGHT: f32 = 24.0;
/// How many rows of the message's words a card shows.
const CARD_TEXT_ROWS: usize = 4;
/// What sits under the words and the room between them.
const ATTACH_GAP: f32 = 12.0;
const FILE_HEIGHT: f32 = 48.0;
const PLAYER_HEIGHT: f32 = 56.0;
const PLAY_SIDE: f32 = 40.0;
/// A thumbnail's tallest height.
const THUMB_MAX_HEIGHT: f32 = 200.0;
/// The widest and narrowest shape a thumbnail takes; a longer picture is
/// cropped to it, as in the chat.
const THUMB_MAX_RATIO: f32 = 2.0;
const THUMB_MIN_RATIO: f32 = 0.75;
const THUMB_RADIUS: f32 = 10.0;
/// The unpin and download buttons.
const CLOSE_SIDE: f32 = 28.0;

/// The pins the list shows: the live ones, newest first.
pub fn listed(rows: &[Pinned], now: i64) -> Vec<Pinned> {
    let mut live: Vec<Pinned> = rows
        .iter()
        .filter(|row| row.expires_at > now)
        .cloned()
        .collect();
    live.sort_by_key(|row| std::cmp::Reverse(row.pinned_at));
    live
}

/// What a click on "Go to message" does: take the chat to the pin.
pub fn go_to(chat: &str, message: &str) -> Action {
    Action::OpenMessage {
        chat: chat.to_owned(),
        message: message.to_owned(),
    }
}

/// What the X does: ask first, never unpin at once.
pub fn ask_unpin(chat: &str, message: &str) -> Action {
    Action::ShowDialog(Dialog::ConfirmUnpinMessage {
        chat: chat.to_owned(),
        message: message.to_owned(),
    })
}

/// What a click on a pinned photo or clip does, as in the chat: open the
/// viewer (or the system's app for what it cannot show); fetch the file when
/// it is not on the disk; nothing while it is on its way.
pub fn preview_action(
    path: Option<&Path>,
    downloading: bool,
    chat: &str,
    message: &str,
) -> Option<Action> {
    match path {
        Some(path) => Some(match crate::image_preview::open_target(path, true) {
            crate::image_preview::OpenTarget::Preview => Action::PreviewImage {
                path: path.to_path_buf(),
                chat: chat.to_owned(),
                message: message.to_owned(),
                card: None,
            },
            crate::image_preview::OpenTarget::External => Action::OpenFile(path.to_path_buf()),
        }),
        None => fetch(downloading, chat, message),
    }
}

/// What the play button of a pinned voice note or audio file does: the chat's
/// own play action, which also pauses; fetch the file first when it is not on
/// the disk.
pub fn play_action(
    path: Option<&Path>,
    downloading: bool,
    chat: &str,
    message: &str,
) -> Option<Action> {
    match path {
        Some(path) => Some(Action::PlayVoice {
            message: message.to_owned(),
            path: path.to_path_buf(),
        }),
        None => fetch(downloading, chat, message),
    }
}

fn fetch(downloading: bool, chat: &str, message: &str) -> Option<Action> {
    (!downloading).then(|| Action::Download {
        manual: true,
        card: None,
        chat: chat.to_owned(),
        message: message.to_owned(),
    })
}

/// A thumbnail's size: as wide as `width` allows, in the picture's shape
/// kept between the two ratios, and no taller than `max_height`.
fn thumb_size(ratio: f32, width: f32, max_height: f32) -> Vec2 {
    let ratio = ratio.clamp(THUMB_MIN_RATIO, THUMB_MAX_RATIO);
    let mut size = vec2(width, width / ratio);
    if size.y > max_height {
        size = vec2(max_height * ratio, max_height);
    }
    size
}

/// The width left for an item's words and attachment in a list this wide.
fn text_width(width: f32) -> f32 {
    (width - CARD_TEXT_LEFT - CARD_PAD).max(1.0)
}

/// Docks the list beside the open chat when there is room, as the info panel
/// does. Otherwise returns the conversation's rect for [`show_overlay`],
/// drawn after the conversation so it lies on top.
pub fn show(app: &mut App, ui: &mut egui::Ui) -> Option<Rect> {
    // The last pin may expire or be removed while its list is open.
    let now = crate::util::now();
    let gone = app.pins_panel.as_ref().is_some_and(|chat| {
        app.chat_pins
            .get(chat)
            .is_none_or(|rows| rows.iter().all(|row| row.expires_at <= now))
    });
    if gone {
        app.pins_panel = None;
    }
    if !app.pins_visible() {
        ui.ctx().data_mut(|data| data.remove::<bool>(docked_id()));
        return None;
    }
    if super::narrow(ui.ctx()) {
        return Some(ui.available_rect_before_wrap());
    }
    // The two panels take turns in one place, so they share one width.
    let wanted = app.settings.info_pane_width;
    match pane::docked(
        app,
        ui,
        "chat-pins-pane",
        wanted,
        pane::INFO_MIN,
        pane::INFO_CONVERSATION_MIN,
        |app, ui| contents(app, ui, false),
    ) {
        Docking::Docked { width, wanted } => {
            // Only a drag moves the edge off the width asked for.
            if (width - wanted).abs() > 1.0 {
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

/// The list as a page over the whole conversation in a narrow window.
pub fn show_overlay(app: &mut App, ctx: &egui::Context, region: Rect) {
    let width = region.width();
    pane::overlay(app, ctx, "chat-pins-overlay", width, region, |app, ui| {
        contents(app, ui, true)
    });
    ctx.data_mut(|data| data.insert_temp(docked_id(), false));
}

/// Whether the list was docked (`true`) or laid over the chat (`false`) this
/// frame, for interaction tests.
pub fn docked_id() -> egui::Id {
    egui::Id::unique("chat-pins-docked")
}

fn contents(app: &mut App, ui: &mut egui::Ui, overlay: bool) {
    let Some(chat) = app
        .pins_panel
        .clone()
        .and_then(|chat| app.chat(&chat).cloned())
    else {
        return;
    };
    let palette = app.palette;
    let title = crate::i18n::gettext(app.locale, "Pinned messages");
    let close = crate::i18n::gettext(app.locale, "Close");
    super::info::header(app, ui, Icon::X, &close, &title, Action::ClosePins, false);
    let rows = listed(
        app.chat_pins.get(&chat.id).map_or(&[][..], Vec::as_slice),
        crate::util::now(),
    );
    egui::ScrollArea::vertical()
        .id_salt(("pins-list", chat.id.as_str()))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let width = ui.available_width();
            ui.add_space(LIST_PAD);
            for (index, row) in rows.iter().enumerate() {
                let card = prepare(
                    app,
                    ui,
                    &palette,
                    &chat,
                    row,
                    text_width(width),
                    THUMB_MAX_HEIGHT,
                );
                if index > 0 {
                    // A thin line under the words' column parts two pins.
                    let (line, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
                    ui.painter().rect_filled(
                        line.with_min_x(line.left() + CARD_TEXT_LEFT)
                            .with_max_x(line.right() - CARD_PAD),
                        0.0,
                        palette.pane_edge(),
                    );
                }
                paint_card(app, ui, &palette, &chat, row, &card, overlay);
            }
            ui.add_space(LIST_PAD);
        });
}

/// The attachment a pinned message carries, for the strip and the download.
struct File {
    icon: Icon,
    name: String,
    detail: String,
    path: Option<std::path::PathBuf>,
    downloading: bool,
}

/// What a card shows under the words.
enum Attach {
    /// A document, or a picture that has no thumbnail yet.
    File(File),
    /// A photo or a clip: its thumbnail, opening the viewer.
    Visual {
        uri: Option<String>,
        size: Vec2,
        video: bool,
        action: Option<Action>,
    },
    /// A voice note or an audio file: a play button.
    Voice {
        file: File,
        action: Option<Action>,
        state: crate::audio::State,
    },
}

impl Attach {
    fn height(&self) -> f32 {
        match self {
            Self::File(_) => FILE_HEIGHT,
            Self::Visual { size, .. } => size.y,
            Self::Voice { .. } => PLAYER_HEIGHT,
        }
    }
}

/// A card laid out, before it is drawn: the list needs every card's height
/// to size itself.
struct Prepared {
    sender_id: String,
    name: String,
    when: String,
    body: Option<widgets::Line>,
    attach: Option<Attach>,
    height: f32,
}

fn file_of(app: &App, chat: &str, id: &str) -> Option<File> {
    let message = app.conversations.get(chat)?.message(id)?;
    let media = message.content.media()?;
    let (icon, name) = match &message.content {
        Content::Document { file_name, .. } => (Icon::FileText, file_name.clone()),
        Content::Image { .. } => (Icon::Image, "Photo".to_owned()),
        Content::Video { .. } => (Icon::Video, "Video".to_owned()),
        Content::Audio { .. } => (Icon::Music, "Audio".to_owned()),
        _ => return None,
    };
    let name = match (&media.path, &message.content) {
        (Some(path), content) => super::conversation::attachment_name(content, path),
        _ => name,
    };
    Some(File {
        icon,
        name,
        detail: crate::util::bytes(media.size),
        path: media.path.clone(),
        downloading: matches!(media.state, MediaState::Downloading),
    })
}

/// The card's attachment: what its message holds, with the action a click on
/// it runs.
fn attach_of(
    app: &App,
    ui: &egui::Ui,
    chat: &str,
    id: &str,
    text_width: f32,
    thumb_max: f32,
) -> Option<Attach> {
    let mut file = file_of(app, chat, id)?;
    let message = app.conversations.get(chat)?.message(id)?;
    let media = message.content.media()?;
    match &message.content {
        Content::Image { .. } | Content::Video { .. } => {
            let video = matches!(message.content, Content::Video { .. });
            let ratio = match (media.width, media.height) {
                (Some(w), Some(h)) if w > 0 && h > 0 => w as f32 / h as f32,
                _ => 4.0 / 3.0,
            };
            let size = thumb_size(ratio, text_width, thumb_max);
            // As the chat's tile: the file when it is an image on the disk,
            // else the thumbnail the message came with.
            let uri = media
                .path
                .as_ref()
                .filter(|_| !video)
                .map(|path| {
                    let uri =
                        crate::bounded_image::scaled_uri(path, size, ui.ctx().pixels_per_point());
                    crate::image_cache::touch(ui.ctx(), &uri);
                    uri
                })
                .or_else(|| {
                    message
                        .thumbnail
                        .as_deref()
                        .map(|bytes| super::conversation::thumbnail_uri(ui.ctx(), chat, id, bytes))
                });
            if uri.is_none() {
                return Some(Attach::File(file));
            }
            let action = preview_action(file.path.as_deref(), file.downloading, chat, id);
            Some(Attach::Visual {
                uri,
                size,
                video,
                action,
            })
        }
        Content::Audio {
            seconds,
            voice_note,
            ..
        } => {
            file.name = if *voice_note {
                crate::i18n::gettext(app.locale, "Voice message").into_owned()
            } else if file.path.is_some() {
                file.name
            } else {
                crate::i18n::gettext(app.locale, "Audio").into_owned()
            };
            if let Some(seconds) = seconds {
                file.detail = format!("{} · {}", crate::util::duration(*seconds), file.detail);
            }
            let action = play_action(file.path.as_deref(), file.downloading, chat, id);
            Some(Attach::Voice {
                file,
                action,
                state: app.player.status(id).state,
            })
        }
        _ => Some(Attach::File(file)),
    }
}

fn prepare(
    app: &App,
    ui: &egui::Ui,
    palette: &Palette,
    chat: &Chat,
    row: &Pinned,
    text_width: f32,
    thumb_max: f32,
) -> Prepared {
    let locale = app.locale;
    let (sender_id, sender_hint) = app
        .conversations
        .get(&chat.id)
        .and_then(|conversation| conversation.message(&row.id))
        .map(|message| (message.sender.clone(), message.sender_name.clone()))
        .unwrap_or_default();
    let name = if row.from_me {
        crate::i18n::gettext(locale, "You").into_owned()
    } else if sender_id.is_empty() {
        app.chat_title(chat)
    } else {
        app.display_name_or(&sender_id, sender_hint.as_deref())
    };
    let when = format!(
        "{} {}",
        crate::util::day_label(locale, row.sent_at),
        crate::util::clock(row.sent_at)
    );
    let words = crate::markup::plain(&app.resolve_mention_tokens(&row.text), &[]);
    let attach = attach_of(app, ui, &chat.id, &row.id, text_width, thumb_max);
    // Words that only repeat the file's name are left out.
    let repeats = match &attach {
        Some(Attach::File(file)) => file.name == words.trim(),
        _ => false,
    };
    let body = (!words.trim().is_empty() && !repeats).then(|| {
        widgets::line(
            ui,
            &words,
            theme::TextStyle::Body.font(),
            palette.text,
            text_width,
            CARD_TEXT_ROWS,
        )
    });
    let mut height = CARD_PAD + HEAD_HEIGHT;
    if let Some(body) = &body {
        height += body.size().y;
    }
    if let Some(attach) = &attach {
        height += ATTACH_GAP + attach.height();
    }
    height += CARD_PAD;
    Prepared {
        sender_id,
        name,
        when,
        body,
        attach,
        height,
    }
}

/// One pin: the whole item goes to its message. The time gives its place to
/// the unpin button while the pointer or the keyboard is on the item.
fn paint_card(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat: &Chat,
    row: &Pinned,
    card: &Prepared,
    overlay: bool,
) {
    let locale = app.locale;
    let width = ui.available_width();
    let text_width = text_width(width);
    let (rect, _) = ui.allocate_exact_size(vec2(width, card.height), Sense::hover());
    let mark = rect.shrink2(vec2(LIST_PAD, 2.0));
    // The item takes the pointer first, so its own buttons lie on top.
    let item = ui
        .interact(
            mark,
            ui.scope_id().with(("pin-item", &row.id)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let described = format!(
        "{}: {}, {}",
        crate::i18n::gettext(locale, "Go to message"),
        card.name,
        row.text
    );
    item.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &described));
    theme::reveal_focus_in(ui, &item);
    let unpin_key = item.id.with("unpin");
    let unpin_id = ui.data(|data| data.get_temp::<egui::Id>(unpin_key));
    let focused = ui.memory(|memory| memory.focused());
    let active = item.contains_pointer()
        || focused == Some(item.id)
        || (focused.is_some() && focused == unpin_id);
    if active {
        ui.painter()
            .rect_filled(mark, CARD_RADIUS, palette.surface_hover);
    }
    theme::focus_outline(ui, item.id, mark, f32::from(CARD_RADIUS));
    // Avatar, name and time.
    let person = pictured(
        row.from_me,
        app.me.as_deref(),
        card.sender_id.as_str(),
        &chat.id,
    )
    .to_owned();
    let picture = app.avatar(&person);
    let avatar = Rect::from_min_size(
        rect.left_top() + vec2(CARD_PAD, CARD_PAD),
        Vec2::splat(CARD_AVATAR),
    );
    {
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(avatar));
        widgets::avatar(
            ui,
            palette,
            &card.name,
            &person,
            CARD_AVATAR,
            picture.as_deref(),
        );
    }
    let left = rect.left() + CARD_TEXT_LEFT;
    let right = rect.right() - CARD_PAD;
    let top = rect.top() + CARD_PAD;
    let when = widgets::line(
        ui,
        &card.when,
        theme::TextStyle::Caption.font(),
        palette.secondary,
        text_width,
        1,
    );
    let name = widgets::line(
        ui,
        &card.name,
        theme::TextStyle::BodyStrong.font(),
        palette.text,
        (text_width - when.size().x.max(CLOSE_SIDE) - 8.0).max(1.0),
        1,
    );
    let middle = top + name.size().y / 2.0;
    name.paint(ui, pos2(left, top), palette.text);
    if !active {
        when.paint(
            ui,
            pos2(right - when.size().x, middle - when.size().y / 2.0),
            palette.secondary,
        );
    }
    let mut y = top + HEAD_HEIGHT;
    if let Some(body) = &card.body {
        body.paint(ui, pos2(left, y), palette.text);
        y += body.size().y;
    }
    if let Some(attach) = &card.attach {
        y += ATTACH_GAP;
        let at = pos2(left, y);
        match attach {
            Attach::File(file) => {
                let strip = Rect::from_min_size(at, vec2(text_width, FILE_HEIGHT));
                file_strip(app, ui, palette, chat, row, file, strip, None);
            }
            Attach::Voice {
                file,
                action,
                state,
            } => {
                let strip = Rect::from_min_size(at, vec2(text_width, PLAYER_HEIGHT));
                let play = Some((action.as_ref(), *state));
                file_strip(app, ui, palette, chat, row, file, strip, play);
            }
            Attach::Visual {
                uri,
                size,
                video,
                action,
            } => {
                let thumb = Rect::from_min_size(at, *size);
                let shown = Shown {
                    uri: uri.as_deref(),
                    video: *video,
                    action: action.as_ref(),
                };
                visual(app, ui, palette, row, thumb, &shown);
            }
        }
    }
    // Always there for the keyboard; drawn only while the item is active.
    let unpin = {
        let at = Rect::from_center_size(
            pos2(right - CLOSE_SIDE / 2.0, middle),
            Vec2::splat(CLOSE_SIDE),
        );
        let ui = &mut ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("pin-unpin", &row.id))
                .max_rect(at),
        );
        theme::icon_button_sized(
            ui,
            Icon::PinOff,
            CLOSE_SIDE,
            theme::button::GLYPH_SM,
            if active {
                palette.secondary
            } else {
                Color32::TRANSPARENT
            },
            palette.danger,
            &crate::i18n::gettext(locale, "Unpin"),
        )
    };
    ui.data_mut(|data| data.insert_temp(unpin_key, unpin.id));
    if unpin.clicked() {
        app.actions.push(ask_unpin(&chat.id, &row.id));
    } else if item.clicked() {
        app.actions.push(go_to(&chat.id, &row.id));
        // Over the chat, the list would hide the message it leads to.
        if overlay {
            app.actions.push(Action::ClosePins);
        }
    }
}

/// What a thumbnail draws and does.
struct Shown<'a> {
    uri: Option<&'a str>,
    video: bool,
    action: Option<&'a Action>,
}

/// A photo's or clip's thumbnail. A click runs the action: the chat's viewer.
fn visual(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    row: &Pinned,
    thumb: Rect,
    shown: &Shown,
) {
    ui.painter()
        .rect_filled(thumb, THUMB_RADIUS, palette.popover());
    if let Some(uri) = shown.uri {
        super::conversation::paint_cover(ui, uri.to_owned(), thumb, THUMB_RADIUS);
    }
    if shown.video {
        let disc = Rect::from_center_size(thumb.center(), Vec2::splat(PLAY_SIDE + 8.0));
        ui.painter().circle_filled(
            disc.center(),
            disc.width() / 2.0,
            Color32::from_black_alpha(150),
        );
        theme::paint_icon(ui, Icon::Play, disc, 22.0, Color32::WHITE);
    }
    let label = if shown.video {
        crate::i18n::gettext(app.locale, "Play video")
    } else {
        crate::i18n::gettext(app.locale, "Open photo")
    };
    let response = ui
        .interact(
            thumb,
            ui.scope_id().with(("pin-visual", &row.id)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.as_ref()));
    if response.clicked()
        && let Some(action) = shown.action
    {
        app.actions.push(action.clone());
    }
}

/// The attachment's strip: an icon (or, for audio, the play button), its
/// name and detail, and the download. `play` carries the play action and the
/// player's state.
#[allow(clippy::too_many_arguments)]
fn file_strip(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat: &Chat,
    row: &Pinned,
    file: &File,
    strip: Rect,
    play: Option<(Option<&Action>, crate::audio::State)>,
) {
    ui.painter().rect_filled(strip, 12.0, palette.popover());
    let lead = if play.is_some() { PLAY_SIDE } else { 32.0 };
    let icon = Rect::from_center_size(
        pos2(strip.left() + 12.0 + lead / 2.0, strip.center().y),
        Vec2::splat(lead),
    );
    match play {
        Some((action, state)) => {
            let response = ui
                .interact(
                    icon,
                    ui.scope_id().with(("pin-play", &row.id)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.painter().circle_filled(
                icon.center(),
                lead / 2.0,
                if response.hovered() {
                    palette.accent_hover
                } else {
                    palette.accent
                },
            );
            let playing = state == crate::audio::State::Playing;
            let label = if playing {
                crate::i18n::gettext(app.locale, "Pause")
            } else {
                crate::i18n::gettext(app.locale, "Play")
            };
            theme::paint_icon(
                ui,
                if playing { Icon::Pause } else { Icon::Play },
                icon,
                18.0,
                palette.on_accent,
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, label.as_ref())
            });
            if response.clicked()
                && let Some(action) = action
            {
                app.actions.push(action.clone());
            }
        }
        None => {
            ui.painter().rect_filled(icon, 8.0, palette.surface_hover);
            theme::paint_icon(ui, file.icon, icon, 16.0, palette.accent);
        }
    }
    let button = Rect::from_center_size(
        pos2(strip.right() - 8.0 - CLOSE_SIDE / 2.0, strip.center().y),
        Vec2::splat(CLOSE_SIDE),
    );
    let text_left = icon.right() + 12.0;
    let text_width = (button.left() - 8.0 - text_left).max(20.0);
    let name = widgets::line(
        ui,
        &file.name,
        theme::TextStyle::BodyStrong.font(),
        palette.text,
        text_width,
        1,
    );
    let detail = widgets::line(
        ui,
        &file.detail,
        theme::TextStyle::Caption.font(),
        palette.secondary,
        text_width,
        1,
    );
    // The two lines are centred together in the strip.
    let block = name.size().y + detail.size().y;
    let top = strip.center().y - block / 2.0;
    name.paint(ui, pos2(text_left, top), palette.text);
    detail.paint(ui, pos2(text_left, top + name.size().y), palette.secondary);
    let label = crate::i18n::gettext(app.locale, "Download");
    // A child of its own: a scope would move this ui's cursor up to the button
    // and the next card would start over this one.
    let response = {
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(button));
        ui.add_enabled_ui(!file.downloading, |ui| {
            theme::icon_button_sized(
                ui,
                Icon::Download,
                CLOSE_SIDE,
                theme::button::GLYPH_SM,
                palette.secondary,
                palette.text,
                &label,
            )
        })
        .inner
    };
    if response.clicked() {
        app.actions.push(match &file.path {
            Some(path) => Action::SaveAttachmentAs {
                path: path.clone(),
                name: file.name.clone(),
            },
            None => Action::Download {
                manual: true,
                card: None,
                chat: chat.id.clone(),
                message: row.id.clone(),
            },
        });
    }
}

/// Whose picture a card shows: ours on our own message, never the contact's,
/// and the chat's while the sender of someone else's is not known.
fn pictured<'a>(from_me: bool, me: Option<&'a str>, sender: &'a str, chat: &'a str) -> &'a str {
    match (from_me, sender.is_empty()) {
        (true, _) => me.unwrap_or(sender),
        (false, true) => chat,
        (false, false) => sender,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::Pinner;

    fn pin(id: &str, pinned_at: i64, expires_at: i64) -> Pinned {
        Pinned {
            chat: "chat".into(),
            id: id.into(),
            pinned_at,
            expires_at,
            text: String::new(),
            from_me: false,
            sent_at: 0,
            pinner: Pinner::here(),
        }
    }

    /// The list is newest first and leaves out expired pins.
    #[test]
    fn the_list_is_newest_first_without_expired_pins() {
        let rows = [
            pin("old", 10, 1000),
            pin("gone", 20, 50),
            pin("new", 30, 1000),
        ];
        let ids: Vec<_> = listed(&rows, 100).into_iter().map(|row| row.id).collect();
        assert_eq!(ids, ["new", "old"]);
    }

    /// A card marked You carries our picture, also before its message loads.
    #[test]
    fn our_own_pin_never_shows_the_contacts_picture() {
        assert_eq!(pictured(true, Some("me"), "", "chat"), "me");
        assert_eq!(pictured(true, Some("me"), "alias", "chat"), "me");
        assert_eq!(pictured(true, None, "", "chat"), "");
        assert_eq!(pictured(false, Some("me"), "", "chat"), "chat");
        assert_eq!(pictured(false, Some("me"), "ada", "chat"), "ada");
    }

    /// Go to message opens that message; the X asks before it unpins.
    #[test]
    fn go_to_opens_the_message_and_the_x_asks_first() {
        assert!(matches!(
            go_to("chat", "m1"),
            Action::OpenMessage { chat, message } if chat == "chat" && message == "m1"
        ));
        assert!(matches!(
            ask_unpin("chat", "m1"),
            Action::ShowDialog(Dialog::ConfirmUnpinMessage { chat, message })
                if chat == "chat" && message == "m1"
        ));
    }

    /// A picture is cropped to a shape between the two ratios, within the
    /// tallest height.
    #[test]
    fn thumbnails_keep_their_shape_within_bounds() {
        let tall = thumb_size(0.2, 400.0, 150.0);
        assert!(tall.y <= 150.0 && (tall.x / tall.y - THUMB_MIN_RATIO).abs() < 0.01);
        let wide = thumb_size(5.0, 400.0, 400.0);
        assert!((wide.x / wide.y - THUMB_MAX_RATIO).abs() < 0.01);
    }

    /// A pinned photo or clip opens the chat's viewer; one not on the disk is
    /// fetched, once.
    #[test]
    fn a_photo_pin_opens_the_viewer_and_fetches_when_missing() {
        let path = Path::new("photo.jpg");
        assert!(matches!(
            preview_action(Some(path), false, "chat", "m1"),
            Some(Action::PreviewImage { path, chat, message, card: None })
                if path.as_path() == Path::new("photo.jpg") && chat == "chat" && message == "m1"
        ));
        assert!(matches!(
            preview_action(None, false, "chat", "m1"),
            Some(Action::Download { manual: true, card: None, chat, message })
                if chat == "chat" && message == "m1"
        ));
        assert!(preview_action(None, true, "chat", "m1").is_none());
    }

    /// A pinned voice note plays with the chat's own play action.
    #[test]
    fn an_audio_pin_plays_with_the_chat_action() {
        let path = Path::new("voice.ogg");
        assert!(matches!(
            play_action(Some(path), false, "chat", "m1"),
            Some(Action::PlayVoice { message, path })
                if message == "m1" && path.as_path() == Path::new("voice.ogg")
        ));
        assert!(matches!(
            play_action(None, false, "chat", "m1"),
            Some(Action::Download { manual: true, .. })
        ));
        assert!(play_action(None, true, "chat", "m1").is_none());
    }
}
