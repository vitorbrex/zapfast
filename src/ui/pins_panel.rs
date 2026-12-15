//! The chat's pinned-messages list: a popover under the header's pin button,
//! as Discord's "Pinned messages". One card per pin with the sender, the time,
//! the message's words and its attachment. On hover a card offers "Go to
//! message" and an X that asks before unpinning; an attachment has a download
//! button that uses the ordinary save flow. A photo or a clip shows its
//! thumbnail and opens the chat's viewer; a voice note or an audio file has a
//! play button that drives the chat's player.

use std::path::Path;

use eframe::egui::{self, Align2, Color32, Margin, Rect, Sense, Vec2, pos2, vec2};

use crate::archive::Pinned;
use crate::model::{Action, Chat, Content, Dialog, MediaState};
use crate::theme::{self, Icon, Palette};

use super::widgets;
use crate::app::App;

/// The popover takes half the window's width, kept between these two
/// widths, and the room it keeps from the window's edge.
const PANEL_MIN_WIDTH: f32 = 480.0;
const PANEL_MAX_WIDTH: f32 = 720.0;
const PANEL_EDGE: f32 = 12.0;
/// Space between the header button and the popover.
const PANEL_GAP: f32 = 8.0;
/// The popover grows with its pins up to this share of the window's height,
/// and never past the window's edge.
const PANEL_MAX_SHARE: f32 = 0.85;
/// The list always has room for this many cards at their natural size.
const MIN_CARDS: usize = 3;
/// The popover's title row.
const TITLE_HEIGHT: f32 = 52.0;
/// Card padding and the avatar's column.
const CARD_PAD: f32 = 20.0;
const CARD_AVATAR: f32 = widgets::avatar_size::MD;
const CARD_TEXT_LEFT: f32 = CARD_PAD + CARD_AVATAR + 12.0;
/// The list's inset, and the gap between two cards.
const LIST_PAD: f32 = 16.0;
const CARD_GAP: f32 = 12.0;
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
/// A thumbnail's tallest and shortest height. The tallest shrinks in a short
/// window so that three cards still fit.
const THUMB_MAX_HEIGHT: f32 = 200.0;
const THUMB_MIN_HEIGHT: f32 = 88.0;
/// The widest and narrowest shape a thumbnail takes; a longer picture is
/// cropped to it, as in the chat.
const THUMB_MAX_RATIO: f32 = 2.0;
const THUMB_MIN_RATIO: f32 = 0.75;
const THUMB_RADIUS: f32 = 10.0;
/// The hover controls: a "Go to message" pill and the X.
const GO_HEIGHT: f32 = 28.0;
const CLOSE_SIDE: f32 = 28.0;

/// Where the header's pin button keeps its rectangle, so the popover can
/// anchor under it.
pub fn anchor_id() -> egui::Id {
    egui::Id::unique("pins-panel-anchor")
}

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

