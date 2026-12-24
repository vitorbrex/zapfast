//! Lists in the chat list's place: every list with its chat count, the form
//! that makes or edits one, and the picker of its chats.
//!
//! A list is a local label (`labels.rs`): a name, a colour, and the chats
//! that wear it. Nothing here reaches the phone or the protocol. The panel
//! draws in every theme, with the design system's widgets only.

use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, Sense, Stroke, UiBuilder,
    Vec2, pos2, vec2,
};

use crate::app::App;
use crate::archive::{DEFAULT_COLOR, NAME_LIMIT};
use crate::i18n::{Locale, gettext, ngettext};
use crate::model::{Action, Dialog, ListDraft, ListsView};
use crate::theme::{self, Icon, Palette};

use super::labels::{PRESET_COLORS, color_name, color_of};
use super::widgets;

/// The rows' inset from the column's sides: a hovered row's card starts
/// where the search field does.
const INSET: f32 = 16.0;
/// Room inside a row's card around its content.
const PAD: f32 = 12.0;
/// A chat's photo, or an action's plate.
const AVATAR: f32 = 48.0;
/// Between a row's leading mark and its text.
const GAP: f32 = 12.0;
/// A chat's or an action's row.
const ROW_HEIGHT: f32 = AVATAR + 2.0 * PAD;
/// A list's row: its dot, name and chat count.
const LIST_ROW: f32 = 64.0;
/// A row's card.
const CARD_RADIUS: u8 = 24;
/// The dot that marks a list.
const DOT: f32 = 14.0;
/// A suggestion's row: its dot and name.
const SUGGESTION_ROW: f32 = 56.0;
/// The band under a step's list, round its button.
const FOOTER: f32 = 80.0;
/// A colour in the popup, with the room around it.
const SWATCH: f32 = 36.0;
/// The colour disc in the name field.
const DISC: f32 = 24.0;
/// The colours in a row of the popup.
const PER_LINE: usize = 5;
/// Space between a swatch cell's edge and its dot.
const DOT_INSET: f32 = SWATCH / 2.0 - DOT_RADIUS;
/// Radius of a colour dot in the popup.
const DOT_RADIUS: f32 = 11.0;

/// The names the form suggests, each with the colour it brings.
const SUGGESTIONS: [(&str, &str); 8] = [
    ("New customer", "#2f9a8f"),
    ("New order", "#3b82f6"),
    ("Payment pending", "#bf7f00"),
    ("Follow up", "#9d71ff"),
    ("Paid", "#619b14"),
    ("Order completed", "#008c79"),
    ("Lead", "#e5508f"),
    ("Important", "#e83615"),
];

/// Whether the list column shows Lists in place of the chats.
pub fn active(app: &App) -> bool {
    app.lists.is_some()
}

/// The id of a list's row, for tests and captures.
#[cfg(any(test, feature = "demo"))]
pub fn row_id(label: &str) -> egui::Id {
    egui::Id::unique(("lists-row", label))
}

/// The id of a list's menu button, for tests and captures.
pub fn menu_id(label: &str) -> egui::Id {
    egui::Id::unique(("lists-menu", label))
}

fn colours_id(key: &str) -> egui::Id {
    egui::Id::unique(("lists-colours", key))
}

/// The id of the name field, which takes focus when the form opens.
pub fn name_field_id() -> egui::Id {
    egui::Id::unique("lists-name-field")
}

/// The id of the colour disc in the form, for tests and captures.
pub fn disc_id() -> egui::Id {
    egui::Id::unique("lists-colour-disc")
}

/// The id of the Save button, for tests.
#[cfg(test)]
pub fn save_id() -> egui::Id {
    egui::Id::unique("lists-save")
}

/// Draws the step shown over the whole column.
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let Some(view) = app.lists.clone() else {
        return;
    };
    let rect = ui.available_rect_before_wrap();
    let clip = rect.intersect(ui.clip_rect());
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(clip);
            ui.spacing_mut().item_spacing.y = 0.0;
            match view {
                ListsView::Index => index(app, ui),
                ListsView::Form(draft) => form(app, ui, draft),
                ListsView::Pick(draft) => pick(app, ui, draft),
            }
        },
    );
}

fn header(app: &mut App, ui: &mut egui::Ui, title: &str) {
    super::chats::panel_header(app, ui, title, Action::ListsBack);
}

/// Lays `contents` out `INSET` in from either side.
fn inset<R>(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .inner_margin(Margin::symmetric(INSET as i8, 0))
        .show(ui, contents)
        .inner
}

/// Whether the pointer is over the column: then only the row under it is
/// lit, never the one with keyboard focus too.
fn pointer_inside(ui: &egui::Ui) -> bool {
    ui.ctx()
        .pointer_hover_pos()
        .is_some_and(|pos| ui.clip_rect().contains(pos))
}

/// A row's card, lit while hovered, or while focused with the pointer away
/// from the column.
fn card(ui: &egui::Ui, palette: &Palette, rect: Rect, lit: bool) -> Rect {
    let card = Rect::from_min_max(rect.min + vec2(INSET, 0.0), rect.max - vec2(INSET, 0.0));
    if lit {
        ui.painter()
            .rect_filled(card, CornerRadius::same(CARD_RADIUS), palette.surface_hover);
    }
    card.shrink2(vec2(PAD, 0.0))
}

/// A clickable row `height` tall. `paint` draws inside the card's padding.
fn row(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    height: f32,
    pointer: bool,
    paint: impl FnOnce(&egui::Ui, Rect),
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if ui.is_rect_visible(rect) {
        let lit = response.hovered() || (response.has_focus() && !pointer);
        paint(ui, card(ui, palette, rect, lit));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A photo's place at a row's start.
fn photo(content: Rect) -> Rect {
    Rect::from_min_size(
        pos2(content.left(), content.center().y - AVATAR / 2.0),
        Vec2::splat(AVATAR),
    )
}

/// A row's name, and its detail under it, from `left`.
fn paint_lines(
    ui: &egui::Ui,
    palette: &Palette,
    content: Rect,
    left: f32,
    name: &str,
    detail: Option<&str>,
    trailing: f32,
) {
    let width = (content.right() - trailing - left).max(1.0);
    let name = widgets::line(
        ui,
        name,
        theme::TextStyle::ListTitle.font(),
        palette.text,
        width,
        1,
    );
    match detail {
        Some(detail) => {
            let detail = widgets::line(
                ui,
                detail,
                theme::TextStyle::Body.font(),
                palette.secondary,
                width,
                1,
            );
            let height = name.size().y + 4.0 + detail.size().y;
            let top = content.center().y - height / 2.0;
            name.paint(ui, pos2(left, top), palette.text);
            detail.paint(ui, pos2(left, top + name.size().y + 4.0), palette.secondary);
        }
        None => name.paint(
            ui,
            pos2(left, content.center().y - name.size().y / 2.0),
            palette.text,
        ),
    }
}

/// An action: an icon in a round plate where a photo would be.
fn action_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    pointer: bool,
) -> egui::Response {
    row(ui, palette, label, ROW_HEIGHT, pointer, |ui, content| {
        let plate = photo(content);
        ui.painter()
            .circle_filled(plate.center(), AVATAR / 2.0, palette.accent);
        theme::paint_icon(ui, icon, plate, 24.0, palette.on_accent);
        paint_lines(
            ui,
            palette,
            content,
            content.left() + AVATAR + GAP,
            label,
            None,
            0.0,
        );
    })
}

/// A section's small heading, in line with the rows' content.
fn section(ui: &mut egui::Ui, palette: &Palette, text: &str) {
    ui.add_space(20.0);
    Frame::new()
        .inner_margin(Margin::symmetric((INSET + PAD) as i8, 0))
        .show(ui, |ui| {
            theme::text(
                ui,
                text,
                theme::TextStyle::LabelButton.font(),
                palette.secondary,
            );
        });
    ui.add_space(8.0);
}

/// The chats in a list, as the count line reads.
fn count_line(app: &App, id: &str) -> String {
    let count = app
        .chats
        .iter()
        .filter(|chat| app.chat_wears(chat, id))
        .count();
    let count = ngettext(app.locale, "{count} chat", "{count} chats", count as u32)
        .replace("{count}", &count.to_string());
    if kept_here(app, id) {
        format!("{count} · {}", gettext(app.locale, "Only on this computer"))
    } else {
        count
    }
}

/// Whether the list stays on this computer while the others sync with
/// WhatsApp. With syncing off no list stands out.
fn kept_here(app: &App, id: &str) -> bool {
    app.settings.sync_whatsapp_lists
        && app
            .labels
            .iter()
            .any(|label| label.id == id && !label.synced)
}

// -- Index ------------------------------------------------------------

/// Every list, under New list.
fn index(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = gettext(app.locale, "Lists");
    header(app, ui, &title);
    egui::ScrollArea::vertical()
        .id_salt("lists-panel-index")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let pointer = pointer_inside(ui);
            let new = gettext(app.locale, "New list");
            if action_row(ui, &palette, Icon::Plus, &new, pointer).clicked() {
                app.actions.push(Action::NewList);
            }
            let lists: Vec<(String, String, String, Color32)> = app
                .labels
                .iter()
                .map(|label| {
                    (
                        label.id.clone(),
                        label.name.clone(),
                        count_line(app, &label.id),
                        color_of(&palette, &label.color_hex),
                    )
                })
                .collect();
            if lists.is_empty() {
                ui.add_space(24.0);
                inset(ui, |ui| {
                    ui.add_space(PAD);
                    theme::text(
                        ui,
                        gettext(app.locale, "No lists yet"),
                        theme::TextStyle::Body.font(),
                        palette.secondary,
                    );
                });
            }
            for (id, name, count, colour) in lists {
                list_row(app, ui, &palette, &id, &name, &count, colour, pointer);
            }
            ui.add_space(8.0);
        });
}

