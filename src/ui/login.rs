//! Phone linking with a QR code or pairing code.

use egui::{Align, CornerRadius, Frame, Layout, Margin, Rect, Stroke, Vec2, pos2};

use crate::app::App;
use crate::backend::LinkStatus;
use crate::model::{Action, Dialog};
use crate::qr::Qr;
use crate::theme::{self, Icon};

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if let LinkStatus::Unlinked {
        qr: Some(code),
        pair_code: None,
        pairing_phone: None,
    } = app.link.clone()
    {
        showcase(app, ui, &code);
        return;
    }
    show_card(app, ui);
}

/// The compact centred card, for every state but a QR code in a window wide
/// and tall enough for the sign-in card.
fn show_card(app: &mut App, ui: &mut egui::Ui) {
    card(
        app,
        ui,
        "login",
        &crate::i18n::gettext(app.locale, "A native WhatsApp client."),
        body,
    );
}

/// The centred card of the linking and lock screens: the logo, the name,
/// a line under it, and `body`.
pub(super) fn card(
    app: &mut App,
    ui: &mut egui::Ui,
    salt: &str,
    tagline: &str,
    body: impl FnOnce(&mut App, &mut egui::Ui),
) {
    let palette = app.palette;
    egui::CentralPanel::default()
        .frame(Frame::new().fill(backdrop(&palette)))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let card_width = (460.0_f32.min(rect.width() - 24.0)).max(0.0);
            // Center the card using its previous height. Its content determines
            // the next frame's height.
            let height_id = ui.scope_id().with(format!("{salt}-card-height"));
            let known_height = ui
                .ctx()
                .data(|data| data.get_temp::<f32>(height_id))
                .unwrap_or(560.0);
            let card_height = (known_height.min(rect.height() - 24.0)).max(0.0);
            let card =
                egui::Rect::from_center_size(rect.center(), Vec2::new(card_width, card_height));
            let mut card_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(card)
                    .layout(Layout::top_down(Align::Center)),
            );
            let shown = Frame::new()
                .fill(palette.overlay)
                .corner_radius(CornerRadius::same(theme::RADIUS))
                .inner_margin(Margin::same(32))
                .show(&mut card_ui, |ui| {
                    ui.set_width((card_width - 64.0).max(0.0));
                    ui.spacing_mut().item_spacing.y = 8.0;
                    theme::wordmark(ui, &palette, 32.0);
                    ui.add_space(8.0);
                    theme::text(
                        ui,
                        tagline,
                        theme::TextStyle::Body.font(),
                        palette.secondary,
                    );
                    ui.add_space(16.0);
                    body(app, ui);
                });
            let height = shown.response.rect.height();
            if (height - known_height).abs() > 2.0 {
                ui.ctx()
                    .data_mut(|data| data.insert_temp(height_id, height.round()));
                ui.ctx().request_repaint();
            }
        });
}

/// The window behind the card. The card has no border, so only its fill sets
/// it apart: where a theme paints the overlay like the window (the light
/// themes, both white), the window takes the surface token instead.
fn backdrop(palette: &theme::Palette) -> egui::Color32 {
    let [r, g, b, _] = palette.overlay.to_array();
    let [wr, wg, wb, _] = palette.window.to_array();
    let apart = r.abs_diff(wr) as u16 + g.abs_diff(wg) as u16 + b.abs_diff(wb) as u16;
    if apart < 12 {
        palette.surface
    } else {
        palette.window
    }
}

