//! What a WhatsApp Business account shows about itself: the cover above its
//! picture, its category, whether it is open, and the details section.

use std::path::Path;

use egui::{Align, Color32, CornerRadius, Frame, Margin, Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::business::{Business, Day, OpenNow};
use crate::i18n::{Locale, gettext, pgettext};
use crate::model::{Action, AvatarCrop};
use crate::theme::{self, Icon, TextStyle};

use super::super::focus::{Stop, TabStop};
use super::super::widgets;
use super::{LIST_ICON, LIST_TEXT, PAD, divider, linked_text};

const COVER_STOP: u8 = 50;
const HOURS_STOP: u8 = 51;
/// How far the profile picture stands out of the ring around it.
const RING: f32 = 4.0;
/// The cover's greatest width in Settings, where the column is wide.
const OWN_COVER_WIDTH: f32 = 480.0;

/// Where the cover was drawn, for tests.
pub fn cover_id() -> egui::Id {
    egui::Id::unique("business-cover")
}

/// The contact's cover across the panel. The picture that follows overlaps
/// its lower edge by half of `photo`.
pub(super) fn cover(app: &mut App, ui: &mut egui::Ui, path: &Path, photo: f32) {
    let width = ui.available_width();
    let label = gettext(app.locale, "View cover photo");
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, width / AvatarCrop::COVER_ASPECT),
        Sense::click(),
    );
    let response = response
        .tab_stop(Stop::InfoControl(COVER_STOP))
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.as_ref()));
    paint(app, ui, rect, 0, Some(path));
    theme::focus_outline(ui, response.id, rect.shrink(2.0), 0.0);
    if response.clicked() {
        app.actions.push(super::view_photo(path));
    }
    ui.add_space(-photo / 2.0);
}

fn paint(app: &App, ui: &egui::Ui, rect: Rect, radius: u8, path: Option<&Path>) {
    let radius = CornerRadius::same(radius);
    ui.painter().rect_filled(rect, radius, app.palette.surface);
    if let Some(path) = path {
        let uri = crate::util::image_uri(path);
        crate::ui::conversation::paint_cover(ui, uri, rect, radius);
    }
    ui.ctx().data_mut(|data| data.insert_temp(cover_id(), rect));
}

/// Clears a ring in the pane's colour where the next centred picture goes.
pub(super) fn ring(ui: &egui::Ui, color: Color32, photo: f32) {
    let center = pos2(ui.max_rect().center().x, ui.cursor().top() + photo / 2.0);
    ui.painter()
        .circle_filled(center, photo / 2.0 + RING, color);
}

/// Our own cover in Settings, with the button that changes it. Returns
/// without drawing for an account that is not a business.
pub(in crate::ui) fn own_cover(app: &mut App, ui: &mut egui::Ui, photo: f32) {
    let Some(profile) = app.me.as_ref().and_then(|me| app.business.get(me)) else {
        return;
    };
    let path = profile.cover.clone();
    let removable = profile.cover_id.is_some();
    let palette = app.palette;
    let locale = app.locale;
    let width = ui.available_width().min(OWN_COVER_WIDTH);
    let (rect, _) = ui.allocate_exact_size(
        vec2(width, width / AvatarCrop::COVER_ASPECT),
        Sense::hover(),
    );
    paint(app, ui, rect, 16, path.as_deref());
    let label = gettext(locale, "Edit cover");
    let button_width = theme::soft_button_width(ui, &label, true);
    let mut button = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(rect.right() - button_width - 24.0, rect.top() + 12.0),
                pos2(rect.right() - 12.0, rect.bottom()),
            ))
            .layout(egui::Layout::right_to_left(Align::Min)),
    );
    // The button keeps its contrast over any picture.
    let backing = button.painter().add(egui::Shape::Noop);
    let response = theme::soft_button(&mut button, &palette, Some(Icon::Camera), &label, false);
    button.painter().set(
        backing,
        egui::Shape::rect_filled(
            response.rect,
            response.rect.height() / 2.0,
            palette.popover(),
        ),
    );
    if removable {
        let mut chosen = None;
        let change = gettext(locale, "Change cover");
        let remove = gettext(locale, "Remove cover");
        fastframe_ui::Menu::new().show(&response, |ui| {
            if crate::ui::menu::item(ui, Some(Icon::Image), &change) {
                chosen = Some(Action::PickCoverPhoto);
            }
            if crate::ui::menu::item(ui, Some(Icon::Trash), &remove) {
                chosen = Some(Action::RemoveCoverPhoto);
            }
        });
        app.actions.extend(chosen);
    } else if response.clicked() {
        app.actions.push(Action::PickCoverPhoto);
    }
    ui.add_space(-photo / 2.0);
    ring(ui, palette.panel, photo);
}