/// One list: its dot, name and count. A chevron on hover opens its menu.
#[allow(clippy::too_many_arguments)]
fn list_row(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    id: &str,
    name: &str,
    count: &str,
    colour: Color32,
    pointer: bool,
) {
    let menu = menu_id(id);
    let colours = colours_id(id);
    let mut chevron = Rect::NOTHING;
    let response = row(ui, palette, name, LIST_ROW, pointer, |ui, content| {
        let lead = DOT + GAP;
        paint_dot(
            ui.painter(),
            palette,
            pos2(content.left() + DOT / 2.0, content.center().y),
            DOT / 2.0,
            colour,
        );
        chevron = Rect::from_center_size(
            pos2(content.right() - 12.0, content.center().y),
            Vec2::splat(32.0),
        );
        paint_lines(
            ui,
            palette,
            content,
            content.left() + lead,
            name,
            Some(count),
            36.0,
        );
    });
    #[cfg(any(test, feature = "demo"))]
    ui.ctx()
        .data_mut(|data| data.insert_temp(row_id(id), response.rect));
    // The chevron is always there to anchor the popups; it only shows while
    // the row is lit or one of its popups is open.
    let button = ui.interact(chevron, menu.with("button"), Sense::click());
    #[cfg(any(test, feature = "demo"))]
    if app.open_lists_menu.as_deref() == Some(id) {
        app.open_lists_menu = None;
        egui::Popup::open_id(ui.ctx(), menu);
    }
    let recolour = egui::Id::unique("lists-recolour");
    if ui
        .ctx()
        .data(|data| data.get_temp::<String>(recolour))
        .as_deref()
        == Some(id)
    {
        ui.ctx().data_mut(|data| data.remove::<String>(recolour));
        egui::Popup::open_id(ui.ctx(), colours);
    }
    let open =
        egui::Popup::is_id_open(ui.ctx(), menu) || egui::Popup::is_id_open(ui.ctx(), colours);
    if ui.is_rect_visible(response.rect) && (response.hovered() || button.hovered() || open) {
        theme::paint_icon(ui, Icon::ChevronDown, chevron, 20.0, palette.secondary);
    }
    button.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            gettext(app.locale, "List options"),
        )
    });
    let mut chosen = None;
    egui::Popup::menu(&button)
        .id(menu)
        .width(200.0)
        .frame(widgets::menu_frame(palette))
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if widgets::menu_item(
                ui,
                palette,
                Some(Icon::Pencil),
                &gettext(app.locale, "Edit"),
            ) {
                chosen = Some(Choice::Edit);
            }
            let colour_label = gettext(app.locale, "Choose colour");
            if widgets::menu_item(ui, palette, Some(Icon::Palette), &colour_label) {
                chosen = Some(Choice::Colour);
            }
            let at = app.labels.iter().position(|label| label.id == id);
            if at.is_some_and(|at| at > 0)
                && widgets::menu_item(
                    ui,
                    palette,
                    Some(Icon::ChevronUp),
                    &gettext(app.locale, "Move up"),
                )
            {
                chosen = Some(Choice::Move { up: true });
            }
            if at.is_some_and(|at| at + 1 < app.labels.len())
                && widgets::menu_item(
                    ui,
                    palette,
                    Some(Icon::ChevronDown),
                    &gettext(app.locale, "Move down"),
                )
            {
                chosen = Some(Choice::Move { up: false });
            }
            if kept_here(app, id)
                && widgets::menu_item(
                    ui,
                    palette,
                    Some(Icon::Refresh),
                    &gettext(app.locale, "Sync with WhatsApp"),
                )
            {
                chosen = Some(Choice::Sync);
            }
            widgets::menu_separator(ui, palette);
            let delete = gettext(app.locale, "Delete");
            if widgets::menu_item_tinted(ui, palette, Icon::Trash, palette.danger, &delete) {
                chosen = Some(Choice::Delete);
            }
        });
    match chosen {
        Some(Choice::Edit) => app.actions.push(Action::EditList(id.to_owned())),
        Some(Choice::Colour) => {
            ui.ctx()
                .data_mut(|data| data.insert_temp(recolour, id.to_owned()));
        }
        Some(Choice::Move { up }) => app.actions.push(Action::ReorderLabel {
            id: id.to_owned(),
            up,
        }),
        Some(Choice::Sync) => app
            .actions
            .push(Action::PromoteLabelToWhatsApp(id.to_owned())),
        Some(Choice::Delete) => app
            .actions
            .push(Action::ShowDialog(Dialog::ConfirmDeleteList(id.to_owned()))),
        None => {}
    }
    let current = app
        .labels
        .iter()
        .find(|label| label.id == id)
        .map(|label| label.color_hex.clone())
        .unwrap_or_default();
    if let Some(picked) = colour_popup(app, &button, colours, &current) {
        app.actions.push(Action::UpdateLabel {
            id: id.to_owned(),
            name: name.to_owned(),
            color_hex: picked,
        });
    }
    if response.clicked() {
        app.actions.push(Action::SelectLabel(Some(id.to_owned())));
        app.actions.push(Action::CloseLists);
    }
}

enum Choice {
    Edit,
    Colour,
    Move { up: bool },
    Sync,
    Delete,
}

// -- Colours ----------------------------------------------------------

/// The popup of 20 colours, five to a row, then a row that opens the colour
/// picker for any other. Anchored on `anchor`; returns the colour chosen this
/// frame.
fn colour_popup(app: &App, anchor: &egui::Response, id: egui::Id, current: &str) -> Option<String> {
    let palette = app.palette;
    let locale = app.locale;
    let mut picked = None;
    // Opened only with `Popup::open_id`/`toggle_id`: the anchor's own click is
    // taken (the chevron opens a menu first, the disc toggles it itself), and
    // letting the popup toggle on it too would open it twice or cover the menu.
    egui::Popup::menu(anchor)
        .open_memory(None)
        .id(id)
        .width(PER_LINE as f32 * SWATCH + 16.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(widgets::menu_frame(&palette))
        .show(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for line in PRESET_COLORS.chunks(PER_LINE) {
                ui.horizontal(|ui| {
                    for hex in line {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(SWATCH), Sense::click());
                        theme::reveal_focus(&response);
                        let name = color_name(locale, hex);
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, name.as_ref())
                        });
                        let dot = color_of(&palette, hex);
                        let chosen = hex.eq_ignore_ascii_case(current);
                        paint_dot(ui.painter(), &palette, rect.center(), DOT_RADIUS, dot);
                        if chosen {
                            ui.painter().circle_stroke(
                                rect.center(),
                                15.0,
                                Stroke::new(2.0, palette.text),
                            );
                        } else if response.hovered() {
                            ui.painter().circle_stroke(
                                rect.center(),
                                15.0,
                                Stroke::new(1.5, palette.secondary),
                            );
                        }
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            picked = Some((*hex).to_owned());
                        }
                    }
                });
            }
            if let Some(hex) = custom_colour(ui, &palette, locale, id, current) {
                picked = Some(hex);
            }
        });
    if picked.is_some() {
        egui::Popup::close_id(&anchor.ctx, id);
    }
    picked
}

