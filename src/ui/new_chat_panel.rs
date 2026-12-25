//! New chat in the chat list's place, as WhatsApp Web's drawer: the list
//! column turns into New chat, and New group and New contact open in the
//! same column, one step over the other, each with Back. A step slides in
//! from the side it comes from.
//!
//! Showcase only: the plain theme keeps its dialog. The steps are the same
//! `Dialog::NewChat` (with or without a group draft) and `Dialog::NewContact`
//! the dialog draws, with the same ids and actions; this view only draws
//! them where the list is. When the list is not drawn (a compact rail, a
//! crowded window), the dialog draws them, as before.

use egui::{Align, CornerRadius, Frame, Layout, Margin, Rect, Sense, UiBuilder, Vec2, pos2, vec2};

use crate::app::App;
use crate::model::{Action, Dialog};
use crate::new_group::{Draft, Stage};
use crate::theme::{self, Icon, Palette};

use super::widgets;

/// The search field's and the rows' inset from the column's sides: a
/// hovered row's card starts where the search field does.
pub(super) const INSET: f32 = 16.0;
/// Room inside a row's card around its avatar.
pub(super) const PAD: f32 = 12.0;
/// A person's or an action's photo.
const AVATAR: f32 = 48.0;
/// Between the photo and the text.
const GAP: f32 = 12.0;
/// A row: the photo and its room above and below.
pub(super) const ROW_HEIGHT: f32 = AVATAR + 2.0 * PAD;
/// A row's card, concentric with the round photo inside it.
const CARD_RADIUS: u8 = (AVATAR / 2.0 + PAD) as u8;
/// The letter over the contacts it starts.
pub(super) const LETTER_HEIGHT: f32 = 48.0;
/// The new group's photo.
const GROUP_PHOTO: f32 = 160.0;
/// The footer under a step's list, round its button.
const FOOTER: f32 = 80.0;
/// How long a step takes to slide in.
const SLIDE_SECONDS: f64 = 0.2;

/// The id the new group's photo is drawn under before it has a chat.
const PREVIEW_ID: &str = "new-group@g.us";

/// Which step the column shows.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Root,
    Members,
    Naming,
    Contact,
    Phone,
}

impl Step {
    /// How deep the step is: deeper slides in from the right.
    fn depth(self) -> u8 {
        match self {
            Self::Root => 0,
            Self::Members | Self::Contact | Self::Phone => 1,
            Self::Naming => 2,
        }
    }
}

fn step(app: &App) -> Option<Step> {
    match &app.dialog {
        Some(Dialog::NewChat) => match app.new_group.as_ref() {
            None if app.new_chat_dial.is_some() => Some(Step::Phone),
            None => Some(Step::Root),
            // Adding members to a group stays a dialog.
            Some(draft) if draft.adding.is_some() => None,
            Some(draft) => Some(match draft.stage {
                Stage::Choosing => Step::Members,
                Stage::Naming => Step::Naming,
            }),
        },
        Some(Dialog::NewContact) if app.new_contact_from_list => Some(Step::Contact),
        _ => None,
    }
}

/// Whether the list column should show New chat in place of the chats.
pub fn active(app: &App) -> bool {
    step(app).is_some()
}
fn opened_id() -> egui::Id {
    egui::Id::unique("new-chat-panel-opened")
}

/// Whether this pass is the first one that draws New chat: its field then
/// takes the focus from wherever the reader was, the message list included.
fn opened_now(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(opened_id()))
        .unwrap_or(false)
}

fn drawn_id() -> egui::Id {
    egui::Id::unique("new-chat-panel-drawn")
}

/// Whether the column drew New chat in this pass: the dialog then stays
/// out of the way.
pub fn drawn(ctx: &egui::Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|data| data.get_temp::<u64>(drawn_id())) == Some(pass)
}

/// Whether the column drew New chat in this pass or the one before: the
/// keys, handled before anything is drawn, ask this.
pub fn drawn_lately(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|data| data.get_temp::<u64>(drawn_id()))
        .is_some_and(|pass| pass + 1 >= now)
}

