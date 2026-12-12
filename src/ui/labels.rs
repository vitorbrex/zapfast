//! Label chips, the label menu, and the label manager.
//!
//! Labels are local to this computer: a name, a colour, and the chats that
//! wear them. They are not WhatsApp Business labels or WhatsApp lists, and
//! nothing here reaches the phone or the protocol.

use std::borrow::Cow;

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, Vec2, pos2, vec2};

use crate::app::App;
use crate::i18n::{Locale, gettext, ngettext, pgettext};
use crate::model::{Action, Chat, Dialog, Label};
use crate::theme::{self, Icon, Palette};

use super::focus::{Stop, TabStop};
use super::widgets;

/// Colours offered when a label is made or edited.
pub const PRESET_COLORS: [&str; 10] = [
    "#3b82f6", "#22c55e", "#eab308", "#f97316", "#ef4444", "#ec4899", "#a855f7", "#14b8a6",
    "#64748b", "#0ea5e9",
];

/// Stable label-chip id used by interaction tests.
pub fn chip_id(label: &str) -> egui::Id {
    egui::Id::unique(("label-chip", label))
}

/// Stable id for the label chip row, used by interaction tests.
pub fn chip_row_id() -> egui::Id {
    egui::Id::unique("label-chip-row")
}

/// Stable id for the manager's name field.
pub fn name_field_id() -> egui::Id {
    egui::Id::unique("label-name-field")
}

/// Stable id for one row of the manager.
pub fn label_row_id(id: &str) -> egui::Id {
    egui::Id::unique(("label-row", id))
}

/// Stable id for a colour swatch, in the manager and in a row being edited.
pub fn swatch_id(hex: &str) -> egui::Id {
    egui::Id::unique(("label-swatch", hex))
}

/// Reads a `#rrggbb` colour, falling back to the theme accent.
pub fn color_of(palette: &Palette, hex: &str) -> Color32 {
    let digits = hex.trim_start_matches('#');
    if digits.len() != 6 {
        return palette.accent;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    match (channel(0), channel(2), channel(4)) {
        (Some(red), Some(green), Some(blue)) => Color32::from_rgb(red, green, blue),
        _ => palette.accent,
    }
}

/// The spoken name of a preset colour, for screen readers.
fn color_name(locale: Locale, hex: &str) -> Cow<'static, str> {
    match hex {
        "#3b82f6" => pgettext(locale, "label colour", "Blue"),
        "#22c55e" => pgettext(locale, "label colour", "Green"),
        "#eab308" => pgettext(locale, "label colour", "Yellow"),
        "#f97316" => pgettext(locale, "label colour", "Orange"),
        "#ef4444" => pgettext(locale, "label colour", "Red"),
        "#ec4899" => pgettext(locale, "label colour", "Pink"),
        "#a855f7" => pgettext(locale, "label colour", "Purple"),
        "#14b8a6" => pgettext(locale, "label colour", "Teal"),
        "#64748b" => pgettext(locale, "label colour", "Grey"),
        "#0ea5e9" => pgettext(locale, "label colour", "Sky blue"),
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
            ui.spacing_mut().item_spacing = vec2(4.0, 6.0);
            label_chips(app, ui, palette);
            ui.add_space(4.0);
        });
    });
    let hidden = row.content_size.x - row.state.clamped_offset().x - row.inner_rect.width();
    if hidden > 0.5 {
        widgets::fade_right(ui, row.inner_rect, super::chats::CHIP_FADE, palette.panel);
    }
    ui.ctx()
        .data_mut(|data| data.insert_temp(chip_row_id(), row.inner_rect));
}

fn label_chips(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let active = active_label(app);
    let rows: Vec<(String, String, usize, Color32)> = app
        .labels
        .iter()
        .map(|label| {
            (
                label.id.clone(),
                label.name.clone(),
                app.label_unread(&label.id),
                color_of(palette, &label.color_hex),
            )
        })
        .collect();
    let mut pick: Option<Option<String>> = None;
    for (index, (id, name, count, color)) in rows.into_iter().enumerate() {
        let selected = active.as_deref() == Some(id.as_str());
        let chip =
            widgets::unread_chip(ui, app.locale, palette, Some(color), &name, count, selected)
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
        app.actions.push(Action::ShowDialog(Dialog::Labels));
    }
    if let Some(label) = pick {
        app.actions.push(Action::SelectLabel(label));
    }
}

