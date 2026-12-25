//! Label chips and the label menu. The lists panel manages the labels.
//!
//! Labels sync bidirectionally with WhatsApp Custom Lists and Business Labels
//! via app-state sync (`label_edit` and `label_jid`), while remaining usable
//! offline with a local queue.

use std::borrow::Cow;

use egui::{Color32, Pos2, Rect, Sense, pos2, vec2};

use crate::app::App;
use crate::i18n::{Locale, gettext, pgettext};
use crate::model::{Action, Chat, Label};
use crate::theme::{self, Icon, Palette};

use super::focus::{Stop, TabStop};
use super::widgets;

/// Colours offered when a list is made or edited, in rows of five. `color_of`
/// draws each one with at least 3:1 against the panel and surface colours of
/// both themes, so the dot stays visible (tested).
pub const PRESET_COLORS: [&str; 20] = [
    "#ff2e74", "#e83615", "#c25ae0", "#ff4901", "#bc7c55", "#9b8d01", "#bf7f00", "#a88652",
    "#619b14", "#849329", "#9d71ff", "#2f9a8f", "#0095d3", "#3b82f6", "#7b7b7b", "#e5508f",
    "#8466ff", "#0079ee", "#008c79", "#858d91",
];

/// The lists a chat is in, in the reader's own order. A locked chat's stay
/// off its row.
pub fn worn<'a>(app: &'a App, chat: &Chat) -> Vec<&'a Label> {
    if chat.locked || chat.labels.is_empty() {
        return Vec::new();
    }
    app.labels
        .iter()
        .filter(|label| chat.labels.contains(&label.id))
        .collect()
}

/// A tag's fill over `backdrop`, and its text: the list's colour, moved
/// toward the theme's text only as far as it needs to read at 4.5:1.
fn tag_colors(palette: &Palette, hex: &str, backdrop: Color32) -> (Color32, Color32) {
    let color = color_of(palette, hex);
    let fill = theme::blend(backdrop, color, 0.16);
    (fill, theme::readable_on(fill, color, palette.text, 4.5))
}

/// Paints the tags of a chat's lists in one line from `at` to `right`. The
/// ones without room are counted at the end, and hovering names every list.
pub fn paint_row_tags(
    ui: &egui::Ui,
    palette: &Palette,
    lists: &[&Label],
    backdrop: Color32,
    at: Pos2,
    right: f32,
) {
    const HEIGHT: f32 = 18.0;
    const PAD: f32 = 4.0;
    const GAP: f32 = 4.0;
    const RADIUS: f32 = 4.0;
    /// Room kept for the count while more lists follow.
    const COUNT_ROOM: f32 = 32.0;
    /// The narrowest text worth starting a tag for.
    const MIN_TEXT: f32 = 32.0;
    let font = theme::TextStyle::MicroMedium.font();
    let mut x = at.x;
    let mut hidden = lists.len();
    let mut cut = false;
    let mut tag = |x: f32, text: &str, fill: Color32, ink: Color32, room: f32| {
        let line = widgets::line(ui, text, font.clone(), ink, room, 1);
        let rect = Rect::from_min_size(pos2(x, at.y), vec2(line.size().x + 2.0 * PAD, HEIGHT));
        ui.painter().rect_filled(rect, RADIUS, fill);
        line.paint(
            ui,
            pos2(x + PAD, rect.center().y - line.size().y / 2.0),
            ink,
        );
        cut |= line.is_elided();
        rect.right() + GAP
    };
    for (index, list) in lists.iter().enumerate() {
        let after = if index + 1 < lists.len() {
            COUNT_ROOM
        } else {
            0.0
        };
        let room = right - x - after - 2.0 * PAD;
        if index > 0 && room < MIN_TEXT {
            break;
        }
        let (fill, ink) = tag_colors(palette, &list.color_hex, backdrop);
        x = tag(x, &list.name.to_uppercase(), fill, ink, room.max(0.0));
        hidden -= 1;
    }
    if hidden > 0 {
        let fill = theme::blend(backdrop, palette.text, 0.1);
        let ink = theme::readable_on(fill, palette.secondary, palette.text, 4.5);
        x = tag(x, &format!("+{hidden}"), fill, ink, COUNT_ROOM);
    }
    if hidden > 0 || cut {
        let names: Vec<&str> = lists.iter().map(|list| list.name.as_str()).collect();
        let area = Rect::from_min_max(at, pos2(x - GAP, at.y + HEIGHT));
        ui.interact(area, ui.scope_id().with("list-tags"), Sense::hover())
            .on_hover_text(names.join(", "));
    }
}