/// The category and whether the business is open, under the name.
pub(super) fn summary(app: &App, ui: &mut egui::Ui, profile: &Business) {
    let palette = app.palette;
    if !profile.categories.is_empty() {
        ui.add_space(4.0);
        theme::paragraph(
            ui,
            profile.categories.join(", "),
            TextStyle::Body.font(),
            palette.secondary,
        );
    }
    if let Some(hours) = &profile.hours {
        let (text, color) = match hours.open_now(crate::util::now()) {
            OpenNow::Open => (gettext(app.locale, "Open now"), palette.link),
            OpenNow::Closed => (gettext(app.locale, "Closed now"), palette.danger),
            OpenNow::ByAppointment => (
                gettext(app.locale, "By appointment only"),
                palette.secondary,
            ),
        };
        ui.add_space(4.0);
        theme::text(ui, text, TextStyle::Body.font(), color);
    }
}

/// A day's opening hours, one line per shift.
fn day_lines(locale: Locale, day: &Day) -> Vec<String> {
    match day {
        Day::Closed => vec![pgettext(locale, "business hours", "Closed").into_owned()],
        Day::AllDay => vec![gettext(locale, "Open 24 hours").into_owned()],
        Day::Appointment => vec![gettext(locale, "By appointment only").into_owned()],
        Day::Shifts(shifts) => shifts
            .iter()
            .map(|shift| {
                format!(
                    "{} - {}",
                    crate::util::minutes_of_day(shift.open),
                    crate::util::minutes_of_day(shift.close)
                )
            })
            .collect(),
    }
}

fn weekday(locale: Locale, index: usize) -> String {
    jiff::civil::Weekday::from_monday_zero_offset(index as i8)
        .map(|day| crate::util::weekday_name(locale, day))
        .unwrap_or_default()
}

/// The "Business account" section: description, hours, address, email and
/// websites, each only when the business filled it in.
pub(super) fn section(app: &mut App, ui: &mut egui::Ui, profile: &Business) {
    let palette = app.palette;
    let locale = app.locale;
    divider(ui, &palette);
    let title = gettext(locale, "Business account");
    let mut open = None;
    detail(
        ui,
        &palette,
        Icon::Info,
        TextStyle::BodyStrong.font(),
        |ui| {
            theme::text(ui, title, TextStyle::BodyStrong.font(), palette.text);
            if !profile.description.trim().is_empty() {
                ui.add_space(4.0);
                open = linked_text(ui, &palette, &profile.description, 13.5, None).0;
            }
        },
    );
    if let Some(hours) = &profile.hours {
        let today = hours.today(crate::util::now());
        let expanded = app.info_expanded.hours;
        let name = weekday(locale, today);
        let times = day_lines(locale, &hours.week[today]).join(", ");
        let response = today_row(ui, &palette, &name, &times, expanded);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                format!("{}: {name}, {times}", gettext(locale, "Business hours")),
            )
        });
        if response.clicked() {
            app.info_expanded.hours = !expanded;
        }
        if expanded {
            for index in (1..7).map(|offset| (today + offset) % 7) {
                day_row(ui, &palette, locale, index, &hours.week[index]);
            }
            ui.add_space(8.0);
        }
    }
    let details = profile
        .address
        .iter()
        .map(|text| (Icon::MapPin, text))
        .chain(profile.email.iter().map(|text| (Icon::Contact, text)))
        .chain(profile.websites.iter().map(|text| (Icon::Link, text)));
    for (icon, text) in details {
        detail(ui, &palette, icon, TextStyle::Compact.font(), |ui| {
            if let (Some(url), _) = linked_text(ui, &palette, text, 13.5, None) {
                open = Some(url);
            }
        });
    }
    if let Some(url) = open {
        app.actions.push(Action::OpenUrl(url));
    }
}