/// The labels a chat wears, as a submenu of the chat's context menu.
pub fn chat_menu(app: &mut App, ui: &mut fastframe_ui::MenuUi<'_>, chat: &Chat) {
    let locale = app.locale;
    let manage = gettext(locale, "Manage labels…");
    super::menu::submenu(ui, Icon::Tag, &gettext(locale, "Labels"), |ui| {
        let labels: Vec<(String, String, bool)> = app
            .labels
            .iter()
            .map(|label| {
                (
                    label.id.clone(),
                    label.name.clone(),
                    app.chat_wears(chat, &label.id),
                )
            })
            .collect();
        for (id, name, worn) in labels {
            let icon = if worn { Some(Icon::Check) } else { None };
            if super::menu::item(ui, icon, &name) {
                let mut next: Vec<String> = chat.labels.clone();
                if worn {
                    next.retain(|label| label != &id);
                } else {
                    next.push(id);
                }
                app.actions.push(Action::SetChatLabels {
                    chat: chat.id.clone(),
                    labels: next,
                });
            }
        }
        if !app.labels.is_empty() {
            ui.separator();
        }
        if super::menu::item(ui, Some(Icon::Pencil), &manage) {
            app.actions.push(Action::ShowDialog(Dialog::Labels));
        }
    });
}

/// Height of one row of the manager, and of its add row.
const MANAGER_ROW: f32 = 40.0;
/// Side of the square that holds a colour dot or an icon button.
const SLOT: f32 = 32.0;
/// Diameter of the colour dot in a label row.
const DOT: f32 = 12.0;
/// Diameter of the colour disc in the colour button and its choices.
const DISC: f32 = 20.0;
/// Colour choices on one line of the colour popup.
const CHOICES_PER_LINE: usize = 5;