fn body(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    match app.link.clone() {
        LinkStatus::Starting | LinkStatus::Connecting => {
            busy(
                ui,
                palette.accent,
                &crate::i18n::gettext(locale, "Connecting to WhatsApp…"),
            );
        }
        LinkStatus::Connected | LinkStatus::Disconnected { .. } => {
            busy(
                ui,
                palette.accent,
                &crate::i18n::gettext(locale, "Linked. Waiting for your chats…"),
            );
        }
        LinkStatus::LoggedOut => {
            theme::icon(ui, Icon::Smartphone, 28.0, palette.warning);
            theme::paragraph(
                ui,
                crate::i18n::gettext(
                    locale,
                    "This computer was unlinked from your phone. Requesting a new code.",
                ),
                theme::TextStyle::Body.font(),
                palette.text,
            );
            ui.add_space(8.0);
            busy(
                ui,
                palette.accent,
                &crate::i18n::gettext(locale, "Requesting a new code…"),
            );
        }
        LinkStatus::Failed(message) => {
            let key_lost = archive_key_lost(&message);
            theme::icon(ui, Icon::CircleAlert, 28.0, palette.danger);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(message)
                        .font(theme::TextStyle::Body.font())
                        .color(palette.danger),
                )
                .wrap(),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if theme::pill_button(
                    ui,
                    &palette,
                    &crate::i18n::gettext(locale, "Try again"),
                    true,
                )
                .clicked()
                {
                    app.actions.push(Action::Reconnect);
                }
                if key_lost
                    && theme::pill_button(
                        ui,
                        &palette,
                        &crate::i18n::gettext(locale, "Start over…"),
                        false,
                    )
                    .clicked()
                {
                    app.actions
                        .push(Action::ShowDialog(crate::model::Dialog::ConfirmStartOver));
                }
            });
        }
        LinkStatus::Unlinked {
            qr,
            pair_code,
            pairing_phone,
        } => {
            if let Some(code) = pair_code {
                pair_code_view(app, ui, &code, pairing_phone.as_deref());
            } else if let Some(phone) = pairing_phone {
                let requesting = crate::i18n::gettext(locale, "Requesting a code for +{phone}…")
                    .replace("{phone}", &phone);
                busy(ui, palette.accent, &requesting);
            } else if let Some(qr) = qr {
                qr_view(app, ui, &qr);
            } else {
                busy(
                    ui,
                    palette.accent,
                    &crate::i18n::gettext(locale, "Waiting for a code from WhatsApp…"),
                );
            }
        }
    }
    super::accounts::login_choices(app, ui);
    ui.add_space(16.0);
    theme::paragraph(
        ui,
        crate::i18n::gettext(
            locale,
            "Unofficial client. Using it may be against WhatsApp's terms of service.",
        ),
        theme::TextStyle::Meta.font(),
        palette.dim,
    );
}

/// Measures of the reference's sign-in card, `entrada-qr-wds.md`.
const CARD_WIDTH: f32 = 872.0;
const CARD_PADDING: f32 = 48.0;
const CARD_RADIUS: f32 = 24.0;
const QR_SIDE: f32 = 228.0;
const QR_LOGO: f32 = 52.0;
/// Between the text column and the code.
const COLUMN_GAP: f32 = 48.0;
/// The narrowest text column that keeps a step readable; below it, and in
/// windows too short for the card, the compact card takes over.
const COLUMN_MIN: f32 = 320.0;
/// From a one-line step's disc centre to the next one's. A wrapped step adds
/// its extra lines, so the space from a step's last baseline to the next
/// step's capitals is the same after one line or two.
const STEP_PITCH: f32 = 48.0;
const STEP_DISC: f32 = 24.0;
/// From a step disc's left edge to its text: the disc, then 16.
const STEP_TEXT: f32 = STEP_DISC + 16.0;
const STEP_SIZE: f32 = 17.0;
/// The number inside a disc.
const STEP_NUMBER: f32 = 13.0;
/// Between a disc's edge and the line that joins it to the next, the same
/// above and below.
const STEP_LINE_GAP: f32 = 4.0;
/// From the title's box to the first disc.
const TITLE_GAP: f32 = 32.0;
/// The bottom row, the phone link and the notice: its height and its gap
/// above.
const FOOT_HEIGHT: f32 = 24.0;
const FOOT_GAP: f32 = 28.0;

/// The words a step sets in bold, as the reference does for app and menu names.
const STEP_BOLD: [&str; 5] = [
    "WhatsApp",
    "Linked devices",
    "Link a device",
    "Menu",
    "Settings",
];

/// Whether the window is wide enough for the reference's horizontal card;
/// [`showcase`] checks the height once the text is laid out.
fn showcase_fits(area: egui::Rect) -> bool {
    let width = CARD_WIDTH.min(area.width() - 48.0);
    width - 2.0 * CARD_PADDING - QR_SIDE - COLUMN_GAP >= COLUMN_MIN
}

