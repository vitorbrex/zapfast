//! "Chat themes": the page that sets the look every conversation shares, and
//! the same screens in the side panel for the look of one conversation.
//!
//! Four screens, one page: the themes (a carousel), all the themes (a grid),
//! the wallpaper and the sent-bubble colour. A theme is a wallpaper, a bubble
//! colour and the doodles together. The page ([`show`]) changes the general
//! look; the panel ([`show_in_panel`]) draws inside [`App::in_look`] and
//! changes that conversation alone.

use egui::{
    Align, Color32, CornerRadius, Layout, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
    epaint::Mesh, pos2, vec2,
};

use crate::app::App;
use crate::app::InfoFocus;
use crate::model::{Action, Dialog, InfoView, Page};
use crate::settings::{NotificationSound, WallpaperChoice, WallpaperColor};
use crate::theme::{self, Icon, Palette};
use crate::wallpaper::{self as engine, Look};

/// The screen the page shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// The themes in a two-row carousel, and the customising rows.
    #[default]
    Theme,
    /// Every theme in a grid.
    AllThemes,
    /// The wallpaper alone: ready-made, solid colour or the user's image.
    Wallpaper,
    /// The sent-bubble colour.
    Bubble,
    /// The colour of the unread dots.
    Dot,
    /// The sound of one conversation's notifications.
    Sound,
}

impl View {
    /// The screen that Back and Esc return to; `None` leaves the page.
    pub fn parent(self) -> Option<View> {
        match self {
            View::Theme => None,
            View::AllThemes | View::Wallpaper | View::Bubble | View::Dot | View::Sound => {
                Some(View::Theme)
            }
        }
    }
}

/// Room kept at both sides of the column.
const SIDE: f32 = 16.0;
/// The widest the column grows.
const COLUMN: f32 = 640.0;
/// A theme card, and the ring cell around it (the card plus 4 on each side).
const CARD: Vec2 = vec2(140.0, 96.0);
/// Space between a card and its selection ring.
const INSET: f32 = 4.0;
/// The card's radius; the ring's is this plus [`INSET`], so both are concentric.
const CARD_RADIUS: f32 = 12.0;
/// The bubble swatch.
const SWATCH: f32 = 64.0;
const RING: f32 = 2.0;
const ROW: f32 = 56.0;

fn tr(app: &App, msgid: &'static str) -> String {
    crate::i18n::gettext(app.locale, msgid).into_owned()
}

/// The ring and badge colour: white on the dark page, the text colour on the
/// light one, where white would vanish.
fn ring_color(palette: &Palette) -> Color32 {
    if palette.dark {
        Color32::WHITE
    } else {
        palette.text
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    super::banner(app, ui);
    let view = app.wallpaper_view;
    egui::ScrollArea::vertical()
        .id_salt(("chat-theme-page", view as u8))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let available = ui.available_width();
            let column = (available - 2.0 * SIDE).clamp(0.0, COLUMN);
            ui.horizontal_top(|ui| {
                ui.add_space(((available - column) / 2.0).max(0.0));
                ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(column);
                    ui.add_space(16.0);
                    body(app, ui, view);
                    ui.add_space(24.0);
                });
            });
        });
}

fn body(app: &mut App, ui: &mut egui::Ui, view: View) {
    match view {
        View::Theme => themes_screen(app, ui),
        View::AllThemes => all_themes_screen(app, ui),
        View::Wallpaper => wallpaper_screen(app, ui),
        View::Bubble => bubble_screen(app, ui),
        View::Dot => dot_screen(app, ui),
        View::Sound => sound_screen(app, ui),
    }
}

/// The screens in the info panel, for the conversation in
/// [`App::in_look`]: the panel's own header, then the same content.
pub fn show_in_panel(app: &mut App, ui: &mut egui::Ui) {
    let Some(chat) = app.look_chat.clone() else {
        return;
    };
    let view = app.wallpaper_view;
    let title = tr(
        app,
        match view {
            View::Theme => "Chat theme",
            View::AllThemes => "Themes",
            View::Wallpaper => "Wallpaper",
            View::Bubble => "Chat bubble",
            View::Dot => "Notification dot",
            View::Sound => "Notification sound",
        },
    );
    let back = match view.parent() {
        Some(parent) => Action::SetWallpaperView(parent),
        None => Action::ShowInfo(InfoView::Overview),
    };
    let focus = app.info_focus == Some(InfoFocus::Back);
    if focus {
        app.info_focus = None;
    }
    let label = tr(app, "Back");
    let reset = (
        crate::theme::Icon::RotateLeft,
        tr(app, "Reset"),
        reset_to_general(app, view, &chat),
    );
    super::info::header_with(
        app,
        ui,
        (Icon::ArrowLeft, &label),
        &title,
        back,
        focus,
        Some(reset),
    );
    // The bar floats in the side margin, so both margins stay equal.
    ui.spacing_mut().scroll.floating_allocated_width = 0.0;
    egui::ScrollArea::vertical()
        .id_salt(("chat-theme-panel", view as u8))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: SIDE as i8,
                    right: SIDE as i8,
                    top: 16,
                    bottom: 24,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    body(app, ui, view);
                });
        });
}