/// The manager: list the labels, rename, recolour and delete them, and add one.
///
/// The list comes first and the add row sits under it, so the labels already
/// made are what the eye meets. One colour disc opens the ten choices, instead
/// of ten dots lined up beside the name.
pub fn manager(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let locale = app.locale;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Labels"),
            theme::bold(18.0),
            palette.text,
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    theme::paragraph(
        ui,
        gettext(locale, "Labels stay on this computer."),
        theme::regular(12.5),
        palette.dim,
    );
    ui.add_space(8.0);

    let wearing: Vec<(Label, usize)> = app
        .labels
        .iter()
        .map(|label| {
            let count = app
                .chats
                .iter()
                .filter(|chat| app.chat_wears(chat, &label.id))
                .count();
            (label.clone(), count)
        })
        .collect();
    let mut save: Option<(String, String, String)> = None;
    let mut delete: Option<String> = None;
    if wearing.is_empty() {
        theme::paragraph(
            ui,
            gettext(locale, "No labels yet. Add one below."),
            theme::regular(13.0),
            palette.dim,
        );
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    for (label, count) in wearing {
        label_row(app, ui, palette, &label, count, &mut save, &mut delete);
    }
    ui.spacing_mut().item_spacing.y = 8.0;
    if let Some((id, name, color_hex)) = save {
        app.actions.push(Action::UpdateLabel {
            id,
            name,
            color_hex,
        });
    }
    if let Some(id) = delete {
        app.actions.push(Action::DeleteLabel(id));
    }

    ui.add_space(8.0);
    ui.separator();
    if app.labels.len() >= crate::archive::LABEL_LIMIT {
        theme::paragraph(
            ui,
            gettext(locale, "You have {limit} labels, the most ZapFast keeps.")
                .replace("{limit}", &crate::archive::LABEL_LIMIT.to_string()),
            theme::regular(12.5),
            palette.warning,
        );
        return;
    }
    add_row(app, ui, palette);
}

/// One label: its colour, its name, how many chats wear it, and the two
/// actions. A row being renamed swaps the name for a field.
fn label_row(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &Label,
    count: usize,
    save: &mut Option<(String, String, String)>,
    delete: &mut Option<String>,
) {
    let locale = app.locale;
    let rect = ui
        .allocate_exact_size(vec2(ui.available_width(), MANAGER_ROW), Sense::hover())
        .0;
    ui.ctx()
        .data_mut(|data| data.insert_temp(label_row_id(&label.id), rect));
    let editing = app
        .label_editing
        .as_ref()
        .is_some_and(|(id, _)| id == &label.id);
    let right = rect.right() - 4.0;
    let trash_rect =
        Rect::from_center_size(pos2(right - SLOT / 2.0, rect.center().y), Vec2::splat(SLOT));
    let edit_rect = trash_rect.translate(vec2(-SLOT, 0.0));
    if editing {
        let mut draft = app.label_editing.take().expect("editing a label");
        let disc_rect = Rect::from_center_size(
            pos2(rect.left() + 4.0 + SLOT / 2.0, rect.center().y),
            Vec2::splat(SLOT),
        );
        let mut disc_ui = ui.new_child(egui::UiBuilder::new().max_rect(disc_rect));
        let picked = colour_button(
            &mut disc_ui,
            palette,
            locale,
            swatch_id(&label.id),
            &label.color_hex,
        );
        let field_left = disc_rect.right() + 8.0;
        let field_rect = Rect::from_min_max(
            pos2(
                field_left,
                rect.center().y - widgets::LINE_FIELD_HEIGHT / 2.0,
            ),
            pos2(
                (right - 8.0).max(field_left + 40.0),
                rect.center().y + widgets::LINE_FIELD_HEIGHT / 2.0,
            ),
        );
        let mut field_ui = ui.new_child(egui::UiBuilder::new().max_rect(field_rect));
        let field = widgets::line_field(
            &mut field_ui,
            palette,
            egui::TextEdit::singleline(&mut draft.1)
                .id(rename_field_id(&label.id))
                .char_limit(crate::archive::NAME_LIMIT),
            theme::regular(14.0),
            0.0,
            None,
        );
        let typed = draft.1.trim().to_owned();
        let name = if typed.is_empty() {
            label.name.clone()
        } else {
            typed
        };
        if let Some(color_hex) = picked {
            // A new colour keeps the row open, with what is typed so far.
            *save = Some((label.id.clone(), name, color_hex));
            app.label_editing = Some(draft);
        } else if field.lost_focus() {
            // Enter saves; Escape or a click elsewhere keeps the old name.
            if ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                *save = Some((label.id.clone(), name, label.color_hex.clone()));
            }
        } else {
            app.label_editing = Some(draft);
        }
        return;
    }

    let hover = ui.rect_contains_pointer(rect) && ui.is_enabled();
    if hover {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), palette.surface);
    }
    let dot = pos2(rect.left() + 4.0 + SLOT / 2.0, rect.center().y);
    ui.painter()
        .circle_filled(dot, DOT / 2.0, color_of(palette, &label.color_hex));

    let worn =
        ngettext(locale, "{} chat", "{} chats", count as u32).replace("{}", &count.to_string());
    let worn_width = ui
        .painter()
        .layout_no_wrap(worn.clone(), theme::regular(12.0), palette.dim)
        .size()
        .x;
    let worn_right = edit_rect.left() - 8.0;
    let worn_line = widgets::line(ui, &worn, theme::regular(12.0), palette.dim, worn_width, 1);
    worn_line.paint(
        ui,
        pos2(
            worn_right - worn_width,
            rect.center().y - worn_line.size().y / 2.0,
        ),
        palette.dim,
    );
    let name_left = dot.x + SLOT / 2.0 + 4.0;
    let name = widgets::line(
        ui,
        &label.name,
        theme::medium(14.0),
        palette.text,
        (worn_right - worn_width - 8.0 - name_left).max(40.0),
        1,
    );
    name.paint(
        ui,
        pos2(name_left, rect.center().y - name.size().y / 2.0),
        palette.text,
    );

    let edit = ui.interact(
        edit_rect,
        egui::Id::unique(("label-edit", &label.id)),
        Sense::click(),
    );
    let rename = gettext(locale, "Rename or recolour");
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, rename.as_ref()));
    theme::reveal_focus(&edit);
    theme::paint_icon(
        ui,
        Icon::Pencil,
        edit_rect,
        16.0,
        if edit.hovered() {
            palette.text
        } else {
            palette.secondary
        },
    );
    if edit.clicked() {
        app.label_editing = Some((label.id.clone(), label.name.clone()));
        ui.memory_mut(|memory| memory.request_focus(rename_field_id(&label.id)));
    }
    edit.on_hover_text(rename.as_ref());
    let trash = ui.interact(
        trash_rect,
        egui::Id::unique(("label-delete", &label.id)),
        Sense::click(),
    );
    let remove = gettext(locale, "Delete this label. Its chats keep their messages.");
    trash.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, remove.as_ref()));
    theme::reveal_focus(&trash);
    theme::paint_icon(
        ui,
        Icon::Trash,
        trash_rect,
        16.0,
        if trash.hovered() {
            palette.danger
        } else {
            palette.secondary
        },
    );
    if trash.clicked() {
        *delete = Some(label.id.clone());
    }
    trash.on_hover_text(remove.as_ref());
}

