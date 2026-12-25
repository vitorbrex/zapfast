//! "Message info": who has received, read, or played one of our messages.

use egui::{Color32, Frame, Margin, Sense, vec2};
use fastframe_ui::MessageStatus;

use super::widgets;
use crate::app::App;
use crate::i18n::{Locale, gettext, ngettext};
use crate::model::{ChatKind, Delivery, Message, MessageReceipts, Recipient};
use crate::theme::{self, Palette, TextStyle};

/// The strip with the message keeps this much of the pane on each side.
const STRIP: f32 = 16.0;
/// Sections and people start here; their text shares one column.
const INSET: f32 = 20.0;
const TICKS: f32 = 16.0;
const ROW: f32 = 72.0;
const GAP: f32 = 16.0;
/// A direct chat's two stages stand further in, as they have no pictures.
const STAGE_INSET: f32 = 32.0;

/// The body of the pane, under its title.
pub fn show(app: &mut App, ui: &mut egui::Ui, chat: &str, id: &str) {
    let palette = app.palette;
    let message = app
        .conversations
        .get(chat)
        .and_then(|c| c.message(id))
        .cloned();
    let Some(message) = message else {
        inset(ui, INSET, |ui| {
            let gone = gettext(app.locale, "This message is no longer available.");
            note(ui, &gone, &palette);
        });
        return;
    };
    // The bar floats over the side padding, so both margins stay equal.
    ui.spacing_mut().scroll.floating_allocated_width = 0.0;
    let area = egui::ScrollArea::vertical()
        .id_salt(("message-info", chat, id))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(STRIP);
            if let Some(chat) = app.chat(chat).cloned() {
                inset(ui, STRIP, |ui| {
                    super::conversation::info_preview(app, ui, &chat, &message);
                });
            }
            receipts(app, ui, chat, id, &message);
            ui.add_space(24.0);
        });
    let bubble = super::conversation::bubble_id(chat, id);
    ui.ctx().data_mut(|data| {
        data.insert_temp(bubble.with("message-info-viewport"), area.inner_rect);
        data.insert_temp(bubble.with("message-info-content"), area.content_size);
    });
}

fn inset<R>(ui: &mut egui::Ui, side: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .inner_margin(Margin::symmetric(side as i8, 0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Who received, read, or played the message.
fn receipts(app: &mut App, ui: &mut egui::Ui, chat: &str, id: &str, message: &Message) {
    if ChatKind::from_id(chat) != ChatKind::Group {
        ui.add_space(40.0);
        inset(ui, STAGE_INSET, |ui| direct(app, ui, message));
        return;
    }
    let receipts = app
        .message_receipts
        .clone()
        .filter(|receipts| receipts.chat == chat && receipts.message == id);
    ui.add_space(24.0);
    inset(ui, INSET, |ui| match receipts {
        Some(receipts) => group(app, ui, &receipts),
        None => note(ui, &gettext(app.locale, "Loading…"), &app.palette),
    });
}

/// A direct chat's single recipient: the times its ticks turned.
fn direct(app: &App, ui: &mut egui::Ui, message: &Message) {
    let palette = app.palette;
    let locale = app.locale;
    let delivery = super::conversation::display_delivery(
        message.status,
        message.from_me,
        ChatKind::from_id(&message.chat),
        app.account_receipts_off,
    );
    let read = matches!(delivery, Delivery::Read | Delivery::Played);
    let delivered = read || delivery == Delivery::Delivered;
    let label = if delivery == Delivery::Played {
        gettext(locale, "Played")
    } else {
        gettext(locale, "Read")
    };
    let read_color = if read {
        palette.read
    } else {
        palette.secondary
    };
    title(ui, &label, read_color, TextStyle::BodyLarge, palette.text);
    ui.add_space(8.0);
    theme::text(
        ui,
        stage_time(locale, read, message.read_at),
        TextStyle::Body.font(),
        palette.secondary,
    );
    ui.add_space(32.0);
    title(
        ui,
        &gettext(locale, "Delivered"),
        palette.secondary,
        TextStyle::BodyLarge,
        palette.text,
    );
    ui.add_space(8.0);
    theme::text(
        ui,
        stage_time(locale, delivered, message.delivered_at),
        TextStyle::Body.font(),
        palette.secondary,
    );
}

fn stage_time(locale: Locale, reached: bool, at: Option<i64>) -> String {
    match (reached, known_time(at)) {
        (true, Some(at)) => crate::util::status_stamp(locale, at),
        (true, None) => gettext(locale, "Time not recorded").into_owned(),
        (false, _) => "-".to_owned(),
    }
}

/// Two ticks and what they mean, on one centre line.
fn title(ui: &mut egui::Ui, text: &str, ticks: Color32, style: TextStyle, color: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, _) = ui.allocate_exact_size(vec2(TICKS, TICKS), Sense::hover());
        fastframe_ui::paint::message_status(ui.painter(), rect, MessageStatus::Delivered, ticks);
        theme::text(ui, text, style.font(), color);
    });
}