/// What Reset does in the panel: the conversation goes back to the general
/// look, all of it on the theme screens and one part on the others.
fn reset_to_general(app: &App, view: View, chat: &str) -> Vec<Action> {
    let general = &app.settings;
    match view {
        View::Theme | View::AllThemes => vec![Action::ClearChatLook(chat.to_owned())],
        View::Wallpaper => {
            let image = app.account().settings.wallpaper_image.clone();
            let choice = general.wallpaper_choice_for(image.is_some(), app.palette.dark);
            let mut actions = vec![Action::SetWallpaperDoodles(general.show_wallpaper)];
            match (choice, image) {
                (WallpaperChoice::Upload, Some(path)) => {
                    actions.push(Action::SelectWallpaperImage(path));
                }
                _ => {
                    actions.push(Action::SetWallpaperColor(
                        general.wallpaper_color_for(app.palette.dark),
                    ));
                    actions.push(Action::SetWallpaperChoice(choice));
                }
            }
            actions
        }
        View::Bubble => vec![Action::SetSentBubble(general.sent_bubble)],
        View::Dot => vec![Action::SetUnreadDot(general.unread_dot)],
        View::Sound => vec![Action::SetChatSound {
            chat: chat.to_owned(),
            sound: None,
        }],
    }
}

/// The back arrow, the title, and a Reset button at the right when `reset`
/// has the actions it runs.
fn header(app: &mut App, ui: &mut egui::Ui, title: &str, reset: Option<Vec<Action>>) {
    // In the panel the header is the panel's own, above the scroll.
    if app.look_chat.is_some() {
        return;
    }
    let palette = app.palette;
    let back = match app.wallpaper_view.parent() {
        Some(parent) => Action::SetWallpaperView(parent),
        None => Action::Open(Page::Settings),
    };
    ui.horizontal(|ui| {
        ui.set_height(40.0);
        if theme::icon_button(
            ui,
            Icon::ArrowLeft,
            20.0,
            palette.secondary,
            palette.text,
            &tr(app, "Back"),
        )
        .clicked()
        {
            app.actions.push(back);
        }
        theme::text(ui, title, theme::TextStyle::TitlePage.font(), palette.text);
        if let Some(actions) = reset {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = tr(app, "Reset");
                if theme::soft_button(ui, &palette, Some(Icon::RotateLeft), &label, false).clicked()
                {
                    app.actions.extend(actions);
                }
            });
        }
    });
    ui.add_space(16.0);
}

// ---------------------------------------------------------------- themes

