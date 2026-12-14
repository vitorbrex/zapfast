use egui::{Align, CornerRadius, Frame, Layout, Margin, Stroke};

use super::{dialogs, widgets};
use crate::app::App;
use crate::model::Action;
use crate::theme::{self, Icon};
use crate::updates::DownloadState;

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.show_update {
        return;
    }
    let Some(release) = app.update.clone() else {
        app.actions.push(Action::CloseUpdate);
        return;
    };
    let palette = app.palette;
    let locale = app.locale;
    // The design system's dialog card, as every other dialog wears it.
    let frame = Frame::new()
        .fill(palette.overlay)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(dialogs::SHOWCASE_DIALOG_RADIUS))
        .inner_margin(Margin::same(dialogs::SHOWCASE_DIALOG_MARGIN as i8))
        .shadow(egui::epaint::Shadow::NONE);
    let frame_sides = frame.inner_margin.sum().x;
    let mut close = false;
    let response = egui::Modal::new(egui::Id::unique("zapfast-update"))
        .frame(frame)
        .backdrop_color(palette.shadow)
        .show(ctx, |ui| {
            let room =
                (ctx.content_rect().width() - 2.0 * dialogs::WINDOW_GAP - frame_sides).max(160.0);
            ui.set_width(dialogs::SHOWCASE_CLEAR_WIDTH.min(room));
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.horizontal(|ui| {
                theme::text(
                    ui,
                    crate::i18n::gettext(locale, "Update ZapFast"),
                    theme::TextStyle::TitleDialog.font(),
                    palette.text,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close |= theme::icon_button(
                        ui,
                        Icon::X,
                        16.0,
                        palette.secondary,
                        palette.text,
                        &crate::i18n::gettext(locale, "Close update"),
                    )
                    .clicked();
                });
            });
            ui.add_space(16.0);
            versions(ui, &palette, env!("CARGO_PKG_VERSION"), &release.version);
            // The body, if the state has one, sits 16 below the versions.
            let body = match &app.update_download {
                DownloadState::Downloading { .. }
                | DownloadState::Ready(_)
                | DownloadState::Installing => true,
                other => {
                    matches!(other, DownloadState::Failed(_))
                        || !matches!(app.update_support, Some(Ok(_)))
                }
            };
            if body {
                ui.add_space(16.0);
            }
            // The main button, and whether the release link is the main one.
            let mut action = None;
            let mut link_is_main = false;
            match &app.update_download {
                DownloadState::Downloading { received, total } => {
                    let checking = *total > 0 && received == total;
                    theme::text(
                        ui,
                        if checking {
                            crate::i18n::gettext(locale, "Checking download…")
                        } else {
                            crate::i18n::gettext(locale, "Downloading update…")
                        },
                        theme::TextStyle::LabelButton.font(),
                        palette.text,
                    );
                    ui.add_space(8.0);
                    if *total > 0 {
                        ui.add(
                            egui::ProgressBar::new(*received as f32 / *total as f32)
                                .fill(palette.accent)
                                .desired_height(8.0),
                        );
                        ui.add_space(8.0);
                        let progress_text = crate::i18n::gettext(locale, "{received} of {total} MB")
                            .replace(
                                "{received}",
                                &format!("{:.1}", *received as f64 / 1_000_000.0),
                            )
                            .replace("{total}", &format!("{:.1}", *total as f64 / 1_000_000.0));
                        theme::text(
                            ui,
                            progress_text,
                            theme::TextStyle::Meta.font(),
                            palette.secondary,
                        );
                    } else {
                        theme::spinner(ui, 16.0, palette.accent);
                    }
                }
                DownloadState::Ready(_) => {
                    status(ui, Icon::Check, palette.brand());
                    ui.add_space(8.0);
                    message(
                        ui,
                        &crate::i18n::gettext(locale, "Ready to install"),
                        theme::TextStyle::BodyStrong.font(),
                        palette.text,
                    );
                    ui.add_space(8.0);
                    message(
                        ui,
                        &crate::i18n::gettext(
                            locale,
                            "Finish any unsent messages or recordings before restarting. ZapFast will briefly disconnect, then reconnect automatically.",
                        ),
                        theme::TextStyle::Body.font(),
                        palette.secondary,
                    );
                    action = Some((
                        crate::i18n::gettext(locale, "Restart to update"),
                        Action::InstallUpdate,
                    ));
                }
                DownloadState::Installing => {
                    ui.horizontal(|ui| {
                        theme::spinner(ui, 16.0, palette.accent);
                        theme::text(
                            ui,
                            crate::i18n::gettext(locale, "Preparing to restart…"),
                            theme::TextStyle::Body.font(),
                            palette.text,
                        );
                    });
                }
                // Idle, failed, or a state this build does not know.
                _ => {
                    if let DownloadState::Failed(error) = &app.update_download {
                        status(ui, Icon::Info, palette.danger);
                        ui.add_space(8.0);
                        message(ui, error, theme::TextStyle::Body.font(), palette.danger);
                    }
                    match &app.update_support {
                        None => {
                            theme::spinner(ui, 16.0, palette.accent);
                        }
                        Some(Err(reason)) => {
                            message(ui, reason, theme::TextStyle::Body.font(), palette.secondary);
                            link_is_main = true;
                        }
                        Some(Ok(_)) => {
                            action = Some((
                                if matches!(app.update_download, DownloadState::Failed(_)) {
                                    crate::i18n::gettext(locale, "Retry download")
                                } else {
                                    crate::i18n::gettext(locale, "Download update")
                                },
                                Action::DownloadUpdate,
                            ));
                        }
                    }
                }
            }
            ui.add_space(32.0);
            let notes = crate::i18n::gettext(locale, "Release notes");
            let github = crate::i18n::gettext(locale, "Download from GitHub");
            let (cancel, confirm) = if link_is_main {
                (
                    None,
                    Some((github.as_ref(), widgets::FooterAction::Primary)),
                )
            } else {
                (
                    Some(notes.as_ref()),
                    action
                        .as_ref()
                        .map(|(label, _)| (label.as_ref(), widgets::FooterAction::Primary)),
                )
            };
            let press = widgets::dialog_footer(ui, &palette, cancel, confirm, true);
            if press.cancel || (press.confirm && link_is_main) {
                app.actions.push(Action::OpenUrl(release.url.clone()));
            } else if press.confirm
                && let Some((_, action)) = action
            {
                app.actions.push(action);
            }
        });
    if close || response.should_close() {
        app.actions.push(Action::CloseUpdate);
    }
}

