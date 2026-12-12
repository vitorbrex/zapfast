//! Poll composition and voting controls.

use super::widgets;
use crate::app::App;
use crate::model::{Action, Content, Dialog, Message, PollState};
use crate::theme::{self, Icon, Palette};
use egui::{Align, Layout, Sense, Stroke, pos2, vec2};

pub fn create(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let locale = app.locale;
    if palette.showcase() {
        showcase_create(app, ui, chat);
        return;
    }
    ui.horizontal(|ui| {
        theme::icon(ui, Icon::ListChecks, 20.0, palette.accent);
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Create poll"),
            theme::TextStyle::TitleSection.font(),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    ui.add_space(8.0);
    ui.add_enabled_ui(!app.poll_creating, |ui| {
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Question"),
            theme::TextStyle::CompactMedium.font(),
            palette.secondary,
        );
        let format = egui::TextFormat::simple(theme::TextStyle::Body.font(), palette.text);
        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| {
            crate::bidi::layout_field(ui, text.as_str(), &format)
        };
        let question_align = if crate::bidi::base_rtl(&app.poll_draft.question) {
            Align::RIGHT
        } else {
            Align::LEFT
        };
        let question_hint = crate::i18n::gettext(locale, "Ask a question");
        ui.add(
            egui::TextEdit::singleline(&mut app.poll_draft.question)
                .id_salt("poll-question")
                .hint_text(question_hint)
                .char_limit(255)
                .font(theme::TextStyle::Body.font())
                .desired_width(f32::INFINITY)
                .align(egui::Align2([question_align, egui::Align::TOP]))
                .layouter(&mut layouter),
        );
        ui.add_space(8.0);
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Answers"),
            theme::TextStyle::CompactMedium.font(),
            palette.secondary,
        );
        let height = (ui.ctx().content_rect().height() - 320.0).clamp(90.0, 330.0);
        let mut remove = None;
        let removable = app.poll_draft.options.len() > 2;
        egui::ScrollArea::vertical()
            .id_salt("poll-answers")
            .max_height(height)
            .show(ui, |ui| {
                let answer_format =
                    egui::TextFormat::simple(theme::TextStyle::Body.font(), palette.text);
                let mut answer_layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| {
                    crate::bidi::layout_field(ui, text.as_str(), &answer_format)
                };
                for (index, answer) in app.poll_draft.options.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 32.0).max(100.0);
                        let answer_align = if crate::bidi::base_rtl(answer) {
                            Align::RIGHT
                        } else {
                            Align::LEFT
                        };
                        let answer_hint = crate::i18n::gettext(locale, "Answer {index}")
                            .replace("{index}", &(index + 1).to_string());
                        ui.add(
                            egui::TextEdit::singleline(answer)
                                .id_salt(("poll-answer", index))
                                .hint_text(answer_hint)
                                .char_limit(100)
                                .font(theme::TextStyle::Body.font())
                                .desired_width(width)
                                .align(egui::Align2([answer_align, egui::Align::TOP]))
                                .layouter(&mut answer_layouter),
                        );
                        if removable
                            && theme::icon_button(
                                ui,
                                Icon::X,
                                14.0,
                                palette.dim,
                                palette.text,
                                &crate::i18n::gettext(locale, "Remove answer"),
                            )
                            .clicked()
                        {
                            remove = Some(index);
                        }
                    });
                }
            });
        if let Some(index) = remove {
            app.poll_draft.options.remove(index);
        }
        if app.poll_draft.options.len() < 12
            && theme::soft_button(
                ui,
                &palette,
                Some(Icon::Plus),
                &crate::i18n::gettext(locale, "Add answer"),
                false,
            )
            .clicked()
        {
            app.poll_draft.options.push(String::new());
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            widgets::switch(ui, &mut app.poll_draft.multiple);
            theme::text(
                ui,
                crate::i18n::gettext(locale, "Allow multiple answers"),
                theme::TextStyle::Compact.font(),
                palette.text,
            );
        });
    });
    ui.add_space(8.0);
    let valid = app.poll_draft.validated();
    if let Err(error) = valid.as_ref() {
        theme::text(
            ui,
            error.said(locale),
            theme::TextStyle::Meta.font(),
            palette.dim,
        );
    }
    ui.horizontal(|ui| {
        if theme::soft_button(
            ui,
            &palette,
            None,
            &crate::i18n::gettext(locale, "Cancel"),
            false,
        )
        .clicked()
        {
            app.actions.push(Action::CloseDialog);
        }
        ui.add_enabled_ui(
            valid.is_ok() && !app.poll_creating && app.link.is_connected(),
            |ui| {
                let button_label = if app.poll_creating {
                    crate::i18n::gettext(locale, "Sending…")
                } else {
                    crate::i18n::gettext(locale, "Send poll")
                };
                if theme::pill_button(ui, &palette, &button_label, true).clicked() {
                    app.actions.push(Action::CreatePoll {
                        chat: chat.into(),
                        draft: app.poll_draft.clone(),
                    });
                }
            },
        );
    });
}

