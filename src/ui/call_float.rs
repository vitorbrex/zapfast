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
use crate::ui::call::{MINI_AVATAR, MINI_PILL_SIZE, mini_colors, pill, status};
use crate::ui::widgets;

const NAME: &str = "zapfast-call-float";
/// The window opens at this size and may not shrink past the minimum.
pub const SIZE: [f32; 2] = [320.0, 72.0];
const MIN_SIZE: [f32; 2] = [280.0, 64.0];
const PADDING: f32 = 12.0;

pub fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of(NAME)
}

/// Whether the floating window is up in this pass: a call that is live while
/// the main window is minimized, or was closed to the background.
pub fn wanted(app: &App, ctx: &egui::Context) -> bool {
    let live = app.call.as_ref().is_some_and(|call| call.phase.is_live());
    live && (app.call_float_open || ctx.input(|input| input.viewport().minimized) == Some(true))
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
        if content(app, ui) == Outcome::Back {
            restore_main(app, ui.ctx());
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    /// The card itself was double clicked.
    Back,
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
                // The pills are placed first, from the right, so the name
                // gives way to them and never the other way round.
                let pills = MINI_PILL_SIZE.x * 2.0 + ui.spacing().item_spacing.x;
                let room = (ui.available_width() - pills - ui.spacing().item_spacing.x).max(0.0);
                ui.allocate_ui_with_layout(
                    vec2(room, MINI_AVATAR - 8.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&peer)
                                    .font(theme::semibold(15.0))
                                    .color(mini.text),
                            )
                            .truncate(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(status(locale, &call))
                                    .font(theme::medium(13.0))
                                    .color(mini.muted),
                            )
                            .truncate(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let tip = gettext(locale, "Hang up");
                    let colors = (palette.danger_fill, egui::Color32::WHITE);
                    if pill(ui, MINI_PILL_SIZE, Icon::PhoneOff, colors, &tip, live).clicked() {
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
                    if pill(ui, MINI_PILL_SIZE, icon, colors, &tip, live).clicked() {
                        app.actions.push(Action::SetCallMuted(!call.muted));
                    }
                });
            });
        });
    if background.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    outcome
}
