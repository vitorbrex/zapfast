//! The small window a live call keeps above everything else once the main
//! window has been put away: minimized, or closed while ZapFast keeps
//! running in the background. It also shows a call that rings while the main
//! window is away.
//!
//! It is a second viewport of the same app, so it reads the call from the
//! same state the call screen does and pushes the same [`Action`]s. It has two
//! forms (see [`Form`]):
//!
//! - the **window**, for a ringing call and for a call with the other side's
//!   video on: the state and length, the name, round controls, and a large
//!   rounded tile with the video, or the picture of who is on the call;
//! - the **bar**, for a call with audio only, and for any call the reader
//!   minimized: the small picture, who and how long, the microphone, the audio
//!   settings and the hang up button.
//!
//! The reader switches between them with the first of the three buttons at
//! the right edge; the other two open the app and close this window. A double
//! click on what is left of the card opens the app too.
//!
//! The viewport is declared from the main window's `ui` pass, which eframe
//! keeps running while a child viewport is visible, even with the main window
//! hidden or minimized. A pass that runs no `ui` cannot declare it (see
//! `App::window_logic`).

use egui::{
    Align, Color32, CornerRadius, Layout, Rect, Sense, UiBuilder, Vec2, ViewportBuilder,
    ViewportCommand, ViewportId, pos2, vec2,
};

use crate::app::App;
use crate::calls::{CallPhase, CallUpdate};
use crate::i18n::gettext;
use crate::model::Action;
use crate::theme::{self, Icon};
use crate::ui::call::{
    MiniColors, cover_uv, fit_inside, image_size, mini_colors, mirrored, pill_toward, status,
    status_color,
};
use crate::ui::widgets;

const NAME: &str = "zapfast-call-float";

/// The compact window: 480 by 200. The tile on the right is 176 wide, so the
/// controls and the name keep 256 beside it.
pub const WINDOW_SIZE: [f32; 2] = [480.0, 200.0];
/// The thin bar: 360 by 40.
pub const BAR_SIZE: [f32; 2] = [360.0, 40.0];

/// The gap to the screen's right edge, and to its bottom edge (which keeps
/// clear of the Windows taskbar).
const SCREEN_MARGIN: f32 = 24.0;
const SCREEN_MARGIN_BOTTOM: f32 = 64.0;
const WINDOW_PADDING: f32 = 16.0;
const TILE_WIDTH: f32 = 176.0;
const TILE_RADIUS: u8 = 14;
const TILE_AVATAR: f32 = 96.0;
/// The round control of the window, the hang up pill beside it, and the
/// answer and decline pills with their words.
const ROUND: f32 = 40.0;
const HANG_UP: Vec2 = vec2(56.0, 40.0);
const ANSWER: Vec2 = vec2(122.0, 40.0);
/// The three small buttons at the right edge: switch form, open the app,
/// close. Same click area and same axis as the round buttons.
const GHOST: f32 = 28.0;
const GHOST_ICON: f32 = 16.0;
const GHOST_GAP: f32 = 4.0;
const BAR_AVATAR: f32 = 28.0;
/// The bar's small buttons: a 26 px click area with a 14 px glyph, and the
/// hang up pill a little wider.
const TINY: f32 = 26.0;
const TINY_ICON: f32 = 14.0;
const BAR_HANG_UP: Vec2 = vec2(34.0, 26.0);
/// The padding at both ends of the bar: before the picture and after the last button.
pub const BAR_PADDING: f32 = 8.0;
const BAR_GAP: f32 = 4.0;
const GAP: f32 = 8.0;
const DOT: f32 = 8.0;

/// Which of the two shapes the floating window has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// The compact window: for a ringing call and for video.
    Window,
    /// The thin bar: for a call with audio only.
    Bar,
}

impl Form {
    /// The size of the native window for this form.
    pub fn size(self) -> [f32; 2] {
        match self {
            Form::Window => WINDOW_SIZE,
            Form::Bar => BAR_SIZE,
        }
    }
}

/// What the reader picked: the form they asked for, and the form the call
/// would have had on its own at that moment. The pick holds only while that
/// automatic form is still what it was; when the call changes what it wants
/// (video comes on, the call is answered), the call decides again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Choice {
    pub generation: u64,
    pub automatic: Form,
    pub pick: Form,
}

/// The form a call has on its own: the window for a ringing call, and for a
/// call the other side shows video on; the bar for audio only.
pub fn automatic(call: &CallUpdate) -> Form {
    if call.phase == CallPhase::Incoming || (call.video && call.remote_video) {
        Form::Window
    } else {
        Form::Bar
    }
}

