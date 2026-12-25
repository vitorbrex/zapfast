//! The loading screen: the app's mark, what is happening, a thin progress
//! line and the encryption note on the window's flat colour, while the first
//! chats arrive.

use egui::{Align2, CornerRadius, Frame, Pos2, Rect, Vec2};

use crate::app::App;
use crate::backend::LinkStatus;
use crate::model::{Action, Dialog};
use crate::theme::{self, Icon, TextStyle};

/// The mark's side.
const MARK: f32 = 64.0;
/// The progress line's width and thickness.
const BAR_WIDTH: f32 = 200.0;
const BAR_HEIGHT: f32 = 4.0;
/// Space under the mark, and between the text, the line and the note.
const MARK_GAP: f32 = 24.0;
const TEXT_GAP: f32 = 16.0;
/// The footer's distance from the bottom, and the least space above it.
const FOOTER_MARGIN: f32 = 32.0;
/// How far the column rises as it fades in, and how long that takes.
const RISE: f32 = 8.0;
const ENTRANCE: f64 = 0.32;
/// One sweep of the line while how far it has got is unknown.
const SWEEP: f64 = 1.6;
/// The share of the line the sweeping segment covers.
const SEGMENT: f32 = 0.4;
/// How long the line takes to reach a new percentage.
const STEP: f64 = 0.24;

/// Whether the window shows the loading screen: nothing to list yet while
/// the link starts, connects or brings the history in. An account being
/// added keeps the linking card, which can cancel it.
pub fn visible(app: &App) -> bool {
    !app.adding_account
        && app.chats.is_empty()
        && match app.link {
            LinkStatus::Starting | LinkStatus::Connecting => true,
            LinkStatus::Connected => app.syncing,
            _ => false,
        }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let downloading = matches!(app.link, LinkStatus::Connected);
    let label = match app.sync_percent.filter(|_| downloading) {
        Some(percent) => crate::i18n::gettext(app.locale, "Loading your chats [{percent}%]")
            .replace("{percent}", &percent.min(100).to_string()),
        None if downloading => crate::i18n::gettext(app.locale, "Loading your chats…").into_owned(),
        None => crate::i18n::gettext(app.locale, "Connecting to WhatsApp…").into_owned(),
    };
    let fraction = app
        .sync_percent
        .filter(|_| downloading)
        .map(|percent| percent.min(100) as f32 / 100.0);
    egui::CentralPanel::default()
        .frame(Frame::new().fill(palette.window))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let now = ui.input(|input| input.time);
            let id = egui::Id::unique("loading-screen");
            let started = ui
                .ctx()
                .data_mut(|data| *data.get_temp_mut_or_insert_with(id, || now));
            let entrance = ease_out(((now - started) / ENTRANCE).clamp(0.0, 1.0) as f32);
            ui.multiply_opacity(entrance);
            let floor = if downloading {
                footer(app, ui, rect)
            } else {
                rect.bottom()
            };

            let column = (rect.width() - 32.0).max(0.0);
            let bar_width = BAR_WIDTH.min(rect.width() - 64.0).max(0.0);
            let text =
                ui.painter()
                    .layout(label, TextStyle::BodyLarge.font(), palette.text, column);
            let note = ui.painter().layout_no_wrap(
                crate::i18n::gettext(app.locale, "End-to-end encrypted").into_owned(),
                TextStyle::Secondary.font(),
                palette.secondary,
            );
            let height =
                MARK + MARK_GAP + text.size().y + TEXT_GAP + BAR_HEIGHT + TEXT_GAP + note.size().y;
            // Centred in the window, and clear of the footer in a short one.
            let top = (rect.center().y - height / 2.0)
                .min(floor - FOOTER_MARGIN - height)
                .max(rect.top())
                + RISE * (1.0 - entrance);
            let middle = rect.center().x;

            theme::mark(ui, Pos2::new(middle, top + MARK / 2.0), MARK);
            let painter = ui.painter();
            let at = Pos2::new(middle, top + MARK + MARK_GAP);
            let line_top = at.y + text.size().y + TEXT_GAP;
            painter.galley(
                Align2::CENTER_TOP.anchor_size(at, text.size()).min,
                text,
                palette.text,
            );

            let track = Rect::from_min_size(
                Pos2::new(middle - bar_width / 2.0, line_top),
                Vec2::new(bar_width, BAR_HEIGHT),
            );
            let radius = CornerRadius::same((BAR_HEIGHT / 2.0) as u8);
            painter.rect_filled(track, radius, palette.outline);
            let fill = palette.text;
            let mut animating = entrance < 1.0;
            match fraction {
                Some(fraction) => {
                    let (shown, moving) = step_towards(ui.ctx(), id.with("step"), fraction, now);
                    animating |= moving;
                    let mut done = track;
                    done.set_width(track.width() * shown);
                    painter.rect_filled(done, radius, fill);
                }
                None => {
                    let phase = ease_in_out(((now % SWEEP) / SWEEP) as f32);
                    let segment = track.width() * SEGMENT;
                    let left = track.left() - segment + (track.width() + segment) * phase;
                    let sweep = Rect::from_min_size(
                        Pos2::new(left, track.top()),
                        Vec2::new(segment, BAR_HEIGHT),
                    );
                    painter
                        .with_clip_rect(track)
                        .rect_filled(sweep, radius, fill);
                    animating = true;
                }
            }

            let icon = 16.0;
            let width = icon + 4.0 + note.size().x;
            let left = middle - width / 2.0;
            let center_y = track.bottom() + TEXT_GAP + note.size().y / 2.0;
            theme::paint_icon(
                ui,
                Icon::Lock,
                Rect::from_center_size(Pos2::new(left + icon / 2.0, center_y), Vec2::splat(icon)),
                icon,
                palette.secondary,
            );
            ui.painter().galley(
                Pos2::new(left + icon + 4.0, center_y - note.size().y / 2.0),
                note,
                palette.secondary,
            );
            if animating {
                ui.ctx().request_repaint();
            }
        });
}