/// The sign-in screen, the same in every theme: one horizontal card with numbered
/// steps on the left, the code on the right, and the unofficial-client notice
/// at its foot. No "stay signed in" box: a desktop app stays linked. A window
/// too small for it shows the compact card.
fn showcase(app: &mut App, ui: &mut egui::Ui, code: &str) {
    let palette = app.palette;
    let locale = app.locale;
    if !showcase_fits(ui.max_rect()) {
        show_card(app, ui);
        return;
    }
    let area = ui.max_rect();
    let width = CARD_WIDTH.min(area.width() - 48.0);
    let inner_width = width - 2.0 * CARD_PADDING;
    let column_width = inner_width - QR_SIDE - COLUMN_GAP;

    // Lay the text out first: a long translation wraps a step to a
    // second line and the card grows to hold it.
    let title = ui.painter().layout(
        crate::i18n::gettext(locale, "Link this computer").into_owned(),
        theme::TextStyle::Display.font(),
        palette.text,
        column_width,
    );
    let step1 = crate::i18n::gettext(locale, "Open WhatsApp on your phone");
    let step2 = crate::i18n::gettext(locale, "Tap Menu or Settings, then Linked devices");
    let step3 = crate::i18n::gettext(locale, "Tap Link a device and point the phone at this code");
    let text_width = column_width - STEP_TEXT;
    let steps: Vec<_> = [&step1, &step2, &step3]
        .into_iter()
        .map(|step| {
            ui.painter()
                .layout_job(step_job(step, text_width, palette.text))
        })
        .collect();
    // Optical alignment: the first line's capitals, not its box, are
    // centred on the disc, so the text's top is that far above the centre.
    let (cap_top, baseline) = super::widgets::section::cap_span(ui, theme::regular(STEP_SIZE));
    let text_above = (cap_top + baseline) / 2.0;
    // Each disc sits on its step's first line; a wrapped step pushes
    // the next one down by its extra lines.
    let mut centers = Vec::with_capacity(steps.len());
    let mut center = title.size().y + TITLE_GAP + STEP_DISC / 2.0;
    for galley in &steps {
        centers.push(center);
        center += STEP_PITCH + extra_lines(galley);
    }
    let last = steps.last().map_or(0.0, |galley| galley.size().y);
    let steps_bottom = centers.last().copied().unwrap_or(0.0) - text_above + last;
    let link_width = ui
        .painter()
        .layout_no_wrap(
            crate::i18n::gettext(locale, "Link with phone number instead").into_owned(),
            theme::TextStyle::ListTitle.font(),
            palette.text,
        )
        .size()
        .x
        + 4.0
        + 16.0;
    let notice = ui.painter().layout(
        crate::i18n::gettext(
            locale,
            "Unofficial client. Using it may be against WhatsApp's terms of service.",
        )
        .into_owned(),
        theme::TextStyle::Secondary.font(),
        palette.dim,
        // Beside the phone link, never under it: a longer translation of
        // the link narrows the notice, which wraps.
        (inner_width + 4.0 - link_width - COLUMN_GAP).min(column_width),
    );
    let foot = FOOT_HEIGHT.max(notice.size().y);
    let inner_height = (QR_SIDE + FOOT_GAP).max(steps_bottom + FOOT_GAP) + foot;
    let height = inner_height + 2.0 * CARD_PADDING;
    // A long translation can make the card taller than the window; the
    // compact card takes over rather than cut the phone link off.
    if height + 48.0 > area.height() {
        show_card(app, ui);
        return;
    }
    egui::CentralPanel::default()
        .frame(Frame::new().fill(backdrop(&palette)))
        .show(ui, |ui| {
            // Center the card and the account choices under it, measured
            // last frame.
            let below_id = ui.scope_id().with("login-below-height");
            let below = ui
                .ctx()
                .data(|data| data.get_temp::<f32>(below_id))
                .unwrap_or(0.0);
            let top = (area.center().y - (height + below) / 2.0).max(area.top() + 24.0);
            let card = Rect::from_min_size(
                pos2((area.center().x - width / 2.0).round(), top.round()),
                Vec2::new(width, height),
            );
            ui.painter().rect(
                card,
                CARD_RADIUS,
                palette.overlay,
                Stroke::NONE,
                egui::StrokeKind::Inside,
            );
            let inner = card.shrink(CARD_PADDING);

            // The code, top right. White and the theme's darkest colour keep
            // the contrast a phone camera needs in every theme.
            let slot = Rect::from_min_size(
                pos2(inner.right() - QR_SIDE, inner.top()),
                Vec2::splat(QR_SIDE),
            );
            match Qr::encode_for_logo(code) {
                Some(qr) => {
                    qr.paint_filling(ui, slot, qr_ink(&palette), egui::Color32::WHITE);
                    // Level H restores the 30 % of modules the logo and its
                    // white margin cover (about 7 %).
                    let clear = Rect::from_center_size(slot.center(), Vec2::splat(QR_LOGO + 8.0));
                    ui.painter().rect_filled(clear, 12.0, egui::Color32::WHITE);
                    egui::Image::new(egui::include_image!(
                        "../../assets/brand/logo-simbolo-claro.svg"
                    ))
                    .fit_to_exact_size(Vec2::splat(QR_LOGO))
                    .paint_at(
                        ui,
                        Rect::from_center_size(slot.center(), Vec2::splat(QR_LOGO)),
                    );
                }
                None => {
                    ui.painter().rect_filled(slot, 8.0, palette.surface);
                    theme::paint_icon(ui, Icon::CircleAlert, slot, 32.0, palette.danger);
                }
            }

            // The title and the steps, left. The title's box starts 7 px
            // above its capitals: raising it 6 puts them on the code's top
            // edge (optical alignment).
            ui.painter()
                .galley(inner.left_top() - Vec2::new(0.0, 6.0), title, palette.text);
            let line = Stroke::new(1.0, palette.secondary);
            // One axis for the discs and the lines: the middle of a
            // physical pixel, so the 1 px line is sharp and splits the disc
            // in two equal halves.
            let ppp = ui.ctx().pixels_per_point();
            let snap = |value: f32| ((value * ppp).floor() + 0.5) / ppp;
            let axis = snap(inner.left() + STEP_DISC / 2.0);
            let radius = STEP_DISC / 2.0 - 0.5;
            for (index, (galley, center)) in steps.into_iter().zip(&centers).enumerate() {
                let center = pos2(axis, snap(inner.top() + center));
                ui.painter().circle_stroke(center, radius, line);
                if index > 0 {
                    // The line that joins a disc to the one above, from the
                    // middle of one edge to the middle of the other, with
                    // the same gap at both ends.
                    let above = snap(inner.top() + centers[index - 1]);
                    ui.painter().vline(
                        axis,
                        above + STEP_DISC / 2.0 + STEP_LINE_GAP
                            ..=center.y - STEP_DISC / 2.0 - STEP_LINE_GAP,
                        line,
                    );
                }
                // The number centred by its ink: a digit's box has more
                // room above it than below.
                let number = ui.painter().layout_no_wrap(
                    (index + 1).to_string(),
                    theme::medium(STEP_NUMBER),
                    palette.text,
                );
                let ink = super::widgets::section::ink(&number)
                    .unwrap_or_else(|| Rect::from_min_size(egui::Pos2::ZERO, number.size()));
                ui.painter()
                    .galley(center - ink.center().to_vec2(), number, palette.text);
                let at = pos2(inner.left() + STEP_TEXT, center.y - text_above);
                ui.painter().galley(at, galley, palette.text);
            }

            // The foot: the notice left, in place of the reference's terms
            // line, and linking by phone number right. The chevron's own
            // side bearing is 4 px, so the row ends 4 px past the code for
            // its stroke to meet the code's edge.
            let foot_rect = Rect::from_min_max(
                pos2(inner.left(), inner.bottom() - foot),
                pos2(slot.right() + 4.0, inner.bottom()),
            );
            ui.painter().galley(
                pos2(
                    foot_rect.left(),
                    foot_rect.center().y - notice.size().y / 2.0,
                ),
                notice,
                palette.dim,
            );
            let mut foot_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(foot_rect)
                    .layout(Layout::right_to_left(Align::Center)),
            );
            if super::widgets::underlined_link(
                &mut foot_ui,
                &palette,
                &crate::i18n::gettext(locale, "Link with phone number instead"),
                theme::TextStyle::ListTitle.font(),
                Some(Icon::ChevronRight),
            )
            .clicked()
            {
                app.actions.push(Action::ShowDialog(Dialog::PairWithPhone));
            }

            // Under the card: the account choices, when there are several.
            let under = Rect::from_min_max(
                pos2(card.left(), card.bottom() + 24.0),
                pos2(card.right(), area.bottom()),
            );
            let mut under_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(under)
                    .layout(Layout::top_down(Align::Center)),
            );
            super::accounts::login_choices(app, &mut under_ui);
            let used = under_ui.min_rect().height();
            let measured = if used > 0.0 { 24.0 + used } else { 0.0 };
            if (measured - below).abs() > 1.0 {
                ui.ctx()
                    .data_mut(|data| data.insert_temp(below_id, measured.round()));
                ui.ctx().request_repaint();
            }
        });
}