/// Side margin of the WDS poll composer; [`super::dialogs`] sets it as the
/// frame's inner margin.
pub const SHOWCASE_CREATE_MARGIN: f32 = 20.0;
/// Width of the WDS poll composer, margins included.
pub const SHOWCASE_CREATE_WIDTH: f32 = 436.0;

/// The poll draft as it is sent: the empty field kept at the end for the
/// next answer is not an answer.
fn showcase_draft(draft: &crate::model::PollDraft) -> crate::model::PollDraft {
    let mut draft = draft.clone();
    while draft.options.len() > 2 && draft.options.last().is_some_and(|o| o.trim().is_empty()) {
        draft.options.pop();
    }
    draft
}

/// WDS "Create poll" panel (`enquete-wds.md` §2): fields with a line under
/// them, a new answer field once the last one has text, the multiple
/// answers switch, and a round send button inside the footer band.
fn showcase_create(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let locale = app.locale;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        if theme::icon_button(
            ui,
            Icon::X,
            20.0,
            palette.secondary,
            palette.text,
            &crate::i18n::gettext(locale, "Close"),
        )
        .clicked()
        {
            app.actions.push(Action::CloseDialog);
        }
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Create poll"),
            theme::TextStyle::ListTitle.font(),
            palette.text,
        );
    });
    // Gaps from `enquete-wds.md` §2: the first section title about 60 px
    // below the panel's top, each section title 57-60 px above its field.
    let section = |ui: &mut egui::Ui, title: &str, below: f32| {
        theme::text(
            ui,
            title,
            theme::TextStyle::TitleSection.font(),
            palette.text,
        );
        ui.add_space(below);
    };
    ui.add_space(12.0);
    ui.add_enabled_ui(!app.poll_creating, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        section(ui, &crate::i18n::gettext(locale, "Question"), 35.0);
        let format = egui::TextFormat::simple(theme::TextStyle::BodyLarge.font(), palette.text);
        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| {
            crate::bidi::layout_field(ui, text.as_str(), &format)
        };
        let question_align = if crate::bidi::base_rtl(&app.poll_draft.question) {
            Align::RIGHT
        } else {
            Align::LEFT
        };
        widgets::line_field(
            ui,
            &palette,
            egui::TextEdit::singleline(&mut app.poll_draft.question)
                .id_salt("poll-question")
                .hint_text(crate::i18n::gettext(locale, "Ask a question"))
                .char_limit(255)
                .align(egui::Align2([question_align, egui::Align::TOP]))
                .layouter(&mut layouter),
            theme::TextStyle::BodyLarge.font(),
            0.0,
            None,
        );
        ui.add_space(48.0);
        section(ui, &crate::i18n::gettext(locale, "Answers"), 38.0);
        let height = (ui.ctx().content_rect().height() - 420.0).clamp(120.0, 330.0);
        let mut remove = None;
        let count = app.poll_draft.options.len();
        egui::ScrollArea::vertical()
            .id_salt("poll-answers")
            .max_height(height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let answer_format =
                    egui::TextFormat::simple(theme::TextStyle::BodyLarge.font(), palette.text);
                let mut answer_layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| {
                    crate::bidi::layout_field(ui, text.as_str(), &answer_format)
                };
                for (index, answer) in app.poll_draft.options.iter_mut().enumerate() {
                    if index > 0 {
                        // 83 from one field's top to the next.
                        ui.add_space(83.0 - widgets::LINE_FIELD_HEIGHT);
                    }
                    let answer_align = if crate::bidi::base_rtl(answer) {
                        Align::RIGHT
                    } else {
                        Align::LEFT
                    };
                    let removable = count > 2 && !(index + 1 == count && answer.is_empty());
                    let mut trailing = |ui: &mut egui::Ui| {
                        if theme::icon_button(
                            ui,
                            Icon::X,
                            16.0,
                            palette.secondary,
                            palette.text,
                            &crate::i18n::gettext(locale, "Remove answer"),
                        )
                        .clicked()
                        {
                            remove = Some(index);
                        }
                    };
                    widgets::line_field(
                        ui,
                        &palette,
                        egui::TextEdit::singleline(answer)
                            .id_salt(("poll-answer", index))
                            .hint_text(crate::i18n::gettext(locale, "Add answer"))
                            .char_limit(100)
                            .align(egui::Align2([answer_align, egui::Align::TOP]))
                            .layouter(&mut answer_layouter),
                        theme::TextStyle::BodyLarge.font(),
                        if removable { 28.0 } else { 0.0 },
                        if removable { Some(&mut trailing) } else { None },
                    );
                }
            });
        if let Some(index) = remove {
            app.poll_draft.options.remove(index);
        }
        if app.poll_draft.options.len() < 12
            && app
                .poll_draft
                .options
                .last()
                .is_some_and(|last| !last.trim().is_empty())
        {
            app.poll_draft.options.push(String::new());
        }
        ui.add_space(39.0);
        widgets::switch_row(
            ui,
            &palette,
            &crate::i18n::gettext(locale, "Allow multiple answers"),
            &mut app.poll_draft.multiple,
        );
    });
    let draft = showcase_draft(&app.poll_draft);
    let valid = draft.validated();
    ui.add_space(8.0);
    if let Err(error) = valid.as_ref() {
        theme::text(
            ui,
            error.said(locale),
            theme::TextStyle::Meta.font(),
            palette.dim,
        );
    }
    // Footer: a 76 px band across the whole panel in the neutral surface
    // grey (the human's choice over the reference's blue). The send disc
    // sits inside it, centred top to bottom (14 px above and below), its
    // right edge on the fields' and switch's right edge.
    ui.add_space(30.0);
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::hover());
    let disc_right = band.right();
    let band = band.expand2(vec2(SHOWCASE_CREATE_MARGIN, 0.0));
    let corner = theme::RADIUS + 4;
    ui.painter().rect_filled(
        band,
        egui::CornerRadius {
            sw: corner,
            se: corner,
            ..Default::default()
        },
        palette.surface,
    );
    let disc = egui::Rect::from_center_size(
        pos2(disc_right - widgets::SEND_DISC_SIZE / 2.0, band.center().y),
        egui::Vec2::splat(widgets::SEND_DISC_SIZE),
    );
    let enabled = valid.is_ok() && !app.poll_creating && app.link.is_connected();
    let label = if app.poll_creating {
        crate::i18n::gettext(locale, "Sending…")
    } else {
        crate::i18n::gettext(locale, "Send poll")
    };
    let mut slot = ui.new_child(egui::UiBuilder::new().max_rect(disc));
    slot.add_enabled_ui(enabled, |ui| {
        if widgets::send_disc(ui, &palette, &label).clicked()
            && let Ok(draft) = valid
        {
            app.actions.push(Action::CreatePoll {
                chat: chat.into(),
                draft,
            });
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub fn ballot(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: crate::i18n::Locale,
    message: &Message,
    width: f32,
    enabled: bool,
    pending: bool,
    actions: &mut Vec<Action>,
) {
    let Content::Poll {
        question,
        options,
        state,
    } = &message.content
    else {
        return;
    };
    if palette.showcase() {
        let ballot = Ballot {
            message,
            question,
            options,
            state,
            enabled,
            pending,
        };
        showcase_ballot(ui, palette, locale, &ballot, width, actions);
        return;
    }
    let response =
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            let question = widgets::line(
                ui,
                question,
                theme::TextStyle::BodyStrong.font(),
                palette.text,
                width,
                usize::MAX,
            );
            let (rect, _) = ui.allocate_exact_size(question.size(), Sense::hover());
            if ui.is_rect_visible(rect) {
                question.paint(ui, rect.min, palette.text);
            }
            theme::text(
                ui,
                if state.selectable == 1 {
                    crate::i18n::gettext(locale, "Select one answer")
                } else {
                    crate::i18n::gettext(locale, "Select answers")
                },
                theme::TextStyle::Micro.font(),
                palette.secondary,
            );
            ui.add_space(4.0);
            for (index, option) in options.iter().enumerate() {
                let selected = state.selected.contains(&index);
                let label = widgets::line(
                    ui,
                    option,
                    theme::TextStyle::Compact.font(),
                    palette.text,
                    (width - 58.0).max(50.0),
                    3,
                );
                let (rect, response) = ui.allocate_exact_size(
                    vec2(width, label.size().y.max(18.0) + 34.0),
                    if enabled && state.can_vote && !pending {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                let active = enabled && state.can_vote && !pending;
                if ui.is_rect_visible(rect) {
                    if active && response.hovered() {
                        ui.painter().rect_filled(rect, 5.0, palette.surface_hover);
                    }
                    let center = pos2(rect.left() + 10.0, rect.top() + 16.0);
                    if selected {
                        ui.painter().circle_filled(center, 8.0, palette.accent);
                        theme::paint_icon(
                            ui,
                            Icon::Check,
                            egui::Rect::from_center_size(center, vec2(12.0, 12.0)),
                            12.0,
                            palette.window,
                        );
                    } else {
                        ui.painter().circle_stroke(
                            center,
                            8.0,
                            Stroke::new(1.5, palette.secondary),
                        );
                    }
                    label.paint(ui, pos2(rect.left() + 25.0, rect.top() + 6.0), palette.text);
                    let count = state.counts.get(index).copied().unwrap_or_default();
                    ui.painter().text(
                        pos2(rect.right() - 5.0, center.y),
                        egui::Align2::RIGHT_CENTER,
                        count.to_string(),
                        theme::TextStyle::Meta.font(),
                        palette.secondary,
                    );
                    let track = egui::Rect::from_min_size(
                        pos2(rect.left() + 25.0, rect.bottom() - 12.0),
                        vec2((width - 30.0).max(0.0), 6.0),
                    );
                    ui.painter()
                        .rect_filled(track, 3.0, palette.text.gamma_multiply(0.10));
                    if state.voters > 0 && count > 0 {
                        let fraction = (count as f32 / state.voters as f32).min(1.0);
                        let bar = egui::Rect::from_min_size(
                            track.min,
                            vec2(track.width() * fraction, track.height()),
                        );
                        ui.painter().rect_filled(
                            bar,
                            3.0,
                            if selected {
                                palette.accent
                            } else {
                                palette.secondary
                            },
                        );
                    }
                }
                ui.ctx().data_mut(|data| {
                    data.insert_temp(
                        super::conversation::bubble_id(&message.chat, &message.id)
                            .with(("poll-option", index)),
                        rect,
                    )
                });
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::CheckBox, active, selected, option)
                });
                if active
                    && response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    && let Some(choices) = selection_after_click(state, index)
                {
                    actions.push(Action::VotePoll {
                        chat: message.chat.clone(),
                        message: message.id.clone(),
                        choices,
                    });
                }
            }
            let detail = if pending {
                crate::i18n::gettext(locale, "Sending vote…")
            } else if state.refresh_failed {
                crate::i18n::gettext(
                    locale,
                    "Waiting for your phone · earlier votes may be missing",
                )
            } else if state.refreshing && !state.history_complete {
                crate::i18n::gettext(locale, "Loading earlier votes from your phone…")
            } else if !state.history_complete {
                crate::i18n::gettext(locale, "Earlier votes have not been loaded yet")
            } else {
                crate::i18n::ngettext(locale, "{} voter", "{} voters", state.voters as u32)
                    .replace("{}", &state.voters.to_string())
                    .into()
            };
            let line = widgets::line(
                ui,
                &detail,
                theme::TextStyle::Micro.font(),
                palette.dim,
                width,
                usize::MAX,
            );
            let (rect, _) = ui.allocate_exact_size(line.size(), Sense::hover());
            if ui.is_rect_visible(rect) {
                line.paint(ui, rect.min, palette.dim);
            }
            if !state.can_vote {
                widgets::rich_text(
                    ui,
                    &crate::i18n::gettext(locale, "Voting key unavailable · use your phone"),
                    theme::TextStyle::Micro.font(),
                    palette.dim,
                );
            } else if !enabled {
                theme::text(
                    ui,
                    crate::i18n::gettext(locale, "Reconnect to vote"),
                    theme::TextStyle::Micro.font(),
                    palette.dim,
                );
            }
        });
    if enabled
        && state.refresh_needed
        && !state.refreshing
        && ui.is_rect_visible(response.response.rect)
    {
        actions.push(Action::RefreshPoll {
            chat: message.chat.clone(),
            message: message.id.clone(),
        });
    }
}