/// Stable label-chip id used by interaction tests.
pub fn chip_id(label: &str) -> egui::Id {
    egui::Id::unique(("label-chip", label))
}

/// Stable id for the label chip row, used by interaction tests.
pub fn chip_row_id() -> egui::Id {
    egui::Id::unique("label-chip-row")
}

/// Contrast a label colour keeps against the light surfaces it is drawn on.
const LIGHT_DOT_CONTRAST: f32 = 3.1;

/// Reads a `#rrggbb` colour, falling back to the theme accent. On a light
/// theme a colour too pale for its surface is darkened just enough to keep
/// 3:1, so the dot never fades; the stored hex is left as it was.
pub fn color_of(palette: &Palette, hex: &str) -> Color32 {
    let digits = hex.trim_start_matches('#');
    if digits.len() != 6 {
        return palette.accent;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    match (channel(0), channel(2), channel(4)) {
        (Some(red), Some(green), Some(blue)) => {
            let colour = Color32::from_rgb(red, green, blue);
            if palette.dark {
                return colour;
            }
            let surfaces = [palette.panel, palette.surface, palette.surface_hover];
            let visible = |c: Color32| {
                surfaces
                    .iter()
                    .all(|&surface| theme::contrast(c, surface) >= LIGHT_DOT_CONTRAST)
            };
            (1..=40)
                .map(|step| colour.lerp_to_gamma(Color32::BLACK, step as f32 / 100.0))
                .find(|&c| visible(c))
                .filter(|_| !visible(colour))
                .unwrap_or(colour)
        }
        _ => palette.accent,
    }
}

/// The spoken name of a preset colour, for screen readers.
pub(super) fn color_name(locale: Locale, hex: &str) -> Cow<'static, str> {
    match hex {
        "#ff2e74" => pgettext(locale, "label colour", "Pink"),
        "#e83615" => pgettext(locale, "label colour", "Red"),
        "#c25ae0" => pgettext(locale, "label colour", "Orchid"),
        "#ff4901" => pgettext(locale, "label colour", "Orange"),
        "#bc7c55" => pgettext(locale, "label colour", "Brown"),
        "#9b8d01" => pgettext(locale, "label colour", "Mustard"),
        "#bf7f00" => pgettext(locale, "label colour", "Amber"),
        "#a88652" => pgettext(locale, "label colour", "Sand"),
        "#619b14" => pgettext(locale, "label colour", "Lime"),
        "#849329" => pgettext(locale, "label colour", "Olive"),
        "#9d71ff" => pgettext(locale, "label colour", "Lavender"),
        "#2f9a8f" => pgettext(locale, "label colour", "Aqua"),
        "#0095d3" => pgettext(locale, "label colour", "Sky blue"),
        "#3b82f6" => pgettext(locale, "label colour", "Blue"),
        "#7b7b7b" => pgettext(locale, "label colour", "Grey"),
        "#e5508f" => pgettext(locale, "label colour", "Rose"),
        "#8466ff" => pgettext(locale, "label colour", "Violet"),
        "#0079ee" => pgettext(locale, "label colour", "Royal blue"),
        "#008c79" => pgettext(locale, "label colour", "Teal"),
        "#858d91" => pgettext(locale, "label colour", "Slate"),
        _ => pgettext(locale, "label colour", "Colour"),
    }
}

/// The label the chip rows show as chosen. Chips read as unchosen in the
/// archive and the locked folder, which the label filter does not reach.
fn active_label(app: &App) -> Option<String> {
    if app.show_archived || app.locked_folder_open() {
        return None;
    }
    app.label_filter.clone()
}

/// A row of label chips under the built-in ones, once there is a label.
///
/// The row has no All chip of its own: a label is one more choice beside the
/// built-in chips, so picking it lets go of them, picking one of them lets go
/// of it, and All above shows every chat again.
pub fn chip_row(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    // The row appears with the labels, not before them.
    if app.labels.is_empty() {
        return;
    }
    ui.add_space(2.0);
    let row = widgets::chip_scroll_row(ui, "label-chips", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 8.0);
            label_chips(app, ui, palette);
            ui.add_space(4.0);
        });
    });
    widgets::row_fades(ui, &row, palette.panel);
    ui.ctx()
        .data_mut(|data| data.insert_temp(chip_row_id(), row.inner_rect));
}