fn themes_screen(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = tr(app, "Chat themes");
    header(app, ui, &title, Some(reset_all()));

    // "Themes", with "See all" at the right.
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            // Leave room for the pill: a long subtitle wraps instead of touching it.
            ui.set_max_width((ui.available_width() - 116.0).max(120.0));
            theme::text(
                ui,
                tr(app, "Themes"),
                theme::TextStyle::TitleHeader.font(),
                palette.text,
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(tr(
                        app,
                        "This changes the colour and wallpaper of the chat.",
                    ))
                    .font(theme::TextStyle::Body.font())
                    .color(palette.secondary),
                )
                .wrap()
                .selectable(false),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // Ends on the line of the rows' switches and arrows.
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(12.0);
            if outline_pill(ui, &palette, &tr(app, "See all")).clicked() {
                app.actions.push(Action::SetWallpaperView(View::AllThemes));
            }
        });
    });
    ui.add_space(12.0);

    // Two rows of cards that scroll sideways.
    let count = engine::THEMES.len();
    egui::ScrollArea::horizontal()
        .id_salt("chat-theme-carousel")
        .scroll_source(super::widgets::drag_row_source())
        .on_drag_cursor(egui::CursorIcon::Grabbing)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for column in 0..count.div_ceil(2) {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        for index in [column * 2, column * 2 + 1] {
                            if index < count {
                                theme_card(app, ui, index);
                            }
                        }
                    });
                }
            });
        });
    ui.add_space(8.0);

    // Doodles.
    let current = app.look();
    let uses_image = current.choice(palette.dark) == WallpaperChoice::Upload;
    let mut doodles = current.show_wallpaper;
    let label = tr(app, "Doodles");
    let changed = ui
        .add_enabled_ui(!uses_image, |ui| {
            settings_row(ui, &palette, Some(Icon::Sticker), &label, |ui| {
                crate::ui::widgets::switch(ui, &mut doodles).changed()
            })
        })
        .inner;
    if changed {
        app.actions.push(Action::SetWallpaperDoodles(doodles));
    }
    divider(ui, &palette);

    theme::text(
        ui,
        tr(app, "Customize"),
        theme::TextStyle::TitleHeader.font(),
        palette.text,
    );
    ui.add_space(8.0);

    // Chat bubble: the sent colour as a dot.
    let bubble = current.sent_bubble.unwrap_or(engine::DEFAULT_BUBBLE);
    let dot = engine::sent_fill(bubble, palette.dark);
    let label = tr(app, "Chat bubble");
    if nav_row(ui, &palette, Icon::MessageCircle, &label, |ui, rect| {
        ui.painter().circle_filled(rect.center(), 12.0, dot);
        ui.painter()
            .circle_stroke(rect.center(), 11.5, Stroke::new(1.0, palette.outline));
    })
    .clicked()
    {
        app.actions.push(Action::SetWallpaperView(View::Bubble));
    }

    // Notification dot: the colour of unread marks.
    let label = tr(app, "Notification dot");
    if nav_row(ui, &palette, Icon::Bell, &label, |ui, rect| {
        ui.painter()
            .circle_filled(rect.center(), 12.0, palette.dot());
        ui.painter()
            .circle_stroke(rect.center(), 11.5, Stroke::new(1.0, palette.outline));
    })
    .clicked()
    {
        app.actions.push(Action::SetWallpaperView(View::Dot));
    }

    // Notification sound: only a conversation has one of its own here.
    if app.look_chat.is_some() {
        let label = tr(app, "Notification sound");
        if nav_row(ui, &palette, Icon::Volume2, &label, |_, _| {}).clicked() {
            app.actions.push(Action::SetWallpaperView(View::Sound));
        }
    }

    // Wallpaper: a thumbnail of what shows now.
    let look = app.wallpaper();
    let label = tr(app, "Wallpaper");
    if nav_row(ui, &palette, Icon::Image, &label, |ui, rect| {
        paint_look(ui, &palette, rect, 8.0, &look, true);
    })
    .clicked()
    {
        app.actions.push(Action::SetWallpaperView(View::Wallpaper));
    }
}

/// One theme card of the carousel, in its ring cell.
fn theme_card(app: &mut App, ui: &mut egui::Ui, index: usize) {
    let theme_def = &engine::THEMES[index];
    let selected = theme_selected(app, theme_def);
    let name = tr(app, theme_def.name);
    let palette = app.palette;
    let look = theme_look(app, theme_def);
    let bubble = engine::sent_fill(theme_def.bubble, palette.dark);
    let (cell, response) = ring_cell(ui, CARD);
    let rect = cell.shrink(INSET);
    paint_look(ui, &palette, rect, CARD_RADIUS, &look, true);
    sample_bubbles(ui, rect, &palette, bubble);
    ring(ui, &palette, cell, rect, CARD_RADIUS, selected);
    if response.on_hover_text(name).clicked() {
        app.actions.extend(apply_theme(theme_def));
    }
}

fn all_themes_screen(app: &mut App, ui: &mut egui::Ui) {
    let title = tr(app, "Themes");
    header(app, ui, &title, Some(reset_all()));
    let columns = 3;
    let cell = ui.available_width() / columns as f32;
    // The cards grow with the column, 140 x 96 at the widest.
    let width = (cell - 2.0 * INSET).clamp(80.0, 200.0);
    let size = vec2(width, width * CARD.y / CARD.x);
    let count = engine::THEMES.len();
    for row in 0..count.div_ceil(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for index in row * columns..((row + 1) * columns).min(count) {
                ui.allocate_ui(vec2(cell, size.y + 2.0 * INSET), |ui| {
                    ui.vertical_centered(|ui| themed(app, ui, index, size));
                });
            }
        });
    }
}

/// A theme card at `size`, for the grid.
fn themed(app: &mut App, ui: &mut egui::Ui, index: usize, size: Vec2) {
    let theme_def = &engine::THEMES[index];
    let selected = theme_selected(app, theme_def);
    let palette = app.palette;
    let look = theme_look(app, theme_def);
    let bubble = engine::sent_fill(theme_def.bubble, palette.dark);
    let (cell, response) = ring_cell(ui, size);
    let rect = cell.shrink(INSET);
    paint_look(ui, &palette, rect, CARD_RADIUS, &look, true);
    sample_bubbles(ui, rect, &palette, bubble);
    ring(ui, &palette, cell, rect, CARD_RADIUS, selected);
    if response.clicked() {
        app.actions.extend(apply_theme(theme_def));
    }
}

fn reset_all() -> Vec<Action> {
    vec![
        Action::SetWallpaperChoice(WallpaperChoice::Preset(0)),
        Action::SetWallpaperDoodles(true),
        Action::SetSentBubble(None),
    ]
}