/// A poll message and its voting state, as the showcase ballot reads it.
struct Ballot<'a> {
    message: &'a Message,
    question: &'a str,
    options: &'a [String],
    state: &'a PollState,
    enabled: bool,
    pending: bool,
}

/// WDS poll bubble (`enquete-wds.md` §1). Measures are from the bubble's
/// edge; the bubble already insets its content by 12, so they are taken
/// from here minus 12. No hover fill: the circle is the only cue.
const SHOWCASE_ROW: f32 = 56.0;
const SHOWCASE_CIRCLE_X: f32 = 15.0 + 10.0 - 12.0;
const SHOWCASE_LABEL_X: f32 = 44.0 - 12.0;
const SHOWCASE_BAR: f32 = 8.0;
const SHOWCASE_FACE: f32 = 16.0;

fn showcase_ballot(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: crate::i18n::Locale,
    ballot: &Ballot<'_>,
    width: f32,
    actions: &mut Vec<Action>,
) {
    let Ballot {
        message,
        question,
        options,
        state,
        enabled,
        pending,
    } = *ballot;
    let fill = if message.from_me {
        palette.bubble_out
    } else {
        palette.bubble_in
    };
    let track = palette.text.gamma_multiply(0.10);
    let active = enabled && state.can_vote && !pending;
    let response =
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            // Bubble padding is 8; the title starts 16 below the bubble top.
            ui.add_space(8.0);
            let title = widgets::line(
                ui,
                question,
                theme::TextStyle::TitleCard.font(),
                palette.text,
                width,
                usize::MAX,
            );
            let (rect, _) = ui.allocate_exact_size(title.size(), Sense::hover());
            if ui.is_rect_visible(rect) {
                title.paint(ui, rect.min, palette.text);
            }
            ui.add_space(8.0);
            let hint = if state.selectable == 1 {
                crate::i18n::gettext(locale, "Select one answer")
            } else {
                crate::i18n::gettext(locale, "Select answers")
            };
            let (rect, _) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
            if ui.is_rect_visible(rect) {
                let icon = egui::Rect::from_min_size(
                    pos2(rect.left(), rect.center().y - 8.0),
                    vec2(16.0, 16.0),
                );
                theme::paint_icon(ui, Icon::CheckCheck, icon, 16.0, palette.secondary);
                ui.painter().text(
                    pos2(rect.left() + 20.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    hint,
                    theme::TextStyle::Secondary.font(),
                    palette.secondary,
                );
            }
            ui.add_space(8.0);
            for (index, option) in options.iter().enumerate() {
                let selected = state.selected.contains(&index);
                let count = state.counts.get(index).copied().unwrap_or_default();
                let faces: Vec<_> = if state.hide_voter_names {
                    Vec::new()
                } else {
                    state
                        .votes
                        .iter()
                        .filter(|vote| vote.choices.contains(&index))
                        .take(3)
                        .collect()
                };
                let tally = widgets::line(
                    ui,
                    &count.to_string(),
                    theme::TextStyle::TitleSubpage.font(),
                    palette.text,
                    f32::INFINITY,
                    1,
                );
                let faces_width = if faces.is_empty() {
                    0.0
                } else {
                    SHOWCASE_FACE + (faces.len() - 1) as f32 * 10.0 + 6.0
                };
                let side = if count > 0 {
                    tally.size().x + faces_width + 8.0
                } else {
                    0.0
                };
                let label = widgets::line(
                    ui,
                    option,
                    theme::TextStyle::BodyLarge.font(),
                    palette.text,
                    (width - SHOWCASE_LABEL_X - side).max(50.0),
                    3,
                );
                let label_height = label.size().y.max(20.0);
                let bar_offset = 8.0 + (label_height + 2.0).max(20.0);
                let (rect, response) = ui.allocate_exact_size(
                    vec2(width, SHOWCASE_ROW.max(bar_offset + SHOWCASE_BAR + 12.0)),
                    if active {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                if ui.is_rect_visible(rect) {
                    let label_top = rect.top() + 8.0;
                    let middle = label_top + 10.0;
                    let center = pos2(rect.left() + SHOWCASE_CIRCLE_X, middle);
                    if selected {
                        ui.painter().circle_filled(center, 10.0, palette.text);
                        theme::paint_icon(
                            ui,
                            Icon::Check,
                            egui::Rect::from_center_size(center, vec2(14.0, 14.0)),
                            14.0,
                            fill,
                        );
                    } else {
                        ui.painter().circle_stroke(
                            center,
                            9.0,
                            Stroke::new(2.0, palette.secondary),
                        );
                    }
                    label.paint(
                        ui,
                        pos2(rect.left() + SHOWCASE_LABEL_X, label_top),
                        palette.text,
                    );
                    if count > 0 {
                        let right = rect.right();
                        ui.painter().galley(
                            pos2(right - tally.size().x, middle - tally.size().y / 2.0),
                            tally.galley.clone(),
                            palette.text,
                        );
                        let mut x = right - tally.size().x - 6.0 - SHOWCASE_FACE;
                        for vote in faces.iter().rev() {
                            let face = egui::Rect::from_min_size(
                                pos2(x, middle - SHOWCASE_FACE / 2.0),
                                vec2(SHOWCASE_FACE, SHOWCASE_FACE),
                            );
                            ui.painter().circle_filled(
                                face.center(),
                                SHOWCASE_FACE / 2.0 + 1.0,
                                fill,
                            );
                            widgets::paint_avatar(ui, palette, face, &vote.name, &vote.id, None);
                            x -= 10.0;
                        }
                    }
                    let track_rect = egui::Rect::from_min_max(
                        pos2(rect.left() + SHOWCASE_LABEL_X, rect.top() + bar_offset),
                        pos2(rect.right(), rect.top() + bar_offset + SHOWCASE_BAR),
                    );
                    ui.painter()
                        .rect_filled(track_rect, SHOWCASE_BAR / 2.0, track);
                    if state.voters > 0 && count > 0 {
                        let fraction = (count as f32 / state.voters as f32).min(1.0);
                        let bar = egui::Rect::from_min_size(
                            track_rect.min,
                            vec2(
                                (track_rect.width() * fraction).max(SHOWCASE_BAR),
                                SHOWCASE_BAR,
                            ),
                        );
                        ui.painter()
                            .rect_filled(bar, SHOWCASE_BAR / 2.0, palette.text);
                    }
                }
                ui.ctx().data_mut(|data| {
                    data.insert_temp(
                        super::conversation::bubble_id(&message.chat, &message.id)
                            .with(("poll-option", index)),
                        rect,
                    )
                });
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::CheckBox, active, selected, option)
                });
                if active
                    && response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    && let Some(choices) = selection_after_click(state, index)
                {
                    actions.push(Action::VotePoll {
                        chat: message.chat.clone(),
                        message: message.id.clone(),
                        choices,
                    });
                }
            }
            let status = if pending {
                Some(crate::i18n::gettext(locale, "Sending vote…"))
            } else if state.refresh_failed {
                Some(crate::i18n::gettext(
                    locale,
                    "Waiting for your phone · earlier votes may be missing",
                ))
            } else if state.refreshing && !state.history_complete {
                Some(crate::i18n::gettext(
                    locale,
                    "Loading earlier votes from your phone…",
                ))
            } else if !state.can_vote {
                Some(crate::i18n::gettext(
                    locale,
                    "Voting key unavailable · use your phone",
                ))
            } else if !enabled {
                Some(crate::i18n::gettext(locale, "Reconnect to vote"))
            } else {
                None
            };
            if let Some(status) = status {
                widgets::rich_text(ui, &status, theme::TextStyle::Micro.font(), palette.dim);
            }
        });
    if enabled
        && state.refresh_needed
        && !state.refreshing
        && ui.is_rect_visible(response.response.rect)
    {
        actions.push(Action::RefreshPoll {
            chat: message.chat.clone(),
            message: message.id.clone(),
        });
    }
}