/// The row that makes a label: a colour disc, the name, and the Create button.
fn add_row(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let locale = app.locale;
    let create_label = gettext(locale, "Create");
    let button_width = (ui
        .painter()
        .layout_no_wrap(
            create_label.to_string(),
            theme::semibold(14.0),
            palette.text,
        )
        .size()
        .x
        + 40.0)
        .max(88.0)
        .ceil();
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), MANAGER_ROW),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_space(4.0);
            let color = app.label_color.clone();
            if let Some(hex) = colour_button(ui, palette, locale, swatch_id("new"), &color) {
                app.label_color = hex;
            }
            let width =
                (ui.available_width() - button_width - ui.spacing().item_spacing.x).max(80.0);
            let field = ui
                .allocate_ui(vec2(width, widgets::LINE_FIELD_HEIGHT), |ui| {
                    widgets::line_field(
                        ui,
                        palette,
                        egui::TextEdit::singleline(&mut app.label_name)
                            .id(name_field_id())
                            .hint_text(
                                egui::RichText::new(gettext(locale, "New label"))
                                    .color(palette.dim)
                                    .font(theme::regular(14.0)),
                            )
                            .char_limit(crate::archive::NAME_LIMIT),
                        theme::regular(14.0),
                        0.0,
                        None,
                    )
                })
                .inner;
            let ready = !app.label_name.trim().is_empty();
            if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                create(app);
            }
            let press = ui
                .add_enabled_ui(ready, |ui| {
                    widgets::text_pill(ui, palette, &create_label, true)
                })
                .inner;
            if press.clicked() {
                create(app);
            }
        },
    );
}

/// Stable id for the field that renames one label.
fn rename_field_id(id: &str) -> egui::Id {
    egui::Id::unique(("label-rename", id))
}

/// Sends the label the create row describes.
fn create(app: &mut App) {
    let name = app.label_name.trim().to_owned();
    if name.is_empty() {
        return;
    }
    let color_hex = app.label_color.clone();
    app.actions.push(Action::CreateLabel { name, color_hex });
}

/// A colour disc that opens the ten colours, and gives back the one picked.
fn colour_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: Locale,
    id: egui::Id,
    hex: &str,
) -> Option<String> {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SLOT), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let label = gettext(locale, "Label colour");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.as_ref()));
    theme::reveal_focus(&response);
    if response.hovered() {
        ui.painter()
            .circle_filled(rect.center(), SLOT / 2.0, palette.surface);
    }
    ui.painter()
        .circle_filled(rect.center(), DISC / 2.0, color_of(palette, hex));
    ui.painter().circle_stroke(
        rect.center(),
        DISC / 2.0 + 3.0,
        Stroke::new(1.0, palette.dim),
    );

    let mut picked = None;
    egui::Popup::menu(&response)
        .id(id.with("popup"))
        .width(CHOICES_PER_LINE as f32 * SLOT + 4.0)
        .frame(widgets::menu_frame(palette))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for line in PRESET_COLORS.chunks(CHOICES_PER_LINE) {
                ui.horizontal(|ui| {
                    for choice in line {
                        let selected = hex.eq_ignore_ascii_case(choice);
                        let (cell, press) =
                            ui.allocate_exact_size(Vec2::splat(SLOT), Sense::click());
                        press.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::Role::RadioButton,
                                true,
                                selected,
                                color_name(locale, choice),
                            )
                        });
                        theme::reveal_focus(&press);
                        ui.ctx()
                            .data_mut(|data| data.insert_temp(swatch_id(choice), cell));
                        ui.painter().circle_filled(
                            cell.center(),
                            DISC / 2.0,
                            color_of(palette, choice),
                        );
                        if selected || press.has_focus() {
                            ui.painter().circle_stroke(
                                cell.center(),
                                DISC / 2.0 + 3.0,
                                Stroke::new(1.5, palette.text),
                            );
                        }
                        if press.on_hover_text(color_name(locale, choice)).clicked() {
                            picked = Some((*choice).to_owned());
                            ui.close();
                        }
                    }
                });
            }
        });
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    fn label(id: &str, name: &str) -> Label {
        Label {
            id: id.to_owned(),
            name: name.to_owned(),
            color_hex: "#22c55e".to_owned(),
            created_at: 1,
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
    fn the_manager_lists_every_label_above_the_add_row() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        app.labels = vec![label("label-1", "Work"), label("label-2", "Family")];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let palette = app.palette;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(480.0, 400.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| manager(&mut app, ui, &palette));
        output.textures_delta.clear();
        let row = |id: &str| {
            ctx.data(|data| data.get_temp::<Rect>(label_row_id(id)))
                .expect("each label gets a row")
        };
        let (first, second) = (row("label-1"), row("label-2"));
        assert_eq!(first.height(), MANAGER_ROW);
        assert!(second.top() >= first.bottom(), "rows do not overlap");
    }

    #[test]
    fn every_preset_colour_has_a_name() {
        for hex in PRESET_COLORS {
            assert_ne!(color_name(Locale::English, hex), "Colour", "{hex}");
        }
    }
}