/// The actions that switch to `theme`.
fn apply_theme(theme_def: &engine::Theme) -> Vec<Action> {
    let mut actions = vec![Action::SetWallpaperChoice(theme_def.choice)];
    if theme_def.choice == WallpaperChoice::Solid {
        actions.push(Action::SetWallpaperColor(WallpaperColor::Theme));
    }
    actions.push(Action::SetWallpaperDoodles(theme_def.doodles));
    actions.push(Action::SetSentBubble(
        (theme_def.bubble != engine::DEFAULT_BUBBLE).then_some(theme_def.bubble),
    ));
    actions
}

fn theme_selected(app: &App, theme_def: &engine::Theme) -> bool {
    let look = app.look();
    look.choice(app.palette.dark) == theme_def.choice
        && look.show_wallpaper == theme_def.doodles
        && look.sent_bubble.unwrap_or(engine::DEFAULT_BUBBLE) == theme_def.bubble
}

/// What a theme's wallpaper looks like on its card.
fn theme_look(app: &App, theme_def: &engine::Theme) -> Look {
    let dark = app.palette.dark;
    Look {
        color: app.palette.chat,
        doodles: theme_def.doodles,
        image: None,
        preset: match theme_def.choice {
            WallpaperChoice::Preset(id) if theme_def.doodles => Some(id),
            _ => None,
        },
        dark,
    }
}

/// Two sample bubbles on a card: one received, one sent.
fn sample_bubbles(ui: &egui::Ui, rect: Rect, palette: &Palette, sent: Color32) {
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let radius = CornerRadius::same(8);
    let received = Rect::from_min_size(rect.min + vec2(12.0, 16.0), vec2(rect.width() * 0.5, 20.0));
    let own = Rect::from_min_size(
        pos2(
            rect.right() - 12.0 - rect.width() * 0.42,
            rect.bottom() - 16.0 - 20.0,
        ),
        vec2(rect.width() * 0.42, 20.0),
    );
    painter.rect_filled(received, radius, palette.bubble_in);
    painter.rect_filled(own, radius, sent);
}

// ------------------------------------------------------------- wallpaper

fn wallpaper_screen(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = tr(app, "Wallpaper");
    header(
        app,
        ui,
        &title,
        Some(vec![
            Action::SetWallpaperChoice(WallpaperChoice::Preset(0)),
            Action::SetWallpaperDoodles(true),
        ]),
    );

    let choice = app.look().choice(palette.dark);

    // Solid colour: a row, then the swatches.
    settings_row(
        ui,
        &palette,
        Some(Icon::Pencil),
        &tr(app, "Solid color"),
        |_| (),
    );
    let current = app.look().wallpaper_color_for(palette.dark);
    let swatch = 40.0;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for color in WallpaperColor::choices(palette.dark) {
            let fill = color.color32(&palette);
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(swatch), Sense::click());
            ui.painter()
                .circle_filled(rect.center(), swatch / 2.0, fill);
            ui.painter().circle_stroke(
                rect.center(),
                swatch / 2.0 - 0.5,
                Stroke::new(1.0, palette.outline),
            );
            let selected = choice == WallpaperChoice::Solid && current == *color;
            if selected {
                let ring_color = ring_color(&palette);
                ui.painter().circle_stroke(
                    rect.center(),
                    swatch / 2.0 - 1.0,
                    Stroke::new(RING, ring_color),
                );
                theme::paint_icon(ui, Icon::Check, rect, 20.0, on(fill));
            }
            if response
                .on_hover_text(color_name(app.locale, *color))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.actions.push(Action::SetWallpaperColor(*color));
                app.actions
                    .push(Action::SetWallpaperChoice(WallpaperChoice::Solid));
            }
        }
    });
    ui.add_space(16.0);

    // Ready-made, the user's image, then "Send image".
    let columns = 3;
    let cell = ui.available_width() / columns as f32;
    let width = (cell - 2.0 * INSET).max(80.0);
    let size = vec2(width, (width * 0.75).round());
    let mut cards: Vec<Tile> = (0..engine::PRESET_COUNT).map(Tile::Preset).collect();
    // The images the reader sent in, newest first.
    let images = app.account().settings.wallpaper_images.clone();
    app.wallpaper_thumbs.retain(&images);
    cards.extend(images.iter().rev().cloned().map(Tile::Image));
    cards.push(Tile::Send);
    for row in cards.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for tile in row {
                ui.allocate_ui(vec2(cell, size.y + 2.0 * INSET), |ui| {
                    ui.vertical_centered(|ui| tile_card(app, ui, tile.clone(), size, choice));
                });
            }
        });
    }
}

#[derive(Clone)]
enum Tile {
    Preset(u8),
    /// An image the reader sent in.
    Image(std::path::PathBuf),
    Send,
}

/// Side of the round trash button on an image card.
const TRASH: f32 = 32.0;

