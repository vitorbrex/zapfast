//! Starting a chat from a phone number: the row that shows who has a typed
//! number, shared by the New chat search and the keypad, and the keypad.

use std::time::{Duration, Instant};

use egui::{CornerRadius, Rect, Sense, UiBuilder, Vec2, pos2, vec2};

use super::new_chat_panel::{self, INSET, PAD, ROW_HEIGHT};
use super::widgets;
use crate::account::NumberCheck;
use crate::app::App;
use crate::model::Action;
use crate::theme::{self, Icon, Palette};

/// How long typing must rest before a number is looked up, in seconds.
const PAUSE: f64 = 0.5;
/// The Add contact button at the end of a row.
const ADD: f32 = 40.0;
const KEY_WIDTH: f32 = 88.0;
const KEY_HEIGHT: f32 = 56.0;
const KEY_GAP: f32 = 8.0;
/// The room the person or the hint takes, so the keys never move.
const RESULT_HEIGHT: f32 = new_chat_panel::LETTER_HEIGHT + ROW_HEIGHT;

const KEYS: [[(&str, &str); 3]; 4] = [
    [("1", ""), ("2", "ABC"), ("3", "DEF")],
    [("4", "GHI"), ("5", "JKL"), ("6", "MNO")],
    [("7", "PQRS"), ("8", "TUV"), ("9", "WXYZ")],
    [("+", ""), ("0", ""), ("", "")],
];

pub fn field_id() -> egui::Id {
    egui::Id::unique("dial-number")
}

/// Who a typed number opens a chat with.
struct Person {
    id: String,
    name: Option<String>,
    saved: bool,
    found: bool,
}

/// The person as far as known, or `None` when WhatsApp says there is none.
fn person(app: &App, phone: &str) -> Option<Person> {
    let typed = format!("{phone}@s.whatsapp.net");
    let (id, verified, found) = match app.numbers.get(phone) {
        Some(NumberCheck::Missing) => return None,
        Some(NumberCheck::Found { id, name }) => (id.clone(), name.clone(), true),
        _ => (typed, None, false),
    };
    let known = app.display_name(&id);
    let name = if crate::model::is_number_only(&known) {
        verified
    } else {
        Some(known)
    };
    let saved = app.is_saved_contact(&id);
    Some(Person {
        id,
        name,
        saved,
        found,
    })
}

/// Looks the number up once typing rests.
fn look_up(app: &mut App, ui: &egui::Ui, phone: &str) {
    let id = egui::Id::unique("dial-typed");
    let now = ui.input(|input| input.time);
    let since = match ui.data(|data| data.get_temp::<(String, f64)>(id)) {
        Some((last, since)) if last == phone => since,
        _ => {
            ui.data_mut(|data| data.insert_temp(id, (phone.to_owned(), now)));
            now
        }
    };
    let left = PAUSE - (now - since);
    if left > 0.0 {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64(left));
    } else {
        app.request_number(phone, Instant::now());
    }
}

/// Opens the chat with a number, unless it is known not to be on WhatsApp.
pub(super) fn start(app: &mut App, phone: &str) {
    let Some(person) = person(app, phone) else {
        return;
    };
    let name = person.name.unwrap_or_else(|| app.display_name(&person.id));
    app.actions.push(Action::StartChat {
        id: person.id,
        name,
        dismiss_dialog: true,
    });
}

/// How tall [`number_row`] is for this number.
pub(super) fn height(app: &App, phone: &str) -> f32 {
    match person(app, phone) {
        Some(person) if !person.saved => new_chat_panel::LETTER_HEIGHT + ROW_HEIGHT,
        _ => ROW_HEIGHT,
    }
}

/// The person with a typed number: a click opens the chat, and the button
/// at the end adds them to the contacts.
pub(super) fn number_row(app: &mut App, ui: &mut egui::Ui, phone: &str, pointer: bool) {
    look_up(app, ui, phone);
    let palette = app.palette;
    let Some(person) = person(app, phone) else {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
        let text = crate::i18n::gettext(app.locale, "This number is not on WhatsApp");
        let line = widgets::line(
            ui,
            &text,
            theme::TextStyle::Body.font(),
            palette.secondary,
            rect.width() - 2.0 * (INSET + PAD),
            1,
        );
        let at = pos2(
            rect.left() + INSET + PAD,
            rect.center().y - line.size().y / 2.0,
        );
        line.paint(ui, at, palette.secondary);
        return;
    };
    if !person.saved {
        let title = crate::i18n::gettext(app.locale, "Not in your contacts");
        new_chat_panel::section_row(ui, &palette, &title);
    }
    let number = crate::util::phone(phone);
    let label = crate::i18n::gettext(app.locale, "Message {number}").replace("{number}", &number);
    let picture = if person.found || person.saved {
        app.avatar(&person.id)
    } else {
        None
    };
    let title = person.name.clone().unwrap_or_else(|| number.clone());
    let detail = person.name.is_some().then_some(number.as_str());
    let trailing = if person.saved { 0.0 } else { ADD + 8.0 };
    let row = new_chat_panel::row(ui, &palette, &label, pointer, |ui, content| {
        widgets::paint_avatar(
            ui,
            &palette,
            new_chat_panel::photo(content),
            &title,
            &person.id,
            picture.as_deref(),
        );
        new_chat_panel::paint_lines(ui, &palette, content, &title, detail, trailing);
    });
    if !person.saved {
        let center = pos2(
            row.rect.right() - INSET - PAD - ADD / 2.0,
            row.rect.center().y,
        );
        let mut button = ui.new_child(
            UiBuilder::new()
                .id_salt("dial-add")
                .max_rect(Rect::from_center_size(center, Vec2::splat(ADD))),
        );
        let add = crate::i18n::gettext(app.locale, "Add contact");
        if theme::icon_button_sized(
            &mut button,
            Icon::UserPlus,
            ADD,
            20.0,
            palette.secondary,
            palette.text,
            &add,
        )
        .clicked()
        {
            app.actions.push(Action::AddNumber(phone.to_owned()));
            return;
        }
    }
    if row.clicked() {
        start(app, phone);
    }
}