/// The message timestamp stays above this full-width action, like interactive cards.
pub fn results_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: crate::i18n::Locale,
    message: &Message,
    width: f32,
    actions: &mut Vec<Action>,
) {
    let Content::Poll { state, .. } = &message.content else {
        return;
    };
    let enabled = state.voters > 0;
    // WDS: a 37 high footer across the whole bubble, under a 1 px rule in
    // the track colour (`enquete-wds.md` §1).
    let showcase = palette.showcase();
    let (height, inset, below) = if showcase {
        (29.0, 12.0, 8.0)
    } else {
        (39.0, 10.0, 5.0)
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let rect = rect.expand2(vec2(inset, 0.0));
    let rect = egui::Rect::from_min_max(rect.min, rect.max + vec2(0.0, below));
    let response = ui.interact(
        rect,
        super::conversation::bubble_id(&message.chat, &message.id).with("poll-results"),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let show_votes = crate::i18n::gettext(locale, "Show votes");
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, enabled, show_votes.as_ref())
    });
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            super::conversation::bubble_id(&message.chat, &message.id).with("poll-results-rect"),
            rect,
        )
    });
    if enabled && (response.hovered() || response.has_focus()) {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius {
                sw: 10,
                se: 10,
                ..Default::default()
            },
            palette.text.gamma_multiply(0.04),
        );
    }
    let (rule, font, ink) = if showcase {
        (
            palette.text.gamma_multiply(0.10),
            theme::TextStyle::LabelButton.font(),
            // WDS `poll-show-votes`.
            egui::Color32::from_rgb(0x21, 0xc0, 0x63),
        )
    } else {
        (
            palette.secondary.gamma_multiply(0.2),
            theme::TextStyle::CompactMedium.font(),
            palette.link,
        )
    };
    ui.painter()
        .hline(rect.x_range(), rect.top(), Stroke::new(1.0, rule));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        crate::i18n::gettext(locale, "Show votes"),
        font,
        if enabled { ink } else { palette.secondary },
    );
    theme::reveal_focus(&response);
    if enabled
        && response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    {
        actions.push(Action::ShowDialog(Dialog::PollResults {
            chat: message.chat.clone(),
            message: message.id.clone(),
        }));
    }
}