/// Fill of the trash button: the DS dark overlay, dark enough for a white icon
/// to keep 3:1 over any photo (tested in `the_trash_reads_over_any_photo`).
pub(crate) fn trash_fill() -> Color32 {
    Color32::from_black_alpha(150)
}

/// Where the trash sits on a card: top right, 8 px in.
fn trash_rect(card: Rect) -> Rect {
    Rect::from_min_size(
        pos2(card.right() - 8.0 - TRASH, card.top() + 8.0),
        Vec2::splat(TRASH),
    )
}

fn tile_card(app: &mut App, ui: &mut egui::Ui, tile: Tile, size: Vec2, choice: WallpaperChoice) {
    let palette = app.palette;
    let (cell, response) = ring_cell(ui, size);
    let rect = cell.shrink(INSET);
    let chosen = app.look().wallpaper_image;
    let selected = match &tile {
        Tile::Preset(id) => choice == WallpaperChoice::Preset(*id),
        Tile::Image(path) => {
            choice == WallpaperChoice::Upload && chosen.as_deref() == Some(path.as_path())
        }
        Tile::Send => false,
    };
    // The trash is allocated after the card, so it wins the click on its corner.
    let mut trash = None;
    match &tile {
        Tile::Preset(id) => {
            let look = Look {
                color: palette.chat,
                doodles: true,
                image: None,
                preset: Some(*id),
                dark: palette.dark,
            };
            paint_look(ui, &palette, rect, CARD_RADIUS, &look, true);
        }
        Tile::Image(path) => {
            let waker = app.waker.clone();
            let thumb = app.wallpaper_thumbs.get(ui.ctx(), path, &waker);
            let radius = CornerRadius::same(CARD_RADIUS as u8);
            match thumb {
                Some((texture, pixels)) => {
                    let uv = engine::cover_uv(pixels, rect.size());
                    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                    painter.image(texture, rect, uv, Color32::WHITE);
                }
                None => {
                    let fill = theme::blend(palette.panel, palette.text, 0.08);
                    ui.painter().rect_filled(rect, radius, fill);
                }
            }
            mask_corners(ui, rect, CARD_RADIUS, palette.panel);
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, palette.outline),
                StrokeKind::Inside,
            );
            let area = trash_rect(rect);
            let id = response.id.with("trash");
            let response = ui
                .interact(area, id, Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.painter()
                .circle_filled(area.center(), TRASH / 2.0, trash_fill());
            theme::paint_icon(ui, Icon::Trash, area, 20.0, Color32::WHITE);
            trash = Some((path.clone(), response));
        }
        Tile::Send => {
            let fill = theme::blend(palette.panel, palette.text, 0.08);
            ui.painter()
                .rect_filled(rect, CornerRadius::same(CARD_RADIUS as u8), fill);
            theme::paint_icon(
                ui,
                Icon::Plus,
                Rect::from_center_size(rect.center() - vec2(0.0, 10.0), Vec2::splat(24.0)),
                24.0,
                palette.text,
            );
            let label = tr(app, "Send image");
            let galley = ui.painter().layout_no_wrap(
                label,
                theme::TextStyle::SecondaryMedium.font(),
                palette.text,
            );
            let at = pos2(
                rect.center().x - galley.size().x / 2.0,
                rect.center().y + 10.0,
            );
            ui.painter().galley(at, galley, palette.text);
        }
    }
    ring(ui, &palette, cell, rect, CARD_RADIUS, selected);
    if let Some((path, trash)) = trash {
        let label = tr(app, "Remove image");
        if trash.on_hover_text(label).clicked() {
            app.actions
                .push(Action::ShowDialog(Dialog::ConfirmRemoveWallpaperImage(
                    path,
                )));
            return;
        }
    }
    if response.clicked() {
        match tile {
            Tile::Preset(id) => {
                app.actions
                    .push(Action::SetWallpaperChoice(WallpaperChoice::Preset(id)));
                app.actions.push(Action::SetWallpaperDoodles(true));
            }
            Tile::Image(path) => app.actions.push(Action::SelectWallpaperImage(path)),
            Tile::Send => app.actions.push(Action::PickWallpaperImage),
        }
    }
}

// ---------------------------------------------------------------- bubble