/// What Back, or Escape, does on the step shown: one step back, and out of
/// New chat from its first step.
pub fn back(app: &App) -> Action {
    match step(app) {
        Some(Step::Contact | Step::Phone) => Action::ShowDialog(Dialog::NewChat),
        Some(Step::Members | Step::Naming) => Action::NewGroupBack,
        _ => Action::CloseDialog,
    }
}

/// Draws the step shown over the whole column.
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let Some(step) = step(app) else {
        return;
    };
    let ctx = ui.ctx().clone();
    let pass = ctx.cumulative_pass_nr();
    let opened = !drawn_lately(&ctx);
    ctx.data_mut(|data| data.insert_temp(opened_id(), opened));
    ctx.data_mut(|data| data.insert_temp(drawn_id(), pass));
    let rect = ui.available_rect_before_wrap();
    let offset = slide(&ctx, step.depth(), rect.width());
    let clip = rect.intersect(ui.clip_rect());
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect.translate(vec2(offset, 0.0)))
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(clip);
            ui.spacing_mut().item_spacing.y = 0.0;
            match step {
                Step::Root => root(app, ui),
                Step::Members => members(app, ui),
                Step::Naming => naming(app, ui),
                Step::Contact => contact(app, ui),
                Step::Phone => super::dial::step(app, ui),
            }
        },
    );
}

/// How far the step is from its place as it slides in: from the right
/// when it goes deeper, from the left when it comes back, and from the
/// left when New chat opens over the chats.
fn slide(ctx: &egui::Context, depth: u8, width: f32) -> f32 {
    if cfg!(test) {
        return 0.0;
    }
    let id = egui::Id::unique("new-chat-panel-slide");
    let now = ctx.input(|input| input.time);
    let opened = !drawn_lately(ctx);
    let (last, from, at) = ctx
        .data(|data| data.get_temp::<(u8, f32, f64)>(id))
        .unwrap_or((depth, 0.0, f64::NEG_INFINITY));
    let (from, at) = if opened {
        (-1.0, now)
    } else if last != depth {
        (if depth > last { 1.0 } else { -1.0 }, now)
    } else {
        (from, at)
    };
    ctx.data_mut(|data| data.insert_temp(id, (depth, from, at)));
    let t = ((now - at) / SLIDE_SECONDS).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        ctx.request_repaint();
    }
    let eased = 1.0 - (1.0 - t).powi(3);
    from * width * (1.0 - eased)
}

/// The step's header: Back and the step's title, as the list's own.
pub(super) fn header(app: &mut App, ui: &mut egui::Ui, title: &str) {
    let action = back(app);
    super::chats::panel_header(app, ui, title, action);
}

/// The search field under the header.
fn search(app: &mut App, ui: &mut egui::Ui) -> egui::Response {
    let palette = app.palette;
    let hint = crate::i18n::gettext(app.locale, "Search name or number");
    let response = inset(ui, |ui| {
        let width = ui.available_width();
        widgets::search_field(
            ui,
            app.locale,
            &palette,
            egui::Id::unique("new-chat-search"),
            &mut app.new_chat_search,
            &hint,
            width,
        )
    });
    if opened_now(ui.ctx()) || ui.memory(|memory| memory.focused().is_none()) {
        response.request_focus();
    }
    theme::reveal_focus_in(ui, &response);
    ui.add_space(8.0);
    response
}

/// Lays `contents` out `INSET` in from either side.
pub(super) fn inset<R>(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .inner_margin(Margin::symmetric(INSET as i8, 0))
        .show(ui, contents)
        .inner
}