/// The code's dark modules: the darker of the window and the text, the
/// window's near-black in a dark theme and the text's in a light one.
fn qr_ink(palette: &theme::Palette) -> egui::Color32 {
    if theme::contrast(palette.window, egui::Color32::WHITE)
        >= theme::contrast(palette.text, egui::Color32::WHITE)
    {
        palette.window
    } else {
        palette.text
    }
}

/// How far a wrapped step's last line sits below its first: 0 for one line.
fn extra_lines(galley: &egui::Galley) -> f32 {
    match (galley.rows.first(), galley.rows.last()) {
        (Some(first), Some(last)) => last.pos.y - first.pos.y,
        _ => 0.0,
    }
}

/// A step's text, at most two lines, with [`STEP_BOLD`]'s words in semibold.
fn step_job(text: &str, width: f32, color: egui::Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob {
        wrap: egui::text::TextWrapping {
            max_width: width.max(0.0),
            max_rows: 2,
            break_anywhere: false,
            overflow_character: Some('…'),
        },
        ..Default::default()
    };
    let mut append = |part: &str, font: egui::FontId| {
        if !part.is_empty() {
            job.append(part, 0.0, egui::TextFormat::simple(font, color));
        }
    };
    let mut rest = text;
    while let Some((at, word)) = STEP_BOLD
        .iter()
        .filter_map(|word| rest.find(word).map(|at| (at, *word)))
        .min_by_key(|(at, _)| *at)
    {
        append(&rest[..at], theme::TextStyle::Lead.font());
        append(word, theme::TextStyle::TitleHeader.font());
        rest = &rest[at + word.len()..];
    }
    append(rest, theme::TextStyle::Lead.font());
    job
}