/// The red of a member's trash: the danger colour, lifted toward the text
/// colour only as far as 3:1 on every surface a row sits on needs; hovered,
/// a step further.
fn trash_tint(palette: &Palette, hovered: bool) -> Color32 {
    let surfaces = [palette.panel, palette.surface, palette.surface_hover];
    let reads = |c: Color32| {
        surfaces
            .iter()
            .all(|&surface| theme::contrast(c, surface) >= TRASH_CONTRAST)
    };
    let lifted = (0..=20)
        .map(|step| {
            palette
                .danger
                .lerp_to_gamma(palette.text, step as f32 / 20.0)
        })
        .find(|&c| reads(c))
        .unwrap_or(palette.text);
    if hovered {
        lifted.lerp_to_gamma(palette.text, 0.2)
    } else {
        lifted
    }
}

/// What a member's trash keeps against its surface (icons need 3:1).
const TRASH_CONTRAST: f32 = 3.2;

/// A dot of `colour`, with a thin outline so a very pale or very dark colour
/// still shows on its surface.
pub(super) fn paint_dot(
    painter: &egui::Painter,
    palette: &Palette,
    centre: Pos2,
    radius: f32,
    colour: Color32,
) {
    painter.circle_filled(centre, radius, colour);
    painter.circle_stroke(centre, radius, Stroke::new(1.0, palette.outline));
}

/// The `#rrggbb` of a colour.
pub fn hex_of(colour: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", colour.r(), colour.g(), colour.b())
}

/// Reads `#rrggbb` (the `#` is optional).
pub fn parse_hex(text: &str) -> Option<Color32> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some(Color32::from_rgb(channel(0)?, channel(2)?, channel(4)?))
}

/// The row under the swatches: a hue ring and "Custom colour". It opens egui's
/// colour picker and a hex field; "Use colour" returns the colour made there.
fn custom_colour(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: Locale,
    popup: egui::Id,
    current: &str,
) -> Option<String> {
    let open_id = popup.with("custom-open");
    let value_id = popup.with("custom-value");
    let text_id = popup.with("custom-hex");
    let hsva_id = popup.with("custom-hsva");
    let open = ui
        .data(|data| data.get_temp::<bool>(open_id))
        .unwrap_or(false);
    ui.add_space(4.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    theme::reveal_focus(&response);
    let label = gettext(locale, "Custom colour");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.as_ref()));
    if response.hovered() {
        ui.painter().rect_filled(
            rect.shrink2(vec2(4.0, 0.0)),
            CornerRadius::same(12),
            palette.surface_hover,
        );
    }
    let ring = Pos2::new(rect.left() + SWATCH / 2.0, rect.center().y);
    for step in 0..24 {
        let a0 = step as f32 / 24.0 * std::f32::consts::TAU;
        let a1 = (step as f32 + 1.5) / 24.0 * std::f32::consts::TAU;
        let point = |angle: f32| ring + vec2(angle.cos(), angle.sin()) * 11.0;
        let hue = egui::ecolor::Hsva::new(step as f32 / 24.0, 0.85, 0.95, 1.0);
        ui.painter()
            .line_segment([point(a0), point(a1)], Stroke::new(4.0, Color32::from(hue)));
    }
    ui.painter().text(
        Pos2::new(rect.left() + SWATCH + 4.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label.as_ref(),
        theme::TextStyle::Body.font(),
        palette.text,
    );
    let mut now_open = open;
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        now_open = !open;
        ui.data_mut(|data| {
            data.insert_temp(open_id, now_open);
            // Start from the colour the list has.
            let start = parse_hex(current).unwrap_or(palette.accent);
            data.insert_temp(value_id, start);
            data.insert_temp(text_id, hex_of(start));
        });
    }
    if !now_open {
        return None;
    }
    let mut colour: Color32 = ui
        .data(|data| data.get_temp(value_id))
        .unwrap_or(palette.accent);
    let mut text: String = ui.data(|data| data.get_temp(text_id)).unwrap_or_default();
    ui.add_space(8.0);
    let mut result = None;
    // On the margins of the dots above: from the first dot's left edge to the
    // last one's right edge.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(DOT_INSET);
        ui.vertical(|ui| {
            ui.set_width(PER_LINE as f32 * SWATCH - 2.0 * DOT_INSET);
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            let mut hsva: egui::ecolor::Hsva = ui
                .data(|data| data.get_temp(hsva_id))
                .filter(|hsva: &egui::ecolor::Hsva| Color32::from(*hsva) == colour)
                .unwrap_or_else(|| egui::ecolor::Hsva::from(colour));
            if colour_plane(ui, palette, locale, &mut hsva) {
                colour = Color32::from(hsva);
                text = hex_of(colour);
            }
            let hex_label = gettext(locale, "Hex");
            let field = widgets::form_field(
                ui,
                palette,
                widgets::Field {
                    label: &hex_label,
                    ..widgets::Field::default()
                },
                egui::TextEdit::singleline(&mut text)
                    .id(text_id.with("field"))
                    .char_limit(7),
                None,
            );
            if field.changed()
                && let Some(parsed) = parse_hex(&text)
            {
                colour = parsed;
                hsva = egui::ecolor::Hsva::from(colour);
            }
            ui.data_mut(|data| data.insert_temp(hsva_id, hsva));
            // The hex line is the field's underline; keep it a full step off the pill.
            ui.add_space(8.0);
            let valid = parse_hex(&text).is_some();
            let apply = ui
                .add_enabled_ui(valid, |ui| {
                    widgets::text_pill(ui, palette, &gettext(locale, "Use colour"), true)
                })
                .inner;
            if apply.clicked() && valid {
                result = Some(hex_of(colour));
            }
        });
    });
    ui.data_mut(|data| {
        data.insert_temp(value_id, colour);
        data.insert_temp(text_id, text);
    });
    if result.is_some() {
        ui.data_mut(|data| data.insert_temp(open_id, false));
    }
    result
}

/// Saturation/brightness square over a hue bar, as wide as the popover's
/// content so both sit on its margins. Returns true when either moved.
fn colour_plane(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: Locale,
    hsva: &mut egui::ecolor::Hsva,
) -> bool {
    use egui::ecolor::Hsva;
    const CELLS: usize = 12;
    const PLANE_HEIGHT: f32 = 148.0;
    const BAR_HEIGHT: f32 = 20.0;
    let width = ui.available_width();
    let mut changed = false;

    let (rect, response) =
        ui.allocate_exact_size(vec2(width, PLANE_HEIGHT), Sense::click_and_drag());
    if let Some(at) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        hsva.s = ((at.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        hsva.v = (1.0 - (at.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        changed = true;
    }
    let tip = gettext(locale, "Saturation and brightness");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, tip.as_ref()));
    let mut mesh = egui::Mesh::default();
    for row in 0..=CELLS {
        for col in 0..=CELLS {
            let (s, v) = (col as f32 / CELLS as f32, 1.0 - row as f32 / CELLS as f32);
            let at = Pos2::new(
                rect.left() + rect.width() * s,
                rect.top() + rect.height() * (1.0 - v),
            );
            mesh.colored_vertex(at, Color32::from(Hsva::new(hsva.h, s, v, 1.0)));
        }
    }
    let stride = (CELLS + 1) as u32;
    for row in 0..CELLS as u32 {
        for col in 0..CELLS as u32 {
            let a = row * stride + col;
            mesh.add_triangle(a, a + 1, a + stride);
            mesh.add_triangle(a + 1, a + stride + 1, a + stride);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, palette.outline),
        egui::StrokeKind::Inside,
    );
    let knob = Pos2::new(
        rect.left() + rect.width() * hsva.s,
        rect.top() + rect.height() * (1.0 - hsva.v),
    );
    ui.painter().circle_filled(
        knob,
        7.0,
        Color32::from(Hsva::new(hsva.h, hsva.s, hsva.v, 1.0)),
    );
    ui.painter()
        .circle_stroke(knob, 8.5, Stroke::new(1.0, Color32::from_black_alpha(110)));
    ui.painter()
        .circle_stroke(knob, 7.0, Stroke::new(2.0, Color32::WHITE));

    let (bar, response) = ui.allocate_exact_size(vec2(width, BAR_HEIGHT), Sense::click_and_drag());
    let reach = BAR_HEIGHT / 2.0;
    if let Some(at) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        hsva.h = ((at.x - bar.left() - reach) / (bar.width() - 2.0 * reach)).clamp(0.0, 1.0);
        changed = true;
    }
    let tip = gettext(locale, "Hue");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, tip.as_ref()));
    let mut mesh = egui::Mesh::default();
    for stop in 0..=6 {
        let x = bar.left() + bar.width() * stop as f32 / 6.0;
        let colour = Color32::from(Hsva::new(stop as f32 / 6.0, 1.0, 1.0, 1.0));
        mesh.colored_vertex(Pos2::new(x, bar.top()), colour);
        mesh.colored_vertex(Pos2::new(x, bar.bottom()), colour);
    }
    for stop in 0..6u32 {
        let a = stop * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    let thumb = Pos2::new(
        bar.left() + reach + (bar.width() - 2.0 * reach) * hsva.h,
        bar.center().y,
    );
    ui.painter().circle_filled(
        thumb,
        reach - 2.0,
        Color32::from(Hsva::new(hsva.h, 1.0, 1.0, 1.0)),
    );
    ui.painter().circle_stroke(
        thumb,
        reach - 1.0,
        Stroke::new(1.0, Color32::from_black_alpha(110)),
    );
    ui.painter()
        .circle_stroke(thumb, reach - 2.0, Stroke::new(2.0, Color32::WHITE));
    changed
}

