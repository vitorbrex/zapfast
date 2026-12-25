//! The showcase's Settings in the list column: a title, the search, the
//! profile card and one row per category, as the reference lays them out.
//! The category picked opens its page in the pane beside the list.

use std::borrow::Cow;

use egui::{Align, Frame, Layout, Margin, Rect, Sense, Stroke, pos2, vec2};

use crate::app::App;
use crate::i18n::Locale;
use crate::model::{Action, Dialog, Page};
use crate::theme::{self, Icon};

use super::widgets;

/// One row of the category list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Account,
    Privacy,
    Chats,
    Notifications,
    Devices,
    Appearance,
    Storage,
    System,
    Shortcuts,
    Help,
}

impl Category {
    pub const ALL: [Category; 10] = [
        Category::Account,
        Category::Privacy,
        Category::Chats,
        Category::Notifications,
        Category::Devices,
        Category::Appearance,
        Category::Storage,
        Category::System,
        Category::Shortcuts,
        Category::Help,
    ];

    fn icon(self) -> Icon {
        match self {
            Category::Account => Icon::Key,
            Category::Privacy => Icon::Lock,
            Category::Chats => Icon::MessageCircle,
            Category::Notifications => Icon::Bell,
            Category::Devices => Icon::Mic,
            Category::Appearance => Icon::Sun,
            Category::Storage => Icon::Download,
            Category::System => Icon::Settings,
            Category::Shortcuts => Icon::Keyboard,
            Category::Help => Icon::CircleHelp,
        }
    }

    fn title(self, locale: Locale) -> Cow<'static, str> {
        use crate::i18n::gettext;
        match self {
            Category::Account => gettext(locale, "Account"),
            Category::Privacy => gettext(locale, "Privacy"),
            Category::Chats => gettext(locale, "Chats"),
            Category::Notifications => gettext(locale, "Notifications"),
            Category::Devices => gettext(locale, "Audio and video"),
            Category::Appearance => gettext(locale, "Appearance"),
            Category::Storage => gettext(locale, "Storage and files"),
            Category::System => gettext(locale, "System"),
            Category::Shortcuts => gettext(locale, "Keyboard shortcuts"),
            Category::Help => gettext(locale, "Help and about"),
        }
    }

    pub fn description(self, locale: Locale) -> Cow<'static, str> {
        use crate::i18n::gettext;
        match self {
            Category::Account => gettext(locale, "Profile, linked accounts"),
            Category::Privacy => gettext(locale, "Last seen, read receipts, blocked contacts"),
            Category::Chats => gettext(locale, "Sending, archived chats, history, media"),
            Category::Notifications => gettext(locale, "Alerts and sounds"),
            Category::Devices => gettext(locale, "Microphone, speaker, camera"),
            Category::Appearance => gettext(locale, "Theme, font, wallpaper, zoom, language"),
            Category::Storage => gettext(locale, "Folders, space used, log"),
            Category::System => gettext(locale, "Background, start-up, updates, network"),
            Category::Shortcuts => gettext(locale, "Quick actions with the keyboard"),
            Category::Help => gettext(locale, "Version, source code, credits"),
        }
    }
}

/// Whether the showcase's split Settings applies: its own themes, and a
/// window wide enough for the list column.
pub fn applies(ctx: &egui::Context) -> bool {
    !super::narrow(ctx)
}