/// New chat's first step: the search, New group and New contact, the chat
/// with ourselves and every contact under its first letter.
fn root(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = crate::i18n::gettext(app.locale, "New chat");
    let dial = crate::i18n::gettext(app.locale, "Phone number");
    let action = back(app);
    super::chats::panel_header_with(
        app,
        ui,
        &title,
        action,
        Some((Icon::Dialpad, dial.as_ref(), Action::DialNumber)),
    );
    let field = search(app, ui);
    inset(ui, |ui| super::new_group::saved_chips(app, ui));
    ui.add_space(8.0);
    let needle = crate::util::search_key(app.new_chat_search.trim());
    let mut contacts = super::dialogs::contact_choices(app, &needle);
    // Asked of everyone: a chip never offers a known number as a new one.
    let typed = typed_number(app, &contacts);
    super::new_group::keep_saved(app, &mut contacts);
    if field.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
        if let Some(id) = contacts.first() {
            start_chat(app, id);
        } else if let Some(phone) = &typed {
            super::dial::start(app, phone);
        }
    }
    let mut list = egui::ScrollArea::vertical()
        .id_salt("new-chat-panel-list")
        .auto_shrink([false, false]);
    // Enter opens the first match, so each new search or chip shows the list
    // from its top. Holding it there every frame would fight the reader.
    let searched = egui::Id::unique("new-chat-panel-searched");
    let shown = (needle.clone(), app.new_chat_saved);
    if ui.data(|data| data.get_temp(searched)) != Some(shown.clone()) {
        list = list.vertical_scroll_offset(0.0);
        ui.data_mut(|data| data.insert_temp(searched, shown));
    }
    list.show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let pointer = pointer_inside(ui);
        if needle.is_empty() {
            let group = crate::i18n::gettext(app.locale, "New group");
            if action_row(ui, &palette, Icon::Users, &group, pointer).clicked() {
                app.actions.push(Action::StartNewGroup);
            }
            let contact = crate::i18n::gettext(app.locale, "New contact");
            if action_row(ui, &palette, Icon::UserPlus, &contact, pointer).clicked() {
                app.new_contact_from_list = true;
                app.actions.push(Action::ShowDialog(Dialog::NewContact));
            }
            if let Some(me) = app.me.clone() {
                let name = app.self_title();
                let detail = crate::i18n::gettext(app.locale, "Message yourself");
                let picture = app.avatar(&me);
                if person_row(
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
        }
        // Rows a view's height or more away only take their room: drawing
        // hundreds of unseen contacts each frame stalls the panel. Those
        // near it stay, for Tab to reach the next.
        let near = ui.clip_rect();
        let near = near.expand2(vec2(0.0, near.height()));
        let mut letter = None;
        for id in &contacts {
            let name = app.display_name(id);
            let first = initial(&name);
            if letter != Some(first) {
                letter = Some(first);
                letter_row(ui, &palette, first);
            }
            let room = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), ROW_HEIGHT));
            if !near.intersects(room) {
                ui.allocate_space(room.size());
                continue;
            }
            let picture = app.avatar(id);
            if person_row(ui, &palette, id, &name, None, picture.as_deref(), pointer).clicked() {
                start_chat(app, id);
            }
        }
        if let Some(phone) = &typed {
            super::dial::number_row(app, ui, phone, pointer);
        }
        if contacts.is_empty() && typed.is_none() {
            ui.add_space(24.0);
            inset(ui, |ui| {
                ui.add_space(PAD);
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "No matching contacts"),
                    theme::TextStyle::Body.font(),
                    palette.secondary,
                );
            });
        }
        ui.add_space(8.0);
    });
}

/// The number typed in the search, when it is a valid phone number that no
/// listed contact has: someone to message who is not in the contacts.
pub(super) fn typed_number(app: &App, contacts: &[String]) -> Option<String> {
    let phone = crate::util::international_phone_with_default(
        app.new_chat_search.trim(),
        app.home_region(),
    )?;
    let known = |id: &str| crate::model::phone_of(id) == Some(phone.as_str());
    (!contacts.iter().any(|id| known(id)) && !app.me.as_deref().is_some_and(known)).then_some(phone)
}

fn start_chat(app: &mut App, id: &str) {
    let name = app.display_name(id);
    app.actions.push(Action::StartChat {
        id: id.to_owned(),
        name,
        dismiss_dialog: true,
    });
}