/// Draws `add` as wide as the panel's rows, whose inset then falls outside
/// the dialog's own margin and lines up with its other rows.
pub(super) fn bleed(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let room = ui.available_rect_before_wrap();
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt("dial-bleed")
            .max_rect(room.expand2(vec2(INSET, 0.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.spacing_mut().item_spacing.y = 0.0;
    add(&mut child);
    let height = child.min_rect().height();
    ui.allocate_space(vec2(room.width(), height));
}

/// The keypad as a step of the New chat panel.
pub(super) fn step(app: &mut App, ui: &mut egui::Ui) {
    let title = crate::i18n::gettext(app.locale, "Phone number");
    new_chat_panel::header(app, ui, &title);
    egui::ScrollArea::vertical()
        .id_salt("new-chat-panel-phone")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            body(app, ui);
        });
}

/// The keypad in the New chat window, where the list column is not drawn.
pub(super) fn window(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.horizontal(|ui| {
        let back = crate::i18n::gettext(app.locale, "Back");
        if theme::icon_button(
            ui,
            Icon::ArrowLeft,
            16.0,
            palette.secondary,
            palette.text,
            &back,
        )
        .clicked()
        {
            app.actions.push(new_chat_panel::back(app));
        }
        theme::text(
            ui,
            crate::i18n::gettext(app.locale, "Phone number"),
            theme::TextStyle::TitleSection.font(),
            palette.text,
        );
    });
    let room = (ui.ctx().content_rect().height() - 160.0).max(100.0);
    egui::ScrollArea::vertical()
        .id_salt("new-chat-phone")
        .max_height(room)
        .auto_shrink([false, true])
        .show(ui, |ui| bleed(ui, |ui| body(app, ui)));
}

/// Keeps what a number is written with, and a plus only at its start.
fn clean(text: &str) -> String {
    let mut kept = String::new();
    for letter in text.chars() {
        let plus = letter == '+' && !kept.contains(|c: char| c == '+' || c.is_ascii_digit());
        if letter.is_ascii_digit() || plus || matches!(letter, ' ' | '-' | '(' | ')') {
            kept.push(letter);
        }
    }
    kept
}

fn body(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let Some(mut text) = app.new_chat_dial.clone() else {
        return;
    };
    let id = field_id();
    // Taken before the field reads it, so the field keeps the focus.
    let enter = ui.memory(|memory| memory.has_focus(id))
        && ui.input_mut(|input| super::keys::take_plain(input, egui::Key::Enter));
    ui.add_space(8.0);
    let label = crate::i18n::gettext(app.locale, "Phone number");
    new_chat_panel::inset(ui, |ui| {
        let field = widgets::ds_text_field(ui, &palette, id, &mut text, &label, None, None);
        if ui.memory(|memory| memory.focused().is_none()) {
            field.request_focus();
        }
    });
    text = clean(&text);
    ui.add_space(8.0);

    let phone = crate::util::international_phone_with_default(text.trim(), app.home_region());
    let mine = phone.as_deref().is_some_and(|phone| {
        app.me
            .as_deref()
            .is_some_and(|me| me.split(['@', ':']).next() == Some(phone))
    });
    if enter {
        match &phone {
            Some(_) if mine => app.actions.push(Action::MessageYourself),
            Some(phone) => start(app, phone),
            None => {}
        }
    }
    let (result, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), RESULT_HEIGHT), Sense::hover());
    let mut area = ui.new_child(
        UiBuilder::new()
            .id_salt("dial-result")
            .max_rect(result)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    area.spacing_mut().item_spacing.y = 0.0;
    let pointer = new_chat_panel::pointer_inside(&area);
    match &phone {
        Some(_) if mine => own_row(app, &mut area, pointer),
        Some(phone) if person(app, phone).is_some() => {
            number_row(app, &mut area, phone, pointer);
        }
        typed => {
            // Either sentence sits in the middle, above the keys.
            let hint = if let Some(phone) = typed {
                look_up(app, &area, phone);
                crate::i18n::gettext(app.locale, "This number is not on WhatsApp")
            } else {
                crate::i18n::gettext(app.locale, "Enter a phone number to start a chat")
            };
            let line = widgets::line(
                &area,
                &hint,
                theme::TextStyle::Body.font(),
                palette.secondary,
                result.width() - 2.0 * (INSET + PAD),
                2,
            );
            line.paint(
                &area,
                result.center() - line.size() / 2.0,
                palette.secondary,
            );
        }
    }
    ui.add_space(8.0);
    if let Some(key) = keypad(app, ui, &palette) {
        if key.is_empty() {
            text.pop();
        } else {
            text.push_str(key);
            text = clean(&text);
        }
        // The next typed digit follows the one just pressed.
        let end = egui::text::CCursor::new(text.chars().count());
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(end)));
        egui::TextEdit::store_state(ui.ctx(), id, state);
        // The keyboard stays on the key it pressed; the pointer goes back
        // to typing.
        if ui.input(|input| input.pointer.any_released()) {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
    }
    ui.add_space(16.0);
    app.new_chat_dial = Some(text);
}