/// How tall a thumbnail may be when the list has `cap` to show cards in: what
/// is left of a third of it after the card's own parts, between the limits.
fn thumb_max_height(cap: f32) -> f32 {
    let card = (cap - 2.0 * LIST_PAD) / MIN_CARDS as f32 - CARD_GAP;
    (card - 2.0 * CARD_PAD - HEAD_HEIGHT - ATTACH_GAP).clamp(THUMB_MIN_HEIGHT, THUMB_MAX_HEIGHT)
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

/// The list's height for cards of the given full heights (their gap
/// included): all of them, up to `share` of the window. It never drops below
/// the first `MIN_CARDS` cards, and never goes past `edge`, the room to the
/// window's edge.
fn list_height(cards: &[f32], share: f32, edge: f32) -> f32 {
    let framed =
        |count: usize| LIST_PAD + cards.iter().take(count).sum::<f32>() + LIST_PAD - CARD_GAP;
    let all = framed(cards.len());
    let three = framed(MIN_CARDS);
    all.min(share.max(three)).min(edge).max(0.0)
}

/// Draws the popover when this chat's list is open.
pub fn show(app: &mut App, ui: &mut egui::Ui, chat: &Chat) {
    if app.pins_panel.as_deref() != Some(chat.id.as_str()) {
        return;
    }
    let now = crate::util::now();
    let rows = listed(
        app.chat_pins.get(&chat.id).map_or(&[][..], Vec::as_slice),
        now,
    );
    if rows.is_empty() {
        app.pins_panel = None;
        return;
    }
    let ctx = ui.ctx().clone();
    let palette = app.palette;
    let screen = ctx.content_rect();
    let anchor = ctx
        .data(|data| data.get_temp::<Rect>(anchor_id()))
        .unwrap_or_else(|| Rect::from_min_size(pos2(screen.right() - 120.0, 64.0), Vec2::ZERO));
    let right = anchor.right().min(screen.right() - PANEL_EDGE);
    // Wider in a wide window, never past the window's left edge.
    let width = (screen.width() * 0.5)
        .clamp(PANEL_MIN_WIDTH, PANEL_MAX_WIDTH)
        .min(right - screen.left() - PANEL_EDGE);
    // The list's room: down to the window's bottom edge at most, and within a
    // share of the window's height, both less the title row.
    let room = (screen.bottom() - anchor.bottom() - PANEL_GAP - PANEL_EDGE).max(160.0);
    let edge = room - TITLE_HEIGHT;
    let share = room.min(screen.height() * PANEL_MAX_SHARE) - TITLE_HEIGHT;
    let card_width = width - 2.0 * LIST_PAD;
    let text_width = card_width - CARD_TEXT_LEFT - CARD_PAD;
    let thumb_max = thumb_max_height(share);
    let cards: Vec<Prepared> = rows
        .iter()
        .map(|row| prepare(app, ui, &palette, chat, row, text_width, thumb_max))
        .collect();
    let heights: Vec<f32> = cards.iter().map(|card| card.height + CARD_GAP).collect();
    let list = list_height(&heights, share, edge);
    let mut close = false;
    let area = egui::Area::new(egui::Id::unique(("pins-panel", chat.id.as_str())))
        .order(egui::Order::Foreground)
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(pos2(right, anchor.bottom() + PANEL_GAP))
        .show(&ctx, |ui| {
            widgets::menu_frame(&palette)
                .inner_margin(Margin::ZERO)
                .corner_radius(14)
                .shadow(palette.bubble_shadow())
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    title_row(app, ui, &palette, width, &mut close);
                    // The list sets its own height: the area's room is only
                    // what its last frame took.
                    let at = ui.cursor().min;
                    let scope =
                        egui::UiBuilder::new().max_rect(Rect::from_min_size(at, vec2(width, list)));
                    ui.scope_builder(scope, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(list)
                            .min_scrolled_height(list)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_width(width);
                                ui.add_space(LIST_PAD);
                                for (row, card) in rows.iter().zip(&cards) {
                                    paint_card(
                                        app, ui, &palette, chat, row, card, width, &mut close,
                                    );
                                }
                                ui.add_space(LIST_PAD - CARD_GAP);
                            });
                    });
                });
        });
    // A click outside the list, or Escape, closes it.
    let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
    let outside = ctx.input(|input| input.pointer.any_pressed())
        && ctx
            .pointer_interact_pos()
            .is_some_and(|at| !area.response.rect.contains(at) && !anchor.contains(at));
    if (close || escape || outside) && app.dialog.is_none() {
        app.pins_panel = None;
    }
}