// -- Form -------------------------------------------------------------

/// Making or editing one list: its name and colour, suggestions while it is
/// new, and the chats it holds.
fn form(app: &mut App, ui: &mut egui::Ui, mut draft: ListDraft) {
    let palette = app.palette;
    let locale = app.locale;
    let title = if draft.id.is_some() {
        gettext(locale, "Edit list")
    } else {
        gettext(locale, "Create new list")
    };
    header(app, ui, &title);
    let mut pick_chats = false;
    let mut save = false;
    egui::ScrollArea::vertical()
        .id_salt("lists-panel-form")
        .max_height((ui.available_height() - FOOTER).max(ROW_HEIGHT))
        .min_scrolled_height(0.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(16.0);
            Frame::new()
                .inner_margin(Margin::symmetric((INSET + PAD) as i8, 0))
                .show(ui, |ui| {
                    save |= name_field(app, ui, &mut draft);
                    if draft.id.is_none() && app.settings.sync_whatsapp_lists {
                        ui.add_space(8.0);
                        let label = gettext(locale, "Sync with WhatsApp");
                        let response = widgets::switch_row(ui, &palette, &label, &mut draft.sync);
                        theme::reveal_focus(&response);
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::Role::CheckBox,
                                true,
                                draft.sync,
                                label.as_ref(),
                            )
                        });
                    }
                });
            if draft.id.is_none() {
                section(ui, &palette, &gettext(locale, "Suggestions"));
                let pointer = pointer_inside(ui);
                suggestions(app, ui, &mut draft, pointer);
            }
            section(ui, &palette, &gettext(locale, "Included chats"));
            let pointer = pointer_inside(ui);
            let label = if draft.chats.is_empty() {
                gettext(locale, "Add people or groups")
            } else {
                gettext(locale, "Edit people or groups")
            };
            if action_row(ui, &palette, Icon::Plus, &label, pointer).clicked() {
                pick_chats = true;
            }
            let mut removed = Vec::new();
            for chat in &draft.chats {
                if chat_row(app, ui, chat, Trailing::Trash, pointer) {
                    removed.push(chat.clone());
                }
            }
            for chat in removed {
                draft.toggle(&chat);
            }
            ui.add_space(8.0);
        });
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), FOOTER),
        Layout::centered_and_justified(egui::Direction::LeftToRight),
        |ui| {
            let label = gettext(locale, "Save list");
            let button = ui
                .add_enabled_ui(draft.can_save(), |ui| {
                    widgets::text_pill(ui, &palette, &label, true)
                })
                .inner;
            #[cfg(test)]
            ui.ctx()
                .data_mut(|data| data.insert_temp(save_id(), button.rect));
            save |= button.clicked();
        },
    );
    if let Some(ListsView::Form(_)) = app.lists {
        app.lists = Some(if pick_chats {
            app.lists_search.clear();
            ListsView::Pick(draft)
        } else {
            ListsView::Form(draft)
        });
    }
    if save {
        app.actions.push(Action::SaveList);
    }
}

/// The name field with its colour disc. Returns whether Enter was pressed
/// in it.
fn name_field(app: &mut App, ui: &mut egui::Ui, draft: &mut ListDraft) -> bool {
    let palette = app.palette;
    let locale = app.locale;
    let label = gettext(locale, "List name");
    let refusal = app.label_name_refusal(draft.name.trim(), draft.id.as_deref());
    let empty = draft.name.is_empty();
    let colour = color_of(&palette, &draft.color_hex);
    let mut disc: Option<egui::Response> = None;
    let mut trailing = |ui: &mut egui::Ui| {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(DISC + 8.0), Sense::click());
        ui.painter()
            .circle_filled(rect.center(), DISC / 2.0, colour);
        ui.painter()
            .circle_stroke(rect.center(), DISC / 2.0, Stroke::new(1.0, palette.outline));
        theme::reveal_focus(&response);
        let tip = gettext(locale, "Choose colour");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip.as_ref()));
        disc = Some(
            ui.interact(rect, disc_id(), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand),
        );
    };
    let response = widgets::form_field(
        ui,
        &palette,
        widgets::Field {
            label: &label,
            error: refusal.as_deref(),
            trailing_width: DISC + 16.0,
            ..widgets::Field::default()
        },
        egui::TextEdit::singleline(&mut draft.name)
            .id(name_field_id())
            .char_limit(NAME_LIMIT),
        Some(&mut trailing),
    );
    widgets::form_field_empty(ui, &response, empty);
    if let Some(disc) = disc {
        #[cfg(any(test, feature = "demo"))]
        if std::mem::take(&mut app.open_lists_colours) {
            egui::Popup::open_id(ui.ctx(), colours_id("form"));
        }
        #[cfg(any(test, feature = "demo"))]
        if std::mem::take(&mut app.open_lists_custom) {
            let popup = colours_id("form");
            let start = parse_hex(&draft.color_hex).unwrap_or(palette.accent);
            ui.data_mut(|data| {
                data.insert_temp(popup.with("custom-open"), true);
                data.insert_temp(popup.with("custom-value"), start);
                data.insert_temp(popup.with("custom-hex"), hex_of(start));
            });
        }
        if disc.clicked() {
            egui::Popup::toggle_id(ui.ctx(), colours_id("form"));
        }
        if let Some(picked) = colour_popup(app, &disc, colours_id("form"), &draft.color_hex) {
            draft.color_hex = picked;
        }
    }
    response.lost_focus()
        && ui.input(|input| input.key_pressed(egui::Key::Enter))
        && draft.can_save()
}

/// The suggested names, one row each with its colour. One fills the form.
fn suggestions(app: &App, ui: &mut egui::Ui, draft: &mut ListDraft, pointer: bool) {
    let palette = app.palette;
    for (name, hex) in SUGGESTIONS {
        let text = gettext(app.locale, name);
        let colour = color_of(&palette, hex);
        let response = row(
            ui,
            &palette,
            &text,
            SUGGESTION_ROW,
            pointer,
            |ui, content| {
                paint_dot(
                    ui.painter(),
                    &palette,
                    pos2(content.left() + DOT / 2.0, content.center().y),
                    DOT / 2.0,
                    colour,
                );
                paint_lines(
                    ui,
                    &palette,
                    content,
                    content.left() + DOT + GAP,
                    &text,
                    None,
                    0.0,
                );
            },
        );
        if response.clicked() {
            draft.name = text.into_owned();
            draft.color_hex = hex.to_owned();
        }
    }
}

// -- Chats ------------------------------------------------------------

/// What ends a chat's row.
#[derive(Clone, Copy, PartialEq)]
enum Trailing {
    /// A red trash button that takes the chat out of the list.
    Trash,
    /// A round check that adds the chat to the list or takes it out.
    Check(bool),
}