/// The form the window has now. A ringing call is always the window: the
/// bar has no way to answer it.
pub fn form(call: &CallUpdate, choice: Option<Choice>) -> Form {
    let automatic = automatic(call);
    if call.phase == CallPhase::Incoming {
        return Form::Window;
    }
    match choice {
        Some(choice) if choice.generation == call.generation && choice.automatic == automatic => {
            choice.pick
        }
        _ => automatic,
    }
}

/// The form of the window for the call in `app`; the bar when there is none.
pub fn current_form(app: &App) -> Form {
    app.call
        .as_ref()
        .map_or(Form::Bar, |call| form(call, app.call_float_choice))
}

pub fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of(NAME)
}

/// Whether the floating window is up in this pass: a call that is live while
/// the main window is minimized, or was closed to the background.
pub fn wanted(app: &App, ctx: &egui::Context) -> bool {
    let live = app.call.as_ref().is_some_and(|call| call.phase.is_live());
    live && !app.call_float_dismissed
        && (app.call_float_open || ctx.input(|input| input.viewport().minimized) == Some(true))
}

/// Declares the floating window when it is wanted. Call it from the main
/// window's `ui` pass; a viewport that is not declared in a pass is closed.
pub fn show(app: &mut App, ctx: &egui::Context) {
    if !wanted(app, ctx) {
        app.call_float_sized_for = None;
        app.call_float_origin = None;
        return;
    }
    let size = current_form(app).size();
    // The bottom-right corner of the screen, clear of the taskbar: small and
    // out of the way, not centred. Chosen once, when the screen's size is
    // known, so dragging the window is not undone.
    if app.call_float_origin.is_none()
        && let Some(screen) = ctx.input(|input| input.viewport().monitor_size)
        && screen.x > size[0]
        && screen.y > size[1]
    {
        app.call_float_origin = Some(pos2(
            screen.x - size[0] - SCREEN_MARGIN,
            screen.y - size[1] - SCREEN_MARGIN_BOTTOM,
        ));
    }
    let mut builder = ViewportBuilder::default()
        .with_title("ZapFast")
        .with_inner_size(size)
        .with_always_on_top()
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false);
    if let Some(origin) = app.call_float_origin {
        builder = builder.with_position(origin);
    }
    ctx.show_viewport_immediate(viewport_id(), builder, |ui, _class| {
        // The window has no frame to close it by, and closing it from the
        // system (Alt+F4) must not end the call: it goes back to the main one.
        if ui.ctx().input(|input| input.viewport().close_requested()) {
            ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
        }
        match content(app, ui) {
            Outcome::Back => restore_main(app, ui.ctx()),
            Outcome::Close => {
                // Only this window goes: the call and the minimized main
                // window stay, and the call ends from the app.
                app.call_float_open = false;
                app.call_float_dismissed = true;
                // The main window declares this viewport: it needs a pass to
                // stop declaring it, or the window stays until the next input.
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
            Outcome::Stay => {}
        }
        // The window was made for one form; a switch resizes it once.
        let form = current_form(app);
        match app.call_float_sized_for {
            Some(sized) if sized != form => {
                let new = Vec2::from(form.size());
                // The bottom-right corner stays where it was, so a taller
                // window grows upward and never off the screen.
                if let Some(rect) = ui.ctx().input(|input| input.viewport().outer_rect) {
                    ui.ctx()
                        .send_viewport_cmd(ViewportCommand::OuterPosition(rect.max - new));
                }
                ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(new));
                ui.ctx().request_repaint();
                app.call_float_sized_for = Some(form);
            }
            None => app.call_float_sized_for = Some(form),
            Some(_) => {}
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    /// The card itself was double clicked, or the open button was.
    Back,
    /// The close button: the window goes, the call goes on.
    Close,
}

/// The main window comes back on the call.
fn restore_main(app: &mut App, ctx: &egui::Context) {
    app.call_float_open = false;
    // The reader chose the app: it stays, it does not go back to the tray.
    app.call_float_from_hidden = false;
    app.actions.push(Action::ReturnToCall);
    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Visible(true));
    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
}

/// Remembers what the reader asked for, against what the call would be on its own.
fn pick(app: &mut App, call: &CallUpdate, pick: Form) {
    app.call_float_choice = Some(Choice {
        generation: call.generation,
        automatic: automatic(call),
        pick,
    });
}

/// What the window holds. Drawn alone, so a capture or a test can show it
/// without a second window.
pub fn content(app: &mut App, ui: &mut egui::Ui) -> Outcome {
    let Some(call) = app.call.clone() else {
        return Outcome::Stay;
    };
    let palette = app.palette;
    let locale = app.locale;
    if call.phase == CallPhase::Active {
        // The length ticks once a second.
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
    }
    let mini = mini_colors(&palette);
    let full = ui.max_rect();
    ui.painter()
        .rect_filled(full, CornerRadius::ZERO, mini.fill);
    ui.painter().rect_stroke(
        full,
        CornerRadius::ZERO,
        egui::Stroke::new(1.0, mini.edge),
        egui::StrokeKind::Inside,
    );
    // The card's drag and double click are registered before the buttons are
    // drawn: the buttons drawn after it take their own clicks, and what is
    // left of the card moves the window or takes it back.
    let background = ui.interact(
        full,
        egui::Id::unique("zapfast-call-float-card"),
        Sense::click_and_drag(),
    );
    if background.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    let mut outcome = Outcome::Stay;
    if background.double_clicked() {
        outcome = Outcome::Back;
    }
    let label = gettext(locale, "Return to the call").into_owned();
    background.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), &label, background.id);

    let form = form(&call, app.call_float_choice);
    match form {
        Form::Window => window(app, ui, &call, &mini, full, &mut outcome),
        Form::Bar => bar(app, ui, &call, &mini, full, &mut outcome),
    }
    if background.hovered() && !ui.ctx().input(|i| i.pointer.any_down()) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    outcome
}