fn label_chips(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let active = active_label(app);
    let rows: Vec<(String, String, widgets::ListCount, Color32)> = app
        .labels
        .iter()
        .map(|label| {
            (
                label.id.clone(),
                label.name.clone(),
                app.label_count(&label.id),
                color_of(palette, &label.color_hex),
            )
        })
        .collect();
    let mut pick: Option<Option<String>> = None;
    for (index, (id, name, count, color)) in rows.into_iter().enumerate() {
        let selected = active.as_deref() == Some(id.as_str());
        let chip = widgets::list_chip(ui, app.locale, palette, color, &name, count, selected)
            .tab_stop(Stop::Label(u8::try_from(index).unwrap_or(u8::MAX)));
        ui.ctx()
            .data_mut(|data| data.insert_temp(chip_id(&id), chip.rect));
        if chip.clicked() {
            // A second click on the active chip returns to every chat, the
            // way the other chips behave.
            pick = Some((!selected).then_some(id));
        }
    }
    let locale = app.locale;
    if theme::icon_button(
        ui,
        Icon::Plus,
        15.0,
        palette.secondary,
        palette.text,
        &gettext(locale, "Manage labels"),
    )
    .tab_stop(Stop::ManageLabels)
    .clicked()
    {
        app.actions.push(Action::OpenLists);
    }
    if let Some(label) = pick {
        app.actions.push(Action::SelectLabel(label));
    }
}

/// A label's row in the chat menu: its colour dot where an icon goes, the
/// name, and a check at the end while the chat wears it. The dot is the one
/// the Lists panel draws.
fn label_item(
    menu: &mut fastframe_ui::MenuUi<'_>,
    palette: &Palette,
    name: &str,
    hex: &str,
    worn: bool,
) -> bool {
    // The swatch reserves the icon column and keeps the row a check item for
    // screen readers; it is clear, and the dot is painted over it.
    let response = menu.add(
        fastframe_ui::MenuItem::new(name)
            .checked(worn)
            .swatch(Color32::TRANSPARENT),
    );
    theme::no_focus_ring_in_layer(menu.ui());
    let metrics = fastframe_ui::tokens(menu.ui().ctx()).shape.metrics.menu;
    let rect = response.rect;
    let centre = egui::pos2(
        rect.left() + metrics.inset + metrics.icon / 2.0,
        rect.center().y,
    );
    super::lists_panel::paint_dot(
        menu.ui().painter(),
        palette,
        centre,
        7.0,
        color_of(palette, hex),
    );
    if worn {
        let slot = egui::Rect::from_center_size(
            egui::pos2(
                rect.right() - metrics.inset - metrics.icon / 2.0,
                rect.center().y,
            ),
            egui::Vec2::splat(metrics.icon),
        );
        theme::paint_icon(menu.ui(), Icon::Check, slot, metrics.icon, palette.text);
    }
    response.clicked()
}