/// The reader's own number opens the chat with themselves.
fn own_row(app: &mut App, ui: &mut egui::Ui, pointer: bool) {
    let Some(me) = app.me.clone() else {
        return;
    };
    let palette = app.palette;
    let name = app.self_title();
    let detail = crate::i18n::gettext(app.locale, "Message yourself");
    let picture = app.avatar(&me);
    if new_chat_panel::person_row(
        ui,
        &palette,
        &me,
        &name,
        Some(detail.as_ref()),
        picture.as_deref(),
        pointer,
    )
    .clicked()
    {
        app.actions.push(Action::MessageYourself);
    }
}

/// Draws the keys and gives the one pressed: its digit, or nothing for the
/// key that deletes.
fn keypad(app: &App, ui: &mut egui::Ui, palette: &Palette) -> Option<&'static str> {
    let width = (3.0 * KEY_WIDTH + 2.0 * KEY_GAP).min(ui.available_width() - 2.0 * INSET);
    let key_width = (width - 2.0 * KEY_GAP) / 3.0;
    let height = 4.0 * KEY_HEIGHT + 3.0 * KEY_GAP;
    let (room, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let origin = pos2(room.center().x - width / 2.0, room.top());
    let digit_font = theme::TextStyle::TitleDialog.font();
    let letters_font = theme::TextStyle::Micro.font();
    let mut pressed = None;
    for (line, keys) in KEYS.iter().enumerate() {
        for (column, (digit, letters)) in keys.iter().enumerate() {
            let rect = Rect::from_min_size(
                origin
                    + vec2(
                        column as f32 * (key_width + KEY_GAP),
                        line as f32 * (KEY_HEIGHT + KEY_GAP),
                    ),
                vec2(key_width, KEY_HEIGHT),
            );
            let id = egui::Id::unique(("dial-key", line, column));
            let response = ui.interact(rect, id, Sense::click());
            let label = if digit.is_empty() {
                crate::i18n::gettext(app.locale, "Delete digit").into_owned()
            } else {
                (*digit).to_owned()
            };
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            theme::reveal_focus(&response);
            if response.hovered() {
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(12), palette.surface_hover);
            }
            theme::focus_outline(ui, id, rect, 12.0);
            if digit.is_empty() {
                theme::paint_icon(ui, Icon::Delete, rect, 22.0, palette.secondary);
            } else {
                let painter = ui.painter();
                let number = painter.layout_no_wrap(label, digit_font.clone(), palette.text);
                let under = painter.layout_no_wrap(
                    (*letters).to_owned(),
                    letters_font.clone(),
                    palette.secondary,
                );
                // Every key of the first three lines leaves the room of the
                // letters, so 1 stands level with 2 and 3.
                let tall = if line < 3 {
                    number.size().y + under.size().y
                } else {
                    number.size().y
                };
                let top = rect.center().y - tall / 2.0;
                let left = rect.center().x - number.size().x / 2.0;
                let below = top + number.size().y;
                painter.galley(pos2(left, top), number, palette.text);
                if !letters.is_empty() {
                    let left = rect.center().x - under.size().x / 2.0;
                    painter.galley(pos2(left, below), under, palette.secondary);
                }
            }
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                pressed = Some(*digit);
            }
        }
    }
    pressed
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn a_number_keeps_one_plus_and_drops_letters() {
        assert_eq!(clean("+1 (201) 555-0123"), "+1 (201) 555-0123");
        assert_eq!(clean("1+2a+3"), "123");
        assert_eq!(clean("++1"), "+1");
    }
}