/// The three buttons at the right edge, in both forms: switch form, open the
/// app, close the window. Placed left to right.
fn edge_buttons(
    ui: &mut egui::Ui,
    app: &mut App,
    call: &CallUpdate,
    mini: &MiniColors,
    outcome: &mut Outcome,
) {
    let palette = app.palette;
    let locale = app.locale;
    let form = form(call, app.call_float_choice);
    let size = match form {
        Form::Window => (GHOST, GHOST_ICON),
        Form::Bar => (TINY, TINY_ICON),
    };
    // A ringing call has no bar to fold into.
    if call.phase != CallPhase::Incoming {
        let (icon, tip, to) = match form {
            Form::Window => (
                Icon::Minimize,
                gettext(locale, "Minimize to a bar"),
                Form::Bar,
            ),
            Form::Bar => (
                Icon::Maximize,
                gettext(locale, "Expand the call window"),
                Form::Window,
            ),
        };
        if ghost(ui, icon, &tip, mini, &palette, size) {
            pick(app, call, to);
        }
    }
    let tip = gettext(locale, "Open the app");
    if ghost(ui, Icon::ExternalLink, &tip, mini, &palette, size) {
        *outcome = Outcome::Back;
    }
    let tip = gettext(locale, "Close window (the call goes on)");
    if ghost(ui, Icon::X, &tip, mini, &palette, size) {
        *outcome = Outcome::Close;
    }
}