/// The labels a chat wears, as a submenu of the chat's context menu.
pub fn chat_menu(app: &mut App, ui: &mut fastframe_ui::MenuUi<'_>, chat: &Chat) {
    let locale = app.locale;
    let manage = gettext(locale, "Manage labels…");
    super::menu::submenu(ui, Icon::Tag, &gettext(locale, "Labels"), |ui| {
        let palette = app.palette;
        let labels: Vec<(String, String, String, bool)> = app
            .labels
            .iter()
            .map(|label| {
                (
                    label.id.clone(),
                    label.name.clone(),
                    label.color_hex.clone(),
                    app.chat_wears(chat, &label.id),
                )
            })
            .collect();
        for (id, name, hex, worn) in labels {
            if label_item(ui, &palette, &name, &hex, worn) {
                app.actions.push(Action::ToggleChatLabel {
                    chat: chat.id.clone(),
                    label: id,
                    assigned: !worn,
                });
            }
        }
        if !app.labels.is_empty() {
            ui.separator();
        }
        if super::menu::item(ui, Some(Icon::Pencil), &manage) {
            app.actions.push(Action::OpenLists);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::model::Label;
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    fn label(id: &str, name: &str) -> Label {
        Label {
            id: id.to_owned(),
            name: name.to_owned(),
            color_hex: "#22c55e".to_owned(),
            created_at: 1,
            synced: false,
        }
    }

    /// Draws the label chips once, so their rects are recorded.
    fn draw(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, 240.0))),
            events,
            ..Default::default()
        };
        let palette = app.palette;
        let mut output = ctx.run_ui(input, |ui| {
            chip_row(app, ui, &palette);
        });
        output.textures_delta.clear();
    }

    fn click(pos: egui::Pos2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    #[test]
    fn a_label_chip_picks_its_label_and_a_second_click_shows_all() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        app.labels = vec![label("label-1", "Work")];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        draw(&mut app, &ctx, Vec::new());
        let rect = ctx
            .data(|data| data.get_temp::<Rect>(chip_id("label-1")))
            .expect("the label chip is drawn");
        let pos = rect.center();
        draw(&mut app, &ctx, click(pos));
        assert!(
            app.actions
                .contains(&Action::SelectLabel(Some("label-1".into()))),
            "a click picks the label"
        );
        app.actions.clear();
        app.label_filter = Some("label-1".into());
        draw(&mut app, &ctx, Vec::new());
        draw(&mut app, &ctx, click(pos));
        assert!(
            app.actions.contains(&Action::SelectLabel(None)),
            "a second click on the active chip shows every chat"
        );
    }

    #[test]
    fn the_label_row_appears_with_the_first_label() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        let ctx = egui::Context::default();
        app.attach(&ctx);
        draw(&mut app, &ctx, Vec::new());
        let drawn = |ctx: &egui::Context, id| ctx.data(|data| data.get_temp::<Rect>(id)).is_some();
        assert!(
            !drawn(&ctx, chip_row_id()),
            "no label row before there is a label"
        );
        app.labels = vec![label("label-1", "Work")];
        draw(&mut app, &ctx, Vec::new());
        assert!(drawn(&ctx, chip_row_id()), "the row appears with a label");
        assert!(
            drawn(&ctx, chip_id("label-1")),
            "each label gets its own chip"
        );
    }

    #[test]
    fn a_colour_falls_back_when_it_is_not_hex() {
        let palette = Palette::dark();
        assert_eq!(
            color_of(&palette, "#22c55e"),
            Color32::from_rgb(34, 197, 94)
        );
        assert_eq!(color_of(&palette, "22c55e"), Color32::from_rgb(34, 197, 94));
        assert_eq!(color_of(&palette, "green"), palette.accent);
        assert_eq!(color_of(&palette, "#12345"), palette.accent);
    }

    #[test]
    fn every_preset_colour_has_a_name() {
        for hex in PRESET_COLORS {
            assert_ne!(color_name(Locale::English, hex), "Colour", "{hex}");
        }
    }

    #[test]
    fn a_tag_reads_in_every_colour_and_theme() {
        for palette in [Palette::light(), Palette::dark()] {
            for hex in PRESET_COLORS.iter().chain(&["#ffffff", "#000000"]) {
                let (fill, ink) = tag_colors(&palette, hex, palette.panel);
                assert!(theme::contrast(ink, fill) >= 4.5, "{hex}");
            }
        }
    }

    fn circles(shape: &egui::Shape, out: &mut Vec<Color32>) {
        match shape {
            egui::Shape::Circle(circle) => out.push(circle.fill),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| circles(shape, out)),
            _ => {}
        }
    }

    #[test]
    fn a_label_row_in_the_chat_menu_paints_the_label_colour() {
        for palette in [Palette::dark(), Palette::light()] {
            for worn in [false, true] {
                let ctx = egui::Context::default();
                let directory = tempfile::tempdir().unwrap();
                let (mut app, _events) =
                    App::headless(AppDirs::under(directory.path()), Settings::default());
                app.palette = palette;
                app.attach(&ctx);
                let id = egui::Id::unique("label-row-menu");
                let want = color_of(&palette, "#22c55e");
                let mut seen = Vec::new();
                for frame in 0..4 {
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            vec2(420.0, 300.0),
                        )),
                        time: Some(f64::from(frame)),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        let trigger = ui.allocate_response(vec2(40.0, 20.0), egui::Sense::click());
                        if frame == 0 {
                            fastframe_ui::Menu::open_at(ui.ctx(), id, trigger.rect.left_bottom());
                        }
                        fastframe_ui::Menu::new()
                            .id(id)
                            .show_context(&trigger, |menu| {
                                label_item(menu, &palette, "Paid", "#22c55e", worn);
                            });
                    });
                    output.textures_delta.clear();
                    seen.clear();
                    for clipped in &output.shapes {
                        circles(&clipped.shape, &mut seen);
                    }
                }
                assert!(
                    seen.contains(&want),
                    "the row paints the label's dot (dark: {}, worn: {worn})",
                    palette.dark
                );
                assert!(
                    theme::contrast(want, palette.popover()) >= 3.0,
                    "the dot reads on the menu"
                );
            }
        }
    }
}