pub(super) fn busy(ui: &mut egui::Ui, color: egui::Color32, label: &str) {
    ui.horizontal(|ui| {
        let width = 24.0
            + 8.0
            + ui.painter()
                .layout_no_wrap(
                    label.to_owned(),
                    theme::TextStyle::LabelButton.font(),
                    color,
                )
                .size()
                .x;
        ui.add_space((ui.available_width() - width).max(0.0) / 2.0);
        theme::spinner(ui, 18.0, color);
        theme::text(
            ui,
            label,
            theme::TextStyle::LabelButton.font(),
            ui.visuals().text_color(),
        );
    });
}

fn qr_view(app: &mut App, ui: &mut egui::Ui, code: &str) {
    let palette = app.palette;
    let locale = app.locale;
    // Wraps, centred, in a narrow window instead of cutting.
    theme::paragraph(
        ui,
        crate::i18n::gettext(locale, "Link this computer"),
        theme::TextStyle::TitleDialog.font(),
        palette.text,
    );
    let side = 260.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
    match Qr::encode(code) {
        Some(qr) => qr.paint(ui, rect, egui::Color32::BLACK, egui::Color32::WHITE),
        None => {
            ui.painter().rect_filled(rect, 8.0, palette.surface);
            theme::paint_icon(ui, Icon::CircleAlert, rect, 32.0, palette.danger);
        }
    }
    ui.add_space(8.0);
    let step1 = crate::i18n::gettext(locale, "Open WhatsApp on your phone");
    let step2 = crate::i18n::gettext(locale, "Tap Menu or Settings, then Linked devices");
    let step3 = crate::i18n::gettext(locale, "Tap Link a device and point the phone at this code");
    steps(ui, &palette, [&step1, &step2, &step3]);
    ui.add_space(8.0);
    if theme::link(
        ui,
        crate::i18n::gettext(locale, "Link with phone number instead"),
        theme::TextStyle::LabelButton.font(),
        palette.link,
    )
    .clicked()
    {
        app.actions.push(Action::ShowDialog(Dialog::PairWithPhone));
    }
}

