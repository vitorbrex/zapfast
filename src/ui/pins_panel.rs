//! The chat's pinned-messages list: a popover under the header's pin button,
//! as Discord's "Pinned messages". One card per pin with the sender, the time,
//! the message's words and its attachment. On hover a card offers "Go to
//! message" and an X that asks before unpinning; an attachment has a download
//! button that uses the ordinary save flow.

use eframe::egui::{self, Align2, Margin, Rect, Sense, Vec2, pos2, vec2};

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
/// The popover's title row.
const TITLE_HEIGHT: f32 = 52.0;
/// Card padding and the avatar's column.
const CARD_PAD: f32 = 16.0;
const CARD_AVATAR: f32 = widgets::avatar_size::MD;
const CARD_TEXT_LEFT: f32 = CARD_PAD + CARD_AVATAR + 12.0;
/// The list's inset, and the gap between two cards.
const LIST_PAD: f32 = 12.0;
const CARD_GAP: f32 = 8.0;
const CARD_RADIUS: u8 = 10;
/// How many rows of the message's words a card shows.
const CARD_TEXT_ROWS: usize = 4;
/// The attachment strip under the words.
const FILE_HEIGHT: f32 = 44.0;
const FILE_GAP: f32 = 8.0;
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
    let room = (screen.bottom() - anchor.bottom() - PANEL_GAP - PANEL_EDGE).max(160.0);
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
                    egui::ScrollArea::vertical()
                        // The list grows down to the window's bottom edge and
                        // scrolls only past it.
                        .max_height(room - TITLE_HEIGHT)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_width(width);
                            ui.add_space(LIST_PAD);
                            for row in &rows {
                                card(app, ui, &palette, chat, row, width, &mut close);
                            }
                            ui.add_space(LIST_PAD - CARD_GAP);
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
        pos2(rect.left() + 16.0, rect.center().y - galley.size().y / 2.0),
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

fn card(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat: &Chat,
    row: &Pinned,
    width: f32,
    close: &mut bool,
) {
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
    let file = file_of(app, &chat.id, &row.id);
    let card_width = width - 2.0 * LIST_PAD;
    let text_width = card_width - CARD_TEXT_LEFT - CARD_PAD;
    let repeats = file.as_ref().is_some_and(|file| file.name == words.trim());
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
    let head = 22.0;
    let mut height = CARD_PAD + head;
    if let Some(body) = &body {
        height += body.size().y;
    }
    if file.is_some() {
        height += FILE_GAP + FILE_HEIGHT;
    }
    height += CARD_PAD;
    let (outer, _) = ui.allocate_exact_size(vec2(width, height + CARD_GAP), Sense::hover());
    let rect = Rect::from_min_size(
        outer.left_top() + vec2(LIST_PAD, 0.0),
        vec2(card_width, height),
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
    // Avatar, name and time.
    let picture = app.avatar(if row.from_me || sender_id.is_empty() {
        &chat.id
    } else {
        &sender_id
    });
    let avatar = Rect::from_min_size(
        rect.left_top() + vec2(CARD_PAD, CARD_PAD),
        Vec2::splat(CARD_AVATAR),
    );
    {
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(avatar));
        widgets::avatar(
            ui,
            palette,
            &name,
            if sender_id.is_empty() {
                &chat.id
            } else {
                &sender_id
            },
            CARD_AVATAR,
            picture.as_deref(),
        );
    }
    let name_galley = ui.painter().layout_no_wrap(
        name.clone(),
        theme::TextStyle::BodyStrong.font(),
        palette.text,
    );
    let name_pos = pos2(rect.left() + CARD_TEXT_LEFT, rect.top() + CARD_PAD);
    let name_width = name_galley.size().x;
    ui.painter().galley(name_pos, name_galley, palette.text);
    let when_galley =
        ui.painter()
            .layout_no_wrap(when, theme::TextStyle::Caption.font(), palette.secondary);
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
    let mut y = rect.top() + CARD_PAD + head;
    if let Some(body) = &body {
        body.paint(ui, pos2(rect.left() + CARD_TEXT_LEFT, y), palette.text);
        y += body.size().y;
    }
    // The attachment strip, with its download.
    if let Some(file) = &file {
        y += FILE_GAP;
        let strip = Rect::from_min_size(
            pos2(rect.left() + CARD_TEXT_LEFT, y),
            vec2(text_width, FILE_HEIGHT),
        );
        file_strip(app, ui, palette, chat, row, file, strip);
    }
    // The hover controls sit on the card's top-right corner.
    if hovered {
        let close_rect = Rect::from_min_size(
            pos2(rect.right() - CARD_PAD - CLOSE_SIDE, rect.top() + 10.0),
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
            pos2(close_rect.left() - 6.0 - go_width, rect.top() + 10.0),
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

fn file_strip(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat: &Chat,
    row: &Pinned,
    file: &File,
    strip: Rect,
) {
    ui.painter().rect_filled(strip, 10.0, palette.popover());
    let icon = Rect::from_center_size(
        pos2(strip.left() + 8.0 + 14.0, strip.center().y),
        Vec2::splat(28.0),
    );
    ui.painter().rect_filled(icon, 8.0, palette.surface_hover);
    theme::paint_icon(ui, file.icon, icon, 16.0, palette.accent);
    let button = Rect::from_center_size(
        pos2(strip.right() - 6.0 - CLOSE_SIDE / 2.0, strip.center().y),
        Vec2::splat(CLOSE_SIDE),
    );
    let text_left = icon.right() + 10.0;
    let text_width = (button.left() - 6.0 - text_left).max(20.0);
    let name = widgets::line(
        ui,
        &file.name,
        theme::TextStyle::BodyStrong.font(),
        palette.text,
        text_width,
        1,
    );
    name.paint(ui, pos2(text_left, strip.top() + 6.0), palette.text);
    let detail = widgets::line(
        ui,
        &file.detail,
        theme::TextStyle::Caption.font(),
        palette.secondary,
        text_width,
        1,
    );
    detail.paint(
        ui,
        pos2(text_left, strip.bottom() - 6.0 - detail.size().y),
        palette.secondary,
    );
    let label = crate::i18n::gettext(app.locale, "Download");
    let response = ui
        .scope_builder(egui::UiBuilder::new().max_rect(button), |ui| {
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
        })
        .inner;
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
}