pub fn results(app: &mut App, ui: &mut egui::Ui, chat: &str, id: &str) {
    let palette = app.palette;
    let locale = app.locale;
    if palette.showcase() {
        showcase_results(app, ui, chat, id);
        return;
    }
    ui.horizontal(|ui| {
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Poll results"),
            theme::TextStyle::TitleHeader.font(),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    let Some(message) = app
        .conversations
        .get(chat)
        .and_then(|c| c.message(id))
        .cloned()
    else {
        widgets::rich_text(
            ui,
            &crate::i18n::gettext(locale, "This poll is no longer available."),
            theme::TextStyle::Body.font(),
            palette.secondary,
        );
        return;
    };
    let Content::Poll {
        question,
        options,
        state,
    } = &message.content
    else {
        return;
    };
    ui.add_space(12.0);
    widgets::rich_text(
        ui,
        question,
        theme::TextStyle::TitleCard.font(),
        palette.text,
    );
    if !state.history_complete {
        widgets::rich_text(
            ui,
            &crate::i18n::gettext(
                locale,
                "Earlier votes may still be missing. Results update as they arrive.",
            ),
            theme::TextStyle::Meta.font(),
            palette.secondary,
        );
    }
    let height = widgets::dialog_scroll_height(ui);
    let area = egui::ScrollArea::vertical()
        .id_salt(("poll-results", chat, id))
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (index, option) in options.iter().enumerate() {
                ui.add_space(16.0);
                let count = state.counts.get(index).copied().unwrap_or(0);
                let heading = ui.horizontal(|ui| {
                    let width = (ui.available_width() - 70.0).max(1.0);
                    let label = widgets::line(
                        ui,
                        option,
                        theme::TextStyle::BodyStrong.font(),
                        palette.text,
                        width,
                        usize::MAX,
                    );
                    let (rect, _) =
                        ui.allocate_exact_size(vec2(width, label.size().y), Sense::hover());
                    label.paint(ui, rect.min, palette.text);
                    theme::text(
                        ui,
                        crate::i18n::ngettext(locale, "{} vote", "{} votes", count as u32)
                            .replace("{}", &count.to_string()),
                        theme::TextStyle::Meta.font(),
                        palette.secondary,
                    );
                });
                ui.ctx().data_mut(|data| {
                    data.insert_temp(
                        super::conversation::bubble_id(chat, id)
                            .with(("poll-result-option", index)),
                        heading.response.rect,
                    )
                });
                let voters: Vec<_> = state
                    .votes
                    .iter()
                    .filter(|vote| vote.choices.contains(&index))
                    .collect();
                for voter in &voters {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let picture = app.avatar(&voter.id);
                        widgets::avatar(
                            ui,
                            &palette,
                            &voter.name,
                            &voter.id,
                            34.0,
                            picture.as_deref(),
                        );
                        ui.vertical(|ui| {
                            widgets::rich_text(
                                ui,
                                &voter.name,
                                theme::TextStyle::Body.font(),
                                palette.text,
                            );
                            theme::text(
                                ui,
                                crate::util::moment_stamp(app.locale, voter.timestamp),
                                theme::TextStyle::Meta.font(),
                                palette.secondary,
                            );
                        });
                    });
                }
                if !state.hide_voter_names && voters.len() < count {
                    theme::text(
                        ui,
                        crate::i18n::gettext(locale, "Participant details are not available yet"),
                        theme::TextStyle::Meta.font(),
                        palette.secondary,
                    );
                }
            }
        });
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            super::conversation::bubble_id(chat, id).with("poll-results-viewport"),
            area.inner_rect,
        )
    });
}