/// The way out and the reason to wait, while the history downloads. Returns
/// where the footer starts.
fn footer(app: &mut App, ui: &mut egui::Ui, rect: Rect) -> f32 {
    let palette = app.palette;
    let mut footer = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(16.0, FOOTER_MARGIN)))
            .layout(egui::Layout::bottom_up(egui::Align::Center)),
    );
    footer.spacing_mut().item_spacing.y = 0.0;
    theme::paragraph(
        &mut footer,
        crate::i18n::gettext(
            app.locale,
            "Keep ZapFast open. Your messages are being downloaded.",
        ),
        TextStyle::Secondary.font(),
        palette.secondary,
    );
    footer.add_space(16.0);
    let backing = footer.painter().add(egui::Shape::Noop);
    let label = crate::i18n::gettext(app.locale, "Log out");
    let response = crate::ui::widgets::text_pill(&mut footer, &palette, &label, false);
    if !response.hovered() {
        footer.painter().set(
            backing,
            egui::Shape::Rect(egui::epaint::RectShape::new(
                response.rect,
                response.rect.height() / 2.0,
                palette.surface,
                egui::Stroke::new(1.0, theme::blend(palette.outline, palette.secondary, 0.35)),
                egui::StrokeKind::Inside,
            )),
        );
    }
    if response.clicked() {
        app.actions.push(Action::ShowDialog(Dialog::ConfirmUnlink));
    }
    response.rect.top()
}

/// Moves the shown share towards `target` over `STEP` seconds, easing out;
/// returns the share to draw and whether it is still moving.
fn step_towards(ctx: &egui::Context, id: egui::Id, target: f32, now: f64) -> (f32, bool) {
    // (where it started, where it goes, when it started)
    let (from, to, since) =
        ctx.data_mut(|data| *data.get_temp_mut_or_insert_with(id, || (target, target, now)));
    let t = ((now - since) / STEP).clamp(0.0, 1.0) as f32;
    let shown = from + (to - from) * ease_out(t);
    if (target - to).abs() > f32::EPSILON {
        ctx.data_mut(|data| data.insert_temp(id, (shown, target, now)));
        return (shown, true);
    }
    (shown, t < 1.0)
}

/// Cubic ease-out: fast start, gentle stop.
fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Cubic ease-in-out: gentle at both ends.
fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_starts_at_zero_and_ends_at_one() {
        for ease in [ease_out, ease_in_out] {
            assert_eq!(ease(0.0), 0.0);
            assert!((ease(1.0) - 1.0).abs() < f32::EPSILON);
        }
        assert!((ease_in_out(0.5) - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn an_account_being_added_keeps_the_linking_card() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _events) = App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        );
        app.chats.clear();
        app.link = LinkStatus::Starting;
        assert!(visible(&app));
        app.adding_account = true;
        assert!(!visible(&app));
    }
}
