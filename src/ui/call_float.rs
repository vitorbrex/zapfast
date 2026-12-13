//! The small window a live call keeps above everything else once the main
//! window has been put away: minimized, or closed while ZapFast keeps
//! running in the background.
//!
//! It is a second viewport of the same app, so it reads the call from the
//! same state the call screen does and pushes the same [`Action`]s. What it
//! draws is the card of the call bar: the picture, who is on the call, how
//! long it has been up, the microphone and the hang up button. A double click
//! on what is left of the card puts the main window back on the call.
//!
//! The viewport is declared from the main window's `ui` pass, which eframe
//! keeps running while a child viewport is visible, even with the main window
//! hidden or minimized. A pass that runs no `ui` cannot declare it (see
//! `App::window_logic`).

use egui::{
    Align, CornerRadius, Layout, Margin, Sense, ViewportBuilder, ViewportCommand, ViewportId, vec2,
};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::Action;
use crate::theme::{self, Icon};
use crate::ui::call::{MINI_AVATAR, MINI_PILL_SIZE, mini_colors, pill_toward, status};
use crate::ui::widgets;

const NAME: &str = "zapfast-call-float";
/// The window opens at this size and may not shrink past the minimum.
pub const SIZE: [f32; 2] = [440.0, 72.0];
const MIN_SIZE: [f32; 2] = [400.0, 64.0];
/// The two ghost buttons at the right edge: back to the app, close the window.
/// Same click area and same axis as the round buttons.
const GHOST: f32 = 32.0;
const GHOST_ICON: f32 = 16.0;
const GAP: f32 = 8.0;
const PADDING: f32 = 12.0;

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
        return;
    }
    let builder = ViewportBuilder::default()
        .with_title("ZapFast")
        .with_inner_size(SIZE)
        .with_min_inner_size(MIN_SIZE)
        .with_always_on_top()
        .with_decorations(false)
        .with_resizable(true)
        .with_taskbar(false);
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
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    /// The card itself was double clicked, or the back button was.
    Back,
    /// The close button: the window goes, the call goes on.
    Close,
}

/// The main window comes back on the call.
fn restore_main(app: &mut App, ctx: &egui::Context) {
    app.call_float_open = false;
    app.actions.push(Action::ReturnToCall);
    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Visible(true));
    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
}

/// What the window holds. Drawn alone, so a capture or a test can show it
/// without a second window.
pub fn content(app: &mut App, ui: &mut egui::Ui) -> Outcome {
    let Some(call) = app.call.clone() else {
        return Outcome::Stay;
    };
    let palette = app.palette;
    let locale = app.locale;
    let peer = app.call_name();
    let picture = app.call_avatar();
    let live = call.phase.is_live();
    if call.phase == crate::calls::CallPhase::Active {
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
    egui::Frame::new()
        .inner_margin(Margin::same(PADDING as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.horizontal_centered(|ui| {
                widgets::avatar(
                    ui,
                    &palette,
                    &peer,
                    &call.chat,
                    MINI_AVATAR - 8.0,
                    picture.as_deref(),
                );
                // The buttons are placed first, from the right, so the name
                // gives way to them and never the other way round.
                let buttons = MINI_PILL_SIZE.x * 2.0 + GHOST * 2.0 + 1.0 + GAP * 5.0;
                let room = (ui.available_width() - buttons - GAP).max(0.0);
                ui.allocate_ui_with_layout(
                    vec2(room, MINI_AVATAR - 8.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&peer)
                                    .font(theme::TextStyle::TitleCard.font())
                                    .color(mini.text),
                            )
                            .truncate(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(status(locale, &call))
                                    .font(theme::TextStyle::LabelButton.font())
                                    .color(mini.muted),
                            )
                            .truncate(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    let tip = gettext(locale, "Close window (the call goes on)");
                    if ghost(ui, Icon::X, &tip, &mini, &palette) {
                        outcome = Outcome::Close;
                    }
                    let tip = gettext(locale, "Open the app");
                    if ghost(ui, Icon::Maximize, &tip, &mini, &palette) {
                        outcome = Outcome::Back;
                    }
                    // A thin rule keeps the window's own buttons apart from
                    // the call's.
                    let (rule, _) = ui.allocate_exact_size(vec2(1.0, 24.0), Sense::hover());
                    ui.painter()
                        .rect_filled(rule, CornerRadius::ZERO, mini.edge);
                    let tip = gettext(locale, "Hang up");
                    let colors = (palette.danger_fill, egui::Color32::WHITE);
                    let darker = egui::Color32::BLACK;
                    let hang_up = pill_toward(
                        ui,
                        MINI_PILL_SIZE,
                        Icon::PhoneOff,
                        colors,
                        darker,
                        &tip,
                        false,
                        live,
                    );
                    hover_ring(ui, &hang_up, mini.ring);
                    if hang_up.clicked() {
                        app.actions.push(Action::HangupCall);
                    }
                    let neutral = (mini.pill, mini.text);
                    let (icon, tip, colors) = if call.muted {
                        (
                            Icon::MicOff,
                            gettext(locale, "Unmute"),
                            (palette.danger_fill, egui::Color32::WHITE),
                        )
                    } else {
                        (Icon::Mic, gettext(locale, "Mute"), neutral)
                    };
                    let mute = pill_toward(
                        ui,
                        MINI_PILL_SIZE,
                        icon,
                        colors,
                        colors.1,
                        &tip,
                        false,
                        live,
                    );
                    hover_ring(ui, &mute, mini.ring);
                    if mute.clicked() {
                        app.actions.push(Action::SetCallMuted(!call.muted));
                    }
                });
            });
        });
    if background.hovered() && !ui.ctx().input(|i| i.pointer.any_down()) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    outcome
}

/// The ring a hovered button wears: the fill alone (the design system's hover
/// surfaces are soft) is not 3:1 against the card, the ring is.
fn hover_ring(ui: &egui::Ui, response: &egui::Response, ring: egui::Color32) {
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
/// system and its own cursor. No hover tip: the window is 72 px tall and a tip
/// would cover the buttons beside it; the name stays for assistive tools.
fn ghost(
    ui: &mut egui::Ui,
    icon: Icon,
    tooltip: &str,
    mini: &crate::ui::call::MiniColors,
    palette: &crate::theme::Palette,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(GHOST, GHOST), Sense::click());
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
        .rect_filled(rect, CornerRadius::same((GHOST / 2.0) as u8), fill);
    hover_ring(ui, &response, mini.ring);
    // Centred on the glyph's own centre, not on the box of the icon.
    icon.image(mini.text, GHOST_ICON).paint_at(
        ui,
        egui::Rect::from_center_size(rect.center(), vec2(GHOST_ICON, GHOST_ICON)),
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