/// Today's hours, which open the rest of the week. The clock and the arrow
/// sit on the day's line, not between the two lines.
fn today_row(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    name: &str,
    times: &str,
    expanded: bool,
) -> egui::Response {
    let width = ui.available_width() - LIST_TEXT - PAD;
    let first = widgets::line(
        ui,
        name,
        TextStyle::BodyLarge.font(),
        palette.text,
        (width - LIST_ICON - 8.0).max(20.0),
        1,
    );
    let second = widgets::line(
        ui,
        times,
        TextStyle::Secondary.font(),
        palette.secondary,
        width.max(20.0),
        3,
    );
    let height = 8.0 + first.size().y + 2.0 + second.size().y + 8.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let response = response
        .tab_stop(Stop::InfoControl(HOURS_STOP))
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, 0.0);
    if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
    }
    let top = rect.top() + 8.0;
    let middle = top + first.size().y / 2.0;
    let arrow = if expanded {
        Icon::ChevronUp
    } else {
        Icon::ChevronDown
    };
    for (icon, left) in [
        (Icon::Clock, rect.left() + PAD),
        (arrow, rect.right() - PAD - LIST_ICON),
    ] {
        let at = Rect::from_min_size(pos2(left, middle - LIST_ICON / 2.0), Vec2::splat(LIST_ICON));
        theme::paint_icon(ui, icon, at, LIST_ICON, palette.secondary);
    }
    let left = rect.left() + LIST_TEXT;
    let below = top + first.size().y + 2.0;
    first.paint(ui, pos2(left, top), palette.text);
    second.paint(ui, pos2(left, below), palette.secondary);
    response
}

/// An icon in the rows' column with wrapped text beside it. The icon is
/// centred on the text's first line, set in `font`.
fn detail(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    icon: Icon,
    font: egui::FontId,
    add: impl FnOnce(&mut egui::Ui),
) {
    let rect = Frame::new()
        .inner_margin(Margin {
            left: LIST_TEXT as i8,
            right: PAD as i8,
            top: 8,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        })
        .response
        .rect;
    let line = widgets::line(ui, "A", font, palette.text, 40.0, 1).size().y;
    let at = Rect::from_min_size(
        pos2(
            rect.left() + PAD,
            rect.top() + 8.0 + (line - LIST_ICON) / 2.0,
        ),
        Vec2::splat(LIST_ICON),
    );
    theme::paint_icon(ui, icon, at, LIST_ICON, palette.secondary);
}

fn day_row(ui: &mut egui::Ui, palette: &theme::Palette, locale: Locale, index: usize, day: &Day) {
    let style = TextStyle::Body;
    let lines = day_lines(locale, day);
    let step = 20.0;
    let height = step * lines.len() as f32 + 8.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let name = weekday(locale, index);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Label,
            true,
            format!("{name}, {}", lines.join(", ")),
        )
    });
    let top = rect.top() + 4.0;
    ui.painter().text(
        pos2(rect.left() + LIST_TEXT, top),
        egui::Align2::LEFT_TOP,
        &name,
        style.font(),
        palette.secondary,
    );
    for (line, text) in lines.iter().enumerate() {
        ui.painter().text(
            pos2(rect.right() - PAD, top + step * line as f32),
            egui::Align2::RIGHT_TOP,
            text,
            style.font(),
            palette.text,
        );
    }
}