/// Width of the WDS poll details panel (`enquete-wds.md` §3).
pub const SHOWCASE_RESULTS_WIDTH: f32 = 566.0;

/// Side inset of the poll details' text; its voter rows run edge to edge.
const SHOWCASE_RESULTS_INSET: f32 = 20.0;

/// The WDS poll details (`enquete-wds.md` §3): close and title on top, the
/// question at 20 px, each answer with its vote pill (a star on the
/// leading one), then a 68 px row per voter with the list's hover card.
fn showcase_results(app: &mut App, ui: &mut egui::Ui, chat: &str, id: &str) {
    let palette = app.palette;
    let locale = app.locale;
    let inset = SHOWCASE_RESULTS_INSET;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.horizontal(|ui| {
        ui.add_space(inset - 4.0);
        if theme::icon_button(
            ui,
            Icon::X,
            20.0,
            palette.text.gamma_multiply(0.8),
            palette.text,
            &crate::i18n::gettext(locale, "Close"),
        )
        .clicked()
        {
            app.actions.push(Action::CloseDialog);
        }
        ui.add_space(12.0);
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Poll results"),
            theme::TextStyle::ListTitle.font(),
            palette.text,
        );
    });
    showcase_results_body(app, ui, chat, id);
}

/// The WDS poll details under their header: the question, each option with
/// its count and voters (`enquete-wds.md` §3). The side panel draws it.
pub fn showcase_results_body(app: &mut App, ui: &mut egui::Ui, chat: &str, id: &str) {
    let palette = app.palette;
    let locale = app.locale;
    let inset = SHOWCASE_RESULTS_INSET;
    ui.spacing_mut().item_spacing.y = 0.0;
    let padded = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(inset as i8, 0))
            .show(ui, |ui| add(ui));
    };
    let Some(message) = app
        .conversations
        .get(chat)
        .and_then(|c| c.message(id))
        .cloned()
    else {
        ui.add_space(20.0);
        padded(ui, &mut |ui| {
            widgets::rich_text(
                ui,
                &crate::i18n::gettext(locale, "This poll is no longer available."),
                theme::TextStyle::BodyLarge.font(),
                palette.secondary,
            );
        });
        return;
    };
    let Content::Poll {
        question,
        options,
        state,
    } = &message.content
    else {
        return;
    };
    ui.add_space(24.0);
    padded(ui, &mut |ui| {
        // The whole question wraps: the panel never hides it behind "…".
        let width = ui.available_width().max(1.0);
        let lines = widgets::line(
            ui,
            question,
            theme::TextStyle::Headline.font(),
            palette.text,
            width,
            8,
        );
        let (rect, _) = ui.allocate_exact_size(lines.size(), egui::Sense::hover());
        lines.paint(ui, rect.min, palette.text);
        if !state.history_complete {
            ui.add_space(8.0);
            widgets::rich_text(
                ui,
                &crate::i18n::gettext(
                    locale,
                    "Earlier votes may still be missing. Results update as they arrive.",
                ),
                theme::TextStyle::Secondary.font(),
                palette.secondary,
            );
        }
    });
    ui.add_space(8.0);
    let leading = state.counts.iter().copied().max().unwrap_or(0);
    let height = widgets::dialog_scroll_height(ui);
    let area = egui::ScrollArea::vertical()
        .id_salt(("poll-results", chat, id))
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (index, option) in options.iter().enumerate() {
                ui.add_space(16.0);
                let count = state.counts.get(index).copied().unwrap_or(0);
                let pill = crate::i18n::ngettext(locale, "{} vote", "{} votes", count as u32)
                    .replace("{}", &count.to_string());
                let star = leading > 0 && count == leading;
                let width = ui.available_width();
                let text_width = (width - 2.0 * inset - 110.0).max(1.0);
                let label = widgets::line(
                    ui,
                    option,
                    theme::TextStyle::BodyLarge.font(),
                    palette.text,
                    text_width,
                    usize::MAX,
                );
                let row_height = label.size().y.max(28.0);
                let (heading, _) = ui.allocate_exact_size(vec2(width, row_height), Sense::hover());
                label.paint(
                    ui,
                    pos2(
                        heading.left() + inset,
                        heading.center().y - label.size().y / 2.0,
                    ),
                    palette.text,
                );
                widgets::vote_pill(
                    ui,
                    &palette,
                    heading.right() - inset,
                    heading.center().y,
                    &pill,
                    star,
                );
                ui.ctx().data_mut(|data| {
                    data.insert_temp(
                        super::conversation::bubble_id(chat, id)
                            .with(("poll-result-option", index)),
                        heading,
                    )
                });
                ui.add_space(8.0);
                let voters: Vec<_> = state
                    .votes
                    .iter()
                    .filter(|vote| vote.choices.contains(&index))
                    .collect();
                for voter in &voters {
                    let picture = app.avatar(&voter.id);
                    widgets::list_row(
                        ui,
                        &palette,
                        super::conversation::bubble_id(chat, id).with((
                            "poll-voter",
                            index,
                            &voter.id,
                        )),
                        |ui, row| {
                            let photo = egui::Rect::from_center_size(
                                pos2(row.left() + inset + 20.0, row.center().y),
                                vec2(40.0, 40.0),
                            );
                            widgets::paint_avatar(
                                ui,
                                &palette,
                                photo,
                                &voter.name,
                                &voter.id,
                                picture.as_deref(),
                            );
                            let left = photo.right() + 15.0;
                            let width = (row.right() - inset - left).max(1.0);
                            let name = widgets::line(
                                ui,
                                &voter.name,
                                theme::TextStyle::BodyLarge.font(),
                                palette.text,
                                width,
                                1,
                            );
                            let stamp = ui.painter().layout_no_wrap(
                                crate::util::moment_stamp(locale, voter.timestamp),
                                theme::TextStyle::BodyLarge.font(),
                                palette.text.gamma_multiply(0.6),
                            );
                            let total = name.size().y + 2.0 + stamp.size().y;
                            let top = row.center().y - total / 2.0;
                            name.paint(ui, pos2(left, top), palette.text);
                            ui.painter().galley(
                                pos2(left, top + name.size().y + 2.0),
                                stamp,
                                palette.text,
                            );
                        },
                    );
                }
                if !state.hide_voter_names && voters.len() < count {
                    padded(ui, &mut |ui| {
                        theme::text(
                            ui,
                            crate::i18n::gettext(
                                locale,
                                "Participant details are not available yet",
                            ),
                            theme::TextStyle::Secondary.font(),
                            palette.secondary,
                        );
                    });
                }
            }
            ui.add_space(8.0);
        });
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            super::conversation::bubble_id(chat, id).with("poll-results-viewport"),
            area.inner_rect,
        )
    });
}