fn bubble_screen(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = tr(app, "Chat bubble");
    header(app, ui, &title, Some(vec![Action::SetSentBubble(None)]));
    let current = app.look().sent_bubble.unwrap_or(engine::DEFAULT_BUBBLE);
    let columns = 4;
    let cell = ui.available_width() / columns as f32;
    let diameter = (cell - 2.0 * INSET).clamp(40.0, SWATCH);
    for row in engine::BUBBLES.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for base in row {
                ui.allocate_ui(vec2(cell, diameter + 2.0 * INSET), |ui| {
                    ui.vertical_centered(|ui| {
                        let fill = engine::sent_fill(*base, palette.dark);
                        let (outer, response) = ui.allocate_exact_size(
                            Vec2::splat(diameter + 2.0 * INSET),
                            Sense::click(),
                        );
                        let center = outer.center();
                        ui.painter().circle_filled(center, diameter / 2.0, fill);
                        ui.painter().circle_stroke(
                            center,
                            diameter / 2.0 - 0.5,
                            Stroke::new(1.0, palette.outline),
                        );
                        if *base == current {
                            ui.painter().circle_stroke(
                                center,
                                diameter / 2.0 + INSET - RING / 2.0,
                                Stroke::new(RING, ring_color(&palette)),
                            );
                            theme::paint_icon(ui, Icon::Check, outer, 24.0, on(fill));
                        }
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            app.actions.push(Action::SetSentBubble(
                                (*base != engine::DEFAULT_BUBBLE).then_some(*base),
                            ));
                        }
                    });
                });
            }
        });
    }
}

// ------------------------------------------------------------------- dot

/// The colour of the unread dots: the green first, then the bubble colours,
/// each moved until it reads at 3:1 on the list.
fn dot_screen(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = tr(app, "Notification dot");
    header(app, ui, &title, Some(vec![Action::SetUnreadDot(None)]));
    let current = app.look().unread_dot;
    let grounds = palette.dot_backgrounds();
    let choices: Vec<Option<[u8; 3]>> = std::iter::once(None)
        .chain(engine::BUBBLES.iter().copied().map(Some))
        .collect();
    let columns = 4;
    let cell = ui.available_width() / columns as f32;
    let diameter = (cell - 2.0 * INSET).clamp(40.0, SWATCH);
    for row in choices.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for choice in row {
                ui.allocate_ui(vec2(cell, diameter + 2.0 * INSET), |ui| {
                    ui.vertical_centered(|ui| {
                        let fill = match choice {
                            Some(base) => engine::dot_fill(*base, &grounds),
                            None => palette.brand(),
                        };
                        let (outer, response) = ui.allocate_exact_size(
                            Vec2::splat(diameter + 2.0 * INSET),
                            Sense::click(),
                        );
                        let center = outer.center();
                        ui.painter().circle_filled(center, diameter / 2.0, fill);
                        ui.painter().circle_stroke(
                            center,
                            diameter / 2.0 - 0.5,
                            Stroke::new(1.0, palette.outline),
                        );
                        if *choice == current {
                            ui.painter().circle_stroke(
                                center,
                                diameter / 2.0 + INSET - RING / 2.0,
                                Stroke::new(RING, ring_color(&palette)),
                            );
                            theme::paint_icon(ui, Icon::Check, outer, 24.0, on(fill));
                        }
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            app.actions.push(Action::SetUnreadDot(*choice));
                        }
                    });
                });
            }
        });
    }
}

// --------------------------------------------------------------- pieces

/// A cell that holds a card of `size` with [`INSET`] around it, for the ring.
fn ring_cell(ui: &mut egui::Ui, size: Vec2) -> (Rect, egui::Response) {
    let (cell, response) = ui.allocate_exact_size(size + Vec2::splat(2.0 * INSET), Sense::click());
    (
        cell,
        response.on_hover_cursor(egui::CursorIcon::PointingHand),
    )
}

/// The selection ring (2 px) around `card`, and the check at its bottom.
fn ring(ui: &egui::Ui, palette: &Palette, cell: Rect, card: Rect, radius: f32, selected: bool) {
    if !selected {
        return;
    }
    let color = ring_color(palette);
    ui.painter().rect_stroke(
        cell.shrink(RING / 2.0),
        CornerRadius::same((radius + INSET) as u8),
        Stroke::new(RING, color),
        StrokeKind::Inside,
    );
    let badge = Rect::from_center_size(
        pos2(card.center().x, card.bottom() - 16.0),
        Vec2::splat(24.0),
    );
    ui.painter().circle_filled(badge.center(), 12.0, color);
    theme::paint_icon(ui, Icon::Check, badge, 16.0, on(color));
}

/// Paints `look` into `rect` with rounded corners. The corners are cut by
/// covering them with the page colour, so the doodles and uploads round too.
fn paint_look(ui: &egui::Ui, palette: &Palette, rect: Rect, radius: f32, look: &Look, tile: bool) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    match look.preset {
        Some(id) if tile && look.image.is_none() => {
            let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
            painter.rect_filled(rect, 0.0, look.color);
            engine::paint_preset(ui, rect, id, look.dark, engine::PRESET_TILE / 2.0);
        }
        _ => engine::paint_rect(ui, rect, look),
    }
    mask_corners(ui, rect, radius, palette.panel);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(radius as u8),
        Stroke::new(1.0, palette.outline),
        StrokeKind::Inside,
    );
}