/// The compact window: state and length above, the name, the controls, and
/// the tile on the right.
fn window(
    app: &mut App,
    ui: &mut egui::Ui,
    call: &CallUpdate,
    mini: &MiniColors,
    full: Rect,
    outcome: &mut Outcome,
) {
    let palette = app.palette;
    let locale = app.locale;
    let live = call.phase.is_live();
    let inner = full.shrink(WINDOW_PADDING);
    let tile = Rect::from_min_max(pos2(inner.right() - TILE_WIDTH, inner.top()), inner.max);
    let left = Rect::from_min_max(
        inner.min,
        pos2(tile.left() - WINDOW_PADDING, inner.bottom()),
    );
    tile_content(app, ui, call, mini, tile);

    // Top row: the state or the length, and the buttons of the window.
    let buttons_width = GHOST * 3.0 + GHOST_GAP * 2.0;
    let row = Rect::from_min_size(left.min, vec2(left.width(), GHOST));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(row.right() - buttons_width, row.top()),
                row.max,
            ))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = GHOST_GAP;
            edge_buttons(ui, app, call, mini, outcome);
        },
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(Rect::from_min_max(
                row.min,
                pos2(row.right() - buttons_width - GAP, row.bottom()),
            ))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| status_line(ui, app, call, mini),
    );

    // The name, large.
    let name = Rect::from_min_size(
        pos2(left.left(), left.top() + GHOST + 10.0),
        vec2(left.width(), 32.0),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(name)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(app.call_name())
                        .font(theme::TextStyle::TitlePage.font())
                        .color(mini.text),
                )
                .truncate(),
            );
        },
    );

    // The controls, along the bottom.
    let controls = Rect::from_min_size(
        pos2(left.left(), left.bottom() - ROUND),
        vec2(left.width(), ROUND),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(controls)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            if call.phase == CallPhase::Incoming {
                let decline = gettext(locale, "Decline");
                let red = (palette.danger_fill, Color32::WHITE);
                if answer(ui, Icon::PhoneOff, &decline, red, Color32::BLACK, true).clicked() {
                    app.actions.push(Action::DeclineCall);
                }
                let accept = gettext(locale, "Accept");
                let green = (palette.accent, palette.on_accent);
                // Answering takes a few seconds; a second click would only ask again.
                let ready = !app.call_being_answered();
                if answer(ui, Icon::Phone, &accept, green, palette.on_accent, ready).clicked() {
                    app.actions.push(Action::AnswerCall);
                }
                return;
            }
            let hang_up = pill_toward(
                ui,
                HANG_UP,
                Icon::PhoneOff,
                (palette.danger_fill, Color32::WHITE),
                Color32::BLACK,
                &gettext(locale, "Hang up"),
                false,
                live,
            );
            hover_ring(ui, &hang_up, mini.ring);
            if hang_up.clicked() {
                app.actions.push(Action::HangupCall);
            }
            let (icon, tip, colors) = mute_look(call, mini, &palette, locale);
            let mute = round(ui, icon, colors, &tip, live);
            hover_ring(ui, &mute, mini.ring);
            if mute.clicked() {
                app.actions.push(Action::SetCallMuted(!call.muted));
            }
            if call.group.is_none() || call.video {
                let (icon, tip, colors) = if !call.video {
                    (
                        Icon::Video,
                        gettext(locale, "Start video"),
                        (mini.pill, mini.text),
                    )
                } else if call.camera_on {
                    (
                        Icon::Video,
                        gettext(locale, "Turn the camera off"),
                        (mini.pill, mini.text),
                    )
                } else {
                    (
                        Icon::VideoOff,
                        gettext(locale, "Turn the camera on"),
                        (palette.danger_fill, Color32::WHITE),
                    )
                };
                let camera = round(ui, icon, colors, &tip, call.phase.is_connected());
                hover_ring(ui, &camera, mini.ring);
                if camera.clicked() {
                    app.actions.push(Action::SetCallCamera(!call.camera_on));
                }
            }
            let tip = gettext(locale, "Audio settings");
            let audio = round(ui, Icon::Volume2, (mini.pill, mini.text), &tip, live);
            hover_ring(ui, &audio, mini.ring);
            if audio.clicked() {
                // The pickers live on the call screen: it opens with them up.
                app.call_devices_open = true;
                *outcome = Outcome::Back;
            }
        },
    );
}

/// The tile: the other side's video, or their picture on a flat surface.
/// Our own camera sits small in its corner while it is on.
fn tile_content(
    app: &mut App,
    ui: &mut egui::Ui,
    call: &CallUpdate,
    mini: &MiniColors,
    tile: Rect,
) {
    let palette = app.palette;
    let radius = CornerRadius::same(TILE_RADIUS);
    let remote = (call.video && call.remote_video)
        .then(|| app.call_remote_frame.clone())
        .flatten();
    if let Some(image) = remote {
        let texture = crate::ui::call::call_texture(
            ui,
            &mut app.call_remote_texture,
            "zapfast-call-remote",
            &image,
        );
        egui::Image::new((texture, tile.size()))
            .uv(cover_uv(image_size(&image), tile.size()))
            .corner_radius(radius)
            .paint_at(ui, tile);
    } else {
        ui.painter().rect_filled(tile, radius, mini.pill);
        let at = Rect::from_center_size(tile.center(), Vec2::splat(TILE_AVATAR));
        let picture = app.call_avatar();
        widgets::paint_avatar(
            ui,
            &palette,
            at,
            &app.call_name(),
            &call.chat,
            picture.as_deref(),
        );
    }
    if call.video
        && call.camera_on
        && let Some(image) = app.call_local_frame.clone()
    {
        let bounds = Rect::from_min_size(egui::Pos2::ZERO, vec2(72.0, 54.0));
        let size = fit_inside(bounds, image_size(&image)).size();
        let at = Rect::from_min_size(
            pos2(tile.right() - 8.0 - size.x, tile.bottom() - 8.0 - size.y),
            size,
        );
        let texture = crate::ui::call::call_texture(
            ui,
            &mut app.call_local_texture,
            "zapfast-call-local",
            &image,
        );
        egui::Image::new((texture, size))
            .uv(mirrored(crate::ui::call::WHOLE_PICTURE))
            .corner_radius(CornerRadius::same(8))
            .paint_at(ui, at);
        ui.painter().rect_stroke(
            at,
            CornerRadius::same(8),
            egui::Stroke::new(1.0, palette.outline),
            egui::StrokeKind::Outside,
        );
    }
}

