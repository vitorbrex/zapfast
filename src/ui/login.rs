//! Phone linking with a QR code or pairing code.

use egui::{Align, CornerRadius, Frame, Layout, Margin, Rect, Stroke, Vec2, pos2};

use crate::app::App;
use crate::backend::LinkStatus;
use crate::model::{Action, Dialog};
use crate::qr::Qr;
use crate::theme::{self, Icon};

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if app.palette.showcase_dark()
        && let LinkStatus::Unlinked {
            qr: Some(code),
            pair_code: None,
            pairing_phone: None,
        } = app.link.clone()
    {
        showcase(app, ui, &code);
        return;
    }
    if app.palette.showcase() {
        let label = match app.link {
            LinkStatus::Starting | LinkStatus::Connecting => Some("Connecting to WhatsApp…"),
            LinkStatus::Connected | LinkStatus::Disconnected { .. } => {
                Some("Linked. Waiting for your chats…")
            }
            _ => None,
        };
        if let Some(label) = label {
            let label = crate::i18n::gettext(app.locale, label);
            loading(app, ui, &label);
            return;
        }
    }
    show_card(app, ui);
}

/// Logo side on the loading screen.
const LOADING_LOGO: f32 = 64.0;
/// Loading bar: width, height, and its gap under the logo.
const LOADING_BAR: Vec2 = Vec2::new(320.0, 4.0);
const LOADING_BAR_GAP: f32 = 40.0;
/// Gap from the bar to the name, and from the name to the status.
const LOADING_TITLE_GAP: f32 = 24.0;
const LOADING_LINE_GAP: f32 = 8.0;
/// Seconds for the bar's segment to cross the track once.
const LOADING_PERIOD: f64 = 1.6;

/// The showcase's loading screen while the session starts or waits for
/// its chats: the brand symbol, a bar on the window's own greys, the name
/// and what it is doing, centred with nothing around them.
fn loading(app: &mut App, ui: &mut egui::Ui, label: &str) {
    let palette = app.palette;
    egui::CentralPanel::default()
        .frame(Frame::new().fill(palette.window))
        .show(ui, |ui| {
            let area = ui.max_rect();
            let painter = ui.painter();
            let title =
                painter.layout_no_wrap("ZapFast".into(), theme::regular(17.0), palette.text);
            let status = painter.layout(
                label.to_owned(),
                theme::regular(14.0),
                palette.secondary,
                (area.width() - 48.0).max(0.0),
            );
            let bar_width = LOADING_BAR.x.min(area.width() - 48.0).max(0.0);
            let height = LOADING_LOGO
                + LOADING_BAR_GAP
                + LOADING_BAR.y
                + LOADING_TITLE_GAP
                + title.size().y
                + LOADING_LINE_GAP
                + status.size().y;
            let mut y = area.center().y - height / 2.0;
            let x = area.center().x;
            let logo =
                Rect::from_center_size(pos2(x, y + LOADING_LOGO / 2.0), Vec2::splat(LOADING_LOGO));
            let source = if palette.dark {
                egui::include_image!("../../assets/brand/logo-simbolo-escuro.svg")
            } else {
                egui::include_image!("../../assets/brand/logo-simbolo-claro.svg")
            };
            egui::Image::new(source)
                .fit_to_exact_size(Vec2::splat(LOADING_LOGO))
                .paint_at(ui, logo);
            y += LOADING_LOGO + LOADING_BAR_GAP;
            let track = Rect::from_min_size(
                pos2(x - bar_width / 2.0, y),
                Vec2::new(bar_width, LOADING_BAR.y),
            );
            let radius = LOADING_BAR.y / 2.0;
            let painter = ui.painter();
            painter.rect_filled(track, radius, palette.outline);
            // An indeterminate segment, a third of the track, sliding across
            // and clipped to it.
            let phase = (ui.input(|input| input.time) / LOADING_PERIOD).fract() as f32;
            let segment = bar_width / 3.0;
            let left = track.left() - segment + phase * (bar_width + segment);
            let fill = Rect::from_min_max(
                pos2(left.max(track.left()), track.top()),
                pos2((left + segment).min(track.right()), track.bottom()),
            );
            if fill.width() > 0.0 {
                painter.rect_filled(fill, radius, palette.brand());
            }
            y += LOADING_BAR.y + LOADING_TITLE_GAP;
            let title_size = title.size();
            painter.galley(pos2(x - title_size.x / 2.0, y), title, palette.text);
            y += title_size.y + LOADING_LINE_GAP;
            let status_size = status.size();
            painter.galley(pos2(x - status_size.x / 2.0, y), status, palette.secondary);
            ui.ctx().request_repaint();
        });
}