/// A chat's row: photo, name and last message. Returns whether the row asked
/// for the chat to be taken out, or toggled.
fn chat_row(app: &mut App, ui: &mut egui::Ui, id: &str, trailing: Trailing, pointer: bool) -> bool {
    let palette = app.palette;
    let name = app.chat_title_of(id);
    let detail = app
        .chat(id)
        .and_then(|chat| chat.last.as_ref())
        .map(|last| last.summary.lines().next().unwrap_or_default().to_owned())
        .filter(|summary| !summary.is_empty());
    let picture = app.avatar(id);
    let mut toggled = false;
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), ROW_HEIGHT),
        match trailing {
            Trailing::Check(_) => Sense::click(),
            Trailing::Trash => Sense::hover(),
        },
    );
    if matches!(trailing, Trailing::Check(_)) {
        theme::reveal_focus(&response);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    }
    if ui.is_rect_visible(rect) {
        let lit = matches!(trailing, Trailing::Check(_))
            && (response.hovered() || (response.has_focus() && !pointer));
        let content = card(ui, &palette, rect, lit).shrink2(vec2(0.0, PAD));
        let content = Rect::from_min_max(
            pos2(content.left(), rect.top() + PAD),
            pos2(content.right(), rect.bottom() - PAD),
        );
        widgets::paint_avatar(ui, &palette, photo(content), &name, id, picture.as_deref());
        let end = Rect::from_center_size(
            pos2(content.right() - 12.0, content.center().y),
            Vec2::splat(32.0),
        );
        match trailing {
            Trailing::Trash => {
                let tip = gettext(app.locale, "Remove from list");
                let button = ui.interact(end, response.id.with("trash"), Sense::click());
                button.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, tip.as_ref())
                });
                theme::reveal_focus(&button);
                theme::paint_icon(
                    ui,
                    Icon::Trash,
                    end,
                    20.0,
                    trash_tint(&palette, button.hovered()),
                );
                toggled = button
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked();
            }
            Trailing::Check(picked) => {
                let check = Rect::from_center_size(end.center(), Vec2::splat(24.0));
                toggled = widgets::round_check(ui, &palette, check, id, picked, true, &name);
            }
        }
        paint_lines(
            ui,
            &palette,
            content,
            content.left() + AVATAR + GAP,
            &name,
            detail.as_deref(),
            24.0 + GAP + 8.0,
        );
    }
    toggled || (matches!(trailing, Trailing::Check(_)) && response.clicked())
}

// -- Pick -------------------------------------------------------------

/// Every chat with a round check; the check at the bottom goes back to the
/// form.
fn pick(app: &mut App, ui: &mut egui::Ui, mut draft: ListDraft) {
    let palette = app.palette;
    let locale = app.locale;
    let title = gettext(locale, "Add people or groups");
    header(app, ui, &title);
    let hint = gettext(locale, "Search name or number");
    inset(ui, |ui| {
        let width = ui.available_width();
        let mut search = std::mem::take(&mut app.lists_search);
        let field = widgets::search_field(
            ui,
            locale,
            &palette,
            egui::Id::unique("lists-search"),
            &mut search,
            &hint,
            width,
        );
        app.lists_search = search;
        if ui.memory(|memory| memory.focused().is_none()) {
            field.request_focus();
        }
        theme::reveal_focus_in(ui, &field);
        ui.add_space(8.0);
    });
    let needle = crate::util::search_key(app.lists_search.trim());
    let ids: Vec<String> = app
        .chats
        .iter()
        .filter(|chat| !chat.is_parent_group)
        .filter(|chat| !chat.locked || draft.chats.contains(&chat.id))
        .filter(|chat| {
            needle.is_empty() || crate::util::search_key(&app.chat_title(chat)).contains(&needle)
        })
        .map(|chat| chat.id.clone())
        .collect();
    let mut toggles = Vec::new();
    egui::ScrollArea::vertical()
        .id_salt("lists-panel-pick")
        .max_height((ui.available_height() - FOOTER).max(ROW_HEIGHT))
        .min_scrolled_height(0.0)
        .auto_shrink([false, false])
        .show_rows(ui, ROW_HEIGHT, ids.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let pointer = pointer_inside(ui);
            for id in &ids[range] {
                let picked = draft.chats.contains(id);
                if chat_row(app, ui, id, Trailing::Check(picked), pointer) {
                    toggles.push(id.clone());
                }
            }
        });
    if ids.is_empty() {
        inset(ui, |ui| {
            ui.add_space(PAD);
            theme::text(
                ui,
                gettext(locale, "No matching chats"),
                theme::TextStyle::Body.font(),
                palette.secondary,
            );
        });
    }
    for id in toggles {
        draft.toggle(&id);
    }
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), FOOTER),
        Layout::centered_and_justified(egui::Direction::LeftToRight),
        |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(((ui.available_width() - widgets::SEND_DISC_SIZE) / 2.0).max(0.0));
                let tip = gettext(locale, "Done");
                if widgets::confirm_button(ui, &palette, &tip).clicked() {
                    app.actions.push(Action::ListsBack);
                }
            });
        },
    );
    if let Some(ListsView::Pick(_)) = app.lists {
        app.lists = Some(ListsView::Pick(draft));
    }
}

/// The colour a new list starts with.
pub fn default_colour() -> &'static str {
    DEFAULT_COLOR
}

// -- The chat header's pill ------------------------------------------------

/// The pill's height, on the 4 point grid.
const PILL_HEIGHT: f32 = 32.0;
/// The widest the pill gets: a longer name is cut with an ellipsis.
const PILL_MAX: f32 = 184.0;
/// Room added to the measured name so that a name that fits is never cut.
const PILL_SLACK: f32 = 5.0;
/// The narrowest worth drawing: the dot and the arrow with a cut name.
const PILL_MIN: f32 = 64.0;
/// Room inside the pill, before its mark and after its arrow.
const PILL_PAD: f32 = 12.0;
/// The dot of a list in the pill and in its menu.
const PILL_DOT: f32 = 10.0;
/// The arrow at the pill's end.
const PILL_ARROW: f32 = 16.0;
/// A list's row in the pill's menu.
const PILL_ROW: f32 = 40.0;
/// The pill menu's width.
const PILL_MENU: f32 = 248.0;

/// The id of the header pill, for interaction tests.
pub fn pill_id() -> egui::Id {
    egui::Id::unique("list-pill")
}

fn pill_menu_id() -> egui::Id {
    pill_id().with("menu")
}

/// A single line of `text`, cut with an ellipsis at `max` wide.
fn fitted(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    max: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = egui::text::TextWrapping {
        max_width: max.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

/// The lists `chat` is in, in the order the lists are kept.
fn lists_of<'a>(app: &'a App, chat: &crate::model::Chat) -> Vec<&'a crate::model::Label> {
    app.labels
        .iter()
        .filter(|label| app.chat_wears(chat, &label.id))
        .collect()
}

/// The pill's words: the first list's name, or the invitation to join one.
fn pill_text(app: &App, chat: &crate::model::Chat) -> String {
    match lists_of(app, chat).first() {
        Some(label) => label.name.clone(),
        None => gettext(app.locale, "Add to list").into_owned(),
    }
}

/// How wide the pill is in `room`, or 0 when there is no room for it. The
/// name gives way first, so the pill never pushes the header's buttons.
pub fn pill_width(ui: &egui::Ui, app: &App, chat: &crate::model::Chat, room: f32) -> f32 {
    let lists = lists_of(app, chat);
    let name = ui.painter().layout_no_wrap(
        pill_text(app, chat),
        theme::TextStyle::SecondaryMedium.font(),
        Color32::WHITE,
    );
    let more = if lists.len() > 1 {
        let count = format!("+{}", lists.len() - 1);
        6.0 + ui
            .painter()
            .layout_no_wrap(
                count,
                theme::TextStyle::SecondaryMedium.font(),
                Color32::WHITE,
            )
            .size()
            .x
    } else {
        0.0
    };
    let mark = if lists.is_empty() { 16.0 } else { PILL_DOT };
    // A little slack over the measure: the name is cut only when the room
    // truly falls short, never by a rounding of the text's width.
    let want =
        (PILL_PAD + mark + 8.0 + name.size().x + more + 4.0 + PILL_ARROW + 8.0).ceil() + PILL_SLACK;
    let width = want.min(PILL_MAX).min(room);
    if width < PILL_MIN { 0.0 } else { width.floor() }
}