/// The letter a name is listed under: its first letter, or `#`.
fn initial(name: &str) -> char {
    name.chars()
        .find(|c| !c.is_whitespace())
        .filter(|c| c.is_alphabetic())
        .map_or('#', |c| c.to_uppercase().next().unwrap_or(c))
}

/// Whether the pointer is over the list: then only the row under it is
/// lit, never the one with keyboard focus too.
pub(super) fn pointer_inside(ui: &egui::Ui) -> bool {
    ui.ctx()
        .pointer_hover_pos()
        .is_some_and(|pos| ui.clip_rect().contains(pos))
}

/// A clickable row, its card lit while hovered, or while focused with the
/// pointer away from the list. `paint` draws inside the card's padding.
pub(super) fn row(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    pointer: bool,
    paint: impl FnOnce(&egui::Ui, Rect),
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if ui.is_rect_visible(rect) {
        let card = Rect::from_min_max(rect.min + vec2(INSET, 0.0), rect.max - vec2(INSET, 0.0));
        if response.contains_pointer() || (response.has_focus() && !pointer) {
            ui.painter()
                .rect_filled(card, CornerRadius::same(CARD_RADIUS), palette.surface_hover);
        }
        paint(ui, card.shrink(PAD));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The photo's place at a row's start.
pub(super) fn photo(content: Rect) -> Rect {
    Rect::from_min_size(
        pos2(content.left(), content.center().y - AVATAR / 2.0),
        Vec2::splat(AVATAR),
    )
}

/// A row's name, and its detail under it, beside the photo.
pub(super) fn paint_lines(
    ui: &egui::Ui,
    palette: &Palette,
    content: Rect,
    name: &str,
    detail: Option<&str>,
    trailing: f32,
) {
    let left = content.left() + AVATAR + GAP;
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

/// New group and New contact: an icon in a round light plate where the
/// photo would be.
fn action_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    pointer: bool,
) -> egui::Response {
    row(ui, palette, label, pointer, |ui, content| {
        let plate = photo(content);
        ui.painter()
            .circle_filled(plate.center(), AVATAR / 2.0, palette.accent);
        theme::paint_icon(ui, icon, plate, 24.0, palette.on_accent);
        paint_lines(ui, palette, content, label, None, 0.0);
    })
}

pub(super) fn person_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    id: &str,
    name: &str,
    detail: Option<&str>,
    picture: Option<&std::path::Path>,
    pointer: bool,
) -> egui::Response {
    row(ui, palette, name, pointer, |ui, content| {
        widgets::paint_avatar(ui, palette, photo(content), name, id, picture);
        paint_lines(ui, palette, content, name, detail, 0.0);
    })
}

/// The letter over the contacts whose names start with it, in line with
/// their photos.
fn letter_row(ui: &mut egui::Ui, palette: &Palette, letter: char) {
    section_row(ui, palette, &letter.to_string());
}

/// A heading over the rows that follow it.
pub(super) fn section_row(ui: &mut egui::Ui, palette: &Palette, title: &str) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), LETTER_HEIGHT), Sense::hover());
    if ui.is_rect_visible(rect) {
        let line = widgets::line(
            ui,
            title,
            theme::TextStyle::LabelButton.font(),
            palette.secondary,
            rect.width(),
            1,
        );
        line.paint(
            ui,
            pos2(
                rect.left() + INSET + PAD,
                rect.bottom() - 12.0 - line.size().y,
            ),
            palette.secondary,
        );
    }
}

/// The room left for a step's list over its footer.
fn list_height(ui: &egui::Ui, footer: bool) -> f32 {
    (ui.available_height() - if footer { FOOTER } else { 0.0 }).max(ROW_HEIGHT)
}

/// The footer's button, centred in its band.
fn footer<R>(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), FOOTER),
        Layout::centered_and_justified(egui::Direction::LeftToRight),
        |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let width = widgets::SEND_DISC_SIZE;
                ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
                contents(ui)
            })
            .inner
        },
    )
    .inner
}