/// The thin bar: the picture, who and how long, then the microphone, the
/// audio settings, the hang up and the three buttons of the window.
fn bar(
    app: &mut App,
    ui: &mut egui::Ui,
    call: &CallUpdate,
    mini: &MiniColors,
    full: Rect,
    outcome: &mut Outcome,
) {
    let palette = app.palette;
    let locale = app.locale;
    let live = call.phase.is_live();
    let peer = app.call_name();
    let picture = app.call_avatar();
    let (left, cluster) = bar_slots(full);
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(left)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(BAR_GAP, BAR_GAP);
            widgets::avatar(
                ui,
                &palette,
                &peer,
                &call.chat,
                BAR_AVATAR,
                picture.as_deref(),
            );
            ui.add_space(4.0);
            status_line(ui, app, call, mini);
        },
    );
    // The buttons sit in a box of their own, flush with the right padding, so
    // the bar never ends in an empty block.
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(cluster)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(BAR_GAP, BAR_GAP);
            {
                let (icon, tip, colors) = mute_look(call, mini, &palette, locale);
                if tiny(ui, mini, Vec2::splat(TINY), icon, colors, &tip, live).clicked() {
                    app.actions.push(Action::SetCallMuted(!call.muted));
                }
                let tip = gettext(locale, "Audio settings");
                let neutral = (mini.pill, mini.text);
                if tiny(
                    ui,
                    mini,
                    Vec2::splat(TINY),
                    Icon::Volume2,
                    neutral,
                    &tip,
                    live,
                )
                .clicked()
                {
                    app.call_devices_open = true;
                    *outcome = Outcome::Back;
                }
                let tip = gettext(locale, "Hang up");
                let red = (palette.danger_fill, Color32::WHITE);
                if tiny(ui, mini, BAR_HANG_UP, Icon::PhoneOff, red, &tip, live).clicked() {
                    app.actions.push(Action::HangupCall);
                }
                // A thin rule keeps the window's own buttons apart from the
                // call's.
                let (rule, _) = ui.allocate_exact_size(vec2(1.0, 16.0), Sense::hover());
                ui.painter()
                    .rect_filled(rule, CornerRadius::ZERO, mini.edge);
                edge_buttons(ui, app, call, mini, outcome);
            }
        },
    );
}

/// Width of the box of buttons of the bar: five small buttons, the wider
/// hang up and the rule, with an equal gap between neighbours.
const BAR_CLUSTER: f32 = TINY * 5.0 + BAR_HANG_UP.x + 1.0 + BAR_GAP * 6.0;

/// The two boxes of the bar: the picture and the length on the left, the
/// buttons on the right. Both start and end at the same padding.
pub(crate) fn bar_slots(full: Rect) -> (Rect, Rect) {
    let inner = Rect::from_min_max(
        pos2(full.left() + BAR_PADDING, full.top()),
        pos2(full.right() - BAR_PADDING, full.bottom()),
    );
    let cluster = Rect::from_min_max(pos2(inner.right() - BAR_CLUSTER, inner.top()), inner.max);
    let left = Rect::from_min_max(inner.min, pos2(cluster.left() - BAR_GAP, inner.bottom()));
    (left, cluster)
}