/// The pill that names the chat's list in the open chat's header, and the
/// menu under it that adds the chat to a list or takes it out of one.
pub fn header_pill(
    ui: &mut egui::Ui,
    app: &mut App,
    palette: &Palette,
    chat: &crate::model::Chat,
    width: f32,
) {
    let lists: Vec<(String, String, Color32)> = lists_of(app, chat)
        .iter()
        .map(|label| {
            (
                label.id.clone(),
                label.name.clone(),
                color_of(palette, &label.color_hex),
            )
        })
        .collect();
    let id = pill_id();
    let popup = pill_menu_id();
    let (rect, _) = ui.allocate_exact_size(vec2(width, PILL_HEIGHT), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            gettext(app.locale, "Lists of this chat"),
        )
    });
    theme::reveal_focus(&response);
    #[cfg(any(test, feature = "demo"))]
    if app.open_list_pill {
        app.open_list_pill = false;
        egui::Popup::open_id(ui.ctx(), popup);
    }
    let open = egui::Popup::is_id_open(ui.ctx(), popup);
    if ui.is_rect_visible(rect) {
        let lit = response.hovered() || open;
        let fill = if lit {
            palette.surface_hover
        } else {
            Color32::TRANSPARENT
        };
        let radius = CornerRadius::same((PILL_HEIGHT / 2.0) as u8);
        ui.painter().rect_filled(rect, radius, fill);
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, palette.outline),
            egui::StrokeKind::Inside,
        );
        let centre = rect.center().y;
        let mut x = rect.left() + PILL_PAD;
        if let Some((_, _, colour)) = lists.first() {
            ui.painter()
                .circle_filled(pos2(x + PILL_DOT / 2.0, centre), PILL_DOT / 2.0, *colour);
            x += PILL_DOT + 8.0;
        } else {
            let mark = Rect::from_min_size(pos2(x, centre - 8.0), Vec2::splat(16.0));
            theme::paint_icon(ui, Icon::Tag, mark, 16.0, palette.secondary);
            x += 16.0 + 8.0;
        }
        let arrow_left = rect.right() - 8.0 - PILL_ARROW;
        let more = (lists.len() > 1).then(|| {
            fitted(
                ui,
                &format!("+{}", lists.len() - 1),
                theme::TextStyle::SecondaryMedium.font(),
                palette.secondary,
                f32::INFINITY,
            )
        });
        let more_room = more.as_ref().map_or(0.0, |galley| galley.size().x + 6.0);
        let room = (arrow_left - 4.0 - more_room - x).max(0.0);
        let text = pill_text(app, chat);
        // The name is cut only when it is wider than its room by more than
        // the slack of the measure, so a name that fits is the same in both
        // themes and at every window size.
        let natural = ui.painter().layout_no_wrap(
            text.clone(),
            theme::TextStyle::SecondaryMedium.font(),
            palette.text,
        );
        let name = if natural.size().x <= room + PILL_SLACK {
            natural
        } else {
            fitted(
                ui,
                &text,
                theme::TextStyle::SecondaryMedium.font(),
                palette.text,
                room,
            )
        };
        let name_width = name.size().x;
        ui.painter()
            .galley(pos2(x, centre - name.size().y / 2.0), name, palette.text);
        if let Some(galley) = more {
            let at = pos2(x + name_width + 6.0, centre - galley.size().y / 2.0);
            ui.painter().galley(at, galley, palette.secondary);
        }
        let arrow = Rect::from_min_size(pos2(arrow_left, centre - 8.0), Vec2::splat(PILL_ARROW));
        theme::paint_icon(ui, Icon::ChevronDown, arrow, PILL_ARROW, palette.secondary);
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let mut toggled: Option<String> = None;
    let mut leave = None;
    egui::Popup::menu(&response)
        .id(popup)
        .width(PILL_MENU)
        .align(egui::RectAlign::BOTTOM_END)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(widgets::menu_frame(palette))
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let all: Vec<(String, String, Color32)> = app
                .labels
                .iter()
                .map(|label| {
                    (
                        label.id.clone(),
                        label.name.clone(),
                        color_of(palette, &label.color_hex),
                    )
                })
                .collect();
            for (list, name, colour) in all {
                let worn = app.chat_wears(chat, &list);
                let (row_rect, row) =
                    ui.allocate_exact_size(vec2(ui.available_width(), PILL_ROW), Sense::click());
                theme::reveal_focus(&row);
                if row.hovered() {
                    ui.painter()
                        .rect_filled(row_rect, CornerRadius::same(8), palette.menu_hover());
                }
                let centre = row_rect.center().y;
                ui.painter().circle_filled(
                    pos2(row_rect.left() + 16.0 + PILL_DOT / 2.0, centre),
                    PILL_DOT / 2.0,
                    colour,
                );
                let text_left = row_rect.left() + 16.0 + PILL_DOT + 12.0;
                let check = Rect::from_center_size(
                    pos2(row_rect.right() - 16.0 - 12.0, centre),
                    Vec2::splat(24.0),
                );
                let galley = fitted(
                    ui,
                    &name,
                    theme::TextStyle::Body.font(),
                    palette.text,
                    check.left() - 12.0 - text_left,
                );
                ui.painter().galley(
                    pos2(text_left, centre - galley.size().y / 2.0),
                    galley,
                    palette.text,
                );
                let hit = widgets::round_check(ui, palette, check, &list, worn, true, &name);
                if hit || row.clicked() {
                    toggled = Some(list);
                }
            }
            if !app.labels.is_empty() {
                widgets::menu_separator(ui, palette);
            }
            if widgets::menu_item(
                ui,
                palette,
                Some(Icon::Plus),
                &gettext(app.locale, "New list"),
            ) {
                leave = Some(Action::NewList);
            }
            if widgets::menu_item(
                ui,
                palette,
                Some(Icon::Pencil),
                &gettext(app.locale, "Manage lists"),
            ) {
                leave = Some(Action::OpenLists);
            }
        });
    if let Some(list) = toggled {
        app.actions.push(Action::ToggleChatLabel {
            chat: chat.id.clone(),
            assigned: !chat.labels.contains(&list),
            label: list,
        });
    }
    if let Some(action) = leave {
        egui::Popup::close_id(ui.ctx(), popup);
        app.actions.push(action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::Command;
    use crate::model::{Chat, Label};
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    fn label(id: &str, name: &str) -> Label {
        Label {
            id: id.to_owned(),
            name: name.to_owned(),
            color_hex: "#3b82f6".to_owned(),
            created_at: 1,
            synced: false,
        }
    }

    fn app_with_chats() -> (App, tempfile::TempDir) {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        app.backend.record_demo_commands();
        let mut chats = Vec::new();
        for (index, name) in ["Ana", "Bruno", "Carla"].into_iter().enumerate() {
            let mut chat = Chat::new(format!("{index}@s.whatsapp.net"), name.to_owned());
            chat.last_activity = 10 - index as i64;
            chats.push(chat);
        }
        chats[0].labels = vec!["label-1".into()];
        chats[1].labels = vec!["label-1".into()];
        app.chats = chats;
        app.labels = vec![label("label-1", "Work")];
        (app, directory)
    }

    fn draw(app: &mut App, width: f32) -> egui::FullOutput {
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 800.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| show(app, ui));
        output.textures_delta.clear();
        output
    }

    fn commands(app: &App) -> Vec<Command> {
        app.backend.take_demo_commands()
    }

    #[test]
    fn a_list_counts_the_chats_that_wear_it() {
        let (mut app, _directory) = app_with_chats();
        app.labels[0].synced = true;
        assert_eq!(count_line(&app, "label-1"), "2 chats");
        app.chats[1].labels.clear();
        assert_eq!(count_line(&app, "label-1"), "1 chat");
        app.chats[0].labels.clear();
        assert_eq!(count_line(&app, "label-1"), "0 chats");
    }

    #[test]
    fn a_new_list_is_created_with_its_chats() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(Action::NewList, &ctx);
        let Some(ListsView::Form(mut draft)) = app.lists.clone() else {
            panic!("the form opens");
        };
        assert!(!draft.can_save(), "no name, nothing to save");
        draft.name = "  Lead ".into();
        draft.color_hex = "#e5508f".into();
        draft.toggle("0@s.whatsapp.net");
        draft.toggle("2@s.whatsapp.net");
        assert!(draft.can_save());
        app.lists = Some(ListsView::Form(draft));
        app.apply(Action::SaveList, &ctx);
        let sent = commands(&app);
        assert!(
            matches!(
                sent.as_slice(),
                [Command::CreateLabel { name, color_hex, chats, sync: true }]
                    if name == "Lead"
                        && color_hex == "#e5508f"
                        && chats == &["0@s.whatsapp.net", "2@s.whatsapp.net"]
            ),
            "one create with the trimmed name, the colour and both chats"
        );
        assert_eq!(app.lists, Some(ListsView::Index), "back to every list");
    }

    #[test]
    fn a_list_is_renamed_and_recoloured_from_its_form() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(Action::EditList("label-1".into()), &ctx);
        let Some(ListsView::Form(mut draft)) = app.lists.clone() else {
            panic!("the form opens");
        };
        assert_eq!(draft.chats.len(), 2, "its chats are listed");
        assert!(!draft.can_save(), "Save waits for a change");
        draft.name = "Clients".into();
        draft.color_hex = "#9d71ff".into();
        assert!(draft.can_save());
        app.lists = Some(ListsView::Form(draft));
        app.apply(Action::SaveList, &ctx);
        let sent = commands(&app);
        assert!(
            matches!(
                sent.as_slice(),
                [Command::UpdateLabel { id, name, color_hex }]
                    if id == "label-1" && name == "Clients" && color_hex == "#9d71ff"
            ),
            "one update, and no chat changes"
        );
    }

    #[test]
    fn a_colour_from_the_row_menu_recolours_the_list() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(
            Action::UpdateLabel {
                id: "label-1".into(),
                name: "Work".into(),
                color_hex: "#e83615".into(),
            },
            &ctx,
        );
        assert!(matches!(
            commands(&app).as_slice(),
            [Command::UpdateLabel { color_hex, .. }] if color_hex == "#e83615"
        ));
    }

    #[test]
    fn adding_and_removing_chats_sets_each_chats_labels() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(Action::EditList("label-1".into()), &ctx);
        let Some(ListsView::Form(mut draft)) = app.lists.clone() else {
            panic!("the form opens");
        };
        draft.toggle("2@s.whatsapp.net");
        draft.toggle("1@s.whatsapp.net");
        app.lists = Some(ListsView::Form(draft));
        app.apply(Action::SaveList, &ctx);
        let sent = commands(&app);
        assert!(
            sent.iter().any(|command| matches!(
                command,
                Command::ToggleChatLabel { chat, label, assigned: true }
                    if chat == "2@s.whatsapp.net" && label == "label-1"
            )),
            "Carla joins"
        );
        assert!(
            sent.iter().any(|command| matches!(
                command,
                Command::ToggleChatLabel { chat, label, assigned: false }
                    if chat == "1@s.whatsapp.net" && label == "label-1"
            )),
            "Bruno leaves"
        );
        assert_eq!(sent.len(), 2, "Ana is untouched");
    }

    #[test]
    fn a_list_can_stay_on_this_computer_and_join_whatsapp_later() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        let mut draft = ListDraft::new(DEFAULT_COLOR);
        draft.name = "Private".into();
        draft.sync = false;
        app.lists = Some(ListsView::Form(draft.clone()));
        app.apply(Action::SaveList, &ctx);
        assert!(matches!(
            commands(&app).as_slice(),
            [Command::CreateLabel { sync: false, .. }]
        ));
        assert!(kept_here(&app, "label-1"));
        assert!(count_line(&app, "label-1").contains("Only on this computer"));
        app.apply(Action::PromoteLabelToWhatsApp("label-1".into()), &ctx);
        assert!(matches!(
            commands(&app).last(),
            Some(Command::PromoteLabelToWhatsApp(id)) if id == "label-1"
        ));
        app.labels[0].synced = true;
        assert!(!kept_here(&app, "label-1"));

        app.labels[0].synced = false;
        app.settings.sync_whatsapp_lists = false;
        assert!(
            !kept_here(&app, "label-1"),
            "nothing syncs, nothing differs"
        );
        draft.name = "Offline".into();
        draft.sync = true;
        app.lists = Some(ListsView::Form(draft));
        app.apply(Action::SaveList, &ctx);
        assert!(matches!(
            commands(&app).last(),
            Some(Command::CreateLabel { sync: false, .. })
        ));
    }

    #[test]
    fn deleting_a_list_asks_first_then_deletes() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(
            Action::ShowDialog(Dialog::ConfirmDeleteList("label-1".into())),
            &ctx,
        );
        assert!(
            commands(&app).is_empty(),
            "the dialog alone deletes nothing"
        );
        app.apply(Action::DeleteLabel("label-1".into()), &ctx);
        assert!(matches!(
            commands(&app).as_slice(),
            [Command::DeleteLabel(id)] if id == "label-1"
        ));
    }

    #[test]
    fn a_taken_name_is_refused_while_the_form_stays() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(Action::NewList, &ctx);
        let mut draft = ListDraft::new(DEFAULT_COLOR);
        draft.name = "WORK".into();
        app.lists = Some(ListsView::Form(draft));
        app.apply(Action::SaveList, &ctx);
        assert!(commands(&app).is_empty());
        assert!(matches!(app.lists, Some(ListsView::Form(_))));
        assert!(app.label_name_refusal("work", None).is_some());
        assert!(
            app.label_name_refusal("work", Some("label-1")).is_none(),
            "a list may keep its own name"
        );
    }

    #[test]
    fn a_long_name_is_cut_to_the_limit() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        let mut draft = ListDraft::new(DEFAULT_COLOR);
        draft.name = "x".repeat(NAME_LIMIT + 20);
        app.lists = Some(ListsView::Form(draft));
        app.apply(Action::SaveList, &ctx);
        assert!(matches!(
            commands(&app).as_slice(),
            [Command::CreateLabel { name, .. }] if name.chars().count() == NAME_LIMIT
        ));
    }

    #[test]
    fn back_steps_from_the_picker_to_the_form_to_the_lists_to_the_chats() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(Action::OpenLists, &ctx);
        app.apply(Action::NewList, &ctx);
        let draft = ListDraft::new(DEFAULT_COLOR);
        app.lists = Some(ListsView::Pick(draft));
        app.apply(Action::ListsBack, &ctx);
        assert!(matches!(app.lists, Some(ListsView::Form(_))));
        app.apply(Action::ListsBack, &ctx);
        assert_eq!(app.lists, Some(ListsView::Index));
        app.apply(Action::ListsBack, &ctx);
        assert_eq!(app.lists, None);
    }

    #[test]
    fn the_draft_keeps_save_off_until_something_changes() {
        let mut draft = ListDraft::of(Some("a".into()), "Work", "#3b82f6", vec!["1".into()]);
        assert!(!draft.changed() && !draft.can_save());
        draft.toggle("2");
        assert!(draft.changed() && draft.can_save());
        draft.toggle("2");
        assert!(!draft.changed(), "putting it back is no change");
        draft.name = "   ".into();
        assert!(!draft.can_save(), "a blank name never saves");
    }

    #[test]
    fn a_member_is_taken_off_the_list_and_saving_waits_for_it() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(Action::EditList("label-1".into()), &ctx);
        let Some(ListsView::Form(mut draft)) = app.lists.clone() else {
            panic!("the form opens");
        };
        let before = draft.chats.len();
        assert!(before >= 2 && !draft.can_save());
        let first = draft.chats[0].clone();
        draft.toggle(&first);
        assert_eq!(
            draft.chats.len(),
            before - 1,
            "the trash removes the member"
        );
        assert!(draft.can_save(), "removing is a change to save");
        app.lists = Some(ListsView::Form(draft));
        app.apply(Action::SaveList, &ctx);
        assert!(
            commands(&app)
                .iter()
                .any(|c| matches!(c, Command::ToggleChatLabel { chat, .. } if *chat == first)),
            "the removal reaches the backend"
        );
    }

    #[test]
    fn any_colour_is_read_and_written_as_hex() {
        assert_eq!(
            parse_hex("#12ab9f"),
            Some(Color32::from_rgb(0x12, 0xab, 0x9f))
        );
        assert_eq!(
            parse_hex("12AB9F"),
            Some(Color32::from_rgb(0x12, 0xab, 0x9f))
        );
        assert_eq!(parse_hex("#12ab9"), None);
        assert_eq!(parse_hex("#zzzzzz"), None);
        assert_eq!(hex_of(Color32::from_rgb(1, 2, 255)), "#0102ff");
        let mut draft = ListDraft::of(Some("a".into()), "Work", "#3b82f6", vec![]);
        assert!(!draft.can_save());
        draft.color_hex = hex_of(Color32::from_rgb(0x12, 0xab, 0x9f));
        assert!(draft.can_save(), "a custom colour is a change");
    }

    #[test]
    fn a_custom_colour_recolours_the_list_from_the_row_menu() {
        let (mut app, _directory) = app_with_chats();
        let ctx = egui::Context::default();
        app.apply(
            Action::UpdateLabel {
                id: "label-1".into(),
                name: "Work".into(),
                color_hex: "#12ab9f".into(),
            },
            &ctx,
        );
        assert!(matches!(
            commands(&app).as_slice(),
            [Command::UpdateLabel { color_hex, .. }] if color_hex == "#12ab9f"
        ));
    }

    #[test]
    fn the_trash_reads_on_every_surface_in_both_themes() {
        for palette in [Palette::dark(), Palette::light()] {
            for hovered in [false, true] {
                let tint = trash_tint(&palette, hovered);
                for surface in [palette.panel, palette.surface, palette.surface_hover] {
                    let ratio = theme::contrast(tint, surface);
                    assert!(ratio >= 3.0, "trash {ratio:.2}:1 (dark: {})", palette.dark);
                }
            }
        }
    }

    #[test]
    fn every_preset_colour_stays_visible_on_every_surface() {
        let mut worst = f32::MAX;
        for palette in [Palette::light(), Palette::dark()] {
            for hex in PRESET_COLORS {
                let dot = color_of(&palette, hex);
                // The pressed surface is left out: a dot never sits on it,
                // and no single hex clears 3:1 on both it and the dark panel.
                for surface in [palette.panel, palette.surface, palette.surface_hover] {
                    let ratio = theme::contrast(dot, surface);
                    worst = worst.min(ratio);
                    assert!(ratio >= 3.0, "{hex} reads {ratio:.2}:1 on {surface:?}");
                }
            }
        }
        assert!(worst >= 3.0);
    }

    #[test]
    fn there_are_twenty_distinct_colours_and_eight_suggestions() {
        let mut colours: Vec<_> = PRESET_COLORS.iter().map(|hex| hex.to_lowercase()).collect();
        colours.sort();
        colours.dedup();
        assert_eq!(colours.len(), 20);
        assert_eq!(SUGGESTIONS.len(), 8);
        for (_, hex) in SUGGESTIONS {
            assert!(PRESET_COLORS.contains(&hex), "{hex} is one of the twenty");
        }
    }

    #[test]
    fn every_step_draws_in_both_themes_and_both_widths() {
        for palette in [Palette::light(), Palette::dark()] {
            for width in [1280.0, 480.0] {
                let (mut app, _directory) = app_with_chats();
                app.palette = palette;
                app.labels.push(label(
                    "label-2",
                    "A very long list name that cannot fit one line",
                ));
                let draft = ListDraft::of(
                    Some("label-1".into()),
                    "Work",
                    "#3b82f6",
                    vec!["0@s.whatsapp.net".into()],
                );
                for view in [
                    ListsView::Index,
                    ListsView::Form(ListDraft::new(DEFAULT_COLOR)),
                    ListsView::Form(draft.clone()),
                    ListsView::Pick(draft),
                ] {
                    app.lists = Some(view);
                    let output = draw(&mut app, width);
                    assert!(!output.shapes.is_empty());
                }
            }
        }
    }

    /// Draws the header pill of `chat` in `room` wide, in `palette`; returns
    /// how wide it came out and whether its menu is open.
    fn draw_pill(app: &mut App, chat: &Chat, room: f32, palette: &Palette) -> (f32, bool) {
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 400.0))),
            ..Default::default()
        };
        let (mut width, mut open) = (0.0, false);
        let mut output = ctx.run_ui(input, |ui| {
            width = pill_width(ui, app, chat, room);
            if width > 0.0 {
                header_pill(ui, app, palette, chat, width);
            }
            open = egui::Popup::is_id_open(ui.ctx(), pill_menu_id());
        });
        output.textures_delta.clear();
        (width, open)
    }

    #[test]
    fn the_pill_names_the_first_list_and_counts_the_rest() {
        let (mut app, _directory) = app_with_chats();
        app.labels.push(label("label-2", "Family"));
        let mut chat = app.chats[0].clone();
        assert_eq!(pill_text(&app, &chat), "Work");
        chat.labels = vec![];
        assert_eq!(pill_text(&app, &chat), "Add to list");
        chat.labels = vec!["label-1".into(), "label-2".into()];
        assert_eq!(lists_of(&app, &chat).len(), 2);
    }

    #[test]
    fn the_pill_gives_way_before_the_buttons_do() {
        let (mut app, _directory) = app_with_chats();
        app.labels[0].name = "Customers waiting for the quarterly review".into();
        let chat = app.chats[0].clone();
        let palette = Palette::dark();
        let (wide, _) = draw_pill(&mut app, &chat, 400.0, &palette);
        assert!(wide <= PILL_MAX, "a long name is cut, not grown: {wide}");
        let (narrow, _) = draw_pill(&mut app, &chat, 100.0, &palette);
        assert!((PILL_MIN..=100.0).contains(&narrow), "{narrow}");
        let (none, _) = draw_pill(&mut app, &chat, PILL_MIN - 1.0, &palette);
        assert_eq!(none, 0.0, "no room, no pill");
    }

    #[test]
    fn the_pill_menu_opens_in_both_themes_with_no_list_one_or_several() {
        for palette in [Palette::dark(), Palette::light()] {
            for worn in [vec![], vec!["label-1"], vec!["label-1", "label-2"]] {
                let (mut app, _directory) = app_with_chats();
                app.labels.push(label("label-2", "Family"));
                let mut chat = app.chats[0].clone();
                chat.labels = worn.iter().map(|id| (*id).to_owned()).collect();
                app.open_list_pill = true;
                for room in [400.0, 120.0] {
                    app.open_list_pill = true;
                    let (width, _) = draw_pill(&mut app, &chat, room, &palette);
                    assert!(width > 0.0);
                }
            }
        }
    }

    #[test]
    fn the_pill_text_and_dot_read_on_the_header() {
        for palette in [Palette::dark(), Palette::light()] {
            assert!(theme::contrast(palette.text, palette.panel) >= 4.5);
            assert!(theme::contrast(palette.secondary, palette.panel) >= 3.0);
        }
    }

    #[test]
    fn the_row_menu_and_colour_popup_open_without_trouble() {
        let (mut app, _directory) = app_with_chats();
        app.lists = Some(ListsView::Index);
        app.open_lists_menu = Some("label-1".into());
        draw(&mut app, 480.0);
        let (mut app, _directory) = app_with_chats();
        app.lists = Some(ListsView::Form(ListDraft::new(DEFAULT_COLOR)));
        app.open_lists_colours = true;
        draw(&mut app, 480.0);
    }

    #[test]
    fn clicking_the_chevron_opens_the_menu_and_not_the_colours() {
        let (mut app, _directory) = app_with_chats();
        app.lists = Some(ListsView::Index);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(480.0, 800.0));
        let frame = |app: &mut App, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| show(app, ui));
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let row = ctx
            .data(|data| data.get_temp::<Rect>(row_id("label-1")))
            .expect("the row was drawn");
        let at = pos2(row.right() - 24.0, row.center().y);
        let button = egui::PointerButton::Primary;
        let click = |pressed| egui::Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![egui::Event::PointerMoved(at)]);
        frame(&mut app, vec![click(true)]);
        frame(&mut app, vec![click(false)]);
        frame(&mut app, vec![]);
        assert!(egui::Popup::is_id_open(&ctx, menu_id("label-1")));
        assert!(!egui::Popup::is_id_open(&ctx, colours_id("label-1")));
    }

    #[test]
    fn clicking_the_colour_disc_opens_the_colours() {
        let (mut app, _directory) = app_with_chats();
        app.lists = Some(ListsView::Form(ListDraft::new(DEFAULT_COLOR)));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(480.0, 800.0));
        let frame = |app: &mut App, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| show(app, ui));
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let at = ctx
            .read_response(disc_id())
            .expect("the disc was drawn")
            .rect
            .center();
        let click = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![egui::Event::PointerMoved(at)]);
        frame(&mut app, vec![click(true)]);
        frame(&mut app, vec![click(false)]);
        frame(&mut app, vec![]);
        assert!(egui::Popup::is_id_open(&ctx, colours_id("form")));
    }
    #[test]
    fn the_custom_colour_picker_opens_in_both_themes() {
        for dark in [true, false] {
            let (mut app, _directory) = app_with_chats();
            app.palette = if dark {
                Palette::dark()
            } else {
                Palette::light()
            };
            app.lists = Some(ListsView::Form(ListDraft::new(DEFAULT_COLOR)));
            app.open_lists_colours = true;
            draw(&mut app, 480.0);
            let ctx = egui::Context::default();
            app.attach(&ctx);
            ctx.data_mut(|data| data.insert_temp(colours_id("form").with("custom-open"), true));
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(480.0, 800.0))),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| show(&mut app, ui));
                output.textures_delta.clear();
            }
        }
    }
}