/// New group's first step: the people picked, the search and every
/// contact with a round check; the arrow goes on to the name.
fn members(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = crate::i18n::gettext(app.locale, "Add group members");
    header(app, ui, &title);
    let picked = app
        .new_group
        .as_ref()
        .map(|draft| draft.members.clone())
        .unwrap_or_default();
    // The chips give way before the list and Next do: in the shortest window
    // a long selection scrolls in a few rows, so the footer stays on screen.
    let chips_room = (ui.available_height() - ROW_HEIGHT - FOOTER - 76.0).clamp(36.0, 104.0);
    if !picked.is_empty() {
        inset(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("new-chat-panel-picked")
                .max_height(chips_room)
                .min_scrolled_height(0.0)
                .auto_shrink([false, true])
                .show(ui, |ui| super::new_group::chips(app, ui, &picked));
        });
        ui.add_space(12.0);
    }
    search(app, ui);
    // The saved-contact chips give way first: in the shortest window the
    // list keeps a row and Next stays on screen.
    if ui.available_height() >= FOOTER + 2.0 * ROW_HEIGHT + 44.0 {
        inset(ui, |ui| super::new_group::saved_chips(app, ui));
        ui.add_space(8.0);
    }
    let needle = crate::util::search_key(app.new_chat_search.trim());
    let mut contacts = super::dialogs::contact_choices(app, &needle);
    super::new_group::keep_saved(app, &mut contacts);
    let ready = app.new_group.as_ref().is_some_and(Draft::can_advance);
    egui::ScrollArea::vertical()
        .id_salt("new-chat-panel-members")
        .max_height(list_height(ui, true))
        .min_scrolled_height(0.0)
        .auto_shrink([false, false])
        .show_rows(ui, ROW_HEIGHT, contacts.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let pointer = pointer_inside(ui);
            for id in &contacts[range] {
                member_row(app, ui, id, picked.contains(id), pointer);
            }
        });
    if contacts.is_empty() {
        inset(ui, |ui| {
            ui.add_space(PAD);
            theme::text(
                ui,
                crate::i18n::gettext(app.locale, "No matching contacts"),
                theme::TextStyle::Body.font(),
                palette.secondary,
            );
        });
    }
    if ready {
        let next = crate::i18n::gettext(app.locale, "Next");
        if footer(ui, |ui| widgets::next_disc(ui, &palette, &next)).clicked() {
            app.actions.push(Action::NewGroupNext);
        }
    }
}

/// One contact with its round check. The row and the check both pick.
fn member_row(app: &mut App, ui: &mut egui::Ui, id: &str, picked: bool, pointer: bool) {
    let palette = app.palette;
    let name = app.display_name(id);
    let picture = app.avatar(id);
    let detail = crate::model::phone_of(id)
        .map(crate::util::phone)
        .filter(|phone| *phone != name);
    let mut toggled = false;
    let response = row(ui, &palette, &name, pointer, |ui, content| {
        widgets::paint_avatar(ui, &palette, photo(content), &name, id, picture.as_deref());
        let check = Rect::from_center_size(
            pos2(content.right() - 12.0, content.center().y),
            Vec2::splat(24.0),
        );
        toggled = widgets::round_check(ui, &palette, check, id, picked, true, &name);
        paint_lines(ui, &palette, content, &name, detail.as_deref(), 24.0 + GAP);
    });
    #[cfg(any(test, feature = "demo"))]
    ui.ctx()
        .data_mut(|data| data.insert_temp(super::new_group::member_row_id(id), response.rect));
    if response.clicked() || toggled {
        app.actions
            .push(Action::ToggleNewGroupMember(id.to_owned()));
    }
}