/// Measured on the reference, from the list column's left edge.
const MARGIN: f32 = 20.0;
const ICON_CENTRE: f32 = 48.0;
const TEXT_LEFT: f32 = 82.0;
const TEXT_RIGHT: f32 = 28.0;
const DIVIDER_LEFT: f32 = 28.0;
const DIVIDER_RIGHT: f32 = 38.0;
const TITLE_CENTRE: f32 = 31.0;
const SEARCH_TOP: f32 = 66.0;
const SEARCH_HEIGHT: f32 = 40.0;
const PROFILE_HEIGHT: f32 = 92.0;
const PROFILE_AVATAR: f32 = 64.0;
const ROW_HEIGHT: f32 = 68.0;
const LOG_OUT_HEIGHT: f32 = 60.0;
const TIP_HEIGHT: f32 = 94.0;
/// Space above the tip title and below its text.
const TIP_PAD_Y: f32 = 14.0;
/// Space between the tip title and its text.
const TIP_TEXT_GAP: f32 = 6.0;
const ICON: f32 = 20.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let response = egui::Panel::left("settings-list")
        .resizable(false)
        .exact_size(super::chats::list_width(app, ui.ctx()))
        .show_separator_line(false)
        .frame(if super::widgets::cards(&palette) {
            super::widgets::card_frame(&palette, false, true)
        } else {
            Frame::new()
                .fill(palette.sidebar())
                .inner_margin(Margin::ZERO)
        })
        .show(ui, |ui| {
            let card = super::widgets::cards(&palette)
                .then(|| super::widgets::paint_card(ui, palette.sidebar()));
            let top = ui.max_rect();
            super::caption_drag(
                ui,
                Rect::from_min_size(top.min, vec2(top.width(), SEARCH_TOP)),
            );
            ui.painter().text(
                pos2(top.left() + MARGIN, top.top() + TITLE_CENTRE),
                egui::Align2::LEFT_CENTER,
                crate::i18n::gettext(app.locale, "Settings"),
                theme::regular(22.0),
                palette.text,
            );
            let search = Rect::from_min_size(
                pos2(top.left() + MARGIN, top.top() + SEARCH_TOP),
                vec2(top.width() - 2.0 * MARGIN, SEARCH_HEIGHT),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(search)
                    .layout(Layout::top_down(Align::Min)),
                |ui| super::settings::search(app, ui),
            );
            let body = Rect::from_min_max(pos2(top.left(), search.bottom() + 18.0), top.max);
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(body)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    // No lane for the bar: the rows end on the same edge as
                    // the search field above them.
                    ui.spacing_mut().scroll.floating_allocated_width = 0.0;
                    egui::ScrollArea::vertical()
                        .id_salt("settings-list")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            tip(app, ui);
                            profile(app, ui);
                            divider(app, ui, 0.0);
                            for category in Category::ALL {
                                category_row(app, ui, category);
                            }
                            log_out(app, ui);
                            divider(app, ui, 10.0);
                        });
                },
            );
            if let Some(card) = card {
                widgets::paint_card_corners(ui, &palette, card);
            }
        });
    widgets::paint_edge_beside(ui, &palette, response.response.rect);
}

/// A 1 px line `before` below the row above it, 10 px clear of the next.
fn divider(app: &App, ui: &mut egui::Ui, before: f32) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), before + 11.0), Sense::hover());
    // Dark: the space alone parts the groups, with no line.
    if widgets::cards(&app.palette) {
        return;
    }
    let y = (rect.top() + before).round() + 0.5;
    ui.painter().hline(
        (rect.left() + DIVIDER_LEFT)..=(rect.right() - DIVIDER_RIGHT),
        y,
        Stroke::new(1.0, app.palette.outline),
    );
}

/// A clickable full-width row, its card painted by `paint_card`.
fn row(ui: &mut egui::Ui, height: f32, label: &str) -> (Rect, egui::Response) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    (
        rect,
        response.on_hover_cursor(egui::CursorIcon::PointingHand),
    )
}

fn paint_card(app: &App, ui: &egui::Ui, rect: Rect, response: &egui::Response, picked: bool) {
    let palette = app.palette;
    let color = if picked {
        Some(palette.list_selected())
    } else if response.hovered() {
        Some(palette.list_hover())
    } else {
        None
    };
    // In by the search field's own margin, so the card lines up with it.
    let card = Rect::from_min_max(rect.min + vec2(MARGIN, 2.0), rect.max - vec2(MARGIN, 2.0));
    if let Some(color) = color {
        widgets::highlight_card(ui, &palette, card, color);
    }
    theme::focus_outline(ui, response.id, card, 12.0);
}

