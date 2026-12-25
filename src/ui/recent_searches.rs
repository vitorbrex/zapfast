//! The people and groups opened from a search, under the search field while it
//! waits for text. They slide in when the field takes the keyboard and leave
//! with it.

use egui::{Id, Rect, Response, Sense, pos2, vec2};

use crate::app::App;
use crate::model::{Action, ChatId, Page};
use crate::theme;
use crate::ui::focus::{Stop, TabStop};
use crate::ui::widgets;

/// How long the section takes to slide in or out, in seconds.
const SLIDE: f32 = 0.15;
/// The title's row, as tall as its button.
const TITLE_HEIGHT: f32 = 36.0;
const FACE: f32 = widgets::avatar_size::LG;
const PERSON_WIDTH: f32 = 72.0;
const PERSON_HEIGHT: f32 = 80.0;
/// The whole section: the title, the people, and the line under them.
const HEIGHT: f32 = TITLE_HEIGHT + 8.0 + PERSON_HEIGHT + 12.0;

/// What the last frame drew, so Tab and a press inside keep the section open
/// once the search field has given up the keyboard.
#[derive(Clone, Default)]
struct Drawn {
    controls: Vec<Id>,
    rect: Option<Rect>,
}

fn drawn_id() -> Id {
    Id::unique("recent-searches-drawn")
}

/// Whether the section has a reason to show this frame.
fn wanted(app: &App, ui: &egui::Ui, field: &Response, drawn: &Drawn) -> bool {
    if app.page != Page::Chats
        || !ui.is_enabled()
        || !app.search.is_empty()
        || app.locked_folder_open()
    {
        return false;
    }
    let focused = ui.memory(|memory| memory.focused());
    let pressed_inside = drawn.rect.is_some_and(|rect| {
        ui.input(|input| {
            (input.pointer.any_down() || input.pointer.any_released())
                && input
                    .pointer
                    .press_origin()
                    .or(input.pointer.interact_pos())
                    .is_some_and(|at| rect.contains(at))
        })
    });
    // The section follows the field's outline, which stays when the window is
    // no longer in front; `Response::has_focus` would not.
    focused.is_some_and(|id| id == field.id || drawn.controls.contains(&id)) || pressed_inside
}

pub fn show(app: &mut App, ui: &mut egui::Ui, field: &Response) {
    let ctx = ui.ctx().clone();
    let people = app.recent_searches();
    let drawn = ctx
        .data(|data| data.get_temp::<Drawn>(drawn_id()))
        .unwrap_or_default();
    let open = !people.is_empty() && wanted(app, ui, field, &drawn);
    let shown = ctx.animate_bool_with_time(Id::unique("recent-searches-slide"), open, SLIDE);
    if shown <= 0.0 {
        ctx.data_mut(|data| data.remove::<Drawn>(drawn_id()));
        return;
    }
    // The space closes with the section, the gap after it included.
    let gap = std::mem::take(&mut ui.spacing_mut().item_spacing.y);
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), ((HEIGHT + gap) * shown).round()),
        Sense::hover(),
    );
    ui.spacing_mut().item_spacing.y = gap;
    // The section comes down from under the field.
    let whole = Rect::from_min_size(
        pos2(rect.left(), rect.bottom() - gap * shown - HEIGHT),
        vec2(rect.width(), HEIGHT),
    );
    let mut body = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("recent-searches-body")
            .max_rect(whole)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    body.set_clip_rect(rect.intersect(ui.clip_rect()));
    body.multiply_opacity(shown);
    body.spacing_mut().item_spacing.y = 0.0;
    let controls = contents(app, &mut body, &people, open);
    ctx.data_mut(|data| {
        data.insert_temp(
            drawn_id(),
            Drawn {
                controls,
                rect: Some(rect),
            },
        );
    });
}

/// Draws the title, the people, and the line under them; returns the controls
/// that may hold the keyboard.
fn contents(app: &mut App, ui: &mut egui::Ui, people: &[ChatId], open: bool) -> Vec<Id> {
    let palette = app.palette;
    let locale = app.locale;
    let mut controls = Vec::new();
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), TITLE_HEIGHT),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            let label = crate::i18n::gettext(locale, "Clear all");
            let clear = theme::soft_button(ui, &palette, None, label.as_ref(), false);
            if open {
                controls.push(clear.id);
            }
            if clear.clicked() {
                app.actions.push(Action::ClearRecentSearches);
            }
            if open {
                clear.tab_stop(Stop::RecentClear);
            }
            let title = widgets::role_line(
                ui,
                crate::i18n::gettext(locale, "Recent searches").as_ref(),
                theme::TextStyle::BodyStrong,
                palette.text,
                ui.available_width(),
                1,
            );
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), title.size().y), Sense::hover());
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Label,
                    true,
                    crate::i18n::gettext(locale, "Recent searches"),
                )
            });
            title.paint(ui, rect.min, palette.text);
        },
    );
    ui.add_space(8.0);
    let output = widgets::chip_scroll_row(ui, "recent-searches", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, id) in people.iter().enumerate() {
                let response = person(app, ui, id);
                if open {
                    controls.push(response.id);
                    response.tab_stop(Stop::RecentPerson(index as u8));
                }
            }
        });
    });
    if !palette.vibrant() {
        widgets::row_fades(ui, &output, palette.panel);
    }
    let line = ui.max_rect().bottom() - 4.0;
    ui.painter().hline(
        ui.max_rect().x_range(),
        line,
        egui::Stroke::new(1.0, palette.outline),
    );
    controls
}

/// One picture over its name; a click opens the chat.
fn person(app: &mut App, ui: &mut egui::Ui, id: &str) -> Response {
    let palette = app.palette;
    let name = app.chat_title_of(id);
    let (rect, response) =
        ui.allocate_exact_size(vec2(PERSON_WIDTH, PERSON_HEIGHT), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name.as_str())
    });
    theme::reveal_focus(&response);
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 12.0, palette.surface_hover);
        }
        let face = Rect::from_min_size(
            pos2(rect.center().x - FACE / 2.0, rect.top() + 6.0),
            vec2(FACE, FACE),
        );
        let picture = app.avatar(id);
        widgets::paint_avatar(ui, &palette, face, &name, id, picture.as_deref());
        let label = widgets::role_line(
            ui,
            &name,
            theme::TextStyle::Caption,
            palette.text,
            PERSON_WIDTH - 8.0,
            1,
        );
        let at = pos2(rect.center().x - label.size().x / 2.0, face.bottom() + 4.0);
        label.paint(ui, at, palette.text);
        theme::focus_outline(ui, response.id, rect, 12.0);
    }
    if response.clicked() {
        app.actions.push(if app.chat(id).is_some() {
            Action::OpenChat(id.to_owned())
        } else {
            Action::StartChat {
                id: id.to_owned(),
                name: name.clone(),
                dismiss_dialog: false,
            }
        });
    }
    response.on_hover_text(name)
}