/// Covers the four corners of `rect` outside a circle of `radius` with `color`.
fn mask_corners(ui: &egui::Ui, rect: Rect, radius: f32, color: Color32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    const STEPS: usize = 12;
    let painter = ui
        .painter()
        .with_clip_rect(rect.expand(1.0).intersect(ui.clip_rect()));
    let corners = [
        (
            rect.left_top(),
            pos2(rect.left() + radius, rect.top() + radius),
            PI,
        ),
        (
            rect.right_top(),
            pos2(rect.right() - radius, rect.top() + radius),
            PI * 1.5,
        ),
        (
            rect.right_bottom(),
            pos2(rect.right() - radius, rect.bottom() - radius),
            0.0,
        ),
        (
            rect.left_bottom(),
            pos2(rect.left() + radius, rect.bottom() - radius),
            FRAC_PI_2,
        ),
    ];
    for (corner, center, start) in corners {
        // Overshoot the corner by a pixel so no seam of the card shows.
        let outward = (corner - center).normalized();
        let tip = corner + outward;
        let mut mesh = Mesh::default();
        mesh.colored_vertex(tip, color);
        let points: Vec<Pos2> = (0..=STEPS)
            .map(|step| {
                let angle = start + FRAC_PI_2 * step as f32 / STEPS as f32;
                center + vec2(angle.cos(), angle.sin()) * (radius + 0.5)
            })
            .collect();
        for point in &points {
            mesh.colored_vertex(*point, color);
        }
        for step in 0..STEPS {
            mesh.add_triangle(0, step as u32 + 1, step as u32 + 2);
        }
        painter.add(Shape::mesh(mesh));
    }
}

/// A full-width row: an optional icon, a label and what `trailing` draws at
/// the right. Returns what `trailing` returned.
fn settings_row<R: Default>(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    trailing: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut result = R::default();
    ui.allocate_ui(vec2(ui.available_width(), ROW), |ui| {
        ui.horizontal_centered(|ui| {
            // The columns of `nav_row`: icon, text and right edge line up.
            let inset = if icon.is_some() { 12.0 } else { 0.0 };
            ui.spacing_mut().item_spacing.x = 0.0;
            if let Some(icon) = icon {
                ui.add_space(inset);
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                theme::paint_icon(ui, icon, rect, 24.0, palette.secondary);
                ui.add_space(12.0);
            }
            theme::text(ui, label, theme::TextStyle::BodyLarge.font(), palette.text);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(inset);
                result = trailing(ui);
            });
        });
    });
    result
}

/// A row that opens a screen: icon, label, a preview at the right drawn by
/// `preview` into a 40 x 28 (or 24 x 24 dot) box, and a chevron.
fn nav_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    preview: impl FnOnce(&egui::Ui, Rect),
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(12),
            theme::blend(palette.panel, palette.text, 0.05),
        );
    }
    let icon_rect = Rect::from_center_size(
        pos2(rect.left() + 12.0 + 12.0, rect.center().y),
        Vec2::splat(24.0),
    );
    theme::paint_icon(ui, icon, icon_rect, 24.0, palette.secondary);
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        theme::TextStyle::BodyLarge.font(),
        palette.text,
    );
    let at = pos2(
        icon_rect.right() + 12.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(at, galley, palette.text);
    let chevron = Rect::from_center_size(
        // The arrow is narrower than its box: its tip, not the box, ends on
        // the line of the switches and pills above.
        pos2(rect.right() - 12.0 - 5.0, rect.center().y),
        Vec2::splat(20.0),
    );
    theme::paint_icon(ui, Icon::ChevronRight, chevron, 20.0, palette.secondary);
    let thumb = Rect::from_center_size(
        pos2(chevron.left() - 4.0 - 20.0, rect.center().y),
        vec2(40.0, 28.0),
    );
    // The preview draws into the 40 x 28 box.
    preview(ui, thumb);
    response
}

// ----------------------------------------------------------------- sound

/// The sound of this conversation's notifications: the choices, the file in
/// use when there is one, and the way to choose another.
fn sound_screen(app: &mut App, ui: &mut egui::Ui) {
    let Some(chat) = app.look_chat.clone() else {
        return;
    };
    let palette = app.palette;
    let current = app
        .chat(&chat)
        .and_then(|chat| chat.notification_sound.clone());
    let sounds = [
        (None, tr(app, "Default")),
        (Some(NotificationSound::Receive), "Pidgin".to_owned()),
        (Some(NotificationSound::Alert), "Pidgin alert".to_owned()),
        (Some(NotificationSound::System), tr(app, "System sound")),
        (Some(NotificationSound::None), tr(app, "No sound")),
    ];
    for (sound, label) in sounds {
        if choice_row(ui, &palette, &label, current == sound).clicked() {
            app.actions.push(Action::SetChatSound {
                chat: chat.clone(),
                sound,
            });
        }
    }
    if let Some(NotificationSound::Custom(path)) = &current {
        let name = path.file_name().map_or_else(
            || tr(app, "Custom"),
            |name| name.to_string_lossy().into_owned(),
        );
        choice_row(ui, &palette, &name, true);
    }
    divider(ui, &palette);
    if nav_row(
        ui,
        &palette,
        Icon::Volume2,
        &tr(app, "Choose a file…"),
        |_, _| {},
    )
    .clicked()
    {
        app.actions.push(Action::PickChatSound(chat));
    }
}