fn group(app: &mut App, ui: &mut egui::Ui, receipts: &MessageReceipts) {
    let palette = app.palette;
    let locale = app.locale;
    let known = receipts.audience_known();
    // Receipts were not kept before this view existed, and a message sent
    // before then has no saved audience. Say so instead of implying that
    // nobody has read it.
    if receipts.recipients.is_empty() {
        let text = gettext(
            locale,
            "No receipts were recorded for this message. Details are available for messages sent from now on.",
        );
        note(ui, &text, &palette);
        return;
    }
    if !known {
        let text = gettext(
            locale,
            "Some receipts for this message were not recorded. Details are complete for messages sent from now on.",
        );
        note(ui, &text, &palette);
        ui.add_space(24.0);
    }
    let played = receipts.played();
    let read = receipts.read();
    let delivered = receipts.delivered();
    let waiting = receipts.remaining();
    if !played.is_empty() {
        let label = gettext(locale, "Played by");
        section(app, ui, &label, palette.read, &played, 0, |r| r.played_at);
        ui.add_space(24.0);
    }
    // Everyone who has yet to read it, whether or not it reached them.
    let unread = if known { delivered.len() + waiting } else { 0 };
    let label = gettext(locale, "Read by");
    section(app, ui, &label, palette.read, &read, unread, |r| r.read_at);
    // With everyone past it, an empty "Delivered to" would only mislead.
    if known && delivered.is_empty() && waiting == 0 {
        return;
    }
    ui.add_space(24.0);
    let label = gettext(locale, "Delivered to");
    let color = palette.secondary;
    section(app, ui, &label, color, &delivered, waiting, |r| {
        r.delivered_at
    });
}

fn section(
    app: &mut App,
    ui: &mut egui::Ui,
    label: &str,
    ticks: Color32,
    recipients: &[&Recipient],
    remaining: usize,
    at: impl Fn(&Recipient) -> Option<i64>,
) {
    let palette = app.palette;
    title(ui, label, ticks, TextStyle::Body, palette.secondary);
    ui.add_space(8.0);
    for recipient in recipients {
        person(app, ui, &recipient.id, known_time(at(recipient)));
    }
    let rest = if remaining > 0 {
        ngettext(app.locale, "{} remaining", "{} remaining", remaining as u32)
            .replace("{}", &remaining.to_string())
    } else if recipients.is_empty() {
        gettext(app.locale, "No one yet").into_owned()
    } else {
        return;
    };
    ui.add_space(4.0);
    theme::text(ui, rest, TextStyle::Body.font(), palette.secondary);
}

/// Picture, name, and time; a stranger's number stands at the row's end.
fn person(app: &mut App, ui: &mut egui::Ui, id: &str, at: Option<i64>) {
    let palette = app.palette;
    let name = app.display_name(id);
    let picture = app.avatar(id);
    let when = at.map(|at| crate::util::status_stamp(app.locale, at));
    let number = id
        .strip_suffix("@s.whatsapp.net")
        .filter(|_| !app.is_saved_contact(id) && !name.starts_with('+'))
        .map(crate::util::phone);
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let spoken = [Some(name.as_str()), when.as_deref(), number.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, spoken.clone()));
    if !ui.is_rect_visible(row) {
        return;
    }
    let size = widgets::avatar_size::LG;
    let face = egui::Rect::from_center_size(
        egui::pos2(row.left() + size / 2.0, row.center().y),
        egui::Vec2::splat(size),
    );
    widgets::paint_avatar(ui, &palette, face, &name, id, picture.as_deref());
    let left = face.right() + GAP;
    let width = (row.right() - left).max(1.0);
    let secondary = palette.secondary;
    let name = widgets::line(
        ui,
        &name,
        TextStyle::BodyLarge.font(),
        palette.text,
        width,
        1,
    );
    let when =
        when.map(|when| widgets::line(ui, &when, TextStyle::Body.font(), secondary, width, 1));
    let below = when.as_ref().map_or(0.0, |when| 2.0 + when.size().y);
    let top = row.center().y - (name.size().y + below) / 2.0;
    name.paint(ui, egui::pos2(left, top), palette.text);
    let second = top + name.size().y + 2.0;
    let mut taken = 0.0;
    let mut middle = second + name.size().y / 2.0;
    if let Some(when) = when {
        taken = when.size().x + 12.0;
        middle = second + when.size().y / 2.0;
        when.paint(ui, egui::pos2(left, second), secondary);
    }
    // A narrow pane drops the number before it could touch the time.
    if let Some(number) = number {
        let number = widgets::line(ui, &number, TextStyle::Meta.font(), secondary, width, 1);
        if number.size().x <= width - taken {
            let at = egui::pos2(
                row.right() - number.size().x,
                middle - number.size().y / 2.0,
            );
            number.paint(ui, at, secondary);
        }
    }
}

/// A receipt time of zero or less is unknown, not the Unix epoch. Archives
/// filed before history receipts dropped it still hold a zero.
fn known_time(at: Option<i64>) -> Option<i64> {
    at.filter(|&at| at > 0)
}

/// Secondary text wrapped over as many lines as it needs.
fn note(ui: &mut egui::Ui, text: &str, palette: &Palette) {
    let width = ui.available_width().max(1.0);
    let line = widgets::line(
        ui,
        text,
        theme::TextStyle::Secondary.font(),
        palette.secondary,
        width,
        usize::MAX,
    );
    let (rect, _) = ui.allocate_exact_size(vec2(width, line.size().y), Sense::hover());
    line.paint(ui, rect.min, palette.secondary);
}

#[cfg(test)]
mod tests {
    use super::known_time;

    #[test]
    fn a_zero_receipt_time_is_unknown() {
        assert_eq!(known_time(Some(0)), None);
        assert_eq!(known_time(Some(-1)), None);
        assert_eq!(known_time(None), None);
        assert_eq!(known_time(Some(1_700_000_000)), Some(1_700_000_000));
    }
}