/// One small pill of the bar, with the same hover ring as the rest.
fn tiny(
    ui: &mut egui::Ui,
    mini: &MiniColors,
    size: Vec2,
    icon: Icon,
    (fill, tint): (Color32, Color32),
    tooltip: &str,
    enabled: bool,
) -> egui::Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    let toward = if fill == mini.pill {
        mini.text
    } else {
        Color32::BLACK
    };
    let fill = if !enabled {
        fill.gamma_multiply(0.6)
    } else if response.is_pointer_button_down_on() {
        theme::blend(fill, toward, 0.24)
    } else if response.hovered() {
        theme::blend(fill, toward, 0.12)
    } else {
        fill
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same((size.y / 2.0) as u8), fill);
    hover_ring(ui, &response, mini.ring);
    icon.image(tint, TINY_ICON).paint_at(
        ui,
        Rect::from_center_size(rect.center(), Vec2::splat(TINY_ICON)),
    );
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// The state of the call, or its length with a dot before it once it is up.
fn status_line(ui: &mut egui::Ui, app: &App, call: &CallUpdate, mini: &MiniColors) {
    ui.spacing_mut().item_spacing.x = 8.0;
    let color = status_color(call, &app.palette);
    if call.phase == CallPhase::Active {
        let (dot, _) = ui.allocate_exact_size(Vec2::splat(DOT), Sense::hover());
        ui.painter().circle_filled(dot.center(), DOT / 2.0, color);
    }
    ui.add(
        egui::Label::new(
            egui::RichText::new(status(app.locale, call))
                .font(theme::TextStyle::LabelButton.font())
                .color(if call.phase == CallPhase::Active {
                    mini.text
                } else {
                    mini.muted
                }),
        )
        .truncate(),
    );
}

/// How the microphone control looks: red while the microphone is off.
fn mute_look(
    call: &CallUpdate,
    mini: &MiniColors,
    palette: &theme::Palette,
    locale: crate::i18n::Locale,
) -> (Icon, String, (Color32, Color32)) {
    if call.muted {
        (
            Icon::MicOff,
            gettext(locale, "Unmute").into_owned(),
            (palette.danger_fill, Color32::WHITE),
        )
    } else {
        (
            Icon::Mic,
            gettext(locale, "Mute").into_owned(),
            (mini.pill, mini.text),
        )
    }
}

/// One round control of the window: no hover tip (the window is short and a
/// tip would cover its neighbours); the name stays for assistive tools.
fn round(
    ui: &mut egui::Ui,
    icon: Icon,
    colors: (Color32, Color32),
    tooltip: &str,
    enabled: bool,
) -> egui::Response {
    pill_toward(
        ui,
        Vec2::splat(ROUND),
        icon,
        colors,
        colors.1,
        tooltip,
        false,
        enabled,
    )
}

/// A pill with its word beside the icon: answer and decline.
fn answer(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    (fill, tint): (Color32, Color32),
    toward: Color32,
    enabled: bool,
) -> egui::Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(ANSWER, sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), label, response.id);
    let fill = if !enabled {
        fill.gamma_multiply(0.6)
    } else if response.is_pointer_button_down_on() {
        theme::blend(fill, toward, 0.24)
    } else if response.hovered() {
        theme::blend(fill, toward, 0.12)
    } else {
        fill
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same((ANSWER.y / 2.0) as u8), fill);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), theme::TextStyle::LabelButton.font(), tint);
    let icon_size = 18.0;
    let width = icon_size + 8.0 + galley.size().x;
    let left = rect.center().x - width / 2.0;
    icon.image(tint, icon_size).paint_at(
        ui,
        Rect::from_center_size(
            pos2(left + icon_size / 2.0, rect.center().y),
            Vec2::splat(icon_size),
        ),
    );
    ui.painter().galley(
        pos2(
            left + icon_size + 8.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        tint,
    );
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// The ring a hovered button wears: the fill alone (the design system's hover
/// surfaces are soft) is not 3:1 against the card, the ring is.
fn hover_ring(ui: &egui::Ui, response: &egui::Response, ring: Color32) {
    if response.hovered() || response.is_pointer_button_down_on() {
        let radius = (response.rect.height() / 2.0) as u8;
        ui.painter().rect_stroke(
            response.rect,
            CornerRadius::same(radius),
            egui::Stroke::new(1.5, ring),
            egui::StrokeKind::Inside,
        );
    }
}

/// A ghost button: no fill at rest, the hover and pressed fills of the design
/// system and its own cursor. No hover tip: the bar is 56 px tall and a tip
/// would cover the buttons beside it; the name stays for assistive tools.
fn ghost(
    ui: &mut egui::Ui,
    icon: Icon,
    tooltip: &str,
    mini: &MiniColors,
    palette: &theme::Palette,
    (side, glyph): (f32, f32),
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tooltip));
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    let fill = if response.is_pointer_button_down_on() {
        palette.surface_active
    } else if response.hovered() {
        palette.surface_hover
    } else {
        mini.fill
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same((side / 2.0) as u8), fill);
    hover_ring(ui, &response, mini.ring);
    // Centred on the glyph's own centre, not on the box of the icon.
    icon.image(mini.text, glyph).paint_at(
        ui,
        Rect::from_center_size(rect.center(), vec2(glyph, glyph)),
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