fn profile(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let me = app.me.clone().unwrap_or_default();
    let name = app
        .me_name
        .clone()
        .unwrap_or_else(|| crate::i18n::gettext(app.locale, "You").into_owned());
    let about = app.me_about.clone().unwrap_or_default();
    // The Account row below is the one marked when its page is open: one
    // highlighted row at a time.
    let (rect, response) = row(ui, PROFILE_HEIGHT, &name);
    paint_card(app, ui, rect, &response, false);
    let avatar = Rect::from_center_size(
        pos2(rect.left() + 60.0, rect.center().y),
        vec2(PROFILE_AVATAR, PROFILE_AVATAR),
    );
    let picture = app.avatar(&me);
    widgets::paint_avatar(ui, &palette, avatar, &name, &me, picture.as_deref());
    let left = avatar.right() + 14.0;
    let width = rect.right() - TEXT_RIGHT - left;
    // The own number sits under the name, in the subtitle style of the rows
    // below; the about line is the fallback when there is no number.
    let number = crate::model::phone_of(&me).map(crate::util::phone);
    let (name_y, about_y) = if about.is_empty() && number.is_none() {
        (rect.center().y, None)
    } else {
        (rect.center().y - 11.0, Some(rect.center().y + 11.0))
    };
    clipped_text(
        ui,
        pos2(left, name_y),
        width,
        &name,
        theme::regular(16.0),
        palette.text,
    );
    let mut copied = false;
    if let (Some(y), Some(number)) = (about_y, number.as_deref()) {
        let label = crate::i18n::gettext(app.locale, "Copy number");
        let copy = widgets::copyable_text(
            ui,
            &palette,
            pos2(left, y),
            width,
            number,
            theme::regular(14.0),
            palette.secondary,
            &label,
        );
        if copy.clicked() {
            copied = true;
            app.actions.push(Action::CopyNumber(format!(
                "+{}",
                crate::model::phone_of(&me).unwrap_or_default()
            )));
        }
    } else if let Some(y) = about_y {
        clipped_text(
            ui,
            pos2(left, y),
            width,
            &about,
            theme::regular(14.0),
            palette.secondary,
        );
    }
    if response.clicked() && !copied {
        app.page = Page::Settings;
        app.settings_category = Some(Category::Account);
    }
}

fn category_row(app: &mut App, ui: &mut egui::Ui, category: Category) {
    let palette = app.palette;
    let locale = app.locale;
    let title = category.title(locale);
    let picked = app.settings_category == Some(category);
    let (rect, response) = row(ui, ROW_HEIGHT, &title);
    paint_card(app, ui, rect, &response, picked);
    let centre = pos2(rect.left() + ICON_CENTRE, rect.center().y);
    theme::paint_icon(
        ui,
        category.icon(),
        Rect::from_center_size(centre, vec2(ICON, ICON)),
        ICON,
        palette.secondary,
    );
    let left = rect.left() + TEXT_LEFT;
    let width = rect.right() - TEXT_RIGHT - left;
    clipped_text(
        ui,
        pos2(left, rect.center().y - 11.0),
        width,
        &title,
        theme::regular(16.0),
        palette.text,
    );
    clipped_text(
        ui,
        pos2(left, rect.center().y + 11.0),
        width,
        &category.description(locale),
        theme::regular(14.0),
        palette.secondary,
    );
    if response.clicked() {
        if category == Category::Shortcuts {
            app.actions.push(Action::ShowDialog(Dialog::Shortcuts));
        } else {
            app.page = Page::Settings;
            app.settings_category = Some(category);
            if !app.app_lock.checking() {
                app.app_lock.page = false;
                app.app_lock.form = None;
            }
        }
    }
}

/// The last row: leaving this computer, in the danger colour. It opens the
/// Account page, where unlinking and removing the account wait.
fn log_out(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let label = crate::i18n::gettext(app.locale, "Log out");
    let (rect, response) = row(ui, LOG_OUT_HEIGHT, &label);
    paint_card(app, ui, rect, &response, false);
    let centre = pos2(rect.left() + ICON_CENTRE, rect.center().y);
    theme::paint_icon(
        ui,
        Icon::LogOut,
        Rect::from_center_size(centre, vec2(ICON, ICON)),
        ICON,
        palette.danger,
    );
    clipped_text(
        ui,
        pos2(rect.left() + TEXT_LEFT, rect.center().y),
        rect.width() - TEXT_LEFT - TEXT_RIGHT,
        &label,
        theme::regular(16.0),
        palette.danger,
    );
    if response.clicked() {
        app.actions.push(Action::ShowDialog(Dialog::ConfirmUnlink));
    }
}

/// One line of text, vertically centred on `at`, cut with an ellipsis where
/// it would pass `width`.
fn clipped_text(
    ui: &egui::Ui,
    at: egui::Pos2,
    width: f32,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    let galley = ui.painter().layout_job(job);
    let pos = pos2(at.x, at.y - galley.size().y / 2.0);
    ui.painter().galley(pos, galley, color);
}

/// The pane beside the list before a category is picked: the settings
/// symbol and the page name, centred.
pub fn placeholder(app: &App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let rect = ui.max_rect();
    let gear = Rect::from_center_size(
        pos2(rect.center().x, rect.center().y - 50.0),
        vec2(56.0, 56.0),
    );
    theme::paint_icon(ui, Icon::Settings, gear, 56.0, palette.surface_active);
    ui.painter().text(
        pos2(rect.center().x, rect.center().y + 30.0),
        egui::Align2::CENTER_CENTER,
        crate::i18n::gettext(app.locale, "Settings"),
        theme::regular(32.0),
        palette.text,
    );
}