fn selection_after_click(state: &PollState, index: usize) -> Option<Vec<usize>> {
    let mut choices = state.selected.clone();
    if choices.contains(&index) {
        choices.retain(|&choice| choice != index);
    } else {
        if state.selectable == 1 {
            choices.clear();
        }
        if state.selectable > 0 && choices.len() >= state.selectable {
            return None;
        }
        choices.push(index);
    }
    choices.sort_unstable();
    Some(choices)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visible_polls_request_history_automatically_without_a_control() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut row = crate::archive::tests::message("chat", "poll", 100, false);
        row.content = Content::Poll {
            question: "Lunch?".into(),
            options: vec!["Pizza".into(), "Pasta".into()],
            state: PollState {
                selectable: 1,
                can_vote: true,
                refresh_needed: true,
                ..Default::default()
            },
        };
        let mut actions = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ballot(
                ui,
                &Palette::dark(),
                crate::i18n::Locale::English,
                &row,
                320.0,
                true,
                false,
                &mut actions,
            )
        });
        output.textures_delta.clear();
        assert!(
            actions
                .iter()
                .any(|action| matches!(action, Action::RefreshPoll { .. }))
        );
        let Content::Poll { state, .. } = &mut row.content else {
            panic!("poll")
        };
        state.refreshing = true;
        actions.clear();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ballot(
                ui,
                &Palette::dark(),
                crate::i18n::Locale::English,
                &row,
                320.0,
                true,
                false,
                &mut actions,
            )
        });
        output.textures_delta.clear();
        assert!(
            actions.is_empty(),
            "rendering while waiting cannot submit more requests"
        );
    }

    #[test]
    fn single_and_multiple_choices_can_be_replaced_and_withdrawn() {
        let mut state = PollState {
            selectable: 1,
            selected: vec![0],
            ..Default::default()
        };
        assert_eq!(selection_after_click(&state, 1), Some(vec![1]));
        assert_eq!(selection_after_click(&state, 0), Some(vec![]));
        state.selectable = 2;
        assert_eq!(selection_after_click(&state, 1), Some(vec![0, 1]));
        state.selected.push(1);
        assert_eq!(selection_after_click(&state, 2), None);
        assert_eq!(selection_after_click(&state, 1), Some(vec![0]));
    }
}