/// Height of a version chip, as the filter chips'.
const VERSION_CHIP_HEIGHT: f32 = 32.0;
/// Room either side of a version's text.
const VERSION_CHIP_PAD: f32 = 16.0;
/// Gap between a chip and the chevron.
const VERSION_GAP: f32 = 8.0;

/// Current version, a chevron, then the new version: two chips of one size
/// and one type style. Only colour sets the new one apart (brand green on a
/// soft green fill, readable at 4.5:1); the current one is quiet.
fn versions(ui: &mut egui::Ui, palette: &theme::Palette, current: &str, new: &str) {
    let fill = palette.overlay.lerp_to_gamma(palette.brand(), 0.18);
    let ink = theme::readable_on(fill, palette.brand(), palette.text, 4.5);
    let chip = |ui: &mut egui::Ui, label: &str, fill: egui::Color32, ink: egui::Color32| {
        let galley =
            ui.painter()
                .layout_no_wrap(label.to_owned(), theme::TextStyle::BodyStrong.font(), ink);
        let size = egui::vec2(
            galley.size().x + 2.0 * VERSION_CHIP_PAD,
            VERSION_CHIP_HEIGHT,
        );
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::from(rect.height() / 2.0), fill);
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, ink);
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        chip(ui, current, palette.surface_active, palette.secondary);
        ui.add_space(VERSION_GAP);
        let (slot, _) =
            ui.allocate_exact_size(egui::vec2(20.0, VERSION_CHIP_HEIGHT), egui::Sense::hover());
        theme::paint_icon(ui, Icon::ChevronRight, slot, 20.0, palette.secondary);
        ui.add_space(VERSION_GAP);
        chip(ui, new, fill, ink);
    });
}

/// A state icon above a state message, so a state is never told by colour alone.
fn status(ui: &mut egui::Ui, icon: Icon, color: egui::Color32) {
    theme::icon(ui, icon, 20.0, color);
}

fn message(ui: &mut egui::Ui, text: &str, font: egui::FontId, color: egui::Color32) {
    let line = super::widgets::line(ui, text, font, color, ui.available_width(), usize::MAX);
    let (rect, _) = ui.allocate_exact_size(line.size(), egui::Sense::hover());
    line.paint(ui, rect.min, color);
}