/// New group's second step: the photo, the name and who is in it; the
/// check creates the group.
fn naming(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let Some(draft) = app.new_group.clone() else {
        return;
    };
    let title = crate::i18n::gettext(app.locale, "New group");
    header(app, ui, &title);
    let ready = app.new_group.as_ref().is_some_and(Draft::can_create);
    let mut submitted = false;
    egui::ScrollArea::vertical()
        .id_salt("new-chat-panel-naming")
        .max_height(list_height(ui, true))
        .min_scrolled_height(0.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(24.0);
            group_photo(app, ui, &draft);
            ui.add_space(32.0);
            Frame::new()
                .inner_margin(Margin::symmetric((INSET + PAD) as i8, 0))
                .show(ui, |ui| {
                    submitted = name_field(app, ui, &draft);
                    ui.add_space(32.0);
                    let names: Vec<String> = draft
                        .members
                        .iter()
                        .map(|id| app.display_name(id))
                        .collect();
                    theme::text(
                        ui,
                        crate::i18n::ngettext(
                            app.locale,
                            "{count} member besides you",
                            "{count} members besides you",
                            names.len() as u32,
                        )
                        .replace("{count}", &names.len().to_string()),
                        theme::TextStyle::LabelButton.font(),
                        palette.text,
                    );
                    ui.add_space(4.0);
                    let list = widgets::line(
                        ui,
                        &names.join(", "),
                        theme::TextStyle::Body.font(),
                        palette.secondary,
                        ui.available_width(),
                        3,
                    );
                    let (spot, _) = ui.allocate_exact_size(list.size(), Sense::hover());
                    list.paint(ui, spot.min, palette.secondary);
                });
        });
    let create = crate::i18n::gettext(app.locale, "Create");
    let needs_name = crate::i18n::gettext(app.locale, "Enter a name for the group.");
    let clicked = footer(ui, |ui| {
        if draft.creating {
            theme::spinner(ui, 24.0, palette.accent)
                .on_hover_text(crate::i18n::gettext(app.locale, "Creating the group…"));
            false
        } else {
            ui.add_enabled_ui(ready, |ui| {
                widgets::confirm_button(ui, &palette, &create).on_disabled_hover_text(needs_name)
            })
            .inner
            .clicked()
        }
    });
    if (clicked || submitted) && ready {
        app.actions.push(Action::CreateGroup);
    }
}

/// The group's photo, large and centred: clicking it picks one. With a
/// photo picked, Remove photo under it.
fn group_photo(app: &mut App, ui: &mut egui::Ui, draft: &Draft) {
    let palette = app.palette;
    let add = crate::i18n::gettext(app.locale, "Add group photo");
    let change = crate::i18n::gettext(app.locale, "Change photo");
    ui.vertical_centered(|ui| {
        let label = if draft.picture.is_some() {
            &change
        } else {
            &add
        };
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(GROUP_PHOTO), Sense::click());
        theme::reveal_focus(&response);
        theme::focus_outline(ui, response.id, rect, GROUP_PHOTO / 2.0);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, !draft.creating, label.as_ref())
        });
        if ui.is_rect_visible(rect) {
            match draft.picture.as_deref() {
                Some(picture) => widgets::paint_avatar(
                    ui,
                    &palette,
                    rect,
                    draft.subject(),
                    PREVIEW_ID,
                    Some(picture),
                ),
                None => {
                    let fill = if response.hovered() {
                        palette.surface_active
                    } else {
                        palette.surface
                    };
                    ui.painter()
                        .circle_filled(rect.center(), GROUP_PHOTO / 2.0, fill);
                    let icon =
                        Rect::from_center_size(rect.center() - vec2(0.0, 16.0), Vec2::splat(32.0));
                    theme::paint_icon(ui, Icon::Camera, icon, 32.0, palette.secondary);
                    let line = widgets::line(
                        ui,
                        add.as_ref(),
                        theme::TextStyle::Body.font(),
                        palette.secondary,
                        GROUP_PHOTO - 2.0 * 24.0,
                        2,
                    );
                    line.paint(
                        ui,
                        pos2(rect.center().x - line.size().x / 2.0, icon.bottom() + 8.0),
                        palette.secondary,
                    );
                }
            }
        }
        if !draft.creating
            && response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(label.as_ref())
                .clicked()
        {
            app.actions.push(Action::PickNewGroupPicture);
        }
        if draft.picture.is_some() {
            ui.add_space(12.0);
            let remove = crate::i18n::gettext(app.locale, "Remove photo");
            let width = theme::soft_button_width(ui, &remove, true);
            ui.allocate_ui_with_layout(
                vec2(width, 40.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_enabled_ui(!draft.creating, |ui| {
                        if theme::soft_button(ui, &palette, Some(Icon::Trash), &remove, false)
                            .clicked()
                        {
                            app.actions.push(Action::RemoveNewGroupPicture);
                        }
                    });
                },
            );
        }
    });
}