/// One choice of a list: the label, and a check at the right when it is on.
fn choice_row(ui: &mut egui::Ui, palette: &Palette, label: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, label));
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(12),
            theme::blend(palette.panel, palette.text, 0.05),
        );
    }
    let line = super::widgets::line(
        ui,
        label,
        theme::TextStyle::BodyLarge.font(),
        palette.text,
        rect.width() - 12.0 - 8.0 - 20.0 - 12.0,
        1,
    );
    let at = pos2(rect.left() + 12.0, rect.center().y - line.size().y / 2.0);
    line.paint(ui, at, palette.text);
    if selected {
        let check = Rect::from_center_size(
            pos2(rect.right() - 12.0 - 10.0, rect.center().y),
            Vec2::splat(20.0),
        );
        theme::paint_icon(ui, Icon::Check, check, 20.0, palette.brand());
    }
    response
}

/// The "See all" pill: an outline, link-coloured text.
fn outline_pill(ui: &mut egui::Ui, palette: &Palette, label: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        theme::TextStyle::LabelButton.font(),
        palette.link,
    );
    let size = vec2(galley.size().x + 32.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(16),
            theme::blend(palette.panel, palette.link, 0.08),
        );
    }
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(16),
        Stroke::new(1.0, palette.outline),
        StrokeKind::Inside,
    );
    let at = pos2(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(at, galley, palette.link);
    response
}

fn divider(ui: &mut egui::Ui, palette: &Palette) {
    ui.add_space(8.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, palette.outline);
    ui.add_space(16.0);
}

/// A solid colour's name in the user's language.
pub fn color_name(locale: crate::i18n::Locale, color: WallpaperColor) -> String {
    match color {
        WallpaperColor::Theme => {
            crate::i18n::pgettext(locale, "wallpaper colour", "Theme").into_owned()
        }
        color => color.label().to_owned(),
    }
}

/// What the Settings row shows as the current wallpaper.
pub fn summary(app: &App) -> String {
    let uploaded = app.account().settings.wallpaper_image.is_some();
    match app
        .settings
        .wallpaper_choice_for(uploaded, app.palette.dark)
    {
        WallpaperChoice::Upload => tr(app, "Image"),
        WallpaperChoice::Preset(_) => tr(app, "Ready-made"),
        WallpaperChoice::Solid => color_name(
            app.locale,
            app.settings.wallpaper_color_for(app.palette.dark),
        ),
    }
}

/// White or near-black, whichever reads better on `fill`.
fn on(fill: Color32) -> Color32 {
    let dark = Color32::from_rgb(0x11, 0x14, 0x15);
    if theme::contrast(Color32::WHITE, fill) >= theme::contrast(dark, fill) {
        Color32::WHITE
    } else {
        dark
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn over(fill: Color32, under: Color32) -> Color32 {
        let a = fill.a() as f32 / 255.0;
        let mix = |top: u8, low: u8| (top as f32 * a + low as f32 * (1.0 - a)).round() as u8;
        Color32::from_rgb(
            mix(fill.r(), under.r()),
            mix(fill.g(), under.g()),
            mix(fill.b(), under.b()),
        )
    }

    /// The white trash keeps 3:1 over the worst photos: pure white and pure black.
    #[test]
    fn the_trash_reads_over_any_photo() {
        for photo in [Color32::WHITE, Color32::BLACK, Color32::from_gray(128)] {
            let disc = over(trash_fill(), photo);
            let ratio = theme::contrast(Color32::WHITE, disc);
            assert!(ratio >= 3.0, "{photo:?}: {ratio}");
        }
    }

    /// The check on a selected colour of the grid, and the ring around it
    /// against the panel, keep 3:1 (WCAG 1.4.11) for every colour and mode.
    #[test]
    fn the_selected_swatch_keeps_its_check_and_ring_visible() {
        for palette in [Palette::dark(), Palette::light()] {
            for base in engine::BUBBLES {
                let fill = engine::sent_fill(base, palette.dark);
                let check = theme::contrast(on(fill), fill);
                assert!(check >= 3.0, "check on {base:02x?}: {check:.2}");
            }
            let ring = theme::contrast(ring_color(&palette), palette.window)
                .min(theme::contrast(ring_color(&palette), palette.panel));
            assert!(
                ring >= 3.0,
                "ring on the panel, dark {}: {ring:.2}",
                palette.dark
            );
        }
    }
}