fn pair_code_view(app: &mut App, ui: &mut egui::Ui, code: &str, phone: Option<&str>) {
    let palette = app.palette;
    let locale = app.locale;
    // Wraps, centred, in a narrow window instead of cutting.
    theme::paragraph(
        ui,
        crate::i18n::gettext(locale, "Enter this code on your phone"),
        theme::TextStyle::TitleDialog.font(),
        palette.text,
    );
    if let Some(phone) = phone {
        let for_phone = crate::i18n::gettext(locale, "for +{phone}").replace("{phone}", phone);
        theme::text(
            ui,
            for_phone,
            theme::TextStyle::Body.font(),
            palette.secondary,
        );
    }
    ui.add_space(8.0);
    let shown = if code.len() == 8 && !code.contains('-') {
        format!("{}-{}", &code[..4], &code[4..])
    } else {
        code.to_owned()
    };
    Frame::new()
        .fill(palette.surface)
        .corner_radius(CornerRadius::same(theme::RADIUS))
        .inner_margin(Margin::symmetric(24, 12))
        .show(ui, |ui| {
            theme::text(ui, &shown, theme::TextStyle::Code.font(), palette.text);
        });
    ui.add_space(8.0);
    let step1 = crate::i18n::gettext(locale, "Open WhatsApp on your phone");
    let step2 = crate::i18n::gettext(locale, "Tap Menu or Settings, then Linked devices");
    let step3 = crate::i18n::gettext(
        locale,
        "Tap Link a device, then Link with phone number instead",
    );
    steps(ui, &palette, [&step1, &step2, &step3]);
    ui.add_space(8.0);
    let label = crate::i18n::gettext(locale, "Copy code");
    if copy_button(ui, &palette, &label).clicked() {
        app.actions.push(Action::CopyText(code.to_owned()));
    }
}

/// The design system's secondary pill, as wide as its icon and label plus
/// 24 on each side, centred in the card's column like the code above it.
fn copy_button(ui: &mut egui::Ui, palette: &theme::Palette, label: &str) -> egui::Response {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            theme::TextStyle::BodyStrong.font(),
            palette.brand(),
        )
        .size()
        .x;
    let width = (text + 18.0 + 8.0 + 48.0).min(ui.available_width());
    ui.allocate_ui_with_layout(
        Vec2::new(width, 40.0),
        Layout::top_down(Align::Center),
        |ui| super::widgets::secondary_pill(ui, palette, Some(Icon::Copy), label),
    )
    .inner
}

/// The numbered steps under a code. A step too long for a narrow window
/// wraps instead of cutting its last words.
fn steps(ui: &mut egui::Ui, palette: &theme::Palette, steps: [&dyn AsRef<str>; 3]) {
    for (index, step) in steps.iter().enumerate() {
        // Top-aligned, so a wrapped step keeps its number on its first line.
        ui.horizontal_top(|ui| {
            ui.add_space(12.0);
            theme::text(
                ui,
                format!("{}.", index + 1),
                theme::TextStyle::LabelButton.font(),
                palette.accent,
            );
            theme::paragraph(
                ui,
                step.as_ref(),
                theme::TextStyle::Body.font(),
                palette.secondary,
            );
        });
    }
}

/// Whether the archive's key is gone for good, rather than the keyring being
/// locked or unavailable, which "Try again" can fix.
fn archive_key_lost(message: &str) -> bool {
    message.contains("OS keyring key is missing")
        || message.contains("archive key in the OS keyring is invalid")
        || message.contains("could not be unlocked with its OS keyring key")
}

#[cfg(test)]
mod start_over_tests {
    #[test]
    fn only_a_lost_key_offers_to_start_over() {
        for lost in [
            "The archive is encrypted but its OS keyring key is missing. Restore the original keyring; the archive has not been changed",
            "The archive key in the OS keyring is invalid",
            "The archive could not be unlocked with its OS keyring key: file is not a database",
        ] {
            assert!(super::archive_key_lost(lost), "{lost}");
        }
        for recoverable in [
            "Unlock your OS keyring and restart ZapFast",
            "The OS keyring could not open ZapFast's archive key",
        ] {
            assert!(!super::archive_key_lost(recoverable), "{recoverable}");
        }
    }
}

#[cfg(test)]
mod sign_in_contrast_tests {
    use crate::theme::{Palette, contrast};
    use egui::Color32;

    /// The sign-in card has the same parts in every theme; only its colours
    /// change, and each part keeps its contrast on the card: text 4.5:1,
    /// the discs and their lines 3:1, the code's modules 7:1 on white.
    #[test]
    fn the_sign_in_card_is_readable_in_light_and_dark() {
        for (name, palette) in [("dark", Palette::dark()), ("light", Palette::light())] {
            let card = palette.overlay;
            for (part, color, least) in [
                ("title and steps", palette.text, 4.5),
                ("notice", palette.dim, 4.5),
                ("phone link, hovered", palette.link, 4.5),
                ("discs and lines", palette.secondary, 3.0),
            ] {
                let ratio = contrast(color, card);
                assert!(ratio >= least, "{name}: {part} {ratio:.2} < {least}");
            }
            let ink = contrast(super::qr_ink(&palette), Color32::WHITE);
            assert!(ink >= 7.0, "{name}: code modules {ink:.2} < 7");
        }
    }
}