/// The group's name on a line, with its count of characters at the end.
/// Returns whether Enter was pressed in it.
fn name_field(app: &mut App, ui: &mut egui::Ui, draft: &Draft) -> bool {
    let palette = app.palette;
    let hint = crate::i18n::gettext(app.locale, "Group name (required)");
    let mut name = draft.name.clone();
    let typed = name.chars().count();
    let counter = format!("{typed}/{}", crate::model::GROUP_NAME_LIMIT);
    let counter_line = widgets::line(
        ui,
        &counter,
        theme::TextStyle::Meta.font(),
        palette.dim,
        80.0,
        1,
    );
    let counter_width = counter_line.size().x + 8.0;
    let format = egui::TextFormat::simple(theme::TextStyle::BodyLarge.font(), palette.text);
    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| {
        crate::bidi::layout_field(ui, text.as_str(), &format)
    };
    let align = if crate::bidi::base_rtl(&name) {
        Align::RIGHT
    } else {
        Align::LEFT
    };
    let mut trailing = |ui: &mut egui::Ui| {
        theme::text(ui, &counter, theme::TextStyle::Meta.font(), palette.dim);
    };
    let response = ui
        .add_enabled_ui(!draft.creating, |ui| {
            widgets::line_field(
                ui,
                &palette,
                egui::TextEdit::singleline(&mut name)
                    .id(super::new_group::name_field_id())
                    .hint_text(
                        egui::RichText::new(hint.as_ref())
                            .color(palette.dim)
                            .font(theme::TextStyle::BodyLarge.font()),
                    )
                    .char_limit(crate::model::GROUP_NAME_LIMIT)
                    .align(egui::Align2([align, Align::TOP]))
                    .layouter(&mut layouter),
                theme::TextStyle::BodyLarge.font(),
                counter_width,
                Some(&mut trailing),
            )
        })
        .inner;
    if !draft.creating && (opened_now(ui.ctx()) || ui.memory(|memory| memory.focused().is_none())) {
        response.request_focus();
    }
    theme::reveal_focus_in(ui, &response);
    // A window that shrinks under the focused field would hide it: bring it
    // back into view once per size change, so scrolling stays free.
    let now = ui.ctx().content_rect().height().round() as i32;
    let seen = egui::Id::unique("new-group-name-window-height");
    let changed = ui.ctx().data_mut(|data| {
        let last = data.get_temp::<i32>(seen);
        data.insert_temp(seen, now);
        last != Some(now)
    });
    if changed && response.has_focus() && response.interact_rect != response.rect {
        response.scroll_to_me(Some(Align::Center));
    }
    let submitted = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    if let Some(edited) = app.new_group.as_mut() {
        edited.name = name;
    }
    submitted
}

/// New contact, from New chat: the dialog's form in the column, with Back
/// in its header instead of Cancel.
fn contact(app: &mut App, ui: &mut egui::Ui) {
    let title = crate::i18n::gettext(app.locale, "New contact");
    header(app, ui, &title);
    egui::ScrollArea::vertical()
        .id_salt("new-chat-panel-contact")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin {
                    left: (INSET + PAD) as i8,
                    right: (INSET + PAD) as i8,
                    top: 16,
                    bottom: 24,
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    super::dialogs::new_contact_showcase(app, ui, true);
                });
        });
}