/// The outlined hint above the profile: a lamp, a title, two lines of body
/// with a green link to the notification settings, and a close button.
fn tip(app: &mut App, ui: &mut egui::Ui) {
    let id = egui::Id::unique("settings-tip-closed");
    if ui.data(|data| data.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    // The text is laid out first: a long title takes a second line and the
    // card grows to hold it, instead of cutting it.
    let avail = ui.available_rect_before_wrap();
    // The scroll bar keeps a gutter on the right; the card takes it back so
    // its right edge lines up with the search field above.
    let card_left = avail.left() + MARGIN;
    let card_right = avail.right() + ui.spacing().scroll.allocated_width() - MARGIN;
    let left = card_left + 69.0;
    let close_x = card_right - 27.0;
    let mut title = egui::text::LayoutJob::simple(
        crate::i18n::gettext(locale, "Choose your notifications").into_owned(),
        theme::semibold(16.0),
        palette.text,
        (close_x - 20.0 - left).max(0.0),
    );
    title.wrap.max_rows = 2;
    let title = ui.painter().layout_job(title);
    let mut job = egui::text::LayoutJob::default();
    let body = |font: egui::FontId, color: egui::Color32| egui::TextFormat {
        line_height: Some(20.0),
        ..egui::TextFormat::simple(font, color)
    };
    job.append(
        &format!(
            "{} ",
            crate::i18n::gettext(
                locale,
                "Get notified about messages, groups or status updates."
            )
        ),
        0.0,
        body(theme::regular(14.0), palette.secondary),
    );
    job.append(
        &crate::i18n::gettext(locale, "Choose now"),
        0.0,
        body(theme::semibold(14.0), palette.brand()),
    );
    job.wrap = egui::text::TextWrapping {
        max_width: (card_right - 20.0 - left).max(0.0),
        // Longer languages need a third line to reach the link.
        max_rows: 3,
        ..Default::default()
    };
    let galley = ui.painter().layout_job(job);
    let height =
        (TIP_PAD_Y + title.size().y + TIP_TEXT_GAP + galley.size().y + TIP_PAD_Y).max(TIP_HEIGHT);
    let (slot, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), height + 18.0), Sense::hover());
    let card = Rect::from_min_max(
        pos2(slot.left() + MARGIN, slot.top()),
        pos2(
            slot.right() + ui.spacing().scroll.allocated_width() - MARGIN,
            slot.top() + height,
        ),
    );
    // Dark: a raised fill, no line, as the reference's nested cards.
    if widgets::cards(&palette) {
        ui.painter().rect_filled(card, 16.0, palette.surface);
    } else {
        ui.painter().rect_stroke(
            card,
            16.0,
            Stroke::new(1.0, palette.outline),
            egui::StrokeKind::Inside,
        );
    }
    theme::paint_icon(
        ui,
        Icon::Lightbulb,
        Rect::from_center_size(
            pos2(card.left() + 35.0, card.top() + 30.0),
            vec2(28.0, 28.0),
        ),
        28.0,
        palette.secondary,
    );
    let left = card.left() + 69.0;
    let close_centre = pos2(card.right() - 27.0, card.top() + 24.0);
    let title_top = card.top() + TIP_PAD_Y;
    let title_bottom = title_top + title.size().y;
    ui.painter()
        .galley(pos2(left, title_top), title, palette.text);
    let body_rect = Rect::from_min_size(pos2(left, title_bottom + TIP_TEXT_GAP), galley.size());
    ui.painter()
        .galley(body_rect.min, galley, palette.secondary);
    let link = ui.interact(body_rect, id.with("link"), Sense::click());
    if link.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let close_rect = Rect::from_center_size(close_centre, vec2(28.0, 28.0));
    let close = ui.interact(close_rect, id.with("close"), Sense::click());
    if close.hovered() {
        ui.painter()
            .circle_filled(close_centre, 16.0, palette.surface_hover);
    }
    theme::paint_icon(
        ui,
        Icon::X,
        Rect::from_center_size(close_centre, vec2(20.0, 20.0)),
        20.0,
        palette.secondary,
    );
    if link.clicked() {
        app.settings_category = Some(Category::Notifications);
    }
    if close.clicked() {
        ui.data_mut(|data| data.insert_temp(id, true));
    }
}