/// The compact centred card, for every state but the dark showcase's code.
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
        .frame(Frame::new().fill(palette.window))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let top = theme::blend(palette.window, palette.accent, 0.10);
            super::widgets::paint_vertical_gradient(ui, rect, top, palette.window);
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
                .fill(palette.panel)
                .stroke(Stroke::new(1.0, palette.outline))
                .corner_radius(CornerRadius::same(theme::RADIUS + 8))
                .inner_margin(Margin::same(32))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 16],
                    blur: 48,
                    spread: 0,
                    color: palette.shadow,
                })
                .show(&mut card_ui, |ui| {
                    ui.set_width((card_width - 64.0).max(0.0));
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let (logo, _) = ui.allocate_exact_size(Vec2::splat(64.0), egui::Sense::hover());
                    theme::mark(ui, logo.center(), 64.0);
                    ui.add_space(4.0);
                    theme::text(ui, "ZapFast", theme::bold(28.0), palette.text);
                    theme::text(ui, tagline, theme::regular(14.5), palette.secondary);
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
                theme::regular(14.0),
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
                        .font(theme::regular(13.5))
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
    ui.add_space(18.0);
    theme::paragraph(
        ui,
        crate::i18n::gettext(
            locale,
            "Unofficial client. Using it may be against WhatsApp's terms of service.",
        ),
        theme::regular(11.5),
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
const STEP_PITCH: f32 = 46.0;
const STEP_DISC: f32 = 26.0;
/// From a step disc's left edge to its text.
const STEP_TEXT: f32 = 39.0;
const STEP_SIZE: f32 = 17.0;
/// From the title's box to the first disc.
const TITLE_GAP: f32 = 30.0;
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

/// The dark showcase's sign-in screen: one horizontal card with numbered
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
        theme::regular(32.0),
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
    let row = ui.fonts_mut(|fonts| fonts.row_height(&theme::regular(STEP_SIZE)));
    // Each disc sits on its step's first line; a wrapped step pushes
    // the next one down by its extra lines.
    let mut centers = Vec::with_capacity(steps.len());
    let mut center = title.size().y + TITLE_GAP + STEP_DISC / 2.0;
    for galley in &steps {
        centers.push(center);
        center += STEP_PITCH + (galley.size().y - row).max(0.0);
    }
    let last = steps.last().map_or(0.0, |galley| galley.size().y);
    let steps_bottom = centers.last().copied().unwrap_or(0.0) - row / 2.0 + last;
    let link_width = ui
        .painter()
        .layout_no_wrap(
            crate::i18n::gettext(locale, "Link with phone number instead").into_owned(),
            theme::medium(16.0),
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
        theme::regular(13.0),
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
        .frame(Frame::new().fill(palette.window))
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

            // The code, top right. White and the window's near-black keep the
            // contrast a phone camera needs in every theme.
            let slot = Rect::from_min_size(
                pos2(inner.right() - QR_SIDE, inner.top()),
                Vec2::splat(QR_SIDE),
            );
            match Qr::encode_for_logo(code) {
                Some(qr) => {
                    qr.paint_filling(ui, slot, palette.window, egui::Color32::WHITE);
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
            for (index, (galley, center)) in steps.into_iter().zip(&centers).enumerate() {
                let center = pos2(inner.left() + STEP_DISC / 2.0, inner.top() + center);
                ui.painter()
                    .circle_stroke(center, STEP_DISC / 2.0 - 0.5, line);
                if index > 0 {
                    // The thin line that joins a disc to the one above.
                    let above = inner.top() + centers[index - 1];
                    ui.painter().vline(
                        center.x,
                        above + STEP_DISC / 2.0..=center.y - STEP_DISC / 2.0,
                        line,
                    );
                }
                ui.painter().text(
                    center,
                    egui::Align2::CENTER_CENTER,
                    (index + 1).to_string(),
                    theme::regular(15.0),
                    palette.text,
                );
                let at = pos2(inner.left() + STEP_TEXT, center.y - row / 2.0);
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
                theme::medium(16.0),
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
        append(&rest[..at], theme::regular(STEP_SIZE));
        append(word, theme::semibold(STEP_SIZE));
        rest = &rest[at + word.len()..];
    }
    append(rest, theme::regular(STEP_SIZE));
    job
}

pub(super) fn busy(ui: &mut egui::Ui, color: egui::Color32, label: &str) {
    ui.horizontal(|ui| {
        let width = 24.0
            + 8.0
            + ui.painter()
                .layout_no_wrap(label.to_owned(), theme::medium(14.0), color)
                .size()
                .x;
        ui.add_space((ui.available_width() - width).max(0.0) / 2.0);
        theme::spinner(ui, 18.0, color);
        theme::text(ui, label, theme::medium(14.0), ui.visuals().text_color());
    });
}

fn qr_view(app: &mut App, ui: &mut egui::Ui, code: &str) {
    let palette = app.palette;
    let locale = app.locale;
    theme::text(
        ui,
        crate::i18n::gettext(locale, "Link this computer"),
        theme::semibold(16.0),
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
    ui.add_space(4.0);
    let step1 = crate::i18n::gettext(locale, "Open WhatsApp on your phone");
    let step2 = crate::i18n::gettext(locale, "Tap Menu or Settings, then Linked devices");
    let step3 = crate::i18n::gettext(locale, "Tap Link a device and point the phone at this code");
    let steps = [&step1, &step2, &step3];
    for (index, step) in steps.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            theme::text(
                ui,
                format!("{}.", index + 1),
                theme::semibold(13.0),
                palette.accent,
            );
            theme::text(ui, step.as_ref(), theme::regular(13.0), palette.secondary);
        });
    }
    ui.add_space(10.0);
    if theme::link(
        ui,
        crate::i18n::gettext(locale, "Link with phone number instead"),
        theme::medium(13.0),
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
    theme::text(
        ui,
        crate::i18n::gettext(locale, "Enter this code on your phone"),
        theme::semibold(16.0),
        palette.text,
    );
    if let Some(phone) = phone {
        let for_phone = crate::i18n::gettext(locale, "for +{phone}").replace("{phone}", phone);
        theme::text(ui, for_phone, theme::regular(13.0), palette.secondary);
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
        .inner_margin(Margin::symmetric(22, 12))
        .show(ui, |ui| {
            theme::text(ui, &shown, theme::bold(30.0), palette.text);
        });
    ui.add_space(8.0);
    let step1 = crate::i18n::gettext(locale, "Open WhatsApp on your phone");
    let step2 = crate::i18n::gettext(locale, "Tap Menu or Settings, then Linked devices");
    let step3 = crate::i18n::gettext(
        locale,
        "Tap Link a device, then Link with phone number instead",
    );
    let steps = [&step1, &step2, &step3];
    for (index, step) in steps.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            theme::text(
                ui,
                format!("{}.", index + 1),
                theme::semibold(13.0),
                palette.accent,
            );
            theme::text(ui, step.as_ref(), theme::regular(13.0), palette.secondary);
        });
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.add_space((ui.available_width() - 200.0).max(0.0) / 2.0);
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::Copy),
            &crate::i18n::gettext(locale, "Copy code"),
            false,
        )
        .clicked()
        {
            app.actions.push(Action::CopyText(code.to_owned()));
        }
    });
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