fn title_row(app: &mut App, ui: &mut egui::Ui, palette: &Palette, width: f32, close: &mut bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, TITLE_HEIGHT), Sense::hover());
    let title = crate::i18n::gettext(app.locale, "Pinned messages");
    let galley = ui.painter().layout_no_wrap(
        title.into_owned(),
        theme::TextStyle::TitleCard.font(),
        palette.text,
    );
    ui.painter().galley(
        pos2(rect.left() + 20.0, rect.center().y - galley.size().y / 2.0),
        galley,
        palette.text,
    );
    let button = Rect::from_center_size(
        pos2(rect.right() - 12.0 - CLOSE_SIDE / 2.0, rect.center().y),
        Vec2::splat(CLOSE_SIDE),
    );
    let response = {
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(button));
        {
            theme::icon_button_sized(
                ui,
                Icon::X,
                CLOSE_SIDE,
                theme::button::GLYPH_SM,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(app.locale, "Close"),
            )
        }
    };
    if response.clicked() {
        *close = true;
    }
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

#[allow(clippy::too_many_arguments)]
fn paint_card(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat: &Chat,
    row: &Pinned,
    card: &Prepared,
    width: f32,
    close: &mut bool,
) {
    let locale = app.locale;
    let card_width = width - 2.0 * LIST_PAD;
    let text_width = card_width - CARD_TEXT_LEFT - CARD_PAD;
    let (outer, _) = ui.allocate_exact_size(vec2(width, card.height + CARD_GAP), Sense::hover());
    let rect = Rect::from_min_size(
        outer.left_top() + vec2(LIST_PAD, 0.0),
        vec2(card_width, card.height),
    );
    let hovered = ui.rect_contains_pointer(rect) && ui.is_rect_visible(rect);
    ui.painter().rect_filled(
        rect,
        CARD_RADIUS,
        if hovered {
            palette.surface_hover
        } else {
            palette.panel
        },
    );
    let sender_id = card.sender_id.as_str();
    let name = card.name.as_str();
    // Avatar, name and time.
    let person = pictured(row.from_me, app.me.as_deref(), sender_id, &chat.id).to_owned();
    let picture = app.avatar(&person);
    let avatar = Rect::from_min_size(
        rect.left_top() + vec2(CARD_PAD, CARD_PAD),
        Vec2::splat(CARD_AVATAR),
    );
    {
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(avatar));
        widgets::avatar(ui, palette, name, &person, CARD_AVATAR, picture.as_deref());
    }
    let name_galley = ui.painter().layout_no_wrap(
        name.to_owned(),
        theme::TextStyle::BodyStrong.font(),
        palette.text,
    );
    let name_pos = pos2(rect.left() + CARD_TEXT_LEFT, rect.top() + CARD_PAD);
    let name_width = name_galley.size().x;
    ui.painter().galley(name_pos, name_galley, palette.text);
    let when_galley = ui.painter().layout_no_wrap(
        card.when.clone(),
        theme::TextStyle::Caption.font(),
        palette.secondary,
    );
    // The time shares the name's baseline: bottoms of the two line boxes,
    // less the descent the larger face carries below it.
    let name_height = ui
        .painter()
        .layout_no_wrap(
            "Ag".into(),
            theme::TextStyle::BodyStrong.font(),
            palette.text,
        )
        .size()
        .y;
    ui.painter().galley(
        pos2(
            name_pos.x + name_width + 8.0,
            name_pos.y + name_height - when_galley.size().y - 1.0,
        ),
        when_galley,
        palette.secondary,
    );
    let mut y = rect.top() + CARD_PAD + HEAD_HEIGHT;
    if let Some(body) = &card.body {
        body.paint(ui, pos2(rect.left() + CARD_TEXT_LEFT, y), palette.text);
        y += body.size().y;
    }
    if let Some(attach) = &card.attach {
        y += ATTACH_GAP;
        let at = pos2(rect.left() + CARD_TEXT_LEFT, y);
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
    // The hover controls sit on the card's top-right corner.
    if hovered {
        let close_rect = Rect::from_min_size(
            pos2(rect.right() - CARD_PAD - CLOSE_SIDE, rect.top() + 12.0),
            Vec2::splat(CLOSE_SIDE),
        );
        let label = crate::i18n::gettext(locale, "Go to message");
        let galley = ui.painter().layout_no_wrap(
            label.to_string(),
            theme::TextStyle::Caption.font(),
            palette.text,
        );
        let go_width = galley.size().x + 24.0;
        let go_rect = Rect::from_min_size(
            pos2(close_rect.left() - 8.0 - go_width, rect.top() + 12.0),
            vec2(go_width, GO_HEIGHT),
        );
        let go = ui
            .interact(
                go_rect,
                ui.scope_id().with(("pin-go", &row.id)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.painter().rect_filled(
            go_rect,
            GO_HEIGHT / 2.0,
            if go.hovered() {
                palette.surface_hover
            } else {
                palette.popover()
            },
        );
        ui.painter()
            .galley(go_rect.center() - galley.size() / 2.0, galley, palette.text);
        go.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.as_ref()));
        if go.clicked() {
            app.actions.push(go_to(&chat.id, &row.id));
            *close = true;
        }
        let x = {
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(close_rect));
            {
                theme::icon_button_sized(
                    ui,
                    Icon::X,
                    CLOSE_SIDE,
                    theme::button::GLYPH_SM,
                    palette.secondary,
                    palette.danger,
                    &crate::i18n::gettext(locale, "Unpin"),
                )
            }
        };
        if x.clicked() {
            app.actions.push(ask_unpin(&chat.id, &row.id));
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

    /// Cards at their natural size: words, a photo thumbnail and a voice
    /// strip, as the demo pins them.
    fn natural(thumb: f32) -> [f32; 3] {
        let words = 2.0 * 22.0;
        let card = |inner: f32| CARD_PAD + HEAD_HEIGHT + inner + CARD_PAD + CARD_GAP;
        [
            card(words),
            card(ATTACH_GAP + thumb),
            card(ATTACH_GAP + PLAYER_HEIGHT),
        ]
    }

    /// The share and the room to the edge, as `show` works them out for a
    /// window of this height with the header's button 60 px from the top.
    fn room(height: f32) -> (f32, f32) {
        let room = height - 60.0 - PANEL_GAP - PANEL_EDGE;
        let share = room.min(height * PANEL_MAX_SHARE) - TITLE_HEIGHT;
        (share, room - TITLE_HEIGHT)
    }

    /// The list always shows three cards at their natural size, in a small,
    /// a medium and a large window, and never goes past the window's edge.
    #[test]
    fn the_list_keeps_room_for_three_cards_and_stays_in_the_window() {
        for height in [640.0, 768.0, 1080.0, 1440.0] {
            let (share, edge) = room(height);
            let cards = natural(thumb_max_height(share));
            let many: Vec<f32> = cards.iter().cycle().take(30).copied().collect();
            let list = list_height(&many, share, edge);
            let three = LIST_PAD + cards.iter().sum::<f32>() + LIST_PAD - CARD_GAP;
            assert!(
                list >= three - 0.5,
                "{height}: {list} shows less than {three}"
            );
            assert!(
                list <= edge + 0.5,
                "{height}: {list} passes the edge {edge}"
            );
        }
    }

    /// Few pins fit exactly, and a short window never lets the list pass the
    /// edge.
    #[test]
    fn the_list_fits_few_pins_and_never_passes_the_edge() {
        let (share, edge) = room(1080.0);
        let one = list_height(&[100.0 + CARD_GAP], share, edge);
        assert_eq!(one, LIST_PAD + 100.0 + LIST_PAD);
        assert_eq!(list_height(&[400.0; 10], 300.0, 200.0), 200.0);
    }

    /// A bigger window gets bigger thumbnails, in bounds, and a picture is
    /// cropped to a shape between the two ratios.
    #[test]
    fn thumbnails_grow_with_the_window_within_bounds() {
        let small = thumb_max_height(room(640.0).0);
        let medium = thumb_max_height(room(768.0).0);
        let large = thumb_max_height(room(1080.0).0);
        assert!(small <= medium && medium <= large);
        assert!((THUMB_MIN_HEIGHT..=THUMB_MAX_HEIGHT).contains(&small));
        assert!((THUMB_MIN_HEIGHT..=THUMB_MAX_HEIGHT).contains(&large));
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
