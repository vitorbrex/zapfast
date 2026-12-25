//! Shared avatars, fields, menus, and badges.

use std::path::Path;

use egui::{
    Align, Color32, CornerRadius, Layout, Rect, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2,
};

use fastframe_ui::MessageStatus;
use fastframe_ui::paint::{self, fill_outline};

use crate::bidi;
use crate::emoji;
use crate::model::Delivery;
use crate::theme::{self, Icon, Palette};

/// Laid-out text and its color emoji placements.
pub struct Line {
    pub galley: std::sync::Arc<egui::Galley>,
    placements: Vec<String>,
    accessible_text: String,
    elided: bool,
}

impl Line {
    pub fn size(&self) -> Vec2 {
        self.galley.size()
    }

    pub fn is_elided(&self) -> bool {
        self.elided
    }

    pub fn paint(&self, ui: &Ui, pos: egui::Pos2, fallback: Color32) {
        let response = ui.interact(
            Rect::from_min_size(pos, self.size()),
            ui.scope_id()
                .with(("painted-text", pos.x.to_bits(), pos.y.to_bits())),
            Sense::hover(),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), &self.accessible_text)
        });
        ui.painter().galley(pos, self.galley.clone(), fallback);
        emoji::paint(ui, &self.galley, pos, &self.placements);
    }

    /// Takes the text's room in `ui`, placed as `ui`'s layout places a
    /// widget, and paints it there. Unlike [`Line::paint`] it takes a galley
    /// whose rows egui centred or right-aligned, which sit about its origin
    /// rather than to its right.
    pub fn show(&self, ui: &mut Ui, fallback: Color32) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(self.size(), Sense::hover());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), &self.accessible_text)
        });
        if ui.is_rect_visible(rect) {
            let origin = rect.min - self.galley.rect.min.to_vec2();
            ui.painter().galley(origin, self.galley.clone(), fallback);
            emoji::paint(ui, &self.galley, origin, &self.placements);
        }
        response
    }
}

/// Text wrapped at words within `width`, each row aligned by `halign`, with
/// colour emoji and right-to-left runs in reading order, as a message body
/// is laid out. For user text that is not a message, such as a status.
pub fn paragraph(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
    halign: Align,
) -> Line {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    job.halign = halign;
    let mut placements = Vec::new();
    let format = egui::TextFormat::simple(font, color);
    emoji::append(ui, &mut job, &mut placements, text, &format);
    let galley = bidi::layout_job(ui, job);
    let elided = galley.elided;
    Line {
        galley,
        placements,
        accessible_text: text.to_owned(),
        elided,
    }
}

/// Lays out text within `width` and `max_rows`, with an ellipsis and color emoji.
pub fn line(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
    max_rows: usize,
) -> Line {
    let format = egui::TextFormat::simple(font, color);
    formatted_line(ui, text, format, width, max_rows)
}

/// [`line()`] in a text role, with the role's own line height: for a block of
/// several lines, which the font's bare height sets too tight.
pub fn role_line(
    ui: &Ui,
    text: &str,
    style: theme::TextStyle,
    color: Color32,
    width: f32,
    max_rows: usize,
) -> Line {
    let format = egui::TextFormat {
        line_height: Some(style.line_height()),
        valign: Align::Center,
        ..egui::TextFormat::simple(style.font(), color)
    };
    formatted_line(ui, text, format, width, max_rows)
}

/// [`line()`] underlined, for a link that has to read as one at rest.
pub fn link_line(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
    max_rows: usize,
) -> Line {
    let format = egui::TextFormat {
        underline: Stroke::new(1.0, color),
        ..egui::TextFormat::simple(font, color)
    };
    formatted_line(ui, text, format, width, max_rows)
}

fn formatted_line(
    ui: &Ui,
    text: &str,
    format: egui::TextFormat,
    width: f32,
    max_rows: usize,
) -> Line {
    let single = text.lines().next().unwrap_or_default();
    if max_rows == 1 && single.chars().any(bidi::is_strong_rtl) {
        return rtl_line(ui, text, single, format, width);
    }
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    job.wrap.max_rows = max_rows;
    // Break anywhere for single-line ellipsis; wrap multi-line text at words.
    job.wrap.break_anywhere = max_rows == 1;
    job.wrap.overflow_character = Some('…');
    let mut placements = Vec::new();
    emoji::append(
        ui,
        &mut job,
        &mut placements,
        if max_rows == 1 { single } else { text },
        &format,
    );
    let galley = bidi::layout_job(ui, job);
    let elided = galley.elided;
    Line {
        galley,
        placements,
        accessible_text: text.to_owned(),
        elided,
    }
}

/// One line of text holding right-to-left script, cut to `width` by its
/// logical end. egui cuts a line in the order it lays glyphs out, which for
/// Arabic and Hebrew is already the visual one, so its ellipsis replaced a
/// letter mid-line and the reordered line overflowed its width (#72). The
/// longest start of the text that fits beside an ellipsis is laid out
/// whole instead, so the ellipsis ends the text as a reader expects.
fn rtl_line(ui: &Ui, text: &str, single: &str, format: egui::TextFormat, width: f32) -> Line {
    let layout = |shown: &str| {
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        job.wrap.max_rows = 1;
        let mut placements = Vec::new();
        emoji::append(ui, &mut job, &mut placements, shown, &format);
        (bidi::layout_job(ui, job), placements)
    };
    let (mut galley, mut placements) = layout(single);
    let elided = galley.size().x > width;
    if elided {
        let ends: Vec<usize> = single
            .char_indices()
            .map(|(at, _)| at)
            .skip(1)
            .chain(std::iter::once(single.len()))
            .collect();
        // Longest prefix, in characters, that fits with the ellipsis.
        let (mut low, mut high) = (0, ends.len());
        let mut best = layout("…");
        while low < high {
            let middle = (low + high).div_ceil(2);
            let shown = format!("{}…", single[..ends[middle - 1]].trim_end());
            let candidate = layout(&shown);
            if candidate.0.size().x <= width {
                best = candidate;
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        (galley, placements) = best;
    }
    Line {
        galley,
        placements,
        accessible_text: text.to_owned(),
        elided,
    }
}

/// How long a [`scrolling_text`] rests at each end before it moves.
const SCROLL_REST: f64 = 3.0;
/// The average speed of a [`scrolling_text`] crossing, in points a second.
const SCROLL_SPEED: f64 = 40.0;
/// How wide the faded edge of a [`scrolling_text`] is where the text is cut.
const SCROLL_FADE: f32 = 24.0;

/// Where a line `overflow` points wider than its room is `elapsed` seconds
/// after it appeared: how far it has moved left, and how long until it next
/// needs repainting. It rests at its start, eases across to its end, rests
/// there, and eases back, over and over.
fn scroll_offset(elapsed: f64, overflow: f32) -> (f32, Option<std::time::Duration>) {
    if overflow <= 0.0 {
        return (0.0, None);
    }
    let travel = f64::from(overflow) / SCROLL_SPEED;
    let cycle = 2.0 * (SCROLL_REST + travel);
    let phase = elapsed.max(0.0) % cycle;
    let crossing = |at: f64| {
        let t = (at / travel).clamp(0.0, 1.0);
        // Smoothstep: starts and stops gently, as fast as SCROLL_SPEED on average.
        (t * t * (3.0 - 2.0 * t)) as f32 * overflow
    };
    let rest = |left: f64| Some(std::time::Duration::from_secs_f64(left));
    if phase < SCROLL_REST {
        (0.0, rest(SCROLL_REST - phase))
    } else if phase < SCROLL_REST + travel {
        (
            crossing(phase - SCROLL_REST),
            Some(std::time::Duration::ZERO),
        )
    } else if phase < 2.0 * SCROLL_REST + travel {
        (overflow, rest(2.0 * SCROLL_REST + travel - phase))
    } else {
        let back = phase - 2.0 * SCROLL_REST - travel;
        (overflow - crossing(back), Some(std::time::Duration::ZERO))
    }
}

/// One line of text with color emoji that never leaves the room it is
/// given. Text too wide for it scrolls from end to end, resting at each,
/// and fades into `background` wherever it is cut instead of ending in an
/// ellipsis. Right-to-left text starts at its right edge, where it begins.
pub fn scrolling_text(
    ui: &mut Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    background: Color32,
) -> egui::Response {
    let width = ui.available_width().max(1.0);
    let line = line(ui, text, font, color, f32::INFINITY, 1);
    let (rect, response) = ui.allocate_exact_size(
        vec2(line.size().x.min(width), line.size().y),
        Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
    let overflow = line.size().x - rect.width();
    // The clock starts when this text shows here, and again whenever it was
    // missing from the previous pass (the view closed, or the text changed).
    let id = response.id.with(text);
    let now = ui.input(|input| input.time);
    let pass = ui.ctx().cumulative_pass_nr();
    let since = ui.ctx().data_mut(|data| {
        let (since, seen) = data.get_temp_mut_or(id, (now, pass));
        if *seen + 1 < pass {
            *since = now;
        }
        *seen = pass;
        *since
    });
    let (travelled, repaint) = scroll_offset(now - since, overflow);
    // How much of the line is hidden past the left edge.
    let offset = if bidi::base_rtl(text.lines().next().unwrap_or_default()) {
        overflow.max(0.0) - travelled
    } else {
        travelled
    };
    if let Some(after) = repaint {
        // Decorative: stepped while a screen reader is attached.
        crate::motion::request_frame_after(ui.ctx(), after);
    }
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let mut clipped = ui.new_child(UiBuilder::new().max_rect(rect));
    clipped.set_clip_rect(rect.intersect(ui.clip_rect()));
    let origin = pos2(rect.left() - offset, rect.top());
    clipped.painter().galley(origin, line.galley.clone(), color);
    emoji::paint(&clipped, &line.galley, origin, &line.placements);
    // Each edge fades in as the text starts to run past it.
    let fade = SCROLL_FADE.min(rect.width() / 3.0);
    let strength = |hidden: f32| (hidden / fade).clamp(0.0, 1.0);
    if offset > 0.0 {
        fade_left(
            &clipped,
            rect,
            fade,
            background.gamma_multiply(strength(offset)),
        );
    }
    if overflow - offset > 0.0 {
        fade_right(
            &clipped,
            rect,
            fade,
            background.gamma_multiply(strength(overflow - offset)),
        );
    }
    response
}

/// Allocates one truncated line with color emoji.
pub fn rich_text(ui: &mut Ui, text: &str, font: egui::FontId, color: Color32) -> egui::Response {
    let width = ui.available_width().max(1.0);
    let line = line(ui, text, font, color, width, 1);
    let (rect, response) = ui.allocate_exact_size(line.size(), Sense::hover());
    if ui.is_rect_visible(rect) {
        line.paint(ui, rect.min, color);
    }
    response
}

/// Selectable version of [`rich_text`].
pub fn selectable_rich_text(
    ui: &mut Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
) -> egui::Response {
    let width = ui.available_width().max(1.0);
    let line = line(ui, text, font, color, width, 1);
    let (rect, response) = ui.allocate_exact_size(line.size(), Sense::CLICK | Sense::DRAG);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
    // Register emoji placements so copied text restores the original sequences.
    if let Some(rows) = ui.ctx().data(|data| {
        data.get_temp::<std::sync::Arc<std::sync::Mutex<Vec<crate::transcript::Row>>>>(
            egui::Id::unique("copy-rows"),
        )
    }) {
        rows.lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(crate::transcript::Row {
                header: String::new(),
                body: line.galley.text().to_owned(),
                placements: line.placements.clone(),
                ..Default::default()
            });
    }
    if ui.is_rect_visible(rect) {
        egui::text_selection::LabelSelectionState::label_text_selection(
            ui,
            &response,
            rect.min,
            line.galley.clone(),
            color,
            egui::Stroke::NONE,
        );
        crate::emoji::paint(ui, &line.galley, rect.min, &line.placements);
    }
    response
}

/// Optical alignment: a centred title with an icon beside it. The text is
/// centred on the column's axis; the icon hangs 8 px to its right, outside
/// the centring. A name too long for both is cut before the icon would pass
/// the margin, and the icon never moves the text off the axis. Returns the
/// text's rect and what `trailing` returned.
pub fn centered_title_with_trailing<R>(
    ui: &mut Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    trailing_width: f32,
    trailing: impl FnOnce(&mut Ui) -> R,
) -> (Rect, R) {
    const GAP: f32 = 8.0;
    const HEIGHT: f32 = 30.0;
    let available = ui.available_width();
    // Room for the icon on both sides keeps the text on the axis.
    let room = (available - 2.0 * (trailing_width + GAP)).max(40.0);
    let width = line(ui, text, font.clone(), color, room, 1).size().x;
    let (row, _) = ui.allocate_exact_size(vec2(available, HEIGHT), Sense::hover());
    let text_rect = Rect::from_center_size(row.center(), vec2(width + 1.0, HEIGHT));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(text_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| selectable_rich_text(ui, text, font, color),
    );
    let icon = Rect::from_min_size(
        pos2(text_rect.right() + GAP, row.top()),
        vec2(trailing_width, HEIGHT),
    );
    let inner = ui
        .scope_builder(
            egui::UiBuilder::new()
                .max_rect(icon)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            trailing,
        )
        .inner;
    (text_rect, inner)
}

/// Optical alignment of lists with letter sections (members, contacts): the
/// rules live here so every such list keeps them.
///
/// * The letter's ink, not its text box, is centred on the avatar's vertical
///   axis. A "J" and an "M" have different side bearings, so a box-centred
///   letter drifts off the axis by a pixel or two.
/// * The letter sits `LETTER_TO_AVATAR` above the avatar of its own group, on
///   the 4/8 base. The room above it (the previous group's avatar, plus the
///   rest of the row) is always larger: the letter belongs to the group below.
/// * Text beside an avatar is centred on it by its ink (cap top to baseline),
///   not by its box, whose ascent and descent are unequal.
pub mod section {
    use super::*;

    /// Height of a letter heading row.
    pub const LETTER_ROW: f32 = 24.0;
    /// Space between the letter's ink and the top of the avatar below it.
    pub const LETTER_TO_AVATAR: f32 = 8.0;
    /// Distance from the left edge of the info panel to the centre of a
    /// member's avatar, and of every round tile that sits in the member list.
    pub const AXIS: f32 = 48.0;
    /// Distance from the left edge of the info panel to the start of the text
    /// beside those avatars and tiles (a member's name, "Add members").
    pub const TEXT_COLUMN: f32 = 88.0;

    /// The box around the visible glyphs of `galley`, relative to its origin.
    /// `None` for a line with nothing to see.
    pub fn ink(galley: &egui::Galley) -> Option<Rect> {
        let mut ink: Option<Rect> = None;
        for placed in &galley.rows {
            for glyph in &placed.row.glyphs {
                if glyph.uv_rect.is_nothing() {
                    continue;
                }
                let rect = Rect::from_min_size(
                    placed.pos + glyph.pos.to_vec2() + glyph.uv_rect.offset,
                    glyph.uv_rect.size,
                );
                ink = Some(ink.map_or(rect, |ink| ink.union(rect)));
            }
        }
        ink
    }

    /// Where a capital sits in a line of `font`: its top and its baseline,
    /// relative to the line's origin.
    pub fn cap_span(ui: &Ui, font: egui::FontId) -> (f32, f32) {
        let capital = line(ui, "H", font, Color32::WHITE, 100.0, 1);
        ink(&capital.galley).map_or((0.0, capital.size().y), |ink| (ink.top(), ink.bottom()))
    }

    /// The origin for painting the letter `letter` of a heading in `row`, in a
    /// list whose rows are `row_height` high and whose avatars are
    /// `avatar` wide and centred at `axis_x`.
    pub fn letter_origin(
        row: Rect,
        letter: &Line,
        axis_x: f32,
        row_height: f32,
        avatar: f32,
    ) -> egui::Pos2 {
        let ink = ink(&letter.galley)
            .unwrap_or_else(|| Rect::from_min_size(egui::Pos2::ZERO, letter.size()));
        // The avatar starts this far inside the row below the heading.
        let pad = (row_height - avatar) / 2.0;
        let bottom = row.bottom() + pad - LETTER_TO_AVATAR;
        pos2(axis_x - ink.center().x, bottom - ink.bottom())
    }

    /// The origin y of a name and of the line under it, centred on `center_y`
    /// by ink: from the name's cap top to the last line's baseline. `name` is
    /// its (box height, cap top, baseline); `sub_baseline` is the baseline of
    /// the second line, if any; `gap` is the space between the two boxes.
    pub fn block_tops(
        center_y: f32,
        name: (f32, f32, f32),
        sub_baseline: Option<f32>,
        gap: f32,
    ) -> (f32, f32) {
        let (height, cap_top, baseline) = name;
        let second = height + gap;
        let bottom = sub_baseline.map_or(baseline, |sub| second + sub);
        let top = center_y - (cap_top + bottom) / 2.0;
        (top, top + second)
    }
}

/// An image for a local file, registered so egui's caches for it can be
/// released once it leaves the screen.
pub fn file_image(ui: &Ui, path: &Path) -> egui::Image<'static> {
    let uri = crate::util::image_uri(path);
    crate::image_cache::touch(ui.ctx(), &uri);
    egui::Image::new(uri)
}

/// An image for a local file shown at no more than `size` points, decoded
/// only as large as that needs ([`crate::bounded_image::scaled_uri`]) and
/// registered like [`file_image`].
pub fn scaled_image(ui: &Ui, path: &Path, size: Vec2) -> egui::Image<'static> {
    let uri = crate::bounded_image::scaled_uri(path, size, ui.ctx().pixels_per_point());
    crate::image_cache::touch(ui.ctx(), &uri);
    egui::Image::new(uri)
}

/// The avatar scale. Every avatar takes one of these sides; a size off the
/// scale needs a recorded decision.
pub mod avatar_size {
    /// A mention suggestion's row.
    pub const XS: f32 = 24.0;
    /// Our account, a group message's sender, a reaction's author.
    pub const SM: f32 = 32.0;
    /// A conversation's header, the rail's collapsed list.
    pub const MD: f32 = 40.0;
    /// A chat list row, a search result.
    pub const LG: f32 = 48.0;
    /// A profile on a settings page.
    pub const XL: f32 = 64.0;
    /// A profile on its own page.
    pub const XXL: f32 = 96.0;
    /// A large profile photo.
    pub const XXXL: f32 = 200.0;
}

/// Round profile picture, or id-colored initials when no picture is available.
pub fn avatar(
    ui: &mut Ui,
    palette: &Palette,
    name: &str,
    id: &str,
    size: f32,
    picture: Option<&Path>,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_avatar(ui, palette, rect, name, id, picture);
    }
    response
}

/// A community's avatar: [`avatar`] on a rounded square, so a community
/// reads apart from the round groups and people listed with it.
pub fn community_avatar(
    ui: &mut Ui,
    palette: &Palette,
    name: &str,
    id: &str,
    size: f32,
    picture: Option<&Path>,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_avatar_shaped(
            ui,
            palette,
            rect,
            community_avatar_radius(size),
            name,
            id,
            picture,
        );
    }
    response
}

/// An avatar that acts as a button. It must be created clickable: first
/// creating it for hover and then calling `interact` registers the same id
/// twice, and the unfocusable first registration makes egui drop keyboard
/// focus from it on every frame.
pub fn clickable_avatar(
    ui: &mut Ui,
    palette: &Palette,
    name: &str,
    id: &str,
    size: f32,
    picture: Option<&Path>,
    label: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, size / 2.0);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        paint_avatar(ui, palette, rect, name, id, picture);
    }
    response
}

pub fn paint_avatar(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    name: &str,
    id: &str,
    picture: Option<&Path>,
) {
    paint_avatar_shaped(ui, palette, rect, rect.width() / 2.0, name, id, picture);
}

/// The corner of a community's avatar: a rounded square, a quarter of its
/// side, so a community reads apart from the round groups listed under it.
pub fn community_avatar_radius(size: f32) -> f32 {
    size / 4.0
}

/// The middle square of a `size`d texture, as texture coordinates: a picture
/// that is not square is cut to its centre rather than stretched.
fn centre_square_uv(size: Vec2) -> Rect {
    if size.x <= 0.0 || size.y <= 0.0 || size.x == size.y {
        return Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    }
    if size.x > size.y {
        let side = size.y / size.x;
        Rect::from_min_max(pos2((1.0 - side) / 2.0, 0.0), pos2((1.0 + side) / 2.0, 1.0))
    } else {
        let side = size.x / size.y;
        Rect::from_min_max(pos2(0.0, (1.0 - side) / 2.0), pos2(1.0, (1.0 + side) / 2.0))
    }
}

/// [`paint_avatar`] with a corner of its own: `radius` is half the side for
/// a round avatar, [`community_avatar_radius`] for a community's.
pub fn paint_avatar_shaped(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    radius: f32,
    name: &str,
    id: &str,
    picture: Option<&Path>,
) {
    let size = rect.width();
    let mut painted = false;
    if let Some(picture) = picture {
        // Decoded at the size drawn: a profile picture is 640 pixels a
        // side, and the chat list shows dozens of them at a tenth of that.
        let image = scaled_image(ui, picture, Vec2::splat(size))
            .fit_to_exact_size(Vec2::splat(size))
            .corner_radius(radius);
        match image.load_for_size(ui.ctx(), Vec2::splat(size)) {
            Ok(egui::load::TexturePoll::Ready { texture }) => {
                image.uv(centre_square_uv(texture.size)).paint_at(ui, rect);
                painted = true;
            }
            Ok(egui::load::TexturePoll::Pending { .. }) => {}
            // The file may be gone from the cache folder: wake once the app
            // next checks pictures against the disk, so it fetches it again.
            // A file that is there but unreadable has nothing to wait for.
            Err(_) if !picture.is_file() => {
                ui.ctx().request_repaint_after(crate::app::PICTURE_CHECK);
            }
            Err(_) => {}
        }
    }
    if !painted {
        let fill = palette.avatar(crate::util::hue(id));
        ui.painter().rect_filled(rect, radius, fill);
        match placeholder(name, id) {
            Placeholder::Icon(icon) => {
                theme::paint_icon(ui, icon, rect, size * 0.5, Color32::WHITE);
            }
            Placeholder::Initials(initials) => {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    initials,
                    theme::semibold(size * 0.38),
                    Color32::WHITE,
                );
            }
        }
    }
}

/// What an avatar without a picture shows on its coloured circle.
#[derive(Debug, PartialEq)]
enum Placeholder {
    Icon(Icon),
    Initials(String),
}

/// A group gets the people icon. A person known only by their number gets
/// the person icon: a number's first and last digits would read as a country
/// code they are not (#1209). Everyone else gets their initials.
fn placeholder(name: &str, id: &str) -> Placeholder {
    if crate::model::ChatKind::from_id(id) == crate::model::ChatKind::Group {
        Placeholder::Icon(Icon::Users)
    } else if crate::model::is_number_only(name) {
        Placeholder::Icon(Icon::User)
    } else {
        Placeholder::Initials(crate::util::initials(name))
    }
}

/// The status ring around an avatar: its stroke, and its gap to the picture.
pub const STATUS_RING_WIDTH: f32 = 2.0;
pub const STATUS_RING_GAP: f32 = 2.0;
/// The arc left empty between two posts' segments.
pub const STATUS_RING_SPACE: f32 = 4.0;

/// The ring's colours on `backdrop`: the brand green for a post not seen
/// yet, a grey for one seen. Both keep 3:1, as an icon does.
pub fn status_ring_colors(palette: &Palette, backdrop: Color32) -> (Color32, Color32) {
    (
        theme::readable_on(backdrop, palette.brand(), palette.text, 3.0),
        theme::readable_on(backdrop, palette.dim, palette.text, 3.0),
    )
}

/// The segments of a ring of `count` posts at `radius`, as start and end
/// angles in radians: clockwise from the top, oldest first, with
/// [`STATUS_RING_SPACE`] between two. One post is a whole circle; so many
/// that the spaces would eat the ring keep only as many as fit.
pub fn status_ring_arcs(count: usize, radius: f32) -> Vec<(f32, f32)> {
    use std::f32::consts::{FRAC_PI_2, TAU};
    if count == 0 || radius <= 0.0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![(-FRAC_PI_2, TAU - FRAC_PI_2)];
    }
    let circumference = TAU * radius;
    let fit = (circumference / (2.0 * STATUS_RING_SPACE)).floor().max(1.0) as usize;
    let count = count.min(fit);
    let space = STATUS_RING_SPACE / radius;
    let step = TAU / count as f32;
    (0..count)
        .map(|index| {
            let start = -FRAC_PI_2 + step * index as f32 + space / 2.0;
            (start, start + step - space)
        })
        .collect()
}

/// Rings `avatar` with one segment per post in `seen`, oldest first: green
/// while not seen, grey once seen. Nothing for no posts. The ring stands
/// [`STATUS_RING_GAP`] clear of the picture and keeps the row's size.
pub fn paint_status_ring(
    ui: &Ui,
    palette: &Palette,
    avatar: Rect,
    backdrop: Color32,
    seen: &[bool],
) {
    let radius = avatar.width() / 2.0 + STATUS_RING_GAP + STATUS_RING_WIDTH / 2.0;
    let (fresh, old) = status_ring_colors(palette, backdrop);
    let centre = avatar.center();
    let arcs = status_ring_arcs(seen.len(), radius);
    // Too many posts to draw one each: the last ones shown stand for the
    // rest, so a ring with anything new still ends in green.
    let skip = seen.len() - arcs.len();
    for ((start, end), viewed) in arcs.into_iter().zip(&seen[skip..]) {
        let color = if *viewed { old } else { fresh };
        if seen.len() == 1 {
            ui.painter()
                .circle_stroke(centre, radius, Stroke::new(STATUS_RING_WIDTH, color));
            continue;
        }
        let steps = (((end - start) * radius) / 2.0).ceil().max(2.0) as usize;
        let points = (0..=steps)
            .map(|step| {
                let angle = start + (end - start) * step as f32 / steps as f32;
                centre + radius * Vec2::angled(angle)
            })
            .collect::<Vec<_>>();
        ui.painter().add(egui::Shape::line(
            points,
            Stroke::new(STATUS_RING_WIDTH, color),
        ));
    }
}

pub fn paint_disappearing_badge(ui: &Ui, palette: &Palette, avatar: Rect) {
    let size = (avatar.width() * 0.38).clamp(14.0, 18.0);
    let rect = Rect::from_center_size(
        pos2(avatar.right() - size * 0.15, avatar.bottom() - size * 0.15),
        Vec2::splat(size),
    );
    ui.painter()
        .circle_filled(rect.center(), size * 0.58, palette.surface);
    theme::paint_icon(ui, Icon::Timer, rect, size, palette.accent);
}

/// The disappearing-messages timer at the avatar's top right corner, for an
/// avatar whose bottom right corner holds the presence dot.
pub fn paint_disappearing_badge_top(ui: &Ui, palette: &Palette, avatar: Rect) {
    let size = (avatar.width() * 0.38).clamp(14.0, 18.0);
    let rect = Rect::from_center_size(
        pos2(avatar.right() - size * 0.15, avatar.top() + size * 0.15),
        Vec2::splat(size),
    );
    ui.painter()
        .circle_filled(rect.center(), size * 0.58, palette.surface);
    theme::paint_icon(ui, Icon::Timer, rect, size, palette.accent);
}

/// Diameter of the presence dot on a 40 point avatar.
const PRESENCE_DOT: f32 = 10.0;
/// Width of the ring that cuts the presence dot out of the picture.
const PRESENCE_RING: f32 = 3.0;

/// Whether someone is online, as a dot on the bottom right of their round
/// `avatar`, as Discord shows it: green online, grey away. A ring of `ring`,
/// the colour behind the avatar, cuts the dot out of the picture.
pub fn paint_presence_dot(ui: &Ui, palette: &Palette, avatar: Rect, online: bool, ring: Color32) {
    let scale = avatar.width() / 40.0;
    // On the circle's edge, at 45 degrees down to the right.
    let center =
        avatar.center() + Vec2::splat(avatar.width() / 2.0 * std::f32::consts::FRAC_1_SQRT_2);
    let dot = PRESENCE_DOT * scale / 2.0;
    ui.painter()
        .circle_filled(center, dot + PRESENCE_RING * scale, ring);
    ui.painter().circle_filled(
        center,
        dot,
        if online {
            palette.brand()
        } else {
            palette.deemphasized()
        },
    );
}

/// Outgoing-message status ticks.
pub fn ticks(ui: &Ui, palette: &Palette, rect: Rect, status: Delivery) {
    ticks_in(ui, palette, rect, status, palette.secondary);
}

/// Status ticks with `plain` for the states that are not read or failed,
/// for ticks drawn over a picture.
pub fn ticks_in(ui: &Ui, palette: &Palette, rect: Rect, status: Delivery, plain: Color32) {
    let Some(mark) = tick_status(status) else {
        return;
    };
    let color = match status {
        Delivery::Read | Delivery::Played => palette.read,
        Delivery::Failed => palette.danger,
        _ => plain,
    };
    let square = Rect::from_center_size(rect.center(), Vec2::splat(rect.height()));
    paint::message_status(ui.painter(), square, mark, color);
}

/// The mark for a delivery state, if it has one: a clock while sending,
/// one tick when sent, two as tall as each other, as people know them from
/// their phone, when delivered, read or played, and an alert when sending
/// failed. Drawn as strokes, they stay crisp at fractional scales.
pub fn tick_status(status: Delivery) -> Option<MessageStatus> {
    Some(match status {
        Delivery::None => return None,
        Delivery::Pending => MessageStatus::Sending,
        Delivery::Sent => MessageStatus::Sent,
        Delivery::Delivered => MessageStatus::Delivered,
        Delivery::Read => MessageStatus::Read,
        Delivery::Played => MessageStatus::Played,
        Delivery::Failed => MessageStatus::Failed,
    })
}

/// Size of an unread count: 12/600, as on the reference.
const BADGE_SIZE: f32 = 12.0;

/// A badge's count, capped at "99+".
fn badge_label(count: u32) -> String {
    if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    }
}

/// How wide [`unread_indicator`] draws, so a row can end it on the same edge
/// as the time above it.
pub fn unread_indicator_width(ui: &Ui, count: u32, marked: bool) -> f32 {
    if count > 0 {
        let galley = ui.painter().layout_no_wrap(
            badge_label(count),
            theme::TextStyle::Badge.font(),
            Color32::WHITE,
        );
        (galley.size().x + 12.0).max(20.0)
    } else if marked {
        10.0
    } else {
        0.0
    }
}

/// Chat-row unread badge.
pub fn badge(ui: &Ui, palette: &Palette, at: egui::Pos2, count: u32, muted: bool) -> f32 {
    let ink = if muted {
        palette.on_accent
    } else {
        palette.dot_ink()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(badge_label(count), theme::semibold(BADGE_SIZE), ink);
    let width = (galley.size().x + 12.0).max(20.0);
    let rect = Rect::from_center_size(at, vec2(width, 20.0));
    let fill = if muted { palette.dim } else { palette.dot() };
    ui.painter().rect_filled(rect, 10.0, fill);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, ink);
    width
}

/// Height of [`icon_badge`], without its ring.
pub const ICON_BADGE_HEIGHT: f32 = 14.0;
/// The ring around [`icon_badge`], in the colour behind it.
pub const ICON_BADGE_RING: f32 = 1.5;

/// A count on an icon's top-right corner, as a rail destination carries:
/// smaller than a chat row's badge, so most of the icon shows, and ringed in
/// `ring`, the colour behind it (no ring where that colour cannot be painted
/// twice). A wide count ("99+") moves left rather than past `max_right`.
/// Returns the badge's rectangle, room for the ring included.
pub fn icon_badge(
    ui: &Ui,
    palette: &Palette,
    icon: Rect,
    count: u32,
    ring: Option<Color32>,
    max_right: f32,
) -> Rect {
    let galley =
        ui.painter()
            .layout_no_wrap(badge_label(count), theme::semibold(9.0), palette.dot_ink());
    let size = vec2(
        (galley.size().x + 8.0).max(ICON_BADGE_HEIGHT),
        ICON_BADGE_HEIGHT,
    );
    let mut center = pos2(icon.right(), icon.top() - 1.0);
    center.x = center.x.min(max_right - ICON_BADGE_RING - size.x / 2.0);
    let rect = Rect::from_center_size(center, size);
    let outer = rect.expand(ICON_BADGE_RING);
    let painter = ui.painter();
    if let Some(ring) = ring {
        painter.rect_filled(outer, outer.height() / 2.0, ring);
    }
    painter.rect_filled(rect, rect.height() / 2.0, palette.dot());
    painter.galley(
        rect.center() - galley.size() / 2.0,
        galley,
        palette.dot_ink(),
    );
    outer
}

/// "@" in the round of a count badge: an unread message mentions us.
pub fn mention_badge(ui: &Ui, palette: &Palette, at: egui::Pos2) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        "@".to_owned(),
        theme::TextStyle::Badge.font(),
        palette.dot_ink(),
    );
    let rect = Rect::from_center_size(at, vec2(20.0, 20.0));
    ui.painter()
        .circle_filled(rect.center(), 10.0, palette.dot());
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        palette.dot_ink(),
    );
    20.0
}

/// Empty unread reminder: the same round as a count badge, with no digit.
pub fn unread_dot(ui: &Ui, palette: &Palette, at: egui::Pos2, muted: bool) -> f32 {
    let fill = if muted { palette.dim } else { palette.dot() };
    ui.painter().circle_filled(at, 5.0, fill);
    10.0
}

/// The unread mark beside a chat: a numbered badge while messages are pending,
/// an empty dot for a chat marked unread by hand, nothing otherwise.
pub fn unread_indicator(
    ui: &Ui,
    palette: &Palette,
    at: egui::Pos2,
    count: u32,
    marked: bool,
    muted: bool,
) -> f32 {
    if count > 0 {
        badge(ui, palette, at, count, muted)
    } else if marked {
        unread_dot(ui, palette, at, muted)
    } else {
        0.0
    }
}

/// Moves the scroll area `id` to `offset` the next time it is shown, where
/// it takes [`take_scroll_offset`]. egui keeps the offset inside
/// `scroll_area::State` and sets it only through the area's builder.
pub fn scroll_offset_later(ctx: &egui::Context, id: egui::Id, offset: Vec2) {
    ctx.data_mut(|data| data.insert_temp(pending_offset_id(id), offset));
}

/// The offset [`scroll_offset_later`] asked the scroll area `id` to move to,
/// once.
pub fn take_scroll_offset(ctx: &egui::Context, id: egui::Id) -> Option<Vec2> {
    ctx.data_mut(|data| data.remove_temp::<Vec2>(pending_offset_id(id)))
}

fn pending_offset_id(id: egui::Id) -> egui::Id {
    id.with("pending-offset")
}

/// The height of a dialog's scrolling body: it grows with the content until
/// the whole dialog takes the window's height less a margin, up to a cap, and
/// then scrolls. Poll results set the measure; give the scroll area this as
/// both its maximum and its minimum scrolled height, so a modal does not
/// shrink it to the space below its first, smaller position.
pub fn dialog_scroll_height(ui: &Ui) -> f32 {
    // What the dialog has laid out above the scroll area: its title, and
    // anything else that stays in place.
    let above = (ui.cursor().top() - ui.min_rect().top()).max(0.0);
    (ui.ctx().content_rect().height() - 158.0 - above)
        .min(592.0 - above)
        .max(100.0)
}

/// Minimum width needed for menu labels.
pub fn menu_width(ui: &Ui, labels: &[&str], icons: bool) -> f32 {
    let widest = labels
        .iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(
                    label.to_string(),
                    theme::TextStyle::Body.font(),
                    Color32::WHITE,
                )
                .size()
                .x
        })
        .fold(0.0, f32::max);
    // A row's insets around its text, then `menu_frame`'s margin and its 1-point stroke on each
    // side: without the stroke the widest label lost its last letters.
    widest + if icons { 52.0 } else { 22.0 } + MENU_FRAME_EXTRA
}

/// What `menu_frame` adds to a menu's width: its 6-point margin and its
/// 1-point stroke, on each side.
const MENU_FRAME_EXTRA: f32 = 2.0 * (6.0 + 1.0);

/// The room a submenu leaves between itself and the window's edges.
const SUBMENU_WINDOW_GAP: f32 = 8.0;

/// The width of a submenu's rows: as wide as the widest of `items`, but
/// never wider than the window, where a long label (a custom sound's file
/// name) ends in an ellipsis instead of running off screen.
fn submenu_width(ui: &Ui, items: &[&str]) -> f32 {
    // `menu_width` counts `menu_frame`'s margin and stroke, and the submenu
    // brings its own frame around the rows.
    let fit = menu_width(ui, items, true) - MENU_FRAME_EXTRA;
    let room = ui.ctx().content_rect().width() - MENU_FRAME_EXTRA - 2.0 * SUBMENU_WINDOW_GAP;
    fit.min(room.max(0.0))
}

/// A context-menu entry that opens a submenu, drawn like the plain entries
/// beside it, with a chevron. The submenu is as wide as the widest of
/// `items`, its rows' labels: otherwise its rows take egui's whole
/// `menu_width` and leave a wide blank strip after their text.
pub fn submenu<R>(
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    items: &[&str],
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<egui::InnerResponse<R>> {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, MENU_ROW_HEIGHT), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    note_menu_row(ui, response.id, label);
    let open = egui::Popup::is_id_open(
        ui.ctx(),
        egui::containers::menu::SubMenu::id_from_widget_id(response.id),
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() || open {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(MENU_ROW_RADIUS),
                palette.menu_hover(),
            );
        }
        let icon_rect =
            Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(18.0));
        icon.image(palette.text, 18.0).paint_at(ui, icon_rect);
        let chevron = Rect::from_center_size(
            pos2(rect.right() - 16.0, rect.center().y),
            Vec2::splat(16.0),
        );
        Icon::ChevronRight
            .image(palette.secondary, 16.0)
            .paint_at(ui, chevron);
        let x = rect.left() + 40.0;
        let mut job = egui::text::LayoutJob::simple_singleline(
            label.to_string(),
            theme::TextStyle::Body.font(),
            palette.text,
        );
        job.wrap = egui::text::TextWrapping {
            max_width: (chevron.left() - 6.0 - x).max(0.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('\u{2026}'),
        };
        let galley = crate::bidi::layout_job(ui, job);
        ui.painter().galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            palette.text,
        );
    }
    let width = submenu_width(ui, items);
    egui::containers::menu::SubMenu::new().show(ui, &response, |ui| {
        ui.set_width(width);
        add_contents(ui)
    })
}

pub fn menu_item(ui: &mut Ui, palette: &Palette, icon: Option<Icon>, label: &str) -> bool {
    menu_item_enabled(ui, palette, icon, label, true)
}

/// A destructive or leaving row's hover: the danger colour, faint, so the
/// row stays readable in the danger colour on it.
pub fn menu_danger_hover(palette: &Palette) -> Color32 {
    palette.danger.gamma_multiply(0.12)
}

/// A destructive row's icon and label: the danger colour, lifted toward the
/// text colour only as far as 4.5:1 on its own hover over the popup needs.
pub fn menu_danger_ink(palette: &Palette) -> Color32 {
    let hover = palette.overlay.lerp_to_gamma(palette.danger, 0.12);
    theme::readable_on(hover, palette.danger, palette.text, 4.5)
}

/// A row that deletes, leaves or logs out: icon and label in the danger
/// colour, and a faint danger hover.
pub fn menu_item_danger(ui: &mut Ui, palette: &Palette, icon: Option<Icon>, label: &str) -> bool {
    menu_item_danger_enabled(ui, palette, icon, label, true)
}

/// [`menu_item_danger`], greyed out and not chosen unless `enabled`.
pub fn menu_item_danger_enabled(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> bool {
    let response = menu_item_danger_response(ui, palette, icon, label, enabled);
    enabled && response.clicked()
}

/// [`menu_item_danger_enabled`]'s response, for a menu that needs the
/// row's id.
pub fn menu_item_danger_response(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> egui::Response {
    menu_item_row(
        ui, palette, icon, None, None, label, label, enabled, enabled, true, false,
    )
}

pub fn menu_item_enabled(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> bool {
    // Drawn either way: a disabled item still shows, greyed out.
    let response = menu_item_response(ui, palette, icon, label, enabled);
    enabled && response.clicked()
}

/// A menu item as [`menu_item_enabled`] draws it, returning its response,
/// for a menu that needs the item's id (to focus it from the keyboard).
pub fn menu_item_response(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> egui::Response {
    menu_item_named(ui, palette, icon, label, label, enabled)
}

/// The room between a row's label and the shortcut at its end.
const MENU_SHORTCUT_GAP: f32 = 24.0;

/// The width of a menu whose one row is `label` with `shortcut` at its end.
pub fn menu_shortcut_width(ui: &Ui, label: &str, shortcut: &str) -> f32 {
    let shortcut = ui.painter().layout_no_wrap(
        shortcut.to_owned(),
        theme::TextStyle::Caption.font(),
        Color32::WHITE,
    );
    menu_width(ui, &[label], false) + MENU_SHORTCUT_GAP + shortcut.size().x
}

/// A menu row without an icon, its keyboard shortcut at the end.
pub fn menu_item_shortcut(ui: &mut Ui, palette: &Palette, label: &str, shortcut: &str) -> bool {
    let response = menu_item_response(ui, palette, None, label, true);
    let galley = ui.painter().layout_no_wrap(
        shortcut.to_owned(),
        theme::TextStyle::Caption.font(),
        palette.dim,
    );
    let at = pos2(
        response.rect.right() - 11.0 - galley.size().x,
        response.rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(at, galley, palette.dim);
    response.clicked()
}

/// As [`menu_item_response`], with a screen reader name that differs from the
/// visible `label`, for a row whose unavailability needs explaining.
pub fn menu_item_named(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    accessible: &str,
    enabled: bool,
) -> egui::Response {
    menu_item_focusable(ui, palette, icon, label, accessible, enabled, enabled)
}

/// [`menu_item_named`] whose row can take focus even when disabled, for a
/// menu opened to read one: the screen reader then says it is unavailable,
/// and why, from its name.
pub fn menu_item_focusable(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    accessible: &str,
    enabled: bool,
    focusable: bool,
) -> egui::Response {
    menu_item_row(
        ui, palette, icon, None, None, label, accessible, enabled, focusable, false, false,
    )
}

/// A row of a selection menu (one value among several). Every row keeps the
/// check column on the left, so all labels line up; only the chosen row
/// shows the check, with no fill and no edge of its own. The menus of the
/// design system (`fastframe_ui::MenuItem::checked`) draw the same row.
pub fn menu_check_item(ui: &mut Ui, palette: &Palette, label: &str, checked: bool) -> bool {
    menu_item_row(
        ui,
        palette,
        None,
        None,
        Some(checked),
        label,
        label,
        true,
        true,
        false,
        true,
    )
    .clicked()
}

/// What a [`dropdown_menu`] row picked: one of its options, or one of the
/// actions after them (as "Choose a file…").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownPick {
    Option(usize),
    Action(usize),
}

/// The design system's dropdown list, the one every dropdown of the app
/// opens: its `options` (label, whether chosen) as check rows, whose labels
/// all start at the same x, the check column kept on every row; then, after
/// a divider, its `actions`, rows that do something rather than pick a
/// value, their labels on the options' x. A hovered row shows a 1 px edge
/// of at least 3:1 against the menu. Returns what was picked this frame.
pub fn dropdown_menu(
    ui: &mut Ui,
    palette: &Palette,
    options: &[(String, bool)],
    actions: &[String],
) -> Option<DropdownPick> {
    let mut picked = None;
    for (index, (option, chosen)) in options.iter().enumerate() {
        if menu_check_item(ui, palette, option, *chosen) {
            picked = Some(DropdownPick::Option(index));
        }
    }
    if !actions.is_empty() {
        if !options.is_empty() {
            menu_separator(ui, palette);
        }
        for (index, action) in actions.iter().enumerate() {
            let clicked = menu_item_row(
                ui, palette, None, None, None, action, action, true, true, false, true,
            )
            .clicked();
            if clicked {
                picked = Some(DropdownPick::Action(index));
            }
        }
    }
    picked
}

/// The edge a hovered [`dropdown_menu`] row draws: the menu's own outline
/// colour, at least 3:1 against the menu's fill, so the row under the pointer
/// shows on every theme without darkening its fill under the label.
fn dropdown_hover_edge(palette: &Palette) -> Color32 {
    // The popup's own edge, stepped further toward the text until it
    // reaches 3:1 against the menu's fill in this palette.
    let menu = palette.popover();
    let mut edge = palette.popover_edge();
    let mut step = 0.0;
    while crate::theme::contrast(edge, menu) < 3.0 && step < 1.0 {
        step += 0.05;
        edge = crate::theme::blend(palette.popover_edge(), palette.text, step);
    }
    edge
}

/// A menu row whose icon keeps its own color, as the attach menu's.
pub fn menu_item_tinted(
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    tint: Color32,
    label: &str,
) -> bool {
    menu_item_row(
        ui,
        palette,
        Some(icon),
        Some(tint),
        None,
        label,
        label,
        true,
        true,
        false,
        false,
    )
    .clicked()
}

#[allow(clippy::too_many_arguments)]
fn menu_item_row(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    tint: Option<Color32>,
    check: Option<bool>,
    label: &str,
    accessible: &str,
    enabled: bool,
    focusable: bool,
    danger: bool,
    // A row of a dropdown list: the check column kept even on a row with no
    // check (an action), and an edge on hover.
    dropdown: bool,
) -> egui::Response {
    let danger = danger && enabled;
    let width = ui.available_width();
    // A disabled row still takes the click, so it does not reach a widget
    // under the menu; `Sense::CLICK` is not focusable, so Tab skips it.
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, MENU_ROW_HEIGHT),
        if focusable {
            Sense::click()
        } else {
            Sense::CLICK
        },
    );
    theme::reveal_focus(&response);
    response.widget_info(|| match check {
        Some(checked) => egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            enabled && ui.is_enabled(),
            checked,
            accessible,
        ),
        None => {
            egui::WidgetInfo::labeled(egui::Role::Button, enabled && ui.is_enabled(), accessible)
        }
    });
    if focusable {
        note_menu_row(ui, response.id, label);
    }
    // Set when the label is cut: two long device names can start alike.
    let mut cut = false;
    if ui.is_rect_visible(rect) {
        // The showcase's rows, measured: an 18 px icon in the label's
        // colour 11 px in, the 14 px label 40 px in.
        // Pointer and keyboard focus share one highlight: the layer's own
        // focus ring is off (`no_focus_ring_in_layer`), so a focused row
        // never gets a block and an edge of its own.
        if (response.hovered() || response.has_focus()) && enabled {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(MENU_ROW_RADIUS),
                if danger {
                    menu_danger_hover(palette)
                } else {
                    palette.menu_hover()
                },
            );
            if dropdown {
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(MENU_ROW_RADIUS),
                    egui::Stroke::new(1.0, dropdown_hover_edge(palette)),
                    egui::StrokeKind::Inside,
                );
            }
        }
        let color = if !enabled {
            palette.dim
        } else if danger {
            menu_danger_ink(palette)
        } else {
            palette.text
        };
        let (inset, size, gap, font) = (11.0, 18.0, 29.0, theme::TextStyle::Body);
        let mut x = rect.left() + inset;
        let icon = match check {
            Some(true) => Some(Icon::Check),
            Some(false) => None,
            None => icon,
        };
        if let Some(icon) = icon {
            let icon_rect =
                Rect::from_center_size(pos2(x + size / 2.0, rect.center().y), Vec2::splat(size));
            icon.image(
                if !enabled {
                    palette.dim
                } else if danger {
                    menu_danger_ink(palette)
                } else if let Some(tint) = tint {
                    tint
                } else {
                    palette.text
                },
                size,
            )
            .paint_at(ui, icon_rect);
        }
        if icon.is_some() || check.is_some() || dropdown {
            x += gap;
        }
        let mut job =
            egui::text::LayoutJob::simple_singleline(label.to_string(), font.font(), color);
        job.wrap = egui::text::TextWrapping {
            max_width: (rect.right() - 10.0 - x).max(0.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('\u{2026}'),
        };
        let galley = crate::bidi::layout_job(ui, job);
        cut = galley.elided;
        ui.painter().galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
    }
    if enabled && response.clicked() {
        ui.close();
    }
    let response = if cut {
        response.on_hover_text(label)
    } else {
        response
    };
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A menu row that takes focus, as letter navigation knows it.
#[derive(Clone)]
struct MenuRow {
    layer: egui::LayerId,
    id: egui::Id,
    /// The letter its label starts with, folded as [`fold_letter`] folds.
    letter: Option<char>,
}

/// The rows that take focus in the menus drawn so far in this pass, in the
/// order they were drawn, which is the order Tab and the arrows walk them,
/// and those of the pass before.
#[derive(Clone, Default)]
struct MenuRows {
    pass: u64,
    rows: Vec<MenuRow>,
    before: (u64, Vec<MenuRow>),
}

fn menu_rows_id() -> egui::Id {
    egui::Id::unique("menu-rows")
}

/// Notes a menu row that takes focus, for [`menu_letters`].
fn note_menu_row(ui: &Ui, id: egui::Id, label: &str) {
    // A popup's first pass only measures it: nothing in it takes focus yet.
    if ui.is_sizing_pass() || !ui.is_enabled() {
        return;
    }
    let pass = ui.ctx().cumulative_pass_nr();
    let row = MenuRow {
        layer: ui.layer_id(),
        id,
        letter: first_letter(label),
    };
    ui.ctx().data_mut(|data| {
        let rows = data.get_temp_mut_or_default::<MenuRows>(menu_rows_id());
        if rows.pass != pass {
            rows.before = (rows.pass, std::mem::take(&mut rows.rows));
            rows.pass = pass;
        }
        rows.rows.push(row);
    });
}

/// The menu rows drawn in the pass before this one: the menus as they are
/// on screen while this pass reads its input.
fn last_menu_rows(ctx: &egui::Context) -> Vec<MenuRow> {
    let Some(before) = ctx.cumulative_pass_nr().checked_sub(1) else {
        return Vec::new();
    };
    ctx.data(|data| data.get_temp::<MenuRows>(menu_rows_id()))
        .map(|rows| {
            if rows.pass == before {
                rows.rows
            } else if rows.before.0 == before {
                rows.before.1
            } else {
                Vec::new()
            }
        })
        .unwrap_or_default()
}

/// The letter a label is found by: its first letter or digit, past any
/// emoji, quote, symbol or direction mark before it.
fn first_letter(label: &str) -> Option<char> {
    label
        .chars()
        .find(|letter| letter.is_alphanumeric())
        .map(fold_letter)
}

/// A letter as letter navigation compares it: in lower case, and an alef
/// with a hamza or madda as the plain alef, the key most layouts type it
/// with.
fn fold_letter(letter: char) -> char {
    match letter {
        '\u{623}' | '\u{625}' | '\u{622}' | '\u{671}' => '\u{627}',
        _ => letter.to_lowercase().next().unwrap_or(letter),
    }
}

/// Moves through the menu that has keyboard focus by letter, as a desktop
/// menu does: each typed character moves focus to the next row whose label
/// starts with it, from the focused row on, wrapping at the end, so the
/// same letter again goes on to the next such row. The row is not chosen:
/// Enter or Space chooses it. A row Tab and the arrows skip, such as a
/// disabled one, is skipped here too.
///
/// It reads what was typed, not which keys were pressed, so it follows any
/// keyboard layout, Arabic too. While a menu row has focus, what is typed
/// goes to no one else, nor do the keys that typed it, so a letter never
/// reaches a shortcut such as the message list's R or the message field.
/// Space, which presses the focused row, is left alone. Called first thing
/// in a frame, before anything else reads its keys.
pub fn menu_letters(ctx: &egui::Context) {
    if !egui::Popup::is_any_open(ctx) {
        return;
    }
    let Some(focused) = ctx.memory(|memory| memory.focused()) else {
        return;
    };
    let rows = last_menu_rows(ctx);
    let Some(layer) = rows
        .iter()
        .find(|row| row.id == focused)
        .map(|row| row.layer)
    else {
        return;
    };
    let typed = ctx.input_mut(take_typed);
    let rows: Vec<&MenuRow> = rows.iter().filter(|row| row.layer == layer).collect();
    let letters: Vec<Option<char>> = rows.iter().map(|row| row.letter).collect();
    let mut at = rows.iter().position(|row| row.id == focused);
    for letter in typed {
        if let Some(found) = next_with_letter(&letters, at, letter) {
            at = Some(found);
        }
    }
    if let Some(row) = at.and_then(|at| rows.get(at))
        && row.id != focused
    {
        ctx.memory_mut(|memory| memory.request_focus(row.id));
        // Moving by letter is keyboard navigation, as the arrows are.
        ctx.data_mut(|data| data.insert_temp(theme::keyboard_focus_id(), true));
    }
}

/// Takes this frame's typed text, apart from spaces, and with it the
/// presses that typed it: those of a key that types a character, with no
/// Ctrl, Command or Alt held.
fn take_typed(input: &mut egui::InputState) -> Vec<char> {
    let mut typed = Vec::new();
    input.events.retain(|event| match event {
        egui::Event::Text(text) if !text.trim().is_empty() => {
            typed.extend(text.chars().filter(|letter| !letter.is_whitespace()));
            false
        }
        _ => true,
    });
    if !typed.is_empty() {
        input.events.retain(|event| {
            !matches!(
                event,
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if types_a_character(*key)
                    && !(modifiers.ctrl || modifiers.command || modifiers.mac_cmd || modifiers.alt)
            )
        });
    }
    typed
}

/// Whether `key` stands for a character: a letter, a digit or a sign, not
/// an arrow, Space, Enter or a function key.
fn types_a_character(key: egui::Key) -> bool {
    use egui::Key;
    !matches!(
        key,
        Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp
    ) && key.symbol_or_name().chars().count() == 1
}

/// The index of the next of `letters` after `from` (from the start when
/// None) that is `typed`, wrapping; `from` itself when it is the only one.
/// None when no row starts with it.
fn next_with_letter(letters: &[Option<char>], from: Option<usize>, typed: char) -> Option<usize> {
    if !typed.is_alphanumeric() {
        return None;
    }
    let typed = fold_letter(typed);
    let start = from.map_or(0, |from| from + 1);
    (0..letters.len())
        .map(|step| (start + step) % letters.len())
        .find(|&index| letters[index] == Some(typed))
}

/// A popup menu's corner, rounder than a card's, as menus float.
const MENU_RADIUS: u8 = 16;
/// A menu row's height: room to aim at, as WhatsApp Web's rows give.
const MENU_ROW_HEIGHT: f32 = 36.0;
/// The hovered row's corner, nested inside [`MENU_RADIUS`].
pub(crate) const MENU_ROW_RADIUS: u8 = 12;

pub fn menu_separator(ui: &mut Ui, palette: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    let stroke = egui::Stroke::new(1.0, palette.menu_hover());
    ui.painter()
        .hline(rect.x_range().shrink(6.0), rect.center().y, stroke);
}

/// Shows `frame` raised like a message bubble: the same soft lift shadow
/// below it and the faint raised edge along its top, for surfaces that sit
/// on the chat (the composer, and the strips above it).
pub fn raised<R>(
    ui: &mut Ui,
    palette: &Palette,
    frame: egui::Frame,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let edge = palette.raised_edge(frame.fill);
    paint::raised(ui, frame.shadow(palette.bubble_shadow()), edge, add)
}

/// Shared popup-menu frame: its own fill ([`Palette::popover`]) and a 1 px
/// edge ([`Palette::popover_edge`]), so it stands apart from the card under
/// it; no shadow. The fill is opaque: nothing under the popup shows through.
pub fn menu_frame(palette: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.popover())
        .stroke(egui::Stroke::new(1.0, palette.popover_edge()))
        .corner_radius(CornerRadius::same(MENU_RADIUS))
        .inner_margin(egui::Margin::same(4))
}

/// A text link over a 2 px underline in the link green, the links of the
/// reference's sign-in card (`entrada-qr-wds.md`). The text turns green on
/// hover. `trailing` draws an icon of the text's size after it.
pub fn underlined_link(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    font: egui::FontId,
    trailing: Option<Icon>,
) -> egui::Response {
    const GAP: f32 = 4.0;
    const UNDERLINE: f32 = 2.0;
    let measure = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), palette.text);
    let icon = font.size;
    let text_width = measure.size().x;
    let width = text_width + trailing.map_or(0.0, |_| GAP + icon);
    let height = measure.size().y + 1.0 + UNDERLINE;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let color = if response.hovered() {
        palette.link
    } else {
        palette.text
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let text_height = galley.size().y;
    ui.painter().galley(rect.left_top(), galley, color);
    let underline = rect.top() + text_height + 1.0 + UNDERLINE / 2.0;
    ui.painter().hline(
        rect.left()..=rect.left() + text_width,
        underline,
        Stroke::new(UNDERLINE, palette.link),
    );
    if let Some(trailing) = trailing {
        let slot = Rect::from_min_size(
            pos2(rect.left() + text_width + GAP, rect.top()),
            vec2(icon, text_height),
        );
        theme::paint_icon(ui, trailing, slot, icon, color);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A one-line text button in the link colour, such as the action of a toast.
/// It underlines on hover and shows the hand, so it reads as clickable.
pub fn text_link(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    font: egui::FontId,
) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, palette.link);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(0.0, 6.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    theme::reveal_focus(&response);
    let at = pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    let underline = at.y + galley.size().y;
    let width = galley.size().x;
    ui.painter().galley(at, galley, palette.link);
    if response.hovered() || response.has_focus() {
        ui.painter().hline(
            rect.left()..=rect.left() + width,
            underline,
            Stroke::new(1.0, palette.link),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A value the user can copy with one click (a phone number, an e-mail):
/// one line starting at `at` (its left edge, vertically centred). On hover or
/// focus the hand shows, the text takes the primary ink, a soft fill sits
/// behind it and a copy icon follows it; the tooltip says what a click does.
/// The row that holds it keeps its own click for everything outside this box.
#[allow(clippy::too_many_arguments)]
pub fn copyable_text(
    ui: &mut Ui,
    palette: &Palette,
    at: egui::Pos2,
    max_width: f32,
    text: &str,
    font: egui::FontId,
    color: Color32,
    label: &str,
) -> egui::Response {
    const ICON: f32 = 16.0;
    const PAD: f32 = 4.0;
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width((max_width - ICON - PAD * 3.0).max(0.0));
    let galley = ui.painter().layout_job(job);
    let size = galley.size();
    let text_rect = Rect::from_min_size(pos2(at.x, at.y - size.y / 2.0), size);
    let hit = Rect::from_min_max(
        text_rect.min - vec2(PAD, 2.0),
        text_rect.max + vec2(PAD * 2.0 + ICON, 2.0),
    );
    let id = ui
        .scope_id()
        .with(("copyable-text", text, at.x as i32, at.y as i32));
    let response = ui
        .interact(hit, id, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    theme::reveal_focus(&response);
    let active = response.hovered() || response.has_focus();
    if active {
        ui.painter()
            .rect_filled(hit, CornerRadius::same(theme::RADIUS), palette.list_hover());
    }
    let ink = if active { palette.text } else { color };
    ui.painter().galley(text_rect.min, galley, ink);
    if active {
        let icon = Rect::from_center_size(
            pos2(text_rect.right() + PAD + ICON / 2.0, text_rect.center().y),
            Vec2::splat(ICON),
        );
        theme::paint_icon(ui, Icon::Copy, icon, ICON, palette.text);
    }
    response
}

/// The pill of a [`pill_action`]: its size, and the gap over its label.
pub const PILL_ACTION: Vec2 = Vec2::new(60.0, 48.0);
const PILL_ACTION_GAP: f32 = 8.0;

/// The height a [`pill_action`] takes: the pill and its one-line label.
pub fn pill_action_height() -> f32 {
    PILL_ACTION.y + PILL_ACTION_GAP + theme::TextStyle::Meta.line_height()
}

/// An action as a quiet pill with its icon, named under it, in a cell of
/// `width`. `shown` is the short label that is drawn and `full` the one
/// assistive technology reads.
pub fn pill_action(
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    shown: &str,
    full: &str,
    width: f32,
    enabled: bool,
) -> egui::Response {
    const ICON: f32 = 22.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, pill_action_height()), sense);
    let pill = Rect::from_min_size(
        pos2(rect.center().x - PILL_ACTION.x / 2.0, rect.top()),
        PILL_ACTION,
    );
    let radius = PILL_ACTION.y / 2.0;
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, pill, radius);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, full));
    let fill = if !enabled {
        palette.surface
    } else if response.is_pointer_button_down_on() {
        palette.surface_active
    } else if response.hovered() {
        palette
            .surface_hover
            .lerp_to_gamma(palette.surface_active, 0.5)
    } else {
        palette.surface
    };
    let ink = if enabled {
        palette.text
    } else {
        palette.secondary
    };
    ui.painter().rect_filled(pill, radius, fill);
    theme::paint_icon(ui, icon, pill, ICON, ink);
    let label = role_line(ui, shown, theme::TextStyle::Meta, ink, width, 1);
    let left = rect.center().x - label.size().x / 2.0;
    label.paint(ui, pos2(left, pill.bottom() + PILL_ACTION_GAP), ink);
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn empty_state(ui: &mut Ui, palette: &Palette, icon: Icon, title: &str, body: &str) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        theme::icon(ui, icon, 40.0, palette.dim);
        ui.add_space(8.0);
        theme::text(ui, title, theme::TextStyle::TitleCard.font(), palette.text);
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(body)
                    .font(theme::TextStyle::Compact.font())
                    .color(palette.secondary),
            )
            .wrap()
            .selectable(false),
        );
    });
}

/// Where the ink of `galley`'s first row centres, from its top: halfway
/// between its first glyph's top and its second's bottom. Laid out from "Hy",
/// that is the span from a capital's top to a descender's bottom, which reads
/// as centred whatever mix of letters a line holds. `None` when either glyph
/// has no ink.
pub fn ink_middle(galley: &egui::Galley) -> Option<f32> {
    let row = galley.rows.first()?;
    let [capital, descender] = [row.glyphs.first()?, row.glyphs.get(1)?];
    let top = capital.pos.y + capital.uv_rect.offset.y;
    let bottom = descender.pos.y + descender.uv_rect.offset.y + descender.uv_rect.size.y;
    (!capital.uv_rect.is_nothing() && !descender.uv_rect.is_nothing())
        .then(|| row.pos.y + (top + bottom) / 2.0)
}

/// The baseline of `galley`'s last row, from the galley's top: where its last
/// glyph stands. `None` for a galley with no glyphs.
pub fn last_baseline(galley: &egui::Galley) -> Option<f32> {
    let row = galley
        .rows
        .iter()
        .rev()
        .find(|row| !row.glyphs.is_empty())?;
    Some(row.pos.y + row.glyphs.last()?.pos.y)
}

/// The slot, `height` high and `width` wide against `right`, that a bubble's
/// time and ticks are centred in when they share the last line of its text:
/// placed so that `time`, a one-line galley in the time's font, stands on
/// `baseline`, the baseline of that line. Text, captions under pictures and
/// videos, and documents all put their time beside the text with it, so the
/// two read as one line in every bubble.
pub fn time_slot(time: &egui::Galley, right: f32, baseline: f32, width: f32, height: f32) -> Rect {
    let top = baseline - last_baseline(time).unwrap_or(time.size().y);
    let center = top + time.size().y / 2.0;
    Rect::from_min_max(
        pos2(right - width, center - height / 2.0),
        pos2(right, center + height / 2.0),
    )
}

/// A contact card's action strip: one row under the card, 44 points high.
pub const CONTACT_CARD_ACTION_HEIGHT: f32 = 44.0;
/// Between a contact card's avatar and its name.
const CONTACT_CARD_GAP: f32 = 12.0;
/// Under a contact card's avatar, for the time line that closes its top block.
const CONTACT_CARD_TIME_ROOM: f32 = 6.0;

/// What a [`contact_card`] shows.
pub struct ContactCard<'a> {
    /// The contact's name, on one line.
    pub name: &'a str,
    /// Colours the avatar when there is no picture.
    pub avatar_id: &'a str,
    pub picture: Option<&'a Path>,
    /// Said when the pointer rests on the name or the avatar: the number the
    /// actions act on, so the name cannot stand in for someone else.
    pub hint: Option<&'a str>,
    /// The text actions under the divider, left to right; with one, it takes
    /// the whole strip. None draws no strip.
    pub actions: &'a [&'a str],
    /// The bubble is your own.
    pub own: bool,
    /// How far the bubble's padding runs beside the card and below it: the
    /// divider and the strip's hover reach the bubble's edges through it.
    pub bleed: Vec2,
    /// The size of the time and ticks the footer draws in the top block.
    pub time: Vec2,
    pub id: egui::Id,
}

/// What [`contact_card`] drew.
pub struct ContactCardShown {
    /// The action clicked, by its place in [`ContactCard::actions`].
    pub clicked: Option<usize>,
    /// Where the footer puts the time and ticks: the top block's bottom right.
    pub time: Rect,
    pub rect: Rect,
    /// Each action's cell, in order.
    pub cells: Vec<Rect>,
    /// The name's text as laid out.
    pub name: Rect,
    /// The hairline's y, when there is a strip.
    pub divider: Option<(f32, egui::Rangef)>,
}

/// A shared contact: the avatar and the name side by side with the time at
/// the end of the block, a hairline across the bubble, then text actions in
/// the link green, each centred in its half of the strip. `palette` is the
/// bubble's ([`Palette::on_bubble`]); `width` is the card's.
pub fn contact_card(
    ui: &mut Ui,
    palette: &Palette,
    card: &ContactCard<'_>,
    width: f32,
) -> ContactCardShown {
    // The air between the time and the divider equals the air between the
    // divider and the action label, so the line sits midway (proximity).
    let label_height = line(
        ui,
        "Ag",
        theme::TextStyle::LabelButton.font(),
        palette.text,
        100.0,
        1,
    )
    .size()
    .y;
    let rule_gap = ((CONTACT_CARD_ACTION_HEIGHT - label_height) / 2.0).round();
    let top_height = avatar_size::LG + CONTACT_CARD_TIME_ROOM + rule_gap;
    let strip = if card.actions.is_empty() {
        0.0
    } else {
        1.0 + CONTACT_CARD_ACTION_HEIGHT
    };
    // A bounded, left-aligned layout: own bubbles inherit right-to-left flow,
    // which would otherwise stretch the card and make its width oscillate.
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        let (rect, _) = ui.allocate_exact_size(vec2(width, top_height + strip), Sense::hover());
        let avatar = Rect::from_min_size(rect.min, Vec2::splat(avatar_size::LG));
        let name_left = avatar.right() + CONTACT_CARD_GAP;
        let name = line(
            ui,
            card.name,
            theme::TextStyle::LabelButton.font(),
            palette.text,
            (rect.right() - name_left).max(1.0),
            1,
        );
        let name_at = pos2(name_left, avatar.center().y - name.size().y / 2.0);
        let time = Rect::from_min_size(
            pos2(
                rect.right() - card.time.x,
                rect.top() + top_height - rule_gap - card.time.y,
            ),
            card.time,
        );
        if ui.is_rect_visible(rect) {
            paint_avatar(ui, palette, avatar, card.name, card.avatar_id, card.picture);
            name.paint(ui, name_at, palette.text);
        }
        if let Some(hint) = card.hint {
            let head = Rect::from_min_max(rect.min, pos2(rect.right(), avatar.bottom()));
            ui.interact(head, card.id.with("head"), Sense::hover())
                .on_hover_text(hint);
        }
        let mut clicked = None;
        let mut cells = Vec::new();
        let mut divider_at = None;
        let count = card.actions.len();
        if count > 0 {
            let divider = rect.top() + top_height;
            let row = Rect::from_min_max(
                pos2(rect.left() - card.bleed.x, divider + 1.0),
                pos2(rect.right() + card.bleed.x, rect.bottom() + card.bleed.y),
            );
            divider_at = Some((divider, row.x_range()));
            if ui.is_rect_visible(row) {
                ui.painter()
                    .hline(row.x_range(), divider + 0.5, palette.bubble_divider());
            }
            let color = palette.bubble_action(card.own);
            let half = row.width() / count as f32;
            for (index, label) in card.actions.iter().enumerate() {
                let cell = Rect::from_min_max(
                    pos2(row.left() + half * index as f32, row.top()),
                    pos2(row.left() + half * (index + 1) as f32, row.bottom()),
                );
                cells.push(cell);
                let corners = CornerRadius {
                    sw: if index == 0 { BUBBLE_RADIUS } else { 0 },
                    se: if index + 1 == count { BUBBLE_RADIUS } else { 0 },
                    ..CornerRadius::ZERO
                };
                let response = ui.interact(cell, card.id.with(("action", index)), Sense::click());
                response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *label));
                theme::reveal_focus(&response);
                let text = line(
                    ui,
                    label,
                    theme::TextStyle::LabelButton.font(),
                    color,
                    (half - 16.0).max(1.0),
                    1,
                );
                if ui.is_rect_visible(cell) {
                    if response.hovered() || response.has_focus() {
                        let strength = if response.is_pointer_button_down_on() {
                            0.08
                        } else {
                            0.04
                        };
                        ui.painter().rect_filled(
                            cell,
                            corners,
                            palette.text.gamma_multiply(strength),
                        );
                    }
                    let centre = pos2(
                        cell.center().x,
                        divider + 1.0 + CONTACT_CARD_ACTION_HEIGHT / 2.0,
                    );
                    if response.has_focus() {
                        ui.painter().rect_stroke(
                            Rect::from_center_size(
                                centre,
                                vec2(half - 8.0, CONTACT_CARD_ACTION_HEIGHT - 8.0),
                            ),
                            4.0,
                            Stroke::new(1.0, color),
                            egui::StrokeKind::Inside,
                        );
                    }
                    text.paint(ui, centre - text.size() / 2.0, color);
                }
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    clicked = Some(index);
                }
            }
        }
        ContactCardShown {
            clicked,
            time,
            rect,
            cells,
            name: Rect::from_min_size(name_at, name.size()),
            divider: divider_at,
        }
    })
    .inner
}

/// Where a search field's text was laid out last frame, for layout tests.
pub fn search_galley_id(field: egui::Id) -> egui::Id {
    field.with("galley")
}

/// Search field with icon and clear button.
pub fn search_field(
    ui: &mut Ui,
    locale: crate::i18n::Locale,
    palette: &Palette,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    width: f32,
) -> egui::Response {
    let height = 40.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let has_focus = ui.memory(|memory| memory.has_focus(id));
    // Over a vibrant window's material, a tint that lets it show through.
    let fill = match (palette.vibrant(), has_focus) {
        (true, false) => palette.tint(theme::TINT_FIELD),
        (true, true) => palette.tint(theme::TINT_FIELD + theme::TINT_HOVER),
        (false, true) => palette.surface_hover,
        (false, false) => palette.surface,
    };
    ui.painter().rect_filled(rect, height / 2.0, fill);
    let icon_rect =
        Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), Vec2::splat(16.0));
    Icon::Search
        .image(palette.secondary, 16.0)
        .paint_at(ui, icon_rect);
    let format = egui::TextFormat::simple(theme::TextStyle::Body.font(), palette.text);
    // A capital, from its top to the baseline, centres on the icons, which
    // is where a word reads as centred. Centring the line box left the
    // platform font's text a point or two below the magnifier, since its box
    // has more room above the capitals than below the descenders; centring
    // capitals and descenders together lifted a word without descenders, the
    // usual case, above it.
    let probe = bidi::layout_field(ui, "H", &format);
    let line_height = probe.size().y;
    let middle = paint::cap_middle(ui.ctx(), &probe);
    let top = fastframe_text::snap_to_pixels(rect.center().y - middle, ui.ctx().pixels_per_point());
    let field_rect = Rect::from_min_max(
        pos2(rect.left() + 40.0, top),
        pos2(rect.right() - 30.0, top + line_height),
    );
    // The editor is one line tall now; the rest of the pill still focuses
    // it, as it did when the editor filled the pill. Registered first, so
    // the editor and the clear button win their own clicks. Not a tab
    // stop of its own: the editor is.
    let pill = ui
        .interact(rect, id.with("pill"), Sense::CLICK)
        .on_hover_cursor(egui::CursorIcon::Text);
    if pill.clicked() {
        ui.memory_mut(|memory| memory.request_focus(id));
    }
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(field_rect)
            .layout(Layout::left_to_right(Align::Min)),
    );
    let mut layouter = |ui: &egui::Ui, buffer: &dyn egui::TextBuffer, _: f32| {
        bidi::layout_field(ui, buffer.as_str(), &format)
    };
    let align = if bidi::base_rtl(text) {
        Align::RIGHT
    } else {
        Align::LEFT
    };
    let output = egui::TextEdit::singleline(text)
        .id(id)
        .hint_text(
            egui::RichText::new(hint)
                .color(palette.dim)
                .font(theme::TextStyle::Body.font()),
        )
        .font(theme::TextStyle::Body.font())
        .text_color(palette.text)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .desired_width(field_rect.width())
        .align(egui::Align2([align, egui::Align::TOP]))
        .layouter(&mut layouter)
        .show(&mut child);
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            search_galley_id(id),
            Rect::from_min_size(output.galley_pos, output.galley.size()),
        );
    });
    let response = output.response.response;
    theme::focus_outline(ui, response.id, rect, height / 2.0);
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_label(hint));
    if !text.is_empty() {
        // The button's own size: a smaller box let it overflow downwards,
        // which put the cross below the field's middle.
        let clear_rect = Rect::from_center_size(
            pos2(rect.right() - 20.0, rect.center().y),
            Vec2::splat(theme::button::ICON_SM),
        );
        let mut clear = ui.new_child(
            UiBuilder::new()
                .max_rect(clear_rect)
                .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
        );
        if theme::icon_button_sized(
            &mut clear,
            Icon::X,
            theme::button::ICON_SM,
            theme::button::GLYPH_SM,
            palette.secondary,
            palette.text,
            crate::i18n::gettext(locale, "Clear").as_ref(),
        )
        .clicked()
        {
            text.clear();
            ui.memory_mut(|memory| memory.request_focus(id));
        }
    }
    response
}

/// Switch control.
/// Switch that shows its state by shape as well as colour: off is an
/// outlined track with a small grey knob, on a filled track with a larger
/// white knob carrying a check (WCAG 1.4.1).
/// fastframe-ui's toggle, which the look draws as ZapFast's switch.
pub fn switch(ui: &mut Ui, on: &mut bool) -> egui::Response {
    ui.add(fastframe_ui::Toggle::without_label(on).style(&fastframe_ui::toggle_styles::Switch))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The author's website, linked from the credit line.
pub const AUTHOR_URL: &str = "https://paolino.me";

/// The redesign author's profile, linked from the credit block.
pub const DESIGNER_URL: &str = "https://github.com/vitorbrex";

/// "Built with love by Carmine Paolino" and, below it, "Redesign by
/// (Brexcode) Vitor Conceição", each name linking to its URL. Returns the URL of
/// the name that was clicked, if any.
pub fn credit(ui: &mut Ui, palette: &Palette, locale: crate::i18n::Locale) -> Option<&'static str> {
    // Translators: {name} is replaced by the author's name, shown as a link.
    let built = crate::i18n::gettext(locale, "Built with love by {name}");
    // Translators: {name} is replaced by the designer's name, shown as a link.
    let redesign = crate::i18n::gettext(locale, "Redesign by {name}");
    let mut clicked = None;
    // Both credits read as one block: keep them on a tight 4 px rhythm,
    // whatever spacing the hosting dialog uses between its sections.
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        if credit_line(
            ui,
            palette,
            Some("\u{2665}  "),
            &built,
            "Carmine Paolino",
            AUTHOR_URL,
        ) {
            clicked = Some(AUTHOR_URL);
        }
        if credit_line(
            ui,
            palette,
            None,
            &redesign,
            "(Brexcode) Vitor Concei\u{e7}\u{e3}o",
            DESIGNER_URL,
        ) {
            clicked = Some(DESIGNER_URL);
        }
    });
    clicked
}

/// One credit sentence with `{name}` drawn as a link. Returns whether the
/// name was clicked.
fn credit_line(
    ui: &mut Ui,
    palette: &Palette,
    lead: Option<&str>,
    sentence: &str,
    name: &str,
    url: &str,
) -> bool {
    let (before, after) = sentence.split_once("{name}").unwrap_or((sentence, ""));
    let mut clicked = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if let Some(lead) = lead {
            theme::text(ui, lead, theme::TextStyle::Secondary.font(), palette.danger);
        }
        theme::text(
            ui,
            before,
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
        clicked = theme::link(
            ui,
            name,
            theme::TextStyle::SecondaryMedium.font(),
            palette.link,
        )
        .on_hover_text(url)
        .clicked();
        if !after.is_empty() {
            theme::text(
                ui,
                after,
                theme::TextStyle::Secondary.font(),
                palette.secondary,
            );
        }
    });
    clicked
}

/// Labeled settings row.
pub fn setting_row(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    description: &str,
    control: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 260.0).max(120.0));
            rich_text(
                ui,
                label,
                theme::TextStyle::LabelButton.font(),
                palette.text,
            );
            if !description.is_empty() {
                let description = line(
                    ui,
                    description,
                    theme::TextStyle::Caption.font(),
                    palette.secondary,
                    ui.available_width(),
                    usize::MAX,
                );
                let (rect, _) = ui.allocate_exact_size(description.size(), Sense::hover());
                if ui.is_rect_visible(rect) {
                    description.paint(ui, rect.min, palette.secondary);
                }
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
    ui.add_space(10.0);
}

// Settings groups (contratos/configuracoes.md, v2): a small header over a
// filled card of rows. Rows run edge to edge inside the card, split by an
// inset hairline, and their hover takes the card's corners.

/// Where a row sits in its group, so its hover takes the card's corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowPlace {
    pub first: bool,
    pub last: bool,
}

impl RowPlace {
    /// The place of row `index` in a group of `count` rows.
    pub fn at(index: usize, count: usize) -> Self {
        Self {
            first: index == 0,
            last: index + 1 >= count,
        }
    }

    fn corners(self) -> CornerRadius {
        let top = if self.first { theme::GROUP_RADIUS } else { 0 };
        let bottom = if self.last { theme::GROUP_RADIUS } else { 0 };
        CornerRadius {
            nw: top,
            ne: top,
            sw: bottom,
            se: bottom,
        }
    }
}

/// A group of settings: its header, then a filled card holding the rows,
/// then the note that explains them, as the platform settings apps do.
pub fn settings_group(
    ui: &mut Ui,
    palette: &Palette,
    header: Option<&str>,
    note: Option<&str>,
    add_contents: impl FnOnce(&mut Ui),
) {
    if let Some(header) = header.filter(|header| !header.is_empty()) {
        ui.horizontal(|ui| {
            ui.add_space(theme::GROUP_PAD_X);
            rich_text(
                ui,
                header,
                theme::TextStyle::SecondaryMedium.font(),
                palette.secondary,
            );
        });
        ui.add_space(theme::GROUP_HEADER_GAP);
    }
    egui::Frame::new()
        .fill(palette.group_fill())
        .corner_radius(CornerRadius::same(theme::GROUP_RADIUS))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui);
        });
    if let Some(note) = note.filter(|note| !note.is_empty()) {
        ui.add_space(theme::GROUP_HEADER_GAP);
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(theme::GROUP_PAD_X as i8, 0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(note)
                            .font(theme::TextStyle::Meta.font())
                            .color(palette.secondary),
                    )
                    .wrap(),
                );
            });
    }
    ui.add_space(theme::GROUP_GAP);
}

/// The hairline between two rows of a group, in from the text's edge.
pub fn group_divider(ui: &mut Ui, palette: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().hline(
            (rect.left() + theme::GROUP_PAD_X)..=rect.right(),
            rect.center().y,
            Stroke::new(1.0, palette.outline),
        );
    }
}

/// Something that lays itself out inside a group, with the rows' padding.
pub fn group_block(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(
            theme::GROUP_PAD_X as i8,
            theme::SETTING_ROW_PAD_Y as i8,
        ))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

/// Space between a row's text and its control.
const SETTING_CONTROL_GAP: f32 = 16.0;
/// Size of the icon at the start of a settings row, as in the category list.
pub const ROW_ICON: f32 = 20.0;
/// Space from a settings row's icon to its text.
pub const ROW_ICON_GAP: f32 = 16.0;
/// Narrowest a settings row's text gets; its control shrinks first.
pub const ROW_MIN_TEXT: f32 = 160.0;
/// Where the text of a settings row with an icon starts, from the card's
/// left edge; forms under a row start here too.
pub const ROW_TEXT_INSET: f32 = theme::GROUP_PAD_X + ROW_ICON + ROW_ICON_GAP;

/// One row of a settings group: `lead`'s icon in a fixed column, the title
/// and its description beside it, the control on the right, centred on the
/// row. The icon takes the description colour (`palette.secondary`). With `clickable` the whole
/// row takes the click and lights under the pointer; the control gets the
/// row's response, so a switch can flip and a menu open from it.
#[allow(clippy::too_many_arguments)]
pub fn settings_row(
    ui: &mut Ui,
    palette: &Palette,
    place: RowPlace,
    label: &str,
    description: &str,
    lead: Option<Icon>,
    clickable: bool,
    control: impl FnOnce(&mut Ui, &egui::Response),
) -> egui::Response {
    let id = ui.scope_id().with(("settings-row", label));
    let width = ui.available_width();
    // The control is drawn after the text, so its width is last frame's.
    let control_width: f32 = ui.data(|data| data.get_temp(id)).unwrap_or(0.0);
    let gap = if control_width > 0.0 {
        SETTING_CONTROL_GAP
    } else {
        0.0
    };
    let text_left = if lead.is_some() {
        ROW_TEXT_INSET
    } else {
        theme::GROUP_PAD_X
    };
    let min_text = row_min_text(ui, label, description);
    let text_width = (width - text_left - theme::GROUP_PAD_X - control_width - gap).max(min_text);
    let title_color = if ui.is_enabled() {
        palette.text
    } else {
        palette.dim
    };
    let title = line(
        ui,
        label,
        theme::TextStyle::BodyLarge.font(),
        title_color,
        text_width,
        usize::MAX,
    );
    let detail = (!description.is_empty()).then(|| {
        line(
            ui,
            description,
            theme::TextStyle::Secondary.font(),
            palette.secondary,
            text_width,
            usize::MAX,
        )
    });
    let text_height = title.size().y + detail.as_ref().map_or(0.0, |d| 2.0 + d.size().y);
    let height = (text_height + 2.0 * theme::SETTING_ROW_PAD_Y).max(theme::SETTING_ROW_MIN);
    let sense = if clickable && ui.is_enabled() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
    let response = if clickable && ui.is_enabled() {
        theme::reveal_focus(&response);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    if ui.is_rect_visible(rect) {
        if clickable && ui.is_enabled() && (response.hovered() || response.has_focus()) {
            let color = if response.is_pointer_button_down_on() {
                palette.group_pressed()
            } else {
                palette.group_hover()
            };
            ui.painter().rect_filled(rect, place.corners(), color);
        }
        if let Some(icon) = lead {
            let color = if ui.is_enabled() {
                palette.secondary
            } else {
                palette.dim
            };
            let center = pos2(
                rect.left() + theme::GROUP_PAD_X + ROW_ICON / 2.0,
                rect.center().y,
            );
            theme::paint_icon(
                ui,
                icon,
                Rect::from_center_size(center, Vec2::splat(ROW_ICON)),
                ROW_ICON,
                color,
            );
        }
        let mut y = rect.center().y - text_height / 2.0;
        let x = rect.left() + text_left;
        title.paint(ui, pos2(x, y), title_color);
        y += title.size().y + 2.0;
        if let Some(detail) = &detail {
            detail.paint(ui, pos2(x, y), palette.secondary);
        }
    }
    // The control gives way before the text does: in a narrow window a
    // field shrinks rather than being drawn over the title.
    let slot_right = rect.right() - theme::GROUP_PAD_X;
    let slot_left = (rect.left() + text_left + min_text + SETTING_CONTROL_GAP).min(slot_right);
    let slot = Rect::from_min_max(pos2(slot_left, rect.top()), pos2(slot_right, rect.bottom()));
    // A child, not a scope: an empty control must not allocate a rect in
    // the column, or the next row would start at this one's middle.
    let mut slot_ui = ui.new_child(
        UiBuilder::new()
            .id_salt(("settings-row-control", label))
            .max_rect(slot)
            .layout(Layout::right_to_left(Align::Center)),
    );
    control(&mut slot_ui, &response);
    let drawn = slot_ui.min_rect();
    let measured = if drawn.width() > 0.5 {
        drawn.width().ceil()
    } else {
        0.0
    };
    if (measured - control_width).abs() > 0.5 {
        ui.data_mut(|data| data.insert_temp(id, measured));
        ui.ctx().request_discard("settings row control width");
    }
    response
}

/// A value on the right of a row, before a chevron, as a menu or a page
/// that the row opens shows it.
fn row_value(ui: &mut Ui, palette: &Palette, value: &str, icon: Option<Icon>, color: Color32) {
    if let Some(icon) = icon {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
        if ui.is_rect_visible(rect) {
            theme::paint_icon(ui, icon, rect, 18.0, palette.secondary);
        }
        ui.add_space(4.0);
    }
    if !value.is_empty() {
        // `value_below` already moved a value that does not fit whole under
        // the title, so the one shown here may take the whole slot.
        let text = line(
            ui,
            value,
            theme::TextStyle::Body.font(),
            color,
            ui.available_width().clamp(60.0, 240.0),
            1,
        );
        let (rect, _) = ui.allocate_exact_size(text.size(), Sense::hover());
        if ui.is_rect_visible(rect) {
            text.paint(ui, rect.min, color);
        }
    }
}

/// Whether a row's `value` (with its 18 px icon) cannot be shown whole in
/// the slot `settings_row` leaves beside the text. Such a value goes under
/// the title instead, so a narrow window never cuts it to a few letters.
fn value_below(ui: &Ui, lead: Option<Icon>, label: &str, description: &str, value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    let text_left = if lead.is_some() {
        ROW_TEXT_INSET
    } else {
        theme::GROUP_PAD_X
    };
    let slot = ui.available_width()
        - theme::GROUP_PAD_X
        - (text_left + row_min_text(ui, label, description) + SETTING_CONTROL_GAP);
    let width = ui
        .painter()
        .layout_no_wrap(
            value.to_owned(),
            theme::TextStyle::Body.font(),
            Color32::WHITE,
        )
        .size()
        .x;
    width + 4.0 + 18.0 > slot.min(240.0 + 4.0 + 18.0)
}

/// The width a row keeps for its text before its control. A row with a
/// short title and no description keeps only the title's width, so a value
/// such as "Automatic" stays beside "Language" in a narrow window.
fn row_min_text(ui: &Ui, label: &str, description: &str) -> f32 {
    if !description.is_empty() {
        return ROW_MIN_TEXT;
    }
    let title = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            theme::TextStyle::BodyLarge.font(),
            Color32::WHITE,
        )
        .size()
        .x;
    title.ceil().min(ROW_MIN_TEXT)
}

/// The description a row shows when its value moved under the title: the
/// value first, then the row's own description.
fn with_value(value: &str, description: &str) -> String {
    if description.is_empty() {
        value.to_owned()
    } else {
        format!("{value}\n{description}")
    }
}

/// Width of the menu a choice row opens.
const CHOICE_MENU_WIDTH: f32 = 260.0;
/// Tallest the menu of a choice row grows before it scrolls.
const CHOICE_MENU_HEIGHT: f32 = 320.0;

/// The popup id of the [`choice_row`] titled `label`, so the demo can open it.
pub fn choice_menu_id(label: &str) -> egui::Id {
    egui::Id::unique(("choice-menu", label))
}

/// A setting picked from a list: the row shows the current choice and opens
/// a [`dropdown_menu`] of the options, a check beside the chosen one, and
/// after them its `actions`. Returns what was picked this frame.
#[allow(clippy::too_many_arguments)]
pub fn choice_row(
    ui: &mut Ui,
    palette: &Palette,
    place: RowPlace,
    label: &str,
    description: &str,
    lead: Option<Icon>,
    selected: &str,
    options: &[(String, bool)],
    actions: &[String],
    extra: impl FnOnce(&mut Ui),
) -> Option<DropdownPick> {
    let mut picked = None;
    let below = value_below(ui, lead, label, description, selected);
    let shown = if below {
        with_value(selected, description)
    } else {
        description.to_owned()
    };
    let row = settings_row(ui, palette, place, label, &shown, lead, true, |ui, _| {
        let color = if ui.is_enabled() {
            palette.secondary
        } else {
            palette.dim
        };
        let value = if below { "" } else { selected };
        row_value(ui, palette, value, Some(Icon::ChevronDown), color);
        extra(ui);
    });
    row.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, ui.is_enabled(), label);
        info.current_text_value = Some(selected.to_owned());
        info
    });
    egui::Popup::menu(&row)
        .id(choice_menu_id(label))
        .align(egui::RectAlign::BOTTOM_END)
        .gap(4.0)
        .width(CHOICE_MENU_WIDTH.min(row.rect.width()))
        .frame(menu_frame(palette))
        .show(|ui| {
            theme::no_focus_ring_in_layer(ui);
            // Up to a hundred themes: the list scrolls rather than run off
            // the window.
            egui::ScrollArea::vertical()
                .max_height(CHOICE_MENU_HEIGHT)
                .show(ui, |ui| {
                    picked = dropdown_menu(ui, palette, options, actions);
                });
        });
    picked
}

/// Where a [`dropdown`] sits: the edge of its button and of its menu (at
/// least 3:1 against what is behind it), whether the menu opens above the
/// button (a dropdown at the bottom of the window), and whether the demo and
/// the tests hold the menu open.
#[derive(Clone, Copy, Debug)]
pub struct DropdownPlace {
    pub edge: Color32,
    pub open_up: bool,
    pub force_open: bool,
}

/// Height of a [`dropdown`]'s button.
const DROPDOWN_HEIGHT: f32 = 32.0;

/// A dropdown outside a settings row (a call's microphone or speaker): a
/// `width`-wide button with the current choice, `selected`, and a chevron,
/// that opens the [`dropdown_menu`] of `options` and `actions`. `label` names
/// it for a screen reader. Returns what was picked this frame.
#[allow(clippy::too_many_arguments)]
pub fn dropdown(
    ui: &mut Ui,
    palette: &Palette,
    id_salt: impl egui::AsIdSalt,
    label: &str,
    selected: &str,
    width: f32,
    options: &[(String, bool)],
    actions: &[String],
    place: DropdownPlace,
) -> Option<DropdownPick> {
    let id = ui.make_persistent_id(id_salt);
    let (rect, _) = ui.allocate_exact_size(vec2(width, DROPDOWN_HEIGHT), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, ui.is_enabled(), label);
        info.current_text_value = Some(selected.to_owned());
        info
    });
    theme::reveal_focus(&response);
    let popup = id.with("dropdown-menu");
    let open = egui::Popup::is_id_open(ui.ctx(), popup);
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::same(MENU_ROW_RADIUS);
        if response.hovered() || open {
            ui.painter()
                .rect_filled(rect, radius, palette.surface_hover);
        }
        ui.painter().rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, place.edge),
            egui::StrokeKind::Inside,
        );
        let chevron = Rect::from_center_size(
            pos2(rect.right() - 10.0 - 8.0, rect.center().y),
            Vec2::splat(16.0),
        );
        Icon::ChevronDown
            .image(palette.secondary, 16.0)
            .paint_at(ui, chevron);
        let x = rect.left() + 12.0;
        let mut job = egui::text::LayoutJob::simple_singleline(
            selected.to_owned(),
            theme::TextStyle::Compact.font(),
            palette.text,
        );
        job.wrap = egui::text::TextWrapping {
            max_width: (chevron.left() - 6.0 - x).max(0.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('\u{2026}'),
        };
        let galley = crate::bidi::layout_job(ui, job);
        ui.painter().galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            palette.text,
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let mut picked = None;
    let menu = egui::Popup::menu(&response)
        .id(popup)
        .align(if place.open_up {
            egui::RectAlign::TOP_START
        } else {
            egui::RectAlign::BOTTOM_START
        })
        .gap(4.0)
        .width(width)
        .frame(menu_frame(palette).stroke(egui::Stroke::new(1.0, place.edge)));
    let menu = if place.force_open {
        menu.open_memory(Some(egui::SetOpenCommand::Bool(true)))
    } else {
        menu
    };
    menu.show(|ui| {
        theme::no_focus_ring_in_layer(ui);
        egui::ScrollArea::vertical()
            .max_height(CHOICE_MENU_HEIGHT)
            .show(ui, |ui| {
                picked = dropdown_menu(ui, palette, options, actions);
            });
    });
    picked
}

/// A row that opens a page, a dialog or a form: its value, if any, then
/// `icon` (a chevron, or an arrow out for what opens outside ZapFast). A
/// `danger` row says its title in the danger colour. Returns whether it was
/// clicked.
#[allow(clippy::too_many_arguments)]
pub fn nav_row(
    ui: &mut Ui,
    palette: &Palette,
    place: RowPlace,
    label: &str,
    description: &str,
    lead: Option<Icon>,
    value: &str,
    icon: Option<Icon>,
    danger: bool,
) -> bool {
    let shown = if danger {
        // The title and its icon take the danger colour; both are painted
        // by `settings_row`, so swap the palette's colours for this row.
        let mut danger_palette = *palette;
        danger_palette.text = palette.danger;
        danger_palette.secondary = palette.danger;
        danger_palette
    } else {
        *palette
    };
    let below = !danger && value_below(ui, lead, label, description, value);
    let detail = if below {
        with_value(value, description)
    } else {
        description.to_owned()
    };
    settings_row(ui, &shown, place, label, &detail, lead, true, |ui, _| {
        if !danger {
            let value = if below { "" } else { value };
            row_value(ui, palette, value, icon, palette.secondary);
        }
    })
    .clicked()
}

/// A switch row: the whole row flips it. Returns whether it changed.
pub fn toggle_row(
    ui: &mut Ui,
    palette: &Palette,
    place: RowPlace,
    label: &str,
    description: &str,
    lead: Option<Icon>,
    on: &mut bool,
) -> bool {
    let mut changed = false;
    settings_row(
        ui,
        palette,
        place,
        label,
        description,
        lead,
        true,
        |ui, row| {
            if row.clicked() {
                *on = !*on;
                changed = true;
            }
            let response = switch(ui, on);
            theme::reveal_focus(&response);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, label)
            });
            changed |= response.changed();
        },
    );
    changed
}

/// A text field in a settings row or form: filled, no border, rounded.
pub fn settings_input<'t>(palette: &Palette, edit: egui::TextEdit<'t>) -> egui::TextEdit<'t> {
    edit.font(theme::TextStyle::Body.font())
        .text_color(palette.text)
        .frame(
            egui::Frame::new()
                .fill(palette.field_fill())
                .corner_radius(CornerRadius::same(theme::FIELD_RADIUS))
                .inner_margin(egui::Margin::symmetric(12, 8)),
        )
}

pub fn paint_vertical_gradient(ui: &Ui, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// The hover or selection behind a chat-list row: a rounded card inset from
/// the list's edges rather than a full-width band.
pub fn row_highlight(ui: &Ui, palette: &Palette, rect: Rect, color: Color32) {
    // WhatsApp's row card: in from the list's left edge, clear of the
    // scroll bar on its right, a little gap between rows.
    // The showcase's card runs 4 px in from either side, as measured.
    let card = Rect::from_min_max(rect.min + vec2(4.0, 2.0), rect.max - vec2(4.0, 2.0));
    highlight_card(ui, palette, card, color);
}

/// Corner of a hovered or open list row (12 px, measured on the reference).
const ROW_CARD_RADIUS: u8 = 12;

/// The card `row_highlight` paints, over `card` itself: the rail's lit and
/// hovered plates look as the selected and hovered chat rows do.
pub fn highlight_card(ui: &Ui, palette: &Palette, card: Rect, color: Color32) {
    let radius = CornerRadius::same(theme::RADIUS + 2);
    // Over a vibrant window's material, a flat tint: the selected row
    // stronger than the one under the pointer.
    if palette.vibrant() {
        let strength = if color == palette.surface_active {
            theme::TINT_SELECTED
        } else {
            theme::TINT_HOVER
        };
        ui.painter()
            .rect_filled(card, radius, palette.tint(strength));
        return;
    }
    // A flat card, as WhatsApp's list draws its hovered and open rows.
    if !palette.vibrant() {
        ui.painter()
            .rect_filled(card, CornerRadius::same(ROW_CARD_RADIUS), color);
        return;
    }
    // Raised like a message bubble, only more gently: the list sits on a
    // flat panel, and a hovered row should not jump out.
    let mut shadow = palette.bubble_shadow();
    shadow.color = shadow.color.gamma_multiply(0.6);
    let edge = palette.raised_edge(color);
    paint::raised_rect(ui.painter(), card, radius, color, shadow, edge);
}

/// A round check box for a picking list, as WhatsApp draws one: an outlined
/// circle in a soft secondary colour, the brand's green with a white check
/// once picked. It takes no room in the layout, so it can sit on top of its row.
/// Returns whether it was clicked (never while disabled).
pub fn round_check(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    key: &str,
    checked: bool,
    enabled: bool,
    label: &str,
) -> bool {
    let id = ui.scope_id().with(("round-check", key));
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    theme::reveal_focus(&response);
    theme::focus_outline(ui, id, rect.expand(3.0), rect.width() / 2.0 + 3.0);
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, checked, label));
    if ui.is_rect_visible(rect) {
        let radius = rect.width() / 2.0 - 1.0;
        if checked {
            // The brand's green with a white check, on every theme: the
            // showcase's accent is neutral, which left a plain white disc.
            ui.painter()
                .circle_filled(rect.center(), radius, palette.brand());
            // On the 4 px grid: 16 in a 24 circle, 12 in a 20 one.
            let mark = ((rect.width() * 0.6) / 4.0).round() * 4.0;
            theme::paint_icon(ui, Icon::CheckMark, rect, mark, Color32::WHITE);
        } else {
            // A soft outline at rest, the text colour under the pointer.
            let color = if enabled && response.hovered() {
                palette.text
            } else {
                palette.secondary.gamma_multiply(0.7)
            };
            ui.painter()
                .circle_stroke(rect.center(), radius - 0.75, egui::Stroke::new(1.5, color));
        }
    }
    enabled
        && response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
}

/// A dialog's option: a 20 px [`round_check`] at the left edge and its
/// label 12 px after it, 14 px regular in the text colour, wrapping to two
/// lines, at least [`PILL_HEIGHT`] tall. Clicking the label flips it too.
/// It replaces a third, text-only button: the footer keeps two actions
/// ([`dialog_footer`]). Returns true when it was flipped.
pub fn check_row(ui: &mut Ui, palette: &Palette, key: &str, label: &str, on: &mut bool) -> bool {
    const CHECK: f32 = 20.0;
    const GAP: f32 = 12.0;
    let width = ui.available_width();
    let galley = line(
        ui,
        label,
        theme::TextStyle::Body.font(),
        palette.text,
        (width - CHECK - GAP).max(40.0),
        2,
    );
    let height = galley.size().y.max(PILL_HEIGHT);
    let (rect, row) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let check = Rect::from_center_size(
        pos2(rect.left() + CHECK / 2.0, rect.center().y),
        Vec2::splat(CHECK),
    );
    let enabled = ui.is_enabled();
    let ticked = round_check(ui, palette, check, key, *on, enabled, label);
    let clicked = row
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked();
    galley.paint(
        ui,
        pos2(check.right() + GAP, rect.center().y - galley.size().y / 2.0),
        palette.text,
    );
    let flipped = enabled && (ticked || clicked);
    if flipped {
        *on = !*on;
    }
    flipped
}

/// The hover behind a row in a dialog's list: flat, since the dialog itself
/// already floats, with a bubble's corners. It stops two points short of the
/// row above and below, leaving four between neighbours; at the sides it
/// keeps the row's width, so the avatars sit four points inside it.
pub fn dialog_row_highlight(ui: &Ui, rect: Rect, color: Color32) {
    ui.painter().rect_filled(
        rect.shrink2(vec2(0.0, 2.0)),
        CornerRadius::same(BUBBLE_RADIUS),
        color,
    );
}

/// Fades the rightmost `width` points of `rect` into `color`, over content
/// that scrolls on past the edge. One gradient quad.
pub fn fade_right(ui: &Ui, rect: Rect, width: f32, color: Color32) {
    let fade = Rect::from_min_max(pos2(rect.right() - width, rect.top()), rect.max);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(fade.left_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.right_top(), color);
    mesh.colored_vertex(fade.right_bottom(), color);
    mesh.colored_vertex(fade.left_bottom(), Color32::TRANSPARENT);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// Fades the leftmost `width` points of `rect` into `color`; the mirror of
/// [`fade_right`].
pub fn fade_left(ui: &Ui, rect: Rect, width: f32, color: Color32) {
    let fade = Rect::from_min_max(rect.min, pos2(rect.left() + width, rect.bottom()));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(fade.left_top(), color);
    mesh.colored_vertex(fade.right_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.right_bottom(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.left_bottom(), color);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// Fades the topmost `height` points of `rect` into `color`, for a column
/// that scrolls on above.
pub fn fade_top(ui: &Ui, rect: Rect, height: f32, color: Color32) {
    let fade = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + height));
    vertical_fade(ui, fade, color, Color32::TRANSPARENT);
}

/// Fades the bottom `height` points of `rect` into `color`; the mirror of
/// [`fade_top`].
pub fn fade_bottom(ui: &Ui, rect: Rect, height: f32, color: Color32) {
    let fade = Rect::from_min_max(pos2(rect.left(), rect.bottom() - height), rect.max);
    vertical_fade(ui, fade, Color32::TRANSPARENT, color);
}

/// Fills `rect` with a gradient from `top` to `bottom`.
fn vertical_fade(ui: &Ui, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// How wide the fade is at an edge of a sideways row that scrolls on.
pub const ROW_FADE: f32 = 16.0;

/// The design system's sideways row: a horizontal scroll area that the
/// pointer can also drag. A press and a drag past the click distance moves
/// the row and selects nothing; a short press still clicks the item under
/// it. The wheel and Shift with the wheel go on scrolling. It draws no bar,
/// which has no room of its own in a row and would lie over the items; the
/// clipped item and [`row_fades`] say there is more.
pub fn drag_row(area: egui::ScrollArea) -> egui::ScrollArea {
    area.scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .scroll_source(drag_row_source())
        .on_drag_cursor(egui::CursorIcon::Grabbing)
}

/// What moves a [`drag_row`]: the wheel and a drag with any pointer. For a
/// row that keeps a bar of its own, such as a strip of thumbnails.
pub fn drag_row_source() -> egui::scroll_area::ScrollSource {
    egui::scroll_area::ScrollSource {
        drag: egui::scroll_area::DragScroll::Always,
        ..Default::default()
    }
}

/// Fades a sideways row into `color` only at the edges that have more to
/// show: the right while the row goes on, the left once it has scrolled.
pub fn row_fades<R>(ui: &Ui, row: &egui::scroll_area::ScrollAreaOutput<R>, color: Color32) {
    let offset = row.state.clamped_offset().x;
    if offset > 0.5 {
        fade_left(ui, row.inner_rect, ROW_FADE, color);
    }
    if row.content_size.x - offset - row.inner_rect.width() > 0.5 {
        fade_right(ui, row.inner_rect, ROW_FADE, color);
    }
}

/// A horizontal row of chips that scrolls when it overflows: a [`drag_row`]
/// that a plain mouse wheel also scrolls, since most mice have no sideways
/// wheel.
pub fn chip_scroll_row<R>(
    ui: &mut Ui,
    id_salt: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    ui.scope(|ui| {
        ui.style_mut().always_scroll_the_only_direction = true;
        drag_row(egui::ScrollArea::horizontal())
            .id_salt(id_salt)
            .animated(false)
            .auto_shrink([false, true])
            .show(ui, add_contents)
    })
    .inner
}

/// A soft shadow cast downward from `edge`, for a bar that content scrolls
/// under, beneath a hairline in the palette's outline colour. One gradient
/// quad.
pub fn paint_shadow_below(ui: &Ui, palette: &Palette, left: f32, right: f32, edge: f32) {
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(left, edge - 1.0), pos2(right, edge)),
        0.0,
        palette.outline,
    );
}

/// The hairline down the right edge of a panel beside content, in the
/// palette's outline colour and inside the panel, as the one along a bar's
/// bottom is. A stroke centred on the edge would lose the half the content
/// beside it paints over, and all but vanish at some display scales.
pub fn paint_edge_beside(ui: &Ui, palette: &Palette, panel: Rect) {
    if cards(palette) {
        return;
    }
    ui.painter().rect_filled(
        Rect::from_min_max(
            pos2(panel.right() - 1.0, panel.top()),
            pos2(panel.right(), panel.bottom()),
        ),
        0.0,
        palette.pane_edge(),
    );
}

/// The gap around each card on the dark showcase, on the window's level.
pub const CARD_GUTTER: i8 = 8;
/// A card's corner: the search field's pill (radius 20) sits 12 in from
/// the card's edge, so the card's corner follows it, a step wider.
pub const CARD_RADIUS: u8 = 16;

/// Whether the panes draw as cards on the window, as the dark showcase does:
/// the list and the conversation stand apart by their own level, with no
/// line between them.
pub fn cards(_palette: &Palette) -> bool {
    true
}

/// The frame of a pane drawn as a card: the window's level all around, the
/// gutter on the sides `left` and `right` choose, and the top and bottom.
pub fn card_frame(palette: &Palette, left: bool, right: bool) -> egui::Frame {
    let side = |on: bool| if on { CARD_GUTTER } else { 0 };
    egui::Frame::new()
        .fill(palette.rail())
        .inner_margin(egui::Margin {
            left: side(left),
            right: side(right),
            top: CARD_GUTTER,
            bottom: CARD_GUTTER,
        })
}

/// Fills a card's body under its content.
pub fn paint_card(ui: &Ui, fill: Color32) -> Rect {
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, CARD_RADIUS, fill);
    rect
}

/// Rounds a card's corners over whatever its content drew there, a list
/// row or a wallpaper, with the window's own colour.
pub fn paint_card_corners(ui: &Ui, palette: &Palette, rect: Rect) {
    ui.painter().rect_stroke(
        rect,
        CARD_RADIUS,
        egui::Stroke::new(f32::from(CARD_RADIUS), palette.rail()),
        egui::StrokeKind::Outside,
    );
}

pub use fastframe_ui::paint::Side;

/// Corner radius of a message bubble.
pub const BUBBLE_RADIUS: u8 = 8;
/// How far a bubble's tail reaches out from its side, and down from its top.
pub const TAIL_WIDTH: f32 = 8.0;
/// The showcase's tail height and the rounding of its tip.
const SHOWCASE_TAIL_HEIGHT: f32 = 13.0;
const TAIL_TIP_ROUND: f32 = 2.5;

/// The corners of a message bubble: the one its tail leaves is square.
pub fn bubble_corners(tail: Option<Side>) -> CornerRadius {
    let mut corners = CornerRadius::same(BUBBLE_RADIUS);
    match tail {
        Some(Side::Left) => corners.nw = 0,
        Some(Side::Right) => corners.ne = 0,
        None => {}
    }
    corners
}

/// A message bubble's backdrop: its soft shadow, its fill, and on the first
/// message of a run a small tail at the top corner toward the sender, as the
/// phone draws it. A handful of vertices; bubbles off screen are culled
/// before tessellation. `pixels_per_point` sets the soft edge the Messages
/// style draws for itself, and `screen` is the span of the view the bubble
/// scrolls in, down which Messages shades your own balloons; WhatsApp's
/// style ignores both.
pub fn bubble_shape(
    palette: &Palette,
    rect: Rect,
    fill: Color32,
    tail: Option<Side>,
    pixels_per_point: f32,
    screen: egui::Rangef,
) -> egui::Shape {
    if palette.bubbles == theme::BubbleStyle::Messages {
        // Your own balloons run from the palette's colour at the top of the
        // view to a deeper one at its bottom, as ChatKit's dynamic gradient
        // does; incoming ones are flat.
        let gradient = palette
            .bubble_out_gradient()
            .filter(|_| fill == palette.bubble_out);
        let color = |point: egui::Pos2| match gradient {
            Some((top, bottom)) if screen.span() > 0.0 => top.lerp_to_gamma(
                bottom,
                ((point.y - screen.min) / screen.span()).clamp(0.0, 1.0),
            ),
            _ => fill,
        };
        let outline = messages_balloon(rect, tail, MESSAGES_SCALE);
        return egui::Shape::mesh(fill_outline(&outline, color, 1.0 / pixels_per_point));
    }
    let corners = bubble_corners(tail);
    let shadow = palette.bubble_shadow();
    let mut shapes = vec![egui::Shape::Rect(shadow.as_shape(rect, corners))];
    // The tail overlaps the bubble by a few points so no seam shows where
    // the two anti-aliased edges meet.
    let tail_points = tail.map(|side| {
        let (edge, out, into): (f32, f32, f32) = match side {
            Side::Left => (rect.left(), -TAIL_WIDTH, 3.0),
            Side::Right => (rect.right(), TAIL_WIDTH, -3.0),
        };
        let top = rect.top();
        // WhatsApp Web's tail, measured: 8 by 13, its outer top corner
        // rounded (redrawn from the measures, not from its artwork).
        let height = SHOWCASE_TAIL_HEIGHT;
        let reach = height * (TAIL_WIDTH + into.abs()) / TAIL_WIDTH;
        let mut points = vec![pos2(edge + into, top), pos2(edge + into, top + reach)];
        {
            // A quadratic curve rounds the tip between the slope and the top.
            let tip = pos2(edge + out, top);
            let slope = (pos2(edge, top + height) - tip).normalized();
            let along = pos2(edge + out - out.signum() * TAIL_TIP_ROUND, top);
            let before = tip + slope * TAIL_TIP_ROUND;
            for step in 0..=4 {
                let t = step as f32 / 4.0;
                let a = before.lerp(tip, t);
                let b = tip.lerp(along, t);
                points.push(a.lerp(b, t));
            }
        }
        // Clockwise winding either way.
        if side == Side::Right {
            points.reverse();
        }
        points
    });
    if let Some(points) = &tail_points {
        let offset = vec2(shadow.offset[0].into(), shadow.offset[1].into());
        let points: Vec<_> = points.iter().map(|point| *point + offset).collect();
        shapes.push(soft_triangle(&points, shadow.color, shadow.blur.into()));
    }
    // The raised edge: the same outline a hair higher, under the fill, so
    // only its top shows, thinning out down the rounded corners.
    let edge = palette.raised_edge(fill);
    let lift = vec2(0.0, -theme::RAISED_EDGE);
    shapes.push(egui::Shape::rect_filled(
        rect.translate(lift),
        corners,
        edge,
    ));
    if let Some(points) = &tail_points {
        shapes.push(egui::Shape::convex_polygon(
            points.iter().map(|point| *point + lift).collect(),
            edge,
            Stroke::NONE,
        ));
    }
    shapes.push(egui::Shape::rect_filled(rect, corners, fill));
    if let Some(points) = tail_points {
        shapes.push(egui::Shape::convex_polygon(points, fill, Stroke::NONE));
    }
    egui::Shape::Vec(shapes)
}

pub use fastframe_ui::paint::{MESSAGES_TEXT_SIZE, messages_balloon};

/// The size of a message's text in ZapFast, every theme alike.
pub const MESSAGE_TEXT_SIZE: f32 = theme::TextStyle::Body.size();
/// How much larger than Messages' own a ZapFast balloon is drawn: its
/// geometry keeps Apple's proportions to the text it holds.
pub const MESSAGES_SCALE: f32 = MESSAGE_TEXT_SIZE / MESSAGES_TEXT_SIZE;

/// How far a bubble's tail reaches past the side of its body, in `style`.
pub fn tail_reach(style: crate::theme::BubbleStyle) -> f32 {
    if style == crate::theme::BubbleStyle::Messages {
        balloon::TIP[0] * MESSAGES_SCALE
    } else {
        TAIL_WIDTH
    }
}

/// How round a picture without a bubble is in the Messages style: a single
/// line's corner, [`balloon::PILL_RADIUS`] at [`MESSAGES_SCALE`], rounded.
pub const MESSAGES_BUBBLE_RADIUS: u8 = 15;

/// Apple's measurements of its Messages balloon, at its 13 pt text, that
/// the tests hold fastframe-ui's [`messages_balloon`] to.
pub mod balloon {
    /// A single line's corner radius: half the 27 point line.
    pub const PILL_RADIUS: f32 = 13.5;
    /// A multi-line balloon's continuous corner, this far each way.
    pub const CORNER: f32 = 14.0;
    /// How far above the balloon's bottom edge the tail leaves its side.
    pub const TAIL_RISE: f32 = 7.5;
    /// The tail's tip: how far out past the body's side and how far up from
    /// its bottom edge.
    pub const TIP: [f32; 2] = [4.7935, 0.395_861_1];
}

/// A triangle in `color` that fades out over `blur` points around its
/// edges, like the blurred shadow of the bubble it belongs to: a sharp one
/// showed as a grey wedge beneath the tail's tip. Six vertices.
fn soft_triangle(points: &[egui::Pos2], color: Color32, blur: f32) -> egui::Shape {
    let centre = (points
        .iter()
        .fold(Vec2::ZERO, |sum, point| sum + point.to_vec2())
        / points.len() as f32)
        .to_pos2();
    let mut mesh = egui::Mesh::default();
    for point in points {
        let out = (*point - centre).normalized();
        mesh.colored_vertex(*point - out * blur / 4.0, color);
        mesh.colored_vertex(*point + out * blur / 2.0, Color32::TRANSPARENT);
    }
    let count = points.len() as u32;
    // Inner vertices are even, their faded partners odd.
    mesh.add_triangle(0, 2, 4);
    for index in 0..count {
        let next = (index + 1) % count;
        mesh.add_triangle(2 * index, 2 * index + 1, 2 * next + 1);
        mesh.add_triangle(2 * index, 2 * next + 1, 2 * next);
    }
    egui::Shape::mesh(mesh)
}

/// Small pill label used for date separators and pinned markers.
pub fn chip(ui: &mut Ui, palette: &Palette, label: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        theme::TextStyle::MetaMedium.font(),
        palette.secondary,
    );
    let size = galley.size() + vec2(20.0, 10.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::from(rect.height() / 2.0);
        if palette.vibrant() {
            // Glass over a vibrant conversation, as the header's.
            ui.painter().rect_filled(rect, radius, palette.glass());
            ui.painter()
                .rect_stroke(rect, radius, palette.glass_edge(), egui::StrokeKind::Inside);
            ui.painter().galley(
                rect.center() - galley.size() / 2.0,
                galley,
                palette.secondary,
            );
            return response;
        }
        // A dark panel all but vanished on a dark chat; halfway to the
        // incoming bubble's colour it reads as a chip without shouting.
        let fill = if palette.dark {
            palette.panel.lerp_to_gamma(palette.bubble_in, 0.5)
        } else {
            palette.panel
        };
        let (shadow, edge) = (palette.bubble_shadow(), palette.raised_edge(fill));
        paint::raised_rect(ui.painter(), rect, radius, fill, shadow, edge);
        ui.painter().galley(
            rect.center() - galley.size() / 2.0,
            galley,
            palette.secondary,
        );
    }
    response
}

/// Selectable pill with an optional count: the Calls page's filters and the
/// media tabs use it. A screen reader hears the chip's name and whether it
/// is selected, then its count as a plain number, since these chips count
/// different things. A chip that counts unread chats is an `unread_chip`,
/// which says so.
pub fn filter_chip(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    count: usize,
    selected: bool,
) -> egui::Response {
    let enabled = ui.is_enabled();
    let number = (count > 0).then_some(count);
    let chip = dotted_chip(ui, palette, None, label, number, false, selected);
    chip.widget_info(|| {
        let label = if count > 0 {
            format!("{label}, {count}")
        } else {
            label.to_owned()
        };
        egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, label)
    });
    chip
}

/// A chip that counts unread chats, as the chat list's filters do: a screen
/// reader hears its name, then the count.
pub fn unread_chip(
    ui: &mut Ui,
    locale: crate::i18n::Locale,
    palette: &Palette,
    label: &str,
    count: usize,
    selected: bool,
) -> egui::Response {
    let enabled = ui.is_enabled();
    let number = (count > 0).then_some(count);
    let chip = dotted_chip(ui, palette, None, label, number, false, selected);
    chip.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            enabled,
            selected,
            unread_chats_label(locale, label, count),
        )
    });
    chip
}

/// How many chats a list's chip stands for.
#[derive(Clone, Copy)]
pub struct ListCount {
    pub chats: usize,
    pub unread: usize,
}

/// A list's chip: its colour, its name and how many chats it holds, zero
/// included, with a dot after the number while any of them is unread. A
/// screen reader hears both counts.
pub fn list_chip(
    ui: &mut Ui,
    locale: crate::i18n::Locale,
    palette: &Palette,
    color: Color32,
    label: &str,
    count: ListCount,
    selected: bool,
) -> egui::Response {
    let enabled = ui.is_enabled();
    let chip = dotted_chip(
        ui,
        palette,
        Some(color),
        label,
        Some(count.chats),
        count.unread > 0,
        selected,
    );
    chip.widget_info(|| {
        let chats =
            crate::i18n::ngettext(locale, "{count} chat", "{count} chats", count.chats as u32)
                .replace("{count}", &count.chats.to_string());
        egui::WidgetInfo::selected(
            egui::Role::Button,
            enabled,
            selected,
            unread_chats_label(locale, &format!("{label}, {chats}"), count.unread),
        )
    });
    chip
}

/// A filter chip's inner margin on each side, as WhatsApp Web's chips have.
const CHIP_PAD: f32 = 12.0;
/// The dot a list's chip ends with while a chat in it is unread.
const CHIP_UNREAD_DOT: f32 = 6.0;

/// The pill the chips above are drawn with, led by a coloured dot when a
/// filter has one and ended by a small one for `unread`. It only draws: each
/// chip says what a screen reader reads.
fn dotted_chip(
    ui: &mut Ui,
    palette: &Palette,
    dot: Option<Color32>,
    label: &str,
    number: Option<usize>,
    unread: bool,
    selected: bool,
) -> egui::Response {
    // WhatsApp's chips: the open one in the text colour on a warm grey,
    // the others in the secondary colour inside a thin outline.
    let color = if selected && palette.vibrant() {
        palette.accent
    } else if selected {
        palette.text
    } else {
        palette.secondary
    };
    let painter = ui.painter();
    // The showcase's chips are WhatsApp's 14/600 labels.
    let font = theme::TextStyle::BodyStrong.font();
    let text = painter.layout_no_wrap(label.to_owned(), font, color);
    let number = number.map(|count| {
        painter.layout_no_wrap(count.to_string(), theme::TextStyle::Micro.font(), color)
    });
    let gap = 5.0;
    let dot_width = if dot.is_some() { 8.0 + gap } else { 0.0 };
    let unread_width = if unread { gap + CHIP_UNREAD_DOT } else { 0.0 };
    let width = dot_width
        + text.size().x
        + number.as_ref().map_or(0.0, |number| gap + number.size().x)
        + unread_width;
    let (rect, response) =
        ui.allocate_exact_size(vec2(width + 2.0 * CHIP_PAD, 32.0), Sense::click());
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, rect.height() / 2.0);
    if ui.is_rect_visible(rect) {
        let radius = rect.height() / 2.0;
        if selected && !palette.vibrant() {
            ui.painter()
                .rect_filled(rect, radius, chip_selected(palette));
        } else if selected {
            ui.painter()
                .rect_filled(rect, radius, palette.accent.gamma_multiply(0.18));
        } else {
            let (hover, edge) = if palette.vibrant() {
                (
                    palette.tint(theme::TINT_HOVER),
                    palette.tint(theme::TINT_SELECTED + theme::TINT_HOVER),
                )
            } else {
                (palette.surface, chip_edge(palette))
            };
            if response.hovered() {
                ui.painter().rect_filled(rect, radius, hover);
            }
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, edge),
                egui::StrokeKind::Inside,
            );
        }
        if let Some(dot) = dot {
            ui.painter().circle_filled(
                pos2(rect.left() + CHIP_PAD + 4.0, rect.center().y),
                4.0,
                dot,
            );
        }
        let mut pos = pos2(
            rect.left() + CHIP_PAD + dot_width,
            rect.center().y - text.size().y / 2.0,
        );
        let advance = text.size().x + gap;
        ui.painter().galley(pos, text, color);
        if let Some(number) = number {
            pos.x += advance;
            pos.y = rect.center().y - number.size().y / 2.0;
            ui.painter().galley(pos, number, color);
        }
        if unread {
            let radius = CHIP_UNREAD_DOT / 2.0;
            ui.painter().circle_filled(
                pos2(rect.right() - CHIP_PAD - radius, rect.center().y),
                radius,
                palette.brand(),
            );
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The open filter chip's fill: WhatsApp's de-emphasised accent.
fn chip_selected(palette: &Palette) -> Color32 {
    palette.surface_active
}

/// A closed filter chip's outline: the text colour at 20% over the list.
fn chip_edge(palette: &Palette) -> Color32 {
    palette.panel.lerp_to_gamma(palette.text, 0.2)
}

/// What a screen reader reads for a chip that counts unread chats: its name,
/// then how many chats under it are unread, in this language's own plural
/// form. The number is of chats, not of the messages inside them.
fn unread_chats_label(locale: crate::i18n::Locale, label: &str, count: usize) -> String {
    if count == 0 {
        return label.to_owned();
    }
    let unread = crate::i18n::ngettext(locale, "{} unread chat", "{} unread chats", count as u32)
        .replace("{}", &count.to_string());
    format!("{label}, {unread}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A menu row cut to fit says its whole label on hover, since two long
    /// device names can start alike; one that fits says nothing more.
    #[test]
    fn a_cut_menu_row_says_its_whole_label_on_hover() {
        let tip = |label: &str| {
            let ctx = egui::Context::default();
            ctx.global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
            let row = std::cell::Cell::new(Rect::NOTHING);
            for pass in 0..6 {
                let mut input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 300.0))),
                    time: Some(f64::from(pass)),
                    ..Default::default()
                };
                if pass > 0 {
                    let at = row.get().center() + vec2(f32::from(u8::from(pass == 1)), 0.0);
                    input.events.push(egui::Event::PointerMoved(at));
                }
                let mut output = ctx.run_ui(input, |ui| {
                    ui.set_max_width(CHOICE_MENU_WIDTH);
                    let top = ui.cursor().min;
                    menu_check_item(ui, &Palette::dark(), label, false);
                    row.set(Rect::from_min_size(
                        top,
                        vec2(CHOICE_MENU_WIDTH, MENU_ROW_HEIGHT),
                    ));
                });
                output.textures_delta.clear();
            }
            ctx.memory(|memory| {
                memory
                    .layer_ids()
                    .any(|layer| layer.order == egui::Order::Tooltip)
            })
        };
        assert!(tip("Microphone Array for Digital Microphones (Realtek)"));
        assert!(!tip("Headset"));
    }

    /// A picture that is not square is cut to its middle square, never
    /// stretched: a community's wide cover keeps its proportions.
    #[test]
    fn a_picture_is_cut_to_its_centre_square() {
        let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        assert_eq!(centre_square_uv(vec2(640.0, 640.0)), full);
        assert_eq!(centre_square_uv(vec2(0.0, 0.0)), full);
        let wide = centre_square_uv(vec2(800.0, 400.0));
        assert_eq!(wide, Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0)));
        let tall = centre_square_uv(vec2(300.0, 600.0));
        assert_eq!(tall, Rect::from_min_max(pos2(0.0, 0.25), pos2(1.0, 0.75)));
    }

    /// The status ring: one arc per post, clockwise from the top with an
    /// even gap between them, and a whole circle for a single post.
    #[test]
    fn status_ring_arcs_split_the_circle_evenly() {
        let radius = 27.0;
        assert!(status_ring_arcs(0, radius).is_empty());
        let one = status_ring_arcs(1, radius);
        assert_eq!(one.len(), 1);
        assert!((one[0].1 - one[0].0 - std::f32::consts::TAU).abs() < 1e-4);
        for count in 2..=7 {
            let arcs = status_ring_arcs(count, radius);
            assert_eq!(arcs.len(), count);
            assert!(
                (arcs[0].0 + std::f32::consts::FRAC_PI_2).abs() < 0.2,
                "{count}: starts at the top"
            );
            let length = arcs[0].1 - arcs[0].0;
            for (start, end) in &arcs {
                assert!(end > start);
                assert!((end - start - length).abs() < 1e-4, "{count}: arcs differ");
            }
            for pair in arcs.windows(2) {
                let gap = (pair[1].0 - pair[0].1) * radius;
                assert!(gap >= STATUS_RING_SPACE - 1e-3, "{count}: gap {gap}");
            }
        }
        // More posts than the ring can tell apart: it caps the arcs.
        let many = status_ring_arcs(500, radius);
        assert!(!many.is_empty() && many.len() < 500);
    }

    /// The ring's green (not seen) and grey (seen) read at 3:1 on the
    /// list in both palettes, and stay different from each other.
    #[test]
    fn status_ring_colors_read_on_both_palettes() {
        for palette in [Palette::dark(), Palette::light()] {
            for backdrop in [palette.panel, palette.surface_hover, palette.surface_active] {
                let (fresh, old) = status_ring_colors(&palette, backdrop);
                assert!(
                    crate::theme::contrast(fresh, backdrop) >= 3.0,
                    "green {fresh:?} on {backdrop:?}"
                );
                assert!(
                    crate::theme::contrast(old, backdrop) >= 3.0,
                    "grey {old:?} on {backdrop:?}"
                );
                assert_ne!(fresh, old);
            }
        }
    }
    /// A letter heading's ink sits on the avatars' axis and 8 px above the
    /// avatar of its group, whatever the letter's side bearings; a name's
    /// ink is centred on the avatar, not its box.
    #[test]
    fn a_letter_heading_is_centred_by_its_ink_on_the_avatar_axis() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 300.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let row = Rect::from_min_size(pos2(24.0, 100.0), vec2(300.0, section::LETTER_ROW));
                for letter in ["J", "M", "W", "I", "T", "Y", "#"] {
                    let line = line(
                        ui,
                        letter,
                        crate::theme::TextStyle::SecondaryStrong.font(),
                        Color32::WHITE,
                        40.0,
                        1,
                    );
                    let origin = section::letter_origin(row, &line, 48.0, 64.0, 48.0);
                    let ink = section::ink(&line.galley).expect("visible");
                    let ink = ink.translate(origin.to_vec2());
                    assert!(
                        (ink.center().x - 48.0).abs() <= 1.0,
                        "{letter}: ink centre {} vs axis 48",
                        ink.center().x
                    );
                    let avatar_top = row.bottom() + 8.0;
                    assert!(
                        (avatar_top - ink.bottom() - section::LETTER_TO_AVATAR).abs() <= 1.0,
                        "{letter}: gap {}",
                        avatar_top - ink.bottom()
                    );
                    // Proximity: more room above the letter than below it.
                    let above = ink.top() - (row.top() - 8.0);
                    assert!(above > section::LETTER_TO_AVATAR, "{letter}: above {above}");
                }
                let (cap_top, baseline) =
                    section::cap_span(ui, crate::theme::TextStyle::BodyLarge.font());
                let (top, _) = section::block_tops(200.0, (18.0, cap_top, baseline), None, 2.0);
                assert!(((top + cap_top + top + baseline) / 2.0 - 200.0).abs() < 0.01);
            });
            output.textures_delta.clear();
        }
    }

    /// The text of a title with an icon beside it sits on the column's axis,
    /// short or long, wide or narrow; the icon stays inside the margin.
    #[test]
    fn a_centred_title_keeps_its_text_on_the_axis_and_its_icon_inside() {
        let long = "A very long group name that cannot fit beside its pencil in a narrow column";
        for (name, column) in [
            ("Rust", 380.0),
            (long, 380.0),
            (long, 240.0),
            ("Ada", 160.0),
        ] {
            let ctx = egui::Context::default();
            crate::theme::install(&ctx);
            let mut measured = None;
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(column + 40.0, 200.0),
                    )),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    let area = Rect::from_min_size(pos2(20.0, 20.0), vec2(column, 100.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        let (text, icon) = centered_title_with_trailing(
                            ui,
                            name,
                            crate::theme::TextStyle::TitleSection.font(),
                            Color32::WHITE,
                            27.0,
                            |ui| ui.min_rect(),
                        );
                        measured = Some((area, text, icon));
                    });
                });
                output.textures_delta.clear();
            }
            let (area, text, icon) = measured.expect("drawn");
            assert!(
                (text.center().x - area.center().x).abs() <= 1.0,
                "{name:?} in {column}: text centre {} vs axis {}",
                text.center().x,
                area.center().x
            );
            assert!(
                icon.right() <= area.right() + 0.5,
                "{name:?} in {column}: icon passes the margin"
            );
        }
    }

    /// A person known only by their number gets the person icon, never two
    /// of its digits (#1209); names keep their initials and groups their icon.
    #[test]
    fn a_number_only_avatar_shows_the_person_icon() {
        let person = "4915123456789@s.whatsapp.net";
        for number in ["+49 151 23456789", "+1 (555) 010-4477", "+55∙∙∙∙∙∙∙∙12"] {
            assert_eq!(
                placeholder(number, person),
                Placeholder::Icon(Icon::User),
                "{number}"
            );
        }
        assert_eq!(
            placeholder("Ada Lovelace", person),
            Placeholder::Initials("AL".into())
        );
        assert_eq!(
            placeholder("Agent 47", person),
            Placeholder::Initials("A4".into()),
            "a name with digits is still a name"
        );
        assert_eq!(
            placeholder("+49 151 23456789", "120363000000000000@g.us"),
            Placeholder::Icon(Icon::Users)
        );
    }

    /// A profile picture is decoded at the size the avatar is drawn, not at
    /// the 640 pixels a side WhatsApp sends, and still knows its own size.
    #[test]
    fn an_avatar_decodes_its_picture_at_the_size_drawn() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("picture.jpg");
        image::RgbImage::from_pixel(640, 640, image::Rgb([90, 120, 200]))
            .save(&path)
            .unwrap();
        let ctx = egui::Context::default();
        crate::bounded_image::install(&ctx);
        let palette = Palette::dark();
        let uri = crate::bounded_image::scaled_uri(&path, Vec2::splat(48.0), 1.0);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let texture = loop {
            let mut texture = None;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(48.0));
                paint_avatar(ui, &palette, rect, "Ada", "ada@s.whatsapp.net", Some(&path));
                if let Ok(egui::load::TexturePoll::Ready { texture: ready }) =
                    egui::Image::new(uri.clone()).load_for_size(ui.ctx(), Vec2::splat(48.0))
                {
                    texture = Some(ready);
                }
            });
            output.textures_delta.clear();
            if let Some(texture) = texture {
                break texture;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the picture never loaded"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(texture.size, Vec2::splat(640.0), "it keeps its own size");
        let pixels = ctx
            .tex_manager()
            .read()
            .meta(texture.id)
            .expect("an allocated texture")
            .resolution;
        assert_eq!(pixels, [64, 64], "decoded at the drawn size, rounded up");
    }

    /// A menu open over a button, with a row for each of `labels` (one
    /// starting with `~` disabled), its first row focused, and the frames
    /// that letter navigation runs in.
    struct LetterMenu {
        ctx: egui::Context,
        labels: Vec<&'static str>,
        rows: Vec<egui::Id>,
        clicked: Vec<usize>,
        /// The events no one took in the last frame.
        left: Vec<egui::Event>,
    }

    impl LetterMenu {
        fn new(labels: &[&'static str]) -> Self {
            let mut menu = Self {
                ctx: egui::Context::default(),
                labels: labels.to_vec(),
                rows: Vec::new(),
                clicked: Vec::new(),
                left: Vec::new(),
            };
            // The popup's first pass only measures it.
            menu.frame(Vec::new());
            menu.frame(Vec::new());
            let first = menu.rows[0];
            menu.ctx.memory_mut(|memory| memory.request_focus(first));
            menu.frame(Vec::new());
            assert_eq!(menu.focused(), Some(0));
            menu
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            let palette = Palette::dark();
            let labels = self.labels.clone();
            let mut rows = Vec::new();
            let mut clicked = Vec::new();
            let mut left = Vec::new();
            let mut output = self.ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    menu_letters(ui.ctx());
                    let button = ui.button("Menu");
                    egui::Popup::menu(&button)
                        .open_memory(Some(egui::SetOpenCommand::Bool(true)))
                        .show(|ui| {
                            for (index, label) in labels.iter().enumerate() {
                                let (label, enabled) = match label.strip_prefix('~') {
                                    Some(label) => (label, false),
                                    None => (*label, true),
                                };
                                let response =
                                    menu_item_response(ui, &palette, None, label, enabled);
                                rows.push(response.id);
                                if enabled && response.clicked() {
                                    clicked.push(index);
                                }
                            }
                        });
                    left = ui.input(|input| input.events.clone());
                },
            );
            output.textures_delta.clear();
            if !rows.is_empty() {
                self.rows = rows;
            }
            self.clicked.extend(clicked);
            self.left = left;
        }

        /// Types `text` as a keyboard does: the key's press, then the text.
        fn type_text(&mut self, key: egui::Key, text: &str) -> Option<usize> {
            self.frame(vec![
                egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::Text(text.to_owned()),
            ]);
            self.frame(Vec::new());
            self.focused()
        }

        fn focused(&self) -> Option<usize> {
            let focused = self.ctx.memory(|memory| memory.focused())?;
            self.rows.iter().position(|row| *row == focused)
        }
    }

    /// A letter moves to the next row whose label starts with it, in either
    /// case; the same letter again goes on to the next such row and wraps
    /// at the end; a letter no row starts with leaves focus where it is.
    #[test]
    fn a_letter_moves_to_the_next_row_that_starts_with_it_and_wraps() {
        let mut menu = LetterMenu::new(&[
            "Reply",
            "React",
            "Copy text",
            "Forward",
            "Delete for me",
            "Delete for everyone",
        ]);
        assert_eq!(menu.type_text(egui::Key::C, "c"), Some(2));
        assert_eq!(menu.type_text(egui::Key::D, "D"), Some(4), "either case");
        assert_eq!(menu.type_text(egui::Key::D, "d"), Some(5), "the next one");
        assert_eq!(menu.type_text(egui::Key::D, "d"), Some(4), "wraps");
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(0), "past the end");
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(1));
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(0));
        assert_eq!(menu.type_text(egui::Key::Z, "z"), Some(0), "no Z row");
        assert_eq!(menu.type_text(egui::Key::F, "f"), Some(3));
        assert_eq!(menu.type_text(egui::Key::F, "f"), Some(3), "the only F row");
    }

    /// A row Tab and the arrows skip, a disabled one, letters skip too.
    #[test]
    fn letters_skip_the_rows_the_arrows_skip() {
        let mut menu = LetterMenu::new(&["Reply", "~Retry", "React"]);
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(2));
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(0));
    }

    /// Letters follow what was typed, not the key: an Arabic layout's letters
    /// find Arabic rows, and an alef with a hamza is found by the plain alef.
    #[test]
    fn arabic_letters_find_arabic_rows() {
        // Reply, Forward (starting with an alef with a hamza below), Delete
        // (starting with a plain alef), Copy.
        let mut menu = LetterMenu::new(&[
            "\u{631}\u{62f}",
            "\u{625}\u{639}\u{627}\u{62f}\u{629} \u{62a}\u{648}\u{62c}\u{64a}\u{647}",
            "\u{627}\u{62d}\u{630}\u{641}",
            "\u{646}\u{633}\u{62e}",
        ]);
        // The keys an Arabic layout types these letters with.
        assert_eq!(menu.type_text(egui::Key::K, "\u{646}"), Some(3));
        assert_eq!(menu.type_text(egui::Key::H, "\u{627}"), Some(1), "hamza");
        assert_eq!(menu.type_text(egui::Key::H, "\u{627}"), Some(2));
        assert_eq!(menu.type_text(egui::Key::V, "\u{631}"), Some(0));
    }

    /// A letter only moves focus: no row is chosen, the menu stays open, and
    /// neither the text nor the key that typed it is left for anyone else.
    /// Space, which presses the focused row, and Ctrl with a letter are left.
    #[test]
    fn a_letter_chooses_nothing_and_goes_to_no_one_else() {
        let mut menu = LetterMenu::new(&["Reply", "Copy text"]);
        menu.frame(vec![
            egui::Event::Key {
                key: egui::Key::C,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Text("c".into()),
            egui::Event::Key {
                key: egui::Key::C,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            },
        ]);
        assert_eq!(menu.focused(), Some(1));
        assert!(menu.clicked.is_empty(), "{:?}", menu.clicked);
        assert!(egui::Popup::is_any_open(&menu.ctx));
        assert!(
            matches!(
                menu.left.as_slice(),
                [egui::Event::Key { key: egui::Key::C, modifiers, .. }] if modifiers.command
            ),
            "{:?}",
            menu.left
        );
        menu.frame(vec![egui::Event::Text(" ".into())]);
        assert!(
            matches!(menu.left.as_slice(), [egui::Event::Text(text)] if text == " "),
            "{:?}",
            menu.left
        );
        assert_eq!(menu.focused(), Some(1));
    }

    /// With focus outside the menu, what is typed is left for that control.
    #[test]
    fn letters_are_left_alone_without_a_focused_menu_row() {
        let mut menu = LetterMenu::new(&["Reply", "Copy text"]);
        menu.ctx
            .memory_mut(|memory| memory.surrender_focus(menu.rows[0]));
        menu.frame(vec![egui::Event::Text("c".into())]);
        assert!(
            matches!(menu.left.as_slice(), [egui::Event::Text(text)] if text == "c"),
            "{:?}",
            menu.left
        );
    }

    /// A name too wide for its room rests three seconds at its start, eases
    /// to its end at 40 points a second on average, rests there as long, and
    /// comes back the same way. One that fits never moves or repaints.
    #[test]
    fn scrolling_text_steps_its_crossing_while_a_screen_reader_is_attached() {
        use std::time::Duration;
        // Wide text in a narrow room, drawn in the middle of its first
        // crossing (after the 3 s rest), when it asks for every frame.
        let delay = |reader: bool| {
            let ctx = crate::motion::tests::reading(reader);
            let draw = |ctx: &egui::Context, time: f64| {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        time: Some(time),
                        ..Default::default()
                    },
                    |ui| {
                        ui.set_max_width(60.0);
                        scrolling_text(
                            ui,
                            "A picture with a very long name indeed.jpg",
                            egui::FontId::proportional(14.0),
                            Color32::WHITE,
                            Color32::BLACK,
                        );
                    },
                );
                output.textures_delta.clear();
                output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
            };
            draw(&ctx, 0.0);
            draw(&ctx, 3.5)
        };
        assert_eq!(delay(false), Duration::ZERO);
        let stepped = delay(true);
        assert!(
            stepped > Duration::from_millis(75) && stepped <= crate::motion::STEP,
            "{stepped:?}"
        );
    }

    #[test]
    fn scrolling_text_rests_at_each_end_and_crosses_in_between() {
        use std::time::Duration;
        assert_eq!(scroll_offset(10.0, 0.0), (0.0, None));
        // 80 points over: two seconds each way, a ten-second round trip.
        let at = |seconds| scroll_offset(seconds, 80.0);
        assert_eq!(at(0.0), (0.0, Some(Duration::from_secs(3))));
        assert_eq!(at(2.0).0, 0.0);
        assert_eq!(
            at(4.0),
            (40.0, Some(Duration::ZERO)),
            "halfway at the midpoint"
        );
        assert!(at(3.2).0 < 80.0 * 0.1 / 2.0, "starts gently");
        assert_eq!(at(5.0), (80.0, Some(Duration::from_secs(3))));
        assert_eq!(at(7.5).0, 80.0);
        assert_eq!(at(9.0).0, 40.0, "halfway back");
        assert_eq!(at(10.0).0, 0.0, "a new round trip begins at the start");
        assert_eq!(at(14.0).0, 40.0);
    }

    /// Opens a submenu of `items` in a window `window` points wide, and
    /// returns its rows' rect with what `menu_width` asks for them.
    fn shown_submenu(items: &[&str], window: f32) -> (Rect, f32) {
        let palette = Palette::dark();
        let ctx = egui::Context::default();
        let row = pos2(60.0, 60.0);
        let frame = |events| {
            let mut shown = None;
            let mut expected = 0.0;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(window, 800.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    expected = menu_width(ui, items, true);
                    let button = ui.button("Menu");
                    egui::Popup::menu(&button)
                        .open_memory(Some(egui::SetOpenCommand::Bool(true)))
                        .at_position(row - vec2(40.0, 20.0))
                        .width(200.0)
                        .frame(menu_frame(&palette))
                        .show(|ui| {
                            shown = submenu(ui, &palette, Icon::Volume2, "Sound", items, |ui| {
                                for item in items {
                                    menu_item(ui, &palette, None, item);
                                }
                            })
                            .map(|inner| inner.response.rect);
                        });
                },
            );
            output.textures_delta.clear();
            shown.map(|rect| (rect, expected))
        };
        frame(vec![]);
        let mut shown = None;
        for _ in 0..4 {
            shown = frame(vec![egui::Event::PointerMoved(row)]);
        }
        shown.expect("the submenu opens on hover")
    }

    /// A submenu is as wide as its labels, not egui's whole `menu_width`,
    /// which left a wide blank strip after "Notification sound" and
    /// "Labels" rows.
    #[test]
    fn a_submenu_is_as_wide_as_its_labels() {
        let items = ["Default", "Choose a file…"];
        let (rect, expected) = shown_submenu(&items, 1600.0);
        assert!(
            (rect.width() - expected).abs() <= 4.0,
            "a submenu for {items:?} is {} points wide, not about {expected}",
            rect.width()
        );
    }

    /// A label wider than the window, such as a custom sound's long file
    /// name, leaves the submenu inside the window.
    #[test]
    fn a_submenu_never_outgrows_the_window() {
        let long = "a very long notification sound file name ".repeat(12) + ".ogg";
        let items = ["Default", long.as_str()];
        let window = 500.0;
        let (rect, expected) = shown_submenu(&items, window);
        assert!(expected > window, "the label is wider than the window");
        assert!(
            rect.left() >= 0.0 && rect.right() <= window,
            "a submenu at {rect:?} runs off a {window}-point window"
        );
        assert!(
            rect.width() + 2.0 * SUBMENU_WINDOW_GAP <= window + 0.5,
            "a submenu {} points wide leaves no gap in a {window}-point window",
            rect.width()
        );
    }

    /// Sent shows one tick and delivered, read or played two, where the
    /// second tick reaches as high as the first (#249); sending shows a
    /// clock and failure an alert.
    #[test]
    fn delivery_ticks_are_equal_height_strokes() {
        assert_eq!(tick_status(Delivery::None), None);
        assert_eq!(tick_status(Delivery::Pending), Some(MessageStatus::Sending));
        assert_eq!(tick_status(Delivery::Failed), Some(MessageStatus::Failed));
        let rect = Rect::from_min_size(pos2(10.0, 10.0), Vec2::splat(16.0));
        // The left and top of each stroke a status paints.
        let strokes = |status: Delivery| {
            let mark = tick_status(status).expect("a mark");
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                paint::message_status(ui.painter(), rect, mark, Color32::WHITE);
            });
            output.textures_delta.clear();
            output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Mesh(mesh) => Some(
                        mesh.vertices
                            .iter()
                            .fold((f32::MAX, f32::MAX), |(left, top), vertex| {
                                (left.min(vertex.pos.x), top.min(vertex.pos.y))
                            }),
                    ),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(strokes(Delivery::Sent).len(), 1, "one tick");
        for status in [Delivery::Delivered, Delivery::Read, Delivery::Played] {
            let ticks = strokes(status);
            assert_eq!(ticks.len(), 2, "{status:?}: two ticks");
            assert!(
                (ticks[0].1 - ticks[1].1).abs() < 0.01,
                "{status:?}: both ticks are as tall: {ticks:?}"
            );
            assert!(ticks[1].0 > ticks[0].0, "the second tick sits to the right");
        }
    }

    /// A raised frame lies on its edge: one point higher, under its fill, in
    /// the palette's raised-edge colour, with the bubble's lift shadow.
    /// A line of Arabic cut to its width ends with the ellipsis where the
    /// text ends (its left, in a right-to-left line), inside the width, with
    /// whole words before it (#72).
    #[test]
    fn a_cut_right_to_left_line_stays_in_its_width_and_ends_in_an_ellipsis() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for text in [
                "المنصب بتاعك مش هو اللي بيحدد قيمتك في الحياة يا صاحبي",
                "39: المنصب بتاعك مش هو اللي بيحدد قيمتك في الحياة",
            ] {
                let line = line(
                    ui,
                    text,
                    egui::FontId::proportional(13.0),
                    Color32::WHITE,
                    150.0,
                    1,
                );
                let galley = &line.galley;
                assert_eq!(galley.rows.len(), 1, "{text}");
                assert!(galley.size().x <= 150.0, "{text}: {}", galley.size().x);
                let shown = galley.text();
                assert!(shown.ends_with('…'), "{shown}");
                let kept = shown.trim_end_matches('…');
                assert!(text.starts_with(kept), "the start is kept: {shown}");
                // The ellipsis is drawn leftmost: the text ends on the left.
                let row = &galley.rows[0];
                let mark = row.glyphs.iter().find(|glyph| glyph.chr == '…').unwrap();
                assert!(
                    row.glyphs
                        .iter()
                        .filter(|glyph| bidi::is_strong_rtl(glyph.chr))
                        .all(|glyph| glyph.pos.x > mark.pos.x),
                    "{shown}"
                );
                assert_eq!(line.accessible_text, text);
            }
            // A line that fits is left alone.
            let short = line(
                ui,
                "مرحبا",
                egui::FontId::proportional(13.0),
                Color32::WHITE,
                150.0,
                1,
            );
            assert_eq!(short.galley.text(), "مرحبا");
        });
        output.textures_delta.clear();
    }

    /// The Downloads row shows the whole folder path: in a narrow window it
    /// wraps at the separators, keeps every character and has no ellipsis.
    #[test]
    fn a_long_folder_path_wraps_at_its_separators_without_an_ellipsis() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let path = r"D:\Arquivos compartilhados\Equipe de atendimento\Downloads do ZapFast\2026\dezembro";
            let shown = line(
                ui,
                path,
                theme::regular(13.0),
                Color32::WHITE,
                160.0,
                usize::MAX,
            );
            let galley = &shown.galley;
            assert!(galley.rows.len() > 1, "{}", galley.rows.len());
            assert!(galley.size().x <= 160.0, "{}", galley.size().x);
            assert_eq!(galley.text(), path, "nothing is cut");
            assert!(!galley.text().contains('…'));
            for row in &galley.rows[..galley.rows.len() - 1] {
                let last = row.glyphs.last().map(|glyph| glyph.chr);
                assert!(
                    matches!(last, Some('\\' | ' ')),
                    "a row ends at a separator or a space: {last:?}"
                );
            }
        });
        output.textures_delta.clear();
    }

    #[test]
    fn a_raised_frame_draws_its_edge_under_its_fill() {
        let palette = Palette::dark();
        let ctx = egui::Context::default();
        let mut rect = Rect::NOTHING;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            rect = raised(
                ui,
                &palette,
                egui::Frame::new().fill(palette.surface).inner_margin(8),
                |ui| ui.label("x"),
            )
            .response
            .rect;
        });
        output.textures_delta.clear();
        // In paint order, looking inside grouped shapes (a frame groups its
        // shadow with its fill).
        let mut fills: Vec<(Rect, Color32)> = Vec::new();
        let mut pending: Vec<&egui::Shape> = output
            .shapes
            .iter()
            .rev()
            .map(|clipped| &clipped.shape)
            .collect();
        while let Some(shape) = pending.pop() {
            match shape {
                egui::Shape::Vec(shapes) => pending.extend(shapes.iter().rev()),
                egui::Shape::Rect(shape) => fills.push((shape.rect, shape.fill)),
                _ => {}
            }
        }
        let edge = fills
            .iter()
            .position(|(at, fill)| {
                *at == rect.translate(vec2(0.0, -theme::RAISED_EDGE))
                    && *fill == palette.raised_edge(palette.surface)
            })
            .expect("the edge is drawn");
        let body = fills
            .iter()
            .position(|(at, fill)| *at == rect && *fill == palette.surface)
            .expect("the frame is drawn");
        assert!(edge < body, "the edge lies under the fill");
    }

    #[test]
    fn a_tail_squares_its_corner_and_points_toward_the_sender() {
        assert_eq!(bubble_corners(None), CornerRadius::same(BUBBLE_RADIUS));
        let left = bubble_corners(Some(Side::Left));
        assert_eq!((left.nw, left.ne), (0, BUBBLE_RADIUS));
        let right = bubble_corners(Some(Side::Right));
        assert_eq!((right.nw, right.ne), (BUBBLE_RADIUS, 0));

        let rect = Rect::from_min_size(pos2(100.0, 50.0), vec2(200.0, 40.0));
        let palette = Palette::light();
        for (side, outside) in [(Side::Left, 92.0), (Side::Right, 308.0)] {
            let egui::Shape::Vec(shapes) =
                bubble_shape(&palette, rect, palette.bubble_out, Some(side), 2.0, SCREEN)
            else {
                panic!("a bubble is a list of shapes");
            };
            // The tail's tip reaches out of the bubble at its top edge. The
            // tail is the last filled triangle, over its shadow and edge.
            let tip = shapes
                .iter()
                .rev()
                .find_map(|shape| match shape {
                    egui::Shape::Path(path) if path.fill == palette.bubble_out => Some(path),
                    _ => None,
                })
                .into_iter()
                .flat_map(|path| path.points.iter())
                .find(|point| !rect.contains(**point));
            let tip = tip.copied().expect("the tail reaches out of the bubble");
            // The tip is rounded: it stops short of the sharp point by a hair.
            assert!(
                (tip.x - outside).abs() <= TAIL_TIP_ROUND
                    && tip.y >= rect.top()
                    && tip.y <= rect.top() + TAIL_TIP_ROUND + 0.5,
                "{side:?}: tail tip {tip:?}"
            );
        }
        // Later messages of a run draw no tail.
        let egui::Shape::Vec(shapes) =
            bubble_shape(&palette, rect, palette.bubble_in, None, 2.0, SCREEN)
        else {
            panic!("a bubble is a list of shapes");
        };
        assert!(
            !shapes
                .iter()
                .any(|shape| matches!(shape, egui::Shape::Path(_)))
        );
    }

    /// WhatsApp's bubbles are drawn exactly as before the Messages balloon
    /// was rebuilt: every shape, point and colour of a tailed and a tailless
    /// bubble, in both palettes, hashes to the value recorded then.
    #[test]
    fn whatsapp_bubbles_are_unchanged() {
        let rect = Rect::from_min_size(pos2(100.5, 50.25), vec2(213.75, 41.5));
        // FNV-1a, stable across toolchains, over every shape's debug text.
        let mut fingerprint: u64 = 0xcbf2_9ce4_8422_2325;
        for palette in [Palette::dark(), Palette::light()] {
            for tail in [None, Some(Side::Left), Some(Side::Right)] {
                for (fill, ppp) in [(palette.bubble_out, 1.0), (palette.bubble_in, 1.5)] {
                    let shape = bubble_shape(&palette, rect, fill, tail, ppp, SCREEN);
                    for byte in format!("{shape:?}").bytes() {
                        fingerprint = (fingerprint ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                    }
                }
            }
        }
        println!("whatsapp bubble fingerprint {fingerprint:#x}");
        assert_eq!(fingerprint, WHATSAPP_BUBBLES);
    }

    /// The fingerprint [`whatsapp_bubbles_are_unchanged`] recorded.
    const WHATSAPP_BUBBLES: u64 = 0xe7d1_0c06_43f5_166d;

    /// Every shape-checking test below draws into this view.
    const SCREEN: egui::Rangef = egui::Rangef {
        min: 0.0,
        max: 800.0,
    };

    /// Twice the signed area of `outline`: positive when it runs clockwise
    /// on screen, where y grows down.
    fn twice_area(outline: &[egui::Pos2]) -> f32 {
        (0..outline.len())
            .map(|i| {
                let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
                a.x * b.y - b.x * a.y
            })
            .sum()
    }

    /// The balloon mirrored back from the left, in the same order, so its
    /// tail is checked as a right one.
    fn as_right(rect: Rect, side: Side, scale: f32) -> Vec<egui::Pos2> {
        let mut outline = messages_balloon(rect, Some(side), scale);
        if side == Side::Left {
            for point in &mut outline {
                point.x = rect.left() + rect.right() - point.x;
            }
            outline.reverse();
        }
        outline
    }

    /// One line of Messages' text and two, at a scale: 29.3 and 44.6 points
    /// high at its own size.
    fn balloons(scale: f32) -> [Rect; 2] {
        [29.3, 44.6]
            .map(|height| Rect::from_min_size(pos2(100.0, 100.0), vec2(180.0, height) * scale))
    }

    /// The tail curls out of the bottom corner exactly as far as Apple's:
    /// its tip 4.7935 points past the body's side and 0.3959 above its
    /// bottom, nothing below the bottom edge or past the other side, and
    /// the side straight down to 7.5 points above the bottom.
    #[test]
    fn messages_tail_reaches_as_far_as_apples() {
        for scale in [1.0, MESSAGES_SCALE, 2.0] {
            for rect in balloons(scale) {
                for side in [Side::Right, Side::Left] {
                    let outline = as_right(rect, side, scale);
                    let tip = outline
                        .iter()
                        .copied()
                        .max_by(|a, b| a.x.total_cmp(&b.x))
                        .unwrap();
                    let expected = pos2(
                        rect.right() + balloon::TIP[0] * scale,
                        rect.bottom() - balloon::TIP[1] * scale,
                    );
                    assert!(
                        tip.distance(expected) < 1e-3,
                        "{side:?} at {scale}: the tip is at {tip:?}, not {expected:?}"
                    );
                    assert!(
                        outline.iter().all(|point| point.y <= rect.bottom() + 1e-3
                            && point.y >= rect.top() - 1e-3
                            && point.x >= rect.left() - 1e-3),
                        "{side:?} at {scale}: the balloon leaves its body's bounds"
                    );
                    // The side: points on the body's edge reach down to the
                    // tail's start and no further.
                    let lowest_on_side = outline
                        .iter()
                        .filter(|point| (point.x - rect.right()).abs() < 1e-3)
                        .map(|point| point.y)
                        .fold(f32::MIN, f32::max);
                    assert!(
                        (lowest_on_side - (rect.bottom() - balloon::TAIL_RISE * scale)).abs()
                            < 1e-3,
                        "{side:?} at {scale}: the side leaves for the tail at {lowest_on_side}"
                    );
                }
                // Without a tail the body is all there is.
                let tailless = messages_balloon(rect, None, scale);
                let right = tailless.iter().map(|p| p.x).fold(f32::MIN, f32::max);
                assert!((right - rect.right()).abs() < 1e-3);
            }
        }
    }

    /// A single line has circular corners of 13.5 points; several lines
    /// Apple's continuous corner, which meets its edges 14 points from the
    /// corner and passes through the joins of its three curves.
    #[test]
    fn messages_corners_are_apples() {
        for scale in [1.0, MESSAGES_SCALE, 2.0] {
            let [single, multiple] = balloons(scale);
            let radius = balloon::PILL_RADIUS * scale;
            let centre = single.left_top() + vec2(radius, radius);
            let corner: Vec<_> = messages_balloon(single, None, scale)
                .into_iter()
                .filter(|point| point.x <= centre.x && point.y <= centre.y)
                .collect();
            assert!(corner.len() > 4, "the corner is a curve");
            for point in &corner {
                // Apple's arc is a cubic, a few thousandths off the circle.
                assert!(
                    (point.distance(centre) - radius).abs() < 0.01 * scale,
                    "{point:?} is off the {radius} point corner"
                );
            }
            let outline = messages_balloon(multiple, None, scale);
            let reach = balloon::CORNER * scale;
            for expected in [
                multiple.left_top() + vec2(0.0, reach),
                multiple.left_top() + vec2(reach, 0.0),
                multiple.right_top() + vec2(-6.767_773, 1.828_331) * scale,
                multiple.right_top() + vec2(-1.828_331, 6.767_773) * scale,
                multiple.left_bottom() + vec2(6.767_773, -1.828_331) * scale,
            ] {
                assert!(
                    outline.iter().any(|point| point.distance(expected) < 1e-3),
                    "the continuous corner misses {expected:?} at {scale}"
                );
            }
            // A taller balloon of several lines keeps the same corners.
            let tall = Rect::from_min_size(multiple.min, vec2(multiple.width(), 300.0));
            assert!(
                messages_balloon(tall, Some(Side::Right), scale)
                    .iter()
                    .any(|point| point.distance(tall.right_top() + vec2(-reach, 0.0)) < 1e-3)
            );
        }
    }

    /// Every balloon, any size, tail or none, is one closed outline that
    /// never crosses itself, runs clockwise, and repeats no point.
    #[test]
    fn messages_balloons_are_simple_closed_outlines() {
        let crosses = |a: egui::Pos2, b: egui::Pos2, c: egui::Pos2, d: egui::Pos2| {
            let turn = |p: egui::Pos2, q: egui::Pos2, r: egui::Pos2| {
                (q - p).x * (r - p).y - (q - p).y * (r - p).x
            };
            let (d1, d2) = (turn(a, b, c), turn(a, b, d));
            let (d3, d4) = (turn(c, d, a), turn(c, d, b));
            d1 * d2 < 0.0 && d3 * d4 < 0.0
        };
        let sizes = [
            vec2(10.0, 10.0),
            vec2(30.0, 20.0),
            vec2(36.0, 32.7),
            vec2(400.0, 32.7),
            vec2(60.0, 49.8),
            vec2(420.0, 240.0),
        ];
        for scale in [1.0, MESSAGES_SCALE, 2.0] {
            for size in sizes {
                let rect = Rect::from_min_size(pos2(12.5, 40.25), size);
                for tail in [None, Some(Side::Left), Some(Side::Right)] {
                    let outline = messages_balloon(rect, tail, scale);
                    let n = outline.len();
                    assert!(n >= 8, "{size:?} {tail:?}: {n} points");
                    assert!(
                        twice_area(&outline) > 0.0,
                        "{size:?} {tail:?}: not clockwise"
                    );
                    for i in 0..n {
                        assert!(
                            outline[i].distance(outline[(i + 1) % n]) > 1e-5,
                            "{size:?} {tail:?}: a point repeats at {i}"
                        );
                        for j in i + 2..n {
                            if (j + 1) % n == i {
                                continue;
                            }
                            assert!(
                                !crosses(
                                    outline[i],
                                    outline[(i + 1) % n],
                                    outline[j],
                                    outline[(j + 1) % n]
                                ),
                                "{size:?} {tail:?} at {scale}: edges {i} and {j} cross"
                            );
                        }
                    }
                }
            }
        }
    }

    /// The balloon grows with the text it holds: at twice the scale, a body
    /// twice the size has a tail reaching twice as far and four times the
    /// area. ZapFast's scale is its text size over Messages' 13 points.
    #[test]
    fn messages_balloons_scale_with_text_size() {
        assert_eq!(MESSAGES_SCALE, MESSAGE_TEXT_SIZE / MESSAGES_TEXT_SIZE);
        assert_eq!(
            MESSAGES_BUBBLE_RADIUS,
            (balloon::PILL_RADIUS * MESSAGES_SCALE).round() as u8
        );
        for (rect, tail) in balloons(1.0).into_iter().zip([Some(Side::Right), None]) {
            let small = messages_balloon(rect, tail, 1.0);
            let big = messages_balloon(Rect::from_min_size(rect.min, rect.size() * 2.0), tail, 2.0);
            let ratio = twice_area(&big) / twice_area(&small);
            assert!((ratio - 4.0).abs() < 0.02, "{ratio}");
            let reach = |outline: &[egui::Pos2]| {
                outline.iter().map(|p| p.x).fold(f32::MIN, f32::max) - rect.left()
            };
            assert!((reach(&big) - 2.0 * reach(&small)).abs() < 1e-3);
        }
    }

    /// The outline is filled exactly, concave notch and all: its triangles
    /// cover its area and no more, every point has a filled vertex and a
    /// clear one just outside, a feather one pixel wide at every scale, all
    /// in one mesh so nothing can open between tail and body. Tailless
    /// balloons are meshes too.
    #[test]
    fn messages_balloons_are_filled_as_their_outline() {
        let palette = Palette::messages();
        let rect = Rect::from_min_size(pos2(100.0, 100.0), vec2(200.0, 34.0));
        for tail in [Some(Side::Right), Some(Side::Left), None] {
            let outline = messages_balloon(rect, tail, MESSAGES_SCALE);
            let area = |a: egui::Pos2, b: egui::Pos2, c: egui::Pos2| {
                ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() / 2.0
            };
            // The fill's triangles: those among the inner vertices, which
            // are even, apart from the feathered edge strip's.
            let fill = fill_outline(&outline, |_| Color32::WHITE, 1.0);
            let triangles: Vec<[u32; 3]> = fill
                .indices
                .chunks(3)
                .filter(|t| t.iter().all(|i| i % 2 == 0))
                .map(|t| [t[0] / 2, t[1] / 2, t[2] / 2])
                .collect();
            assert_eq!(triangles.len(), outline.len() - 2);
            let covered: f32 = triangles
                .iter()
                .map(|t| {
                    area(
                        outline[t[0] as usize],
                        outline[t[1] as usize],
                        outline[t[2] as usize],
                    )
                })
                .sum();
            let polygon = twice_area(&outline) / 2.0;
            assert!(
                (covered - polygon).abs() < 0.5,
                "{tail:?}: {covered} for {polygon}"
            );
            for ppp in [1.0, 1.25, 1.5, 2.0] {
                let egui::Shape::Mesh(mesh) =
                    bubble_shape(&palette, rect, palette.bubble_in, tail, ppp, SCREEN)
                else {
                    panic!("a Messages balloon is one mesh");
                };
                assert_eq!(mesh.vertices.len(), outline.len() * 2);
                for (pair, point) in mesh.vertices.chunks(2).zip(&outline) {
                    assert_eq!(pair[0].color, palette.bubble_in);
                    assert_eq!(pair[1].color, Color32::TRANSPARENT);
                    // Half a pixel either side of the outline, wider only
                    // where a sharp corner keeps the strip's width.
                    let inner = pair[0].pos.distance(*point) * ppp;
                    let outer = pair[1].pos.distance(*point) * ppp;
                    assert!((0.499..=1.001).contains(&inner), "{inner} at {ppp}");
                    assert!((inner - outer).abs() < 1e-3, "{inner} and {outer}");
                }
                // The fill uses only filled vertices, so it meets the
                // feather along shared edges.
                let strip = 6 * outline.len();
                assert!(mesh.indices[strip..].iter().all(|index| index % 2 == 0));
            }
        }
    }

    /// Your own balloons shade from the palette's colour at the top of the
    /// view to Messages' deeper one at its bottom; others' stay flat, and
    /// WhatsApp's palettes have no gradient.
    #[test]
    fn messages_own_balloons_shade_down_the_view() {
        for palette in [Palette::messages(), Palette::messages_light()] {
            let (top, bottom) = palette.bubble_out_gradient().expect("a gradient");
            assert_eq!(top, palette.bubble_out);
            let at = |y: f32| Rect::from_min_size(pos2(100.0, y), vec2(200.0, 34.0));
            let colour = |rect: Rect, fill: Color32| {
                let egui::Shape::Mesh(mesh) =
                    bubble_shape(&palette, rect, fill, Some(Side::Right), 2.0, SCREEN)
                else {
                    panic!("a Messages balloon is one mesh");
                };
                mesh.vertices[0].color
            };
            let high = colour(at(0.0), palette.bubble_out);
            let low = colour(at(SCREEN.max - 34.0), palette.bubble_out);
            assert_eq!(colour(at(-200.0), palette.bubble_out), top);
            assert!(high != low && low != top);
            let lum = |c: Color32| u32::from(c.r()) + u32::from(c.g()) + u32::from(c.b());
            assert!(lum(low) < lum(high), "deeper toward the bottom");
            assert_eq!(colour(at(SCREEN.max + 200.0), palette.bubble_out), bottom);
            assert_eq!(colour(at(400.0), palette.bubble_in), palette.bubble_in);
        }
        assert_eq!(Palette::dark().bubble_out_gradient(), None);
        assert_eq!(Palette::light().bubble_out_gradient(), None);
    }

    /// The knob radius and the track outline a switch paints in one state.
    fn switch_shapes(on: bool) -> (f32, f32) {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        // The look draws ZapFast's switch; `theme::apply` sets it in the app.
        crate::ui::look::install(&ctx, &crate::theme::Palette::light());
        let mut value = on;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            switch(ui, &mut value);
        });
        output.textures_delta.clear();
        let mut knob = 0.0_f32;
        let mut outline = 0.0_f32;
        for clipped in &output.shapes {
            match &clipped.shape {
                egui::Shape::Circle(circle) => knob = knob.max(circle.radius),
                egui::Shape::Rect(rect) => outline = outline.max(rect.stroke.width),
                _ => {}
            }
        }
        (knob, outline)
    }

    /// On and off differ in shape, not only in colour (WCAG 1.4.1).
    #[test]
    fn a_switch_shows_its_state_without_colour() {
        let (off_knob, off_outline) = switch_shapes(false);
        let (on_knob, on_outline) = switch_shapes(true);
        assert!(off_outline > 0.0, "the off track is outlined");
        assert_eq!(on_outline, 0.0, "the on track is filled, not outlined");
        assert!(on_knob > off_knob, "the knob grows when on");
    }

    /// A chip's count is of chats, and a screen reader hears it as such, in
    /// this language's own plural form. No catalog translates these yet, so
    /// the lookup answers English.
    #[test]
    fn a_chip_count_is_read_as_unread_chats_in_the_interface_language() {
        use crate::i18n::Locale;
        assert_eq!(unread_chats_label(Locale::Dutch, "All", 0), "All");
        for count in [1usize, 3] {
            let unread = crate::i18n::ngettext(
                Locale::Dutch,
                "{} unread chat",
                "{} unread chats",
                count as u32,
            )
            .replace("{}", &count.to_string());
            assert_eq!(
                unread_chats_label(Locale::Dutch, "Unread", count),
                format!("Unread, {unread}")
            );
        }
    }

    /// What a screen reader is told about a chip: its name and whether it
    /// is selected, read from the tree of one frame.
    fn chip_said(
        draw: impl Fn(&mut egui::Ui) -> egui::Response,
    ) -> (String, Option<egui::accesskit::Toggled>) {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        ctx.enable_accesskit();
        let mut chip = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| chip = Some(draw(ui)));
        output.textures_delta.clear();
        let id = chip.expect("the chip").id.accesskit_id();
        let tree = output
            .platform_output
            .accesskit_update
            .expect("the tree of one frame");
        let node = &tree
            .nodes
            .iter()
            .find(|(node_id, _)| *node_id == id)
            .expect("the chip's node")
            .1;
        (node.label().unwrap_or_default().to_owned(), node.toggled())
    }

    /// Every chip tells a screen reader its name and whether it is selected,
    /// as it did before their counts were translated. A chip that counts
    /// something other than unread chats says its count as a plain number; a
    /// chip that counts unread chats says so. No catalog translates these
    /// yet, so the lookup answers English.
    #[test]
    fn a_chip_tells_a_screen_reader_its_name_and_state() {
        use crate::i18n::Locale;
        use egui::accesskit::Toggled;
        let palette = crate::theme::Palette::light();
        let links = chip_said(|ui| filter_chip(ui, &palette, "Links", 12, true));
        assert_eq!(links, ("Links, 12".to_owned(), Some(Toggled::True)));
        let missed = chip_said(|ui| filter_chip(ui, &palette, "Missed", 0, false));
        assert_eq!(missed, ("Missed".to_owned(), Some(Toggled::False)));
        let unread = chip_said(|ui| unread_chip(ui, Locale::English, &palette, "Unread", 3, false));
        assert_eq!(
            unread,
            ("Unread, 3 unread chats".to_owned(), Some(Toggled::False))
        );
        let list = |chats, unread| {
            chip_said(|ui| {
                let count = ListCount { chats, unread };
                list_chip(
                    ui,
                    Locale::English,
                    &palette,
                    Color32::RED,
                    "Work",
                    count,
                    true,
                )
            })
            .0
        };
        assert_eq!(list(5, 2), "Work, 5 chats, 2 unread chats");
        assert_eq!(list(1, 0), "Work, 1 chat");
        assert_eq!(list(0, 0), "Work, 0 chats", "an empty list says so");
    }
}

/// Gap from a form field's leading icon to its text, measured on the
/// reference (icon centred 35 px in, text from 62 px).
pub const FIELD_ICON_GAP: f32 = 17.0;
/// Size of a form field's leading icon.
pub const FIELD_ICON: f32 = 20.0;
/// Room under one form field before the next one starts.
pub const FIELD_GAP: f32 = 24.0;
const FIELD_LABEL: f32 = theme::TextStyle::Meta.size();
const FIELD_VALUE: f32 = theme::TextStyle::BodyLarge.size();
const FIELD_VALUE_ROW: f32 = 24.0;
const FIELD_LABEL_GAP: f32 = 8.0;
const FIELD_LINE_GAP: f32 = 8.0;
const FIELD_NOTE: f32 = theme::TextStyle::Body.size();

/// What a [`form_field`] shows around its text.
#[derive(Clone, Copy, Default)]
pub struct Field<'a> {
    /// Floats above the text, and stands in for it while the field is
    /// empty and unfocused.
    pub label: &'a str,
    /// Drawn left of the text; `None` keeps the text where it starts.
    pub icon: Option<Icon>,
    /// Grey line under the field.
    pub help: Option<&'a str>,
    /// Replaces the help and turns the underline to the danger colour.
    pub error: Option<&'a str>,
    /// Room kept right of the text for the `trailing` slot.
    pub trailing_width: f32,
    /// How far before the right edge the underline stops, so it does not run
    /// under a `trailing` widget. 0 draws it the full width.
    pub line_inset: f32,
}

/// The hairline border of outlined pills and theme cards. A form
/// field's underline is [`Palette::input_line`].
fn field_line(palette: &Palette) -> Color32 {
    if palette.dark {
        Color32::from_rgb(0x3E, 0x40, 0x42)
    } else {
        Color32::from_rgb(0xCE, 0xD0, 0xD4)
    }
}

/// The text field of the reference's forms: no box, a label over the text
/// that floats up from the placeholder's place, a hairline under it that
/// turns accent and 2 px thick with focus, help or an error under that.
/// `edit` is configured by the caller (id, layouter); its frame, font,
/// colour and width are set here. `trailing` draws into the slot right of
/// the text (a check, a remove button). The search field keeps its pill.
pub fn form_field(
    ui: &mut Ui,
    palette: &Palette,
    field: Field<'_>,
    edit: egui::TextEdit<'_>,
    trailing: Option<&mut dyn FnMut(&mut Ui)>,
) -> egui::Response {
    let width = ui.available_width();
    let lead = field.icon.map_or(0.0, |_| FIELD_ICON + FIELD_ICON_GAP);
    let note = field.error.or(field.help);
    let body = FIELD_LABEL + 4.0 + FIELD_LABEL_GAP + FIELD_VALUE_ROW + FIELD_LINE_GAP + 2.0;
    // The note row opens and closes over 0.15 s, so an error that appears
    // eases what is below down instead of throwing it.
    let note_open =
        ui.ctx()
            .animate_bool_with_time(ui.next_auto_id().with("field-note"), note.is_some(), 0.15);
    // A note that wraps keeps all its lines; none still opens one line.
    let note_height = note.map_or(FIELD_NOTE, |note| {
        ui.painter()
            .layout(
                note.to_owned(),
                theme::TextStyle::Body.font(),
                palette.secondary,
                (width - lead).max(1.0),
            )
            .size()
            .y
            .max(FIELD_NOTE)
    });
    let height = body + note_open * (6.0 + note_height + 6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let text_left = rect.left() + lead;
    let text_right = rect.right() - field.trailing_width;
    let value_top = rect.top() + FIELD_LABEL + 4.0 + FIELD_LABEL_GAP;
    let value_rect = Rect::from_min_max(
        pos2(text_left, value_top),
        pos2(text_right, value_top + FIELD_VALUE_ROW),
    );
    let response = ui.put(
        value_rect,
        edit.frame(egui::Frame::NONE)
            .font(theme::TextStyle::BodyLarge.font())
            .text_color(palette.text)
            .margin(egui::Margin::ZERO)
            .desired_width(value_rect.width()),
    );
    // `put` leaves the cursor under the value, so what comes next would cover
    // the note. An open note takes its own room.
    if note_open > 0.0 {
        let bottom = egui::lerp(value_rect.bottom()..=rect.bottom(), note_open);
        ui.advance_cursor_after_rect(rect.with_max_y(bottom));
    }
    let focused = response.has_focus();
    let empty = response
        .ctx
        .data(|data| data.get_temp::<bool>(response.id.with("field-empty")))
        .unwrap_or(false);
    // The label rests in the text's place while there is nothing to read.
    let raised =
        ui.ctx()
            .animate_bool_with_time(response.id.with("field-raised"), focused || !empty, 0.15);
    let lit = ui
        .ctx()
        .animate_bool_with_time(response.id.with("field-lit"), focused, 0.15);
    let hot =
        ui.ctx()
            .animate_bool_with_time(response.id.with("field-hot"), response.hovered(), 0.1);
    let painter = ui.painter();
    if let Some(icon) = field.icon {
        let center = pos2(rect.left() + FIELD_ICON / 2.0, value_rect.center().y);
        theme::paint_icon(
            ui,
            icon,
            Rect::from_center_size(center, Vec2::splat(FIELD_ICON)),
            FIELD_ICON,
            palette.secondary,
        );
    }
    if !field.label.is_empty() {
        let size = egui::lerp(FIELD_VALUE..=FIELD_LABEL, raised);
        let color = if field.error.is_some() {
            palette.danger
        } else {
            palette
                .secondary
                .lerp_to_gamma(palette.accent, lit * raised)
        };
        let galley = painter.layout_no_wrap(field.label.to_owned(), theme::regular(size), color);
        let resting = value_rect.center().y - galley.size().y / 2.0;
        let top = egui::lerp(resting..=rect.top(), raised);
        painter.galley(pos2(text_left, top), galley, color);
    }
    let line_y = value_rect.bottom() + FIELD_LINE_GAP;
    let (line_color, thickness) = if field.error.is_some() {
        (palette.danger, 2.0)
    } else {
        (
            palette
                .input_line()
                .lerp_to_gamma(palette.input_line_hover(), hot)
                .lerp_to_gamma(palette.input_focus(), lit),
            egui::lerp(1.0..=2.0, lit),
        )
    };
    painter.rect_filled(
        Rect::from_min_max(
            pos2(text_left, line_y),
            pos2(
                (rect.right() - field.line_inset).max(text_left),
                line_y + thickness,
            ),
        ),
        0.0,
        line_color,
    );
    if let Some(note) = note {
        let color = if field.error.is_some() {
            palette.danger
        } else {
            palette.secondary
        };
        let galley = painter.layout(
            note.to_owned(),
            theme::TextStyle::Body.font(),
            color,
            rect.right() - text_left,
        );
        let at = pos2(text_left, line_y + 2.0 + 6.0);
        // Clipped only while the row is still opening.
        if note_open < 1.0 {
            painter.with_clip_rect(rect).galley(at, galley, color);
        } else {
            painter.galley(at, galley, color);
        }
    }
    if let Some(trailing) = trailing {
        // As tall as the tallest thing a slot holds, centred on the text, so
        // a pill centres on the value row instead of hanging below it.
        let half = value_rect.height().max(PILL_HEIGHT) / 2.0;
        let slot = Rect::from_min_max(
            pos2(text_right, value_rect.center().y - half),
            pos2(rect.right(), value_rect.center().y + half),
        );
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(slot)
                .layout(Layout::right_to_left(Align::Center)),
        );
        trailing(&mut child);
    }
    response
}

/// Records whether a [`form_field`]'s text is empty, read on the next frame
/// to rest its label in the text's place. Call it with the buffer after
/// the field.
pub fn form_field_empty(ui: &Ui, response: &egui::Response, empty: bool) {
    ui.ctx()
        .data_mut(|data| data.insert_temp(response.id.with("field-empty"), empty));
}

/// The design system's text field for any screen: [`form_field`] with its
/// empty-label bookkeeping done. `label` floats over the text and stands in
/// for a placeholder while it is empty; `error` replaces nothing until it is
/// set and then shows under the line in the danger colour. `max_width` caps
/// the field (`None` fills the width there is).
pub fn ds_text_field(
    ui: &mut Ui,
    palette: &Palette,
    id: egui::Id,
    text: &mut String,
    label: &str,
    error: Option<&str>,
    max_width: Option<f32>,
) -> egui::Response {
    ds_field(ui, palette, id, text, label, error, max_width, None)
}

/// [`ds_text_field`] for a password: the text is hidden behind dots, and an
/// eye button at the end of the line shows or hides it.
#[allow(clippy::too_many_arguments)]
pub fn ds_password_field(
    ui: &mut Ui,
    palette: &Palette,
    locale: crate::i18n::Locale,
    id: egui::Id,
    text: &mut String,
    label: &str,
    error: Option<&str>,
    max_width: Option<f32>,
) -> egui::Response {
    ds_field(ui, palette, id, text, label, error, max_width, Some(locale))
}

/// Whether the person has just left a [`ds_text_field`] or
/// [`ds_password_field`]: it lost focus, and not to its own eye button.
/// The moment to check what was typed.
pub fn ds_field_left(ui: &Ui, response: &egui::Response) -> bool {
    let to_eye = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(response.id.with("eye-hovered")))
        .unwrap_or(false);
    response.lost_focus() && !to_eye
}

const EYE_SLOT: f32 = 32.0;
const EYE_ICON: f32 = 18.0;

#[allow(clippy::too_many_arguments)]
fn ds_field(
    ui: &mut Ui,
    palette: &Palette,
    id: egui::Id,
    text: &mut String,
    label: &str,
    error: Option<&str>,
    max_width: Option<f32>,
    // Set for a password field, to name its eye button.
    password: Option<crate::i18n::Locale>,
) -> egui::Response {
    let shown_id = id.with("shown");
    let shown = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(shown_id))
        .unwrap_or(false);
    let empty = text.is_empty();
    let mut toggled = false;
    let mut eye_hovered = false;
    let response = ui
        .scope(|ui| {
            if let Some(max) = max_width {
                ui.set_max_width(max.min(ui.available_width()));
            }
            let mut eye = |ui: &mut Ui| {
                let (rect, eye) = ui.allocate_exact_size(Vec2::splat(EYE_SLOT), Sense::click());
                let eye = eye.on_hover_cursor(egui::CursorIcon::PointingHand);
                let locale = password.unwrap_or_default();
                let name = if shown {
                    crate::i18n::gettext(locale, "Hide password")
                } else {
                    crate::i18n::gettext(locale, "Show password")
                };
                eye.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name.as_ref())
                });
                eye_hovered = eye.hovered();
                let color = if eye.hovered() {
                    palette.text
                } else {
                    palette.secondary
                };
                let icon = if shown { Icon::EyeOff } else { Icon::Eye };
                theme::paint_icon(ui, icon, rect, EYE_ICON, color);
                theme::focus_outline(ui, eye.id, rect, EYE_SLOT / 2.0);
                toggled = eye.clicked();
            };
            form_field(
                ui,
                palette,
                Field {
                    label,
                    error,
                    trailing_width: if password.is_some() { EYE_SLOT } else { 0.0 },
                    ..Field::default()
                },
                egui::TextEdit::singleline(text)
                    .id(id)
                    .password(password.is_some() && !shown),
                if password.is_some() {
                    Some(&mut eye)
                } else {
                    None
                },
            )
        })
        .inner;
    form_field_empty(ui, &response, empty);
    ui.ctx().data_mut(|data| {
        data.insert_temp(response.id.with("eye-hovered"), eye_hovered);
        if toggled {
            data.insert_temp(shown_id, !shown);
        }
    });
    // Showing or hiding the text keeps the person typing.
    if toggled || (eye_hovered && response.lost_focus()) {
        response.request_focus();
    }
    response
}

/// The design system's primary button: [`text_pill`] filled, 40 px tall.
pub fn ds_primary_button(ui: &mut Ui, palette: &Palette, label: &str) -> egui::Response {
    text_pill(ui, palette, label, true)
}

/// The design system's secondary button: [`text_pill`]'s text variant, the
/// same height and radius as [`ds_primary_button`].
pub fn ds_secondary_button(ui: &mut Ui, palette: &Palette, label: &str) -> egui::Response {
    text_pill(ui, palette, label, false)
}

/// [`ds_primary_button`] as wide as its column.
pub fn ds_primary_button_wide(ui: &mut Ui, palette: &Palette, label: &str) -> egui::Response {
    let width = ui.available_width();
    text_pill_sized(ui, palette, label, true, Some(width))
}

/// Height of a [`line_field`]: the text row, the room under it and the line.
pub const LINE_FIELD_HEIGHT: f32 = LINE_FIELD_ROW + LINE_FIELD_GAP + LINE_FIELD_STROKE;
const LINE_FIELD_ROW: f32 = 24.0;
const LINE_FIELD_GAP: f32 = 4.0;
const LINE_FIELD_STROKE: f32 = 2.0;

/// WDS text field with no box and no floating label (`enquete-wds.md` §2):
/// the text, its placeholder (`edit`'s hint) and the same underline as
/// [`form_field`]: 1 px [`Palette::input_line`], a step stronger under the
/// pointer, 2 px [`Palette::input_focus`] with focus.
/// `trailing_width` keeps room right of the text for `trailing`.
pub fn line_field(
    ui: &mut Ui,
    palette: &Palette,
    edit: egui::TextEdit<'_>,
    font: egui::FontId,
    trailing_width: f32,
    trailing: Option<&mut dyn FnMut(&mut Ui)>,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, LINE_FIELD_HEIGHT), Sense::hover());
    let value_rect = Rect::from_min_size(
        rect.min,
        vec2((width - trailing_width).max(1.0), LINE_FIELD_ROW),
    );
    let response = ui.put(
        value_rect,
        edit.frame(egui::Frame::NONE)
            .font(font)
            .text_color(palette.text)
            .margin(egui::Margin::ZERO)
            .desired_width(value_rect.width()),
    );
    let lit =
        ui.ctx()
            .animate_bool_with_time(response.id.with("line-lit"), response.has_focus(), 0.15);
    let hot =
        ui.ctx()
            .animate_bool_with_time(response.id.with("line-hot"), response.hovered(), 0.1);
    let thickness = egui::lerp(1.0..=LINE_FIELD_STROKE, lit);
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(rect.left(), rect.bottom() - thickness), rect.max),
        0.0,
        palette
            .input_line()
            .lerp_to_gamma(palette.input_line_hover(), hot)
            .lerp_to_gamma(palette.input_focus(), lit),
    );
    if let Some(trailing) = trailing {
        let slot = Rect::from_min_max(
            pos2(value_rect.right(), value_rect.top()),
            pos2(rect.right(), value_rect.bottom()),
        );
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(slot)
                .layout(Layout::right_to_left(Align::Center)),
        );
        trailing(&mut child);
    }
    response
}

/// A label on the left and a [`switch`] on the right edge, one 50 px row
/// (WDS poll options, `enquete-wds.md` §2).
pub fn switch_row(ui: &mut Ui, palette: &Palette, label: &str, on: &mut bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 50.0), Sense::hover());
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    let response = switch(&mut child, on);
    let galley = line(
        ui,
        label,
        theme::TextStyle::BodyLarge.font(),
        palette.text,
        (response.rect.left() - rect.left() - 12.0).max(40.0),
        2,
    );
    galley.paint(
        ui,
        pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
        palette.text,
    );
    response
}

/// A form's list row: the label from `indent` (lined up with the fields'
/// text), wrapping before a [`switch`] held to the fields' right edge, at
/// least 48 px tall with 12 px above and below a wrapped label. Clicking
/// the label flips the switch too.
pub fn form_switch_row(
    ui: &mut Ui,
    palette: &Palette,
    indent: f32,
    label: &str,
    enabled: bool,
    on: &mut bool,
) -> egui::Response {
    const MIN_HEIGHT: f32 = 48.0;
    const PAD: f32 = 12.0;
    const GAP: f32 = 16.0;
    let width = ui.available_width();
    let left = ui.cursor().left();
    let top = ui.cursor().top();
    // The switch's width comes from fastframe's style; it is measured
    // where it is placed and remembered for the next pass's wrap.
    let width_id = ui.scope_id().with("form-switch-width");
    let switch_width = ui
        .ctx()
        .data(|data| data.get_temp::<f32>(width_id))
        .unwrap_or(40.0);
    let text_width = (width - indent - GAP - switch_width).max(40.0);
    let ink = if enabled {
        palette.text
    } else {
        palette.secondary
    };
    let galley = line(
        ui,
        label,
        theme::TextStyle::BodyLarge.font(),
        ink,
        text_width,
        4,
    );
    let height = (galley.size().y + 2.0 * PAD).max(MIN_HEIGHT);
    let rect = Rect::from_min_size(pos2(left, top), vec2(width, height));
    let row = ui.allocate_rect(
        rect,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    let mut response = child.add_enabled_ui(enabled, |ui| switch(ui, on)).inner;
    let measured = response.rect.width();
    if (measured - switch_width).abs() > 0.5 {
        ui.ctx()
            .data_mut(|data| data.insert_temp(width_id, measured));
        ui.ctx().request_repaint();
    }
    if enabled && row.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    galley.paint(
        ui,
        pos2(
            rect.left() + indent,
            rect.center().y - galley.size().y / 2.0,
        ),
        ink,
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, *on, label));
    response
}

/// Height a [`form_field`] takes before its note row opens.
pub const FIELD_BODY: f32 =
    FIELD_LABEL + 4.0 + FIELD_LABEL_GAP + FIELD_VALUE_ROW + FIELD_LINE_GAP + 2.0;

/// A form field whose value is chosen from a menu rather than typed: the
/// value (`flag` and `code`) on the field's text row, a chevron at the end
/// and the field's hairline under it, which lights up and thickens while the
/// menu is open or the control has focus. `width` is its whole width; its
/// height is a field's, so the two sit on one row. `name` is what a screen
/// reader says it is.
pub fn field_selector(
    ui: &mut Ui,
    palette: &Palette,
    name: &str,
    flag: &str,
    code: &str,
    width: f32,
    open: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, FIELD_BODY), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            ui.is_enabled(),
            format!("{name}: {flag} {code}"),
        )
    });
    let value_top = rect.top() + FIELD_LABEL + 4.0 + FIELD_LABEL_GAP;
    let value_rect = Rect::from_min_max(
        pos2(rect.left(), value_top),
        pos2(rect.right(), value_top + FIELD_VALUE_ROW),
    );
    let lit = ui.ctx().animate_bool_with_time(
        response.id.with("field-lit"),
        open || response.has_focus(),
        0.15,
    );
    let chevron = Rect::from_center_size(
        pos2(rect.right() - FIELD_ICON / 2.0, value_rect.center().y),
        Vec2::splat(FIELD_ICON),
    );
    theme::paint_icon(ui, Icon::ChevronDown, chevron, 16.0, palette.secondary);
    let text = line(
        ui,
        &format!("{flag} {code}"),
        theme::TextStyle::BodyLarge.font(),
        palette.text,
        (chevron.left() - 4.0 - rect.left()).max(1.0),
        1,
    );
    text.paint(
        ui,
        pos2(rect.left(), value_rect.center().y - text.size().y / 2.0),
        palette.text,
    );
    let line_y = value_rect.bottom() + FIELD_LINE_GAP;
    ui.painter().rect_filled(
        Rect::from_min_max(
            pos2(rect.left(), line_y),
            pos2(rect.right(), line_y + egui::lerp(1.0..=2.0, lit)),
        ),
        0.0,
        field_line(palette).lerp_to_gamma(palette.accent, lit),
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One suggested place: a pin, its name and, under it, its address.
pub fn place_row(
    ui: &mut Ui,
    palette: &Palette,
    title: &str,
    detail: Option<&str>,
) -> egui::Response {
    const HEIGHT: f32 = 56.0;
    /// The hover fill reaches this far past the text, into the margin, so the
    /// pin and the words stay in line with the field above.
    const PAD: f32 = 12.0;
    const PIN: f32 = 20.0;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::click());
    theme::reveal_focus(&response);
    let spoken = detail.map_or_else(|| title.to_owned(), |detail| format!("{title}, {detail}"));
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &spoken));
    if ui.is_rect_visible(rect) {
        if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(
                rect.expand2(vec2(PAD, 0.0)),
                CornerRadius::same(MENU_ROW_RADIUS),
                palette.menu_hover(),
            );
        }
        theme::paint_icon(
            ui,
            Icon::MapPin,
            Rect::from_center_size(
                pos2(rect.left() + PIN / 2.0, rect.center().y),
                Vec2::splat(PIN),
            ),
            PIN,
            palette.secondary,
        );
        let left = rect.left() + PIN + 8.0;
        let room = (rect.right() - left).max(1.0);
        let title = line(
            ui,
            title,
            theme::TextStyle::LabelButton.font(),
            palette.text,
            room,
            1,
        );
        let detail = detail.map(|detail| {
            line(
                ui,
                detail,
                theme::TextStyle::Secondary.font(),
                palette.secondary,
                room,
                1,
            )
        });
        let block = title.size().y + detail.as_ref().map_or(0.0, |detail| detail.size().y);
        let top = rect.center().y - block / 2.0;
        title.paint(ui, pos2(left, top), palette.text);
        if let Some(detail) = detail {
            detail.paint(ui, pos2(left, top + title.size().y), palette.secondary);
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One row of a country list: the flag, the name over the country's own name
/// (when it differs), the calling code at the end and a check on the chosen
/// one, which keeps the hover fill.
pub fn country_row(
    ui: &mut Ui,
    palette: &Palette,
    flag: &str,
    name: &str,
    native: Option<&str>,
    code: &str,
    selected: bool,
) -> egui::Response {
    const HEIGHT: f32 = 48.0;
    const PAD: f32 = 12.0;
    const CHECK: f32 = 16.0;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, name)
    });
    if ui.is_rect_visible(rect) {
        if selected || response.hovered() {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(MENU_ROW_RADIUS),
                palette.menu_hover(),
            );
        }
        let flag_line = line(ui, flag, theme::regular(20.0), palette.text, 32.0, 1);
        flag_line.paint(
            ui,
            pos2(
                rect.left() + PAD,
                rect.center().y - flag_line.size().y / 2.0,
            ),
            palette.text,
        );
        let code_line = line(
            ui,
            code,
            theme::TextStyle::Body.font(),
            palette.secondary,
            64.0,
            1,
        );
        let check_left = rect.right() - PAD - CHECK;
        let code_left = check_left - 8.0 - code_line.size().x;
        code_line.paint(
            ui,
            pos2(code_left, rect.center().y - code_line.size().y / 2.0),
            palette.secondary,
        );
        if selected {
            theme::paint_icon(
                ui,
                Icon::CheckMark,
                Rect::from_center_size(
                    pos2(check_left + CHECK / 2.0, rect.center().y),
                    Vec2::splat(CHECK),
                ),
                CHECK,
                palette.text,
            );
        }
        let text_left = rect.left() + PAD + 32.0 + 8.0;
        let text_width = (code_left - 8.0 - text_left).max(1.0);
        let title = line(ui, name, theme::medium(15.0), palette.text, text_width, 1);
        let sub = native.map(|native| {
            line(
                ui,
                native,
                theme::TextStyle::Secondary.font(),
                palette.secondary,
                text_width,
                1,
            )
        });
        let block = title.size().y + sub.as_ref().map_or(0.0, |sub| sub.size().y);
        let top = rect.center().y - block / 2.0;
        title.paint(ui, pos2(text_left, top), palette.text);
        if let Some(sub) = sub {
            sub.paint(ui, pos2(text_left, top + title.size().y), palette.secondary);
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Small vote-count pill of the WDS poll details (`enquete-wds.md` §3):
/// a dark plate, 12 px bold text at 80 %, 4 px corners, and a star after
/// the count on the leading answer. Paints right-aligned so it ends at
/// `right`, centred on `centre_y`; returns its rect.
pub fn vote_pill(
    ui: &Ui,
    palette: &Palette,
    right: f32,
    centre_y: f32,
    label: &str,
    star: bool,
) -> Rect {
    let ink = palette.text.gamma_multiply(0.8);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::TextStyle::Badge.font(), ink);
    let star_size = if star { 12.0 + 4.0 } else { 0.0 };
    let size = vec2(galley.size().x + star_size + 2.0 * 8.0, 22.0);
    let rect = Rect::from_min_size(egui::pos2(right - size.x, centre_y - size.y / 2.0), size);
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(4),
        palette.text.gamma_multiply(0.08),
    );
    let text_at = egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(text_at, galley.clone(), ink);
    if star {
        let at = Rect::from_center_size(
            egui::pos2(text_at.x + galley.size().x + 4.0 + 6.0, rect.center().y),
            Vec2::splat(12.0),
        );
        theme::paint_icon(ui, Icon::Star, at, 12.0, ink);
    }
    rect
}

/// Height of a contact row in the WDS lists (68 px, `enquete-wds.md` §3).
pub const LIST_ROW_HEIGHT: f32 = 68.0;

/// A full-width WDS list row: `LIST_ROW_HEIGHT` tall, the hover card
/// (`surface_hover`, 12 px corners) 1 px in from either side. `paint`
/// draws the row's content into its rect.
pub fn list_row(
    ui: &mut Ui,
    palette: &Palette,
    id: egui::Id,
    paint: impl FnOnce(&mut Ui, Rect),
) -> egui::Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, LIST_ROW_HEIGHT), Sense::hover());
    let response = ui.interact(rect, id, Sense::hover());
    if response.hovered() {
        highlight_card(
            ui,
            palette,
            rect.shrink2(vec2(1.0, 0.0)),
            palette.surface_hover,
        );
    }
    paint(ui, rect);
    response
}

/// The send disc's diameter.
pub const SEND_DISC_SIZE: f32 = 48.0;

/// Round 48 px send button in the text colour with a dark arrow pointing
/// right (WDS poll footer, `enquete-wds.md` §2). The arrow is drawn here, a
/// notched arrowhead, not taken from any icon set.
pub fn send_disc(ui: &mut Ui, palette: &Palette, tooltip: &str) -> egui::Response {
    arrow_disc(
        ui,
        tooltip,
        palette.text,
        palette.text.lerp_to_gamma(palette.panel, 0.12),
        Color32::from_rgb(0x0A, 0x0A, 0x0A),
    )
}

/// The ink of a glyph on a brand-green badge (not a button): near black on
/// the dark theme's bright green, white on the light theme's.
pub fn brand_ink(palette: &Palette) -> Color32 {
    if palette.dark {
        Color32::from_rgb(0x0A, 0x0A, 0x0A)
    } else {
        Color32::WHITE
    }
}

/// The panel's round "next" action: [`send_disc`]'s 48 px disc and arrow
/// on the filled-button green with its white ink, as every primary button.
pub fn next_disc(ui: &mut Ui, palette: &Palette, tooltip: &str) -> egui::Response {
    let base = palette.button_primary();
    arrow_disc(
        ui,
        tooltip,
        base,
        palette.button_primary_step(1),
        palette.on_button_primary(base),
    )
}

fn arrow_disc(
    ui: &mut Ui,
    tooltip: &str,
    base: Color32,
    hover: Color32,
    ink: Color32,
) -> egui::Response {
    let radius = SEND_DISC_SIZE / 2.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SEND_DISC_SIZE), Sense::click());
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, radius);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), tooltip));
    let enabled = ui.is_enabled();
    let fill = if !enabled {
        base.gamma_multiply(0.5)
    } else if response.hovered() {
        hover
    } else {
        base
    };
    let painter = ui.painter();
    painter.circle_filled(rect.center(), radius, fill);
    // Arrowhead 15 px long, 14 px tall, its notch 3 px in from the back,
    // nudged 1 px right: its mass sits left of the tip, so the box centre
    // looks left of the disc's.
    let c = rect.center() + vec2(1.0, 0.0);
    let back_top = c + vec2(-7.0, -7.0);
    let back_bottom = c + vec2(-7.0, 7.0);
    let tip = c + vec2(8.0, 0.0);
    let notch = c + vec2(-4.0, 0.0);
    for points in [vec![back_top, tip, notch], vec![notch, tip, back_bottom]] {
        painter.add(egui::Shape::convex_polygon(points, ink, Stroke::NONE));
    }
    response.on_hover_text(tooltip)
}

/// Full-width outlined pill with an accent icon and label: the reference's
/// secondary action under a form (40 px tall, 1 px outline, 14 px semibold).
pub fn secondary_pill(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
) -> egui::Response {
    secondary_pill_tinted(ui, palette, icon, label, palette.brand(), None, false)
}

/// [`secondary_pill`] in another colour: `ink` for the icon and label, and
/// with `danger` an outline and hover fill of the same colour, for an action
/// that takes something away.
pub fn secondary_pill_tinted(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    ink: Color32,
    icon_ink: Option<Color32>,
    danger: bool,
) -> egui::Response {
    let height = 40.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::same(20);
        let painter = ui.painter();
        let tint = if danger { ink } else { palette.text };
        let fill = if response.is_pointer_button_down_on() {
            tint.gamma_multiply(0.2)
        } else if response.hovered() {
            tint.gamma_multiply(0.1)
        } else {
            Color32::TRANSPARENT
        };
        painter.rect_filled(rect, radius, fill);
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, if danger { ink } else { field_line(palette) }),
            egui::StrokeKind::Inside,
        );
        let galley =
            painter.layout_no_wrap(label.to_owned(), theme::TextStyle::BodyStrong.font(), ink);
        let icon_room = icon.map_or(0.0, |_| 18.0 + 8.0);
        let left = rect.center().x - (galley.size().x + icon_room) / 2.0;
        if let Some(icon) = icon {
            theme::paint_icon(
                ui,
                icon,
                Rect::from_min_size(pos2(left, rect.center().y - 9.0), Vec2::splat(18.0)),
                18.0,
                icon_ink.unwrap_or(ink),
            );
        }
        let top = rect.center().y - galley.size().y / 2.0;
        painter.galley(pos2(left + icon_room, top), galley, ink);
    }
    theme::focus_outline(ui, response.id, rect, 20.0);
    response
}

/// The one filled button of a destructive action: [`text_pill`]'s size
/// (40 px, fully round, 20 px either side, 14 px semibold) on
/// [`Palette::danger_fill`] with a white label. Hover and press darken it;
/// no shadow, no gradient.
pub fn danger_pill(ui: &mut Ui, palette: &Palette, label: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        theme::TextStyle::BodyStrong.font(),
        Color32::WHITE,
    );
    let width = (galley.size().x + 2.0 * 20.0).max(88.0).ceil();
    let (rect, response) = ui.allocate_exact_size(vec2(width, PILL_HEIGHT), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, PILL_HEIGHT / 2.0);
    if ui.is_rect_visible(rect) {
        let darker = if response.is_pointer_button_down_on() {
            0.24
        } else if response.hovered() {
            0.12
        } else {
            0.0
        };
        let fill = palette.danger_fill.lerp_to_gamma(Color32::BLACK, darker);
        ui.painter().rect_filled(rect, PILL_HEIGHT / 2.0, fill);
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Height of a [`text_pill`] and a [`secondary_pill`].
pub const PILL_HEIGHT: f32 = 40.0;

/// The kind of a dialog's main button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FooterAction {
    /// The brand-green [`text_pill`].
    Primary,
    /// The red [`danger_pill`] of a destructive action.
    Danger,
}

/// What the person pressed in a [`dialog_footer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FooterPress {
    /// The main button.
    pub confirm: bool,
    /// The dismiss button.
    pub cancel: bool,
}

/// The footer row of every dialog: right-aligned, the main button last (at
/// the right edge), the dismiss button before it in [`text_pill`]'s text
/// variant, 8 px apart. `confirm_enabled` greys only the main button.
pub fn dialog_footer(
    ui: &mut Ui,
    palette: &Palette,
    cancel: Option<&str>,
    confirm: Option<(&str, FooterAction)>,
    confirm_enabled: bool,
) -> FooterPress {
    let mut press = FooterPress::default();
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), PILL_HEIGHT),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if let Some((label, kind)) = confirm {
                press.confirm = ui
                    .add_enabled_ui(confirm_enabled, |ui| match kind {
                        FooterAction::Primary => text_pill(ui, palette, label, true),
                        FooterAction::Danger => danger_pill(ui, palette, label),
                    })
                    .inner
                    .clicked();
            }
            if let Some(label) = cancel {
                press.cancel = text_pill(ui, palette, label, false).clicked();
            }
        },
    );
    press
}

/// The design system's text button, sized to its label: 40 px tall, fully
/// round, 14 px semibold, 20 px either side of the text, at least 88 wide.
/// The primary one is filled with the brand green and labelled in
/// `on_accent`; the other is the text variant: no fill and no outline at
/// rest, the label in the text colour, `surface` on hover and
/// `surface_active` while pressed. No shadow. A dialog's footer puts them
/// right-aligned, the primary last ([`dialog_footer`]).
pub fn text_pill_width(ui: &Ui, label: &str) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        theme::TextStyle::BodyStrong.font(),
        Color32::WHITE,
    );
    (galley.size().x + 2.0 * 20.0).max(88.0).ceil()
}

/// The design system's text button, sized to its label (see [`text_pill_width`]).
pub fn text_pill(ui: &mut Ui, palette: &Palette, label: &str, primary: bool) -> egui::Response {
    text_pill_sized(ui, palette, label, primary, None)
}

/// [`text_pill`] with an optional fixed width: a footer action fills its
/// column, every other pill is as wide as its label.
pub fn text_pill_sized(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    primary: bool,
    fixed_width: Option<f32>,
) -> egui::Response {
    // A disabled primary is neutral, not a pale green: egui halves its
    // opacity, and the text colour still reads on a grey fill.
    let disabled = primary && !ui.is_enabled();
    let mut ink = if disabled {
        palette.text
    } else if primary {
        palette.on_accent
    } else {
        palette.text
    };
    // A right-to-left label is placed in visual order, as fastframe-ui's
    // button does for its own.
    let galley = fastframe_ui::bidi::reorder(ui.painter().layout_no_wrap(
        label.to_owned(),
        theme::TextStyle::BodyStrong.font(),
        ink,
    ));
    let width = fixed_width.unwrap_or_else(|| (galley.size().x + 2.0 * 20.0).max(88.0).ceil());
    let (rect, response) = ui.allocate_exact_size(vec2(width, PILL_HEIGHT), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    theme::reveal_focus(&response);
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::same((PILL_HEIGHT / 2.0) as u8);
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();
        let painter = ui.painter();
        if primary {
            let step = if pressed {
                2
            } else if hovered {
                1
            } else {
                0
            };
            let fill = if disabled {
                palette.text.gamma_multiply(0.12)
            } else {
                palette.button_primary_step(step)
            };
            painter.rect_filled(rect, radius, fill);
            if !disabled {
                ink = palette.on_button_primary(fill);
            }
        } else {
            let fill = if pressed {
                palette.surface_active
            } else if hovered {
                palette.surface
            } else {
                Color32::TRANSPARENT
            };
            painter.rect_filled(rect, radius, fill);
        }
        let top_left = rect.center() - galley.size() / 2.0;
        painter.galley_with_override_text_color(top_left, galley, ink);
    }
    theme::focus_outline(ui, response.id, rect, PILL_HEIGHT / 2.0);
    response
}

/// What a theme card's thumbnail shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeThumb {
    /// The light interface.
    Light,
    /// The dark interface.
    Dark,
    /// Light on the left half, dark on the right: the theme follows the
    /// system.
    Split,
}

/// Space between two theme cards.
const THEME_CARD_GAP: f32 = 12.0;
/// A theme card's padding around its thumbnail and name.
const THEME_CARD_PAD: f32 = 8.0;
/// A theme card's corner; the thumbnail's is this less the padding.
const THEME_CARD_RADIUS: f32 = 12.0;
/// The height of a theme card's thumbnail.
const THEME_THUMB_HEIGHT: f32 = 72.0;
/// The height of the name under a thumbnail.
const THEME_NAME_HEIGHT: f32 = 20.0;
/// The selected card's check badge, centred on its thumbnail.
const THEME_BADGE: f32 = 24.0;
/// The check inside [`THEME_BADGE`].
const THEME_BADGE_GLYPH: f32 = 16.0;
/// The ring of card surface around [`THEME_BADGE`].
const THEME_BADGE_RING: f32 = 2.0;

/// The theme picker: one card per option side by side, each a drawn
/// thumbnail of the interface in that theme over its name. The chosen card
/// has a 2 px brand border and a check badge. Returns the card clicked.
pub fn theme_cards(
    ui: &mut Ui,
    palette: &Palette,
    options: &[(&str, ThemeThumb, bool)],
) -> Option<usize> {
    let count = options.len().max(1) as f32;
    let width = ((ui.available_width() - THEME_CARD_GAP * (count - 1.0)) / count).floor();
    let height = THEME_CARD_PAD * 3.0 + THEME_THUMB_HEIGHT + THEME_NAME_HEIGHT;
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = THEME_CARD_GAP;
        for (index, &(name, thumb, chosen)) in options.iter().enumerate() {
            let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), chosen, name)
            });
            theme::reveal_focus(&response);
            if ui.is_rect_visible(rect) {
                paint_theme_card(ui, palette, rect, &response, name, thumb, chosen);
            }
            theme::focus_outline(ui, response.id, rect, THEME_CARD_RADIUS);
            if response.clicked() && !chosen {
                picked = Some(index);
            }
        }
    });
    picked
}

fn paint_theme_card(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    response: &egui::Response,
    name: &str,
    thumb: ThemeThumb,
    chosen: bool,
) {
    let painter = ui.painter();
    let radius = CornerRadius::same(THEME_CARD_RADIUS as u8);
    if response.is_pointer_button_down_on() {
        painter.rect_filled(rect, radius, palette.text.gamma_multiply(0.1));
    } else if response.hovered() {
        painter.rect_filled(rect, radius, palette.text.gamma_multiply(0.05));
    }
    let (width, color) = if chosen {
        (2.0, palette.brand())
    } else {
        (1.0, field_line(palette))
    };
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(width, color),
        egui::StrokeKind::Inside,
    );
    let thumb_rect = Rect::from_min_size(
        rect.min + vec2(THEME_CARD_PAD, THEME_CARD_PAD),
        vec2(rect.width() - 2.0 * THEME_CARD_PAD, THEME_THUMB_HEIGHT),
    );
    match thumb {
        ThemeThumb::Light => paint_thumb(painter, &Palette::light(), thumb_rect),
        ThemeThumb::Dark => paint_thumb(painter, &Palette::dark(), thumb_rect),
        ThemeThumb::Split => {
            let middle = thumb_rect.center().x;
            let mut left = thumb_rect;
            left.max.x = middle;
            let mut right = thumb_rect;
            right.min.x = middle;
            paint_thumb(&painter.with_clip_rect(left), &Palette::light(), thumb_rect);
            paint_thumb(&painter.with_clip_rect(right), &Palette::dark(), thumb_rect);
        }
    }
    let thumb_radius = CornerRadius::same((THEME_CARD_RADIUS - THEME_CARD_PAD) as u8);
    painter.rect_stroke(
        thumb_rect,
        thumb_radius,
        Stroke::new(1.0, field_line(palette)),
        egui::StrokeKind::Inside,
    );
    if chosen {
        // Centred on the thumbnail, the same in every card. A ring of the
        // card's own surface parts the brand disc from a light or a dark
        // thumbnail alike.
        let center = thumb_rect.center();
        painter.circle_filled(center, THEME_BADGE / 2.0 + THEME_BADGE_RING, palette.panel);
        painter.circle_filled(center, THEME_BADGE / 2.0, palette.brand());
        let badge = Rect::from_center_size(center, Vec2::splat(THEME_BADGE));
        theme::paint_icon(
            ui,
            Icon::Check,
            badge,
            THEME_BADGE_GLYPH,
            brand_ink(palette),
        );
    }
    let name_rect = Rect::from_min_size(
        pos2(rect.left(), thumb_rect.bottom() + THEME_CARD_PAD),
        vec2(rect.width(), THEME_NAME_HEIGHT),
    );
    let galley = painter.layout(
        name.to_owned(),
        theme::TextStyle::Body.font(),
        palette.text,
        name_rect.width() - 2.0 * THEME_CARD_PAD,
    );
    painter.galley(
        name_rect.center() - galley.size() / 2.0,
        galley,
        palette.text,
    );
}

/// A thumbnail of the interface in `colors`: the chat list on the left,
/// a chat with three bubbles on the right.
fn paint_thumb(painter: &egui::Painter, colors: &Palette, rect: Rect) {
    let corner = (THEME_CARD_RADIUS - THEME_CARD_PAD) as u8;
    painter.rect_filled(rect, CornerRadius::same(corner), colors.panel);
    let list_right = rect.left() + (rect.width() * 0.38).round();
    let chat = Rect::from_min_max(pos2(list_right, rect.top()), rect.max);
    painter.rect_filled(
        chat,
        CornerRadius {
            ne: corner,
            se: corner,
            ..CornerRadius::ZERO
        },
        colors.chat,
    );
    painter.vline(list_right, rect.y_range(), Stroke::new(1.0, colors.outline));
    let line = colors.secondary.gamma_multiply(0.6);
    for row in 0..3 {
        let y = rect.top() + 12.0 + row as f32 * 16.0;
        painter.circle_filled(pos2(rect.left() + 10.0, y), 4.0, colors.dim);
        let bar = Rect::from_min_max(
            pos2(rect.left() + 18.0, y - 1.5),
            pos2((list_right - 6.0).max(rect.left() + 20.0), y + 1.5),
        );
        painter.rect_filled(bar, CornerRadius::same(2), line);
    }
    let bubble = |left: bool, top: f32, share: f32, color: Color32| {
        let width = (chat.width() - 12.0) * share;
        let x = if left {
            chat.left() + 6.0
        } else {
            chat.right() - 6.0 - width
        };
        let bubble = Rect::from_min_size(pos2(x, chat.top() + top), vec2(width, 10.0));
        painter.rect_filled(bubble, CornerRadius::same(3), color);
    };
    bubble(true, 10.0, 0.5, colors.bubble_in);
    bubble(false, 26.0, 0.55, colors.bubble_out);
    bubble(true, 42.0, 0.35, colors.bubble_in);
}

/// The round confirm button of a form's or picker's corner: a 48 px disc
/// on the filled-button green with a white check, no shadow, the same
/// action button as [`next_disc`].
pub fn confirm_button(ui: &mut Ui, palette: &Palette, tooltip: &str) -> egui::Response {
    let base = palette.button_primary();
    theme::circle_button_sized(
        ui,
        Icon::CheckMark,
        theme::button::CIRCLE_LG,
        theme::button::GLYPH_LG,
        base,
        palette.button_primary_step(1),
        palette.on_button_primary(base),
        tooltip,
    )
}

/// Width of an [`action_tile`]'s pill.
pub const ACTION_TILE_PILL: Vec2 = vec2(60.0, 48.0);

/// The reference's quick action: an outline icon on a grey pill
/// (60 × 48, fully round) over a 12 px label, no shadow. Used under the
/// empty conversation pane and in a contact's info header.
pub fn action_tile(
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    width: f32,
) -> egui::Response {
    let galley = ui.painter().layout(
        label.to_owned(),
        theme::TextStyle::Meta.font(),
        palette.text,
        width,
    );
    let height = ACTION_TILE_PILL.y + 8.0 + galley.size().y;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let pill = Rect::from_center_size(
        pos2(rect.center().x, rect.top() + ACTION_TILE_PILL.y / 2.0),
        ACTION_TILE_PILL,
    );
    let fill = if response.is_pointer_button_down_on() {
        palette.surface.lerp_to_gamma(palette.text, 0.2)
    } else if response.hovered() {
        palette.surface.lerp_to_gamma(palette.text, 0.1)
    } else {
        palette.surface
    };
    let radius = CornerRadius::same((ACTION_TILE_PILL.y / 2.0) as u8);
    ui.painter().rect_filled(pill, radius, fill);
    theme::paint_icon(
        ui,
        icon,
        Rect::from_center_size(pill.center(), Vec2::splat(20.0)),
        20.0,
        palette.text,
    );
    let top = pill.bottom() + 8.0;
    ui.painter().galley(
        pos2(rect.center().x - galley.size().x / 2.0, top),
        galley,
        palette.text,
    );
    theme::focus_outline(ui, response.id, pill, ACTION_TILE_PILL.y / 2.0);
    response
}

// ---------------------------------------------------------------------------
// Voice messages: the recording bar and the pieces of a voice bubble.
// ---------------------------------------------------------------------------

/// What the recording bar asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RecordingBarAction {
    /// Throw the recording away.
    Discard,
    /// Pause the recording, or resume it.
    TogglePause,
    /// Play the paused recording back, or pause that playback.
    TogglePlayback,
    /// Move the playback to this part of the recording, 0.0 to 1.0.
    Seek(f32),
    /// Send the recording.
    Send,
}

/// Where the playback of a paused recording stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RecordingPlayback {
    /// It is sounding now.
    pub playing: bool,
    /// The position while it plays or waits midway; `None` at rest.
    pub position: Option<std::time::Duration>,
    /// The part already played, 0.0 to 1.0.
    pub fraction: f32,
}

/// What [`recording_bar`] shows.
pub struct RecordingBar<'a> {
    /// Recorded time, without the paused stretches.
    pub elapsed: std::time::Duration,
    /// Recent audio levels, newest last, each 0.0 to 1.0 or a little above.
    pub levels: &'a [f32],
    /// The microphone has delivered sound.
    pub listening: bool,
    /// The recording is paused.
    pub paused: bool,
    /// The playback of the recording, offered while it is paused.
    pub playback: RecordingPlayback,
    /// Height of the row, the one-line composer's.
    pub row_height: f32,
    /// Space before the first button: the composer's plus sits this far from
    /// the field's inner edge.
    pub lead: f32,
    /// Space after the send button, the composer's own closing gap.
    pub trail: f32,
    /// Tooltip of the discard button.
    pub discard_label: &'a str,
    /// Tooltip of the pause button.
    pub pause_label: &'a str,
    /// Tooltip of the pause button while paused.
    pub resume_label: &'a str,
    /// Tooltip of the playback button.
    pub play_label: &'a str,
    /// Tooltip of the playback button while it plays.
    pub pause_playback_label: &'a str,
    /// Tooltip of the send button.
    pub send_label: &'a str,
}

/// What [`recording_bar`] did this frame.
pub struct RecordingBarResponse {
    /// The button pressed, if any.
    pub action: Option<RecordingBarAction>,
    /// Where the waveform went.
    pub wave: Rect,
}

/// The bar that replaces the composer while recording, as in WhatsApp Web:
/// discard, a red light with the time, a dotted line that the live waveform
/// fills from the right, pause, and send. While paused, the light gives way
/// to playback and the waveform shows the whole take, to scrub. Every button sits on the
/// [`theme::button`] scale, so none is taller than 40.
pub fn recording_bar(
    ui: &mut Ui,
    palette: &Palette,
    bar: &RecordingBar<'_>,
) -> RecordingBarResponse {
    let side = theme::button::ICON_MD;
    let mut action = None;
    let mut wave = Rect::NOTHING;
    ui.allocate_ui_with_layout(
        vec2(ui.available_width().max(0.0), bar.row_height.max(side)),
        Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = theme::voice::GAP;
            ui.add_space(bar.lead);
            if theme::circle_button_sized(
                ui,
                Icon::Trash,
                side,
                theme::button::GLYPH_LG,
                Color32::TRANSPARENT,
                palette.surface_hover,
                palette.secondary,
                bar.discard_label,
            )
            .clicked()
            {
                action = Some(RecordingBarAction::Discard);
            }
            if bar.paused {
                let (icon, label) = if bar.playback.playing {
                    (Icon::Pause, bar.pause_playback_label)
                } else {
                    (Icon::Play, bar.play_label)
                };
                if theme::circle_button_sized(
                    ui,
                    icon,
                    side,
                    theme::button::GLYPH_LG,
                    Color32::TRANSPARENT,
                    palette.surface_hover,
                    palette.secondary,
                    label,
                )
                .clicked()
                {
                    action = Some(RecordingBarAction::TogglePlayback);
                }
            } else {
                recording_light(
                    ui,
                    palette,
                    bar.elapsed.as_secs_f32(),
                    bar.listening,
                    bar.paused,
                );
            }
            let time = bar.playback.position.filter(|_| bar.paused);
            theme::text(
                ui,
                crate::util::duration(time.unwrap_or(bar.elapsed).as_secs() as u32),
                theme::tabular(fastframe_fonts::Weight::Medium, 14.0),
                palette.text,
            );
            let spacing = ui.spacing().item_spacing.x;
            let wave_width = (ui.available_width() - 2.0 * (side + spacing) - bar.trail).max(0.0);
            let sense = if bar.paused {
                Sense::click()
            } else {
                Sense::hover()
            };
            let (rect, response) =
                ui.allocate_exact_size(vec2(wave_width, theme::voice::BAR_HEIGHT), sense);
            wave = rect;
            if bar.paused {
                let progress = bar.playback.position.map(|_| bar.playback.fraction);
                let count = (rect.width() / theme::voice::PITCH).floor() as usize;
                voice_waveform(
                    ui,
                    palette,
                    rect,
                    &take_peaks(bar.levels, count),
                    progress,
                    progress.map(|_| response.hovered()),
                    palette.accent,
                );
                let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                if response.clicked()
                    && rect.width() > 0.0
                    && let Some(pointer) = response.interact_pointer_pos()
                {
                    let fraction = ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                    action = Some(RecordingBarAction::Seek(fraction));
                }
            } else {
                recording_waveform(ui, palette, rect, bar.levels);
            }
            let (icon, label, color) = if bar.paused {
                (Icon::Mic, bar.resume_label, palette.danger)
            } else {
                (Icon::Pause, bar.pause_label, palette.secondary)
            };
            // Nothing to pause until the microphone delivers sound.
            let pause = ui
                .add_enabled_ui(bar.paused || bar.listening, |ui| {
                    theme::circle_button_sized(
                        ui,
                        icon,
                        side,
                        theme::button::GLYPH_LG,
                        Color32::TRANSPARENT,
                        palette.surface_hover,
                        color,
                        label,
                    )
                })
                .inner;
            if pause.clicked() {
                action = Some(RecordingBarAction::TogglePause);
            }
            if theme::circle_button_sized(
                ui,
                Icon::Send,
                theme::button::CIRCLE_MD,
                theme::button::GLYPH_MD,
                palette.accent,
                palette.accent_hover,
                palette.on_accent,
                bar.send_label,
            )
            .clicked()
            {
                action = Some(RecordingBarAction::Send);
            }
            ui.add_space(bar.trail);
        },
    );
    RecordingBarResponse { action, wave }
}

/// A whole take's levels as `count` bars, each the peak of its stretch, 0 to
/// 100 for [`voice_waveform`].
fn take_peaks(levels: &[f32], count: usize) -> Vec<u8> {
    if levels.is_empty() {
        return Vec::new();
    }
    (0..count)
        .map(|index| {
            let from = index * levels.len() / count;
            let to = ((index + 1) * levels.len() / count).clamp(from + 1, levels.len());
            let peak = levels[from..to].iter().copied().fold(0.0_f32, f32::max);
            ((peak * 4.0).min(1.0) * 100.0) as u8
        })
        .collect()
}

/// The recording light: it pulses red once sound arrives, and stays dim
/// while the microphone wakes or the recording is paused.
pub fn recording_light(
    ui: &mut Ui,
    palette: &Palette,
    seconds: f32,
    listening: bool,
    paused: bool,
) {
    let (slot, _) = ui.allocate_exact_size(Vec2::splat(theme::voice::LIGHT_SLOT), Sense::hover());
    let light = if paused || !listening {
        palette.secondary.gamma_multiply(0.5)
    } else {
        let pulse = 0.55 + 0.45 * (seconds * 3.0).sin().abs();
        // The showcase takes WhatsApp Web's ptt-draft-button-stop.
        let red = if palette.showcase_dark() {
            Color32::from_rgb(0xff, 0x3b, 0x30)
        } else {
            palette.danger
        };
        red.gamma_multiply(pulse)
    };
    ui.painter()
        .circle_filled(slot.center(), theme::voice::LIGHT_RADIUS, light);
}

/// The live waveform of a recording in `rect`: a dotted line for the room
/// not yet filled, then the recent `levels`, newest against the right edge.
pub fn recording_waveform(ui: &Ui, palette: &Palette, rect: Rect, levels: &[f32]) {
    let pitch = theme::voice::PITCH;
    let count = (rect.width() / pitch).floor() as usize;
    let shown = &levels[levels.len().saturating_sub(count)..];
    let dots_end = rect.right() - shown.len() as f32 * pitch;
    let mut x = rect.left() + 1.0;
    while x < dots_end - 1.0 {
        ui.painter().circle_filled(
            pos2(x, rect.center().y),
            0.75,
            palette.secondary.gamma_multiply(0.6),
        );
        x += pitch;
    }
    // The showcase takes ptt-waveform-preview-played (white at 60%).
    let wave = if palette.showcase_dark() {
        palette.deemphasized()
    } else {
        palette.accent
    };
    for (index, level) in shown.iter().enumerate() {
        let height = 2.0_f32 + (level * 4.0).min(1.0) * (theme::voice::BAR_HEIGHT - 4.0);
        let x = rect.right() - (shown.len() - index) as f32 * pitch + 1.0;
        ui.painter().rect_filled(
            Rect::from_center_size(
                pos2(x, rect.center().y),
                vec2(theme::voice::BAR_WIDTH, height),
            ),
            1.0,
            wave,
        );
    }
}

/// The waveform of a voice message in `rect`: bars at rest in a quiet
/// tone, the played part in the accent, and a knob at the position when
/// `knob` is `Some` (`true` while the pointer is over the waveform).
/// `progress` is 0.0 to 1.0 once the clip has started; `knob_color` paints
/// the knob.
pub fn voice_waveform(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    bars: &[u8],
    progress: Option<f32>,
    knob: Option<bool>,
    knob_color: Color32,
) {
    let pitch = theme::voice::PITCH;
    let count = (rect.width() / pitch).floor() as usize;
    let quiet = palette.secondary.gamma_multiply(0.7);
    let played_until = rect.left() + progress.unwrap_or(0.0) * rect.width();
    if count > 0 && !bars.is_empty() {
        for index in 0..count {
            let level = f32::from(bars[index * bars.len() / count]) / 100.0;
            let height = (2.0 + level * (theme::voice::BAR_HEIGHT - 4.0)).max(2.0);
            let x = rect.left() + index as f32 * pitch + 1.0;
            let colour = if progress.is_some() && x <= played_until {
                palette.accent
            } else {
                quiet
            };
            ui.painter().rect_filled(
                Rect::from_center_size(
                    pos2(x, rect.center().y),
                    vec2(theme::voice::BAR_WIDTH, height),
                ),
                1.0,
                colour,
            );
        }
    }
    if let Some(hovered) = knob
        && rect.width() >= 12.0
    {
        let radius = if hovered {
            theme::voice::KNOB_RADIUS + 1.0
        } else {
            theme::voice::KNOB_RADIUS
        };
        let x = played_until.clamp(rect.left() + radius, rect.right() - radius);
        ui.painter()
            .circle_filled(pos2(x, rect.center().y), radius, knob_color);
    }
}

/// Guards the design system's inputs and buttons: a raw egui `TextEdit`,
/// `Button`, `Checkbox` or `selectable_label` outside the DS helpers fails,
/// unless it is listed here with the reason it stays.
#[cfg(test)]
mod raw_controls {
    use std::path::Path;

    /// Raw egui controls that are not used anywhere else.
    const RAW: &[&str] = &[
        "TextEdit::singleline",
        "TextEdit::multiline",
        "Button::new(",
        "ui.button(",
        ".small_button(",
        ".selectable_label(",
        "Checkbox::new",
        "ui.checkbox(",
    ];

    /// A `TextEdit` built inside one of these calls takes the DS look.
    const DS_FIELDS: &[&str] = &["form_field(", "line_field(", "ds_password_field("];

    /// `(file, function)`: raw controls that stay, with the reason.
    const ALLOWED: &[(&str, &str, &str)] = &[
        ("call.rs", "chat_panel", "composer of the call chat"),
        (
            "chat_export.rs",
            "show",
            "checkbox of an option, not a button",
        ),
        ("conversation.rs", "composer_field", "message composer"),
        (
            "dialogs.rs",
            "new_contact",
            "legacy theme only; the DS uses new_contact_showcase",
        ),
        ("info.rs", "identity", "inline name in the panel header"),
        (
            "info.rs",
            "group_description_field",
            "four-line description",
        ),
        (
            "media_gallery.rs",
            "search_field",
            "search has its own field",
        ),
        (
            "new_group.rs",
            "naming_details",
            "legacy theme only; the DS uses new_chat_panel",
        ),
        ("picker.rs", "pill_search", "search has its own field"),
        (
            "picker.rs",
            "gif_tab",
            "key field with its buttons on one row",
        ),
        (
            "polls.rs",
            "create",
            "legacy theme only; the DS uses showcase_create",
        ),
        ("settings.rs", "sections", "with the Settings task"),
        ("updates.rs", "composer", "status composer"),
        ("updates.rs", "reply_bar", "reply composer over the status"),
        ("widgets.rs", "search_field", "search has its own field"),
        ("widgets.rs", "ds_field", "the DS field itself"),
        ("widgets.rs", "frame", "test"),
        ("widgets.rs", "shown_submenu", "test"),
        ("focus.rs", "a_relayout_does_not_advance_tab_twice", "test"),
        ("theme.rs", "soft_button", "the DS ghost button itself"),
    ];

    fn function_of(lines: &[&str], at: usize) -> String {
        lines[..=at]
            .iter()
            .rev()
            .find_map(|line| {
                let line = line.trim_start();
                let line = match line.strip_prefix("pub(") {
                    Some(rest) => rest.split_once(") ").map_or(line, |(_, rest)| rest),
                    None => line.strip_prefix("pub ").unwrap_or(line),
                };
                let rest = line.strip_prefix("fn ")?;
                Some(
                    rest.chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect(),
                )
            })
            .unwrap_or_default()
    }

    #[test]
    fn inputs_and_buttons_use_the_design_system() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files: Vec<_> = std::fs::read_dir(root.join("ui"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
            .collect();
        files.push(root.join("theme.rs"));
        let mut stray = Vec::new();
        for path in files {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let source = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = source.lines().collect();
            for (at, line) in lines.iter().enumerate() {
                // The list above names the patterns; it is not a use.
                if name == "widgets.rs" && line.trim_start().starts_with('"') {
                    continue;
                }
                let Some(raw) = RAW.iter().find(|raw| line.contains(*raw)) else {
                    continue;
                };
                let before = lines[at.saturating_sub(14)..at].join("\n");
                if raw.starts_with("TextEdit") && DS_FIELDS.iter().any(|ds| before.contains(ds)) {
                    continue;
                }
                let function = function_of(&lines, at);
                if ALLOWED
                    .iter()
                    .any(|(file, allowed, _)| *file == name && *allowed == function)
                {
                    continue;
                }
                stray.push(format!("{name}:{} {function}: {raw}", at + 1));
            }
        }
        assert!(
            stray.is_empty(),
            "use the DS helpers (form_field, line_field, text_pill, danger_pill, \
             menu_item) or list the reason in ALLOWED:\n{}",
            stray.join("\n")
        );
    }
}

/// Spacing outside `theme.rs` stays on the 4/8 scale: 0, 2 (hairline step),
/// 4, 8, 12, 16, 20, 24, 32, 40, 48, 64. A number off the scale in a gap,
/// a margin or a spacing constant fails, unless it is listed here with the
/// reason it stays.
#[cfg(test)]
mod spacing_scale {
    use std::path::Path;

    const SCALE: &[f32] = &[
        0.0, 2.0, 4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0, 40.0, 48.0, 64.0,
    ];

    /// Calls whose numbers are spacing.
    const CALLS: &[&str] = &[
        "add_space(",
        "Margin::same(",
        "Margin::symmetric(",
        "item_spacing = vec2(",
        "item_spacing.x = ",
        "item_spacing.y = ",
    ];

    /// Fields of a `Margin { .. }` written one per line.
    const FIELDS: &[&str] = &["left: ", "right: ", "top: ", "bottom: "];

    /// Words that mark a constant as spacing.
    const SPACING_WORDS: &[&str] = &[
        "GAP", "MARGIN", "PAD", "PADDING", "INSET", "SPACE", "SPACING",
    ];

    /// `(file, function or constant, reason)`; `*` takes the whole file.
    const ALLOWED: &[(&str, &str, &str)] = &[
        (
            "pane.rs",
            "*",
            "with the group panel task (info-calendario)",
        ),
        (
            "info.rs",
            "*",
            "with the group panel task (info-calendario)",
        ),
        ("settings.rs", "*", "with the Settings task"),
        ("settings_list.rs", "*", "with the Settings task"),
        ("widgets.rs", "setting_row", "with the Settings task"),
        (
            "edit_message.rs",
            "CROSS_INSET",
            "the cross glyph's own empty edge, for optical alignment",
        ),
        ("conversation.rs", "RUN_GAP", "Apple Messages measure"),
        (
            "conversation.rs",
            "MESSAGES_SIDE_MARGIN",
            "Apple Messages measure",
        ),
        (
            "conversation.rs",
            "MESSAGES_BUBBLE_MARGIN",
            "Apple Messages measure",
        ),
        (
            "conversation.rs",
            "header",
            "64 header = 44 control + 2 x 10",
        ),
        ("chats.rs", "header", "64 header = 44 control + 2 x 10"),
        (
            "chats.rs",
            "macos_header",
            "64 header = 44 control + 2 x 10",
        ),
        (
            "communities.rs",
            "header",
            "64 header = 44 control + 2 x 10",
        ),
        ("updates.rs", "header", "64 header = 44 control + 2 x 10"),
        (
            "dialogs.rs",
            "show",
            "1 pt hairline inset of the results list",
        ),
        ("login.rs", "TITLE_GAP", "measured from the reference"),
        ("login.rs", "FOOT_GAP", "measured from the reference"),
        ("polls.rs", "showcase_create", "measured from the reference"),
        ("new_group.rs", "BODY_INSET", "a height budget, not a gap"),
        (
            "attachment_preview.rs",
            "show",
            "centring offset: half the content",
        ),
        ("calls.rs", "start", "centring offset: half the content"),
        (
            "conversation.rs",
            "bubble",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "bubble_margin",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "text_margin",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "quote_block",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "forwarded_label",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "content",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "carousel",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "attachment",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "COMPOSER_PADDING",
            "with the audio and composer task",
        ),
        (
            "conversation.rs",
            "COMPOSER_TEXT_GAP",
            "with the audio and composer task",
        ),
        (
            "conversation.rs",
            "STRIP_GAP",
            "with the audio and composer task",
        ),
        (
            "conversation.rs",
            "strip_frame",
            "with the audio and composer task",
        ),
        (
            "conversation.rs",
            "link_preview_strip",
            "with the audio and composer task",
        ),
        ("chats.rs", "RIGHT_INSET", "approved row measure"),
        (
            "conversation.rs",
            "reply_card",
            "with the audio and composer task",
        ),
        (
            "conversation.rs",
            "reply_strip",
            "with the audio and composer task",
        ),
        ("conversation.rs", "LOOSE_ALBUM_GAP", "seconds, not spacing"),
        (
            "conversation.rs",
            "messages",
            "WhatsApp bubble measure (#947)",
        ),
        (
            "conversation.rs",
            "OVER_PICTURE_INSET",
            "WhatsApp bubble measure (#947)",
        ),
        ("widgets.rs", "FIELD_ICON_GAP", "approved field measure"),
    ];

    fn owner(lines: &[&str], at: usize) -> String {
        lines[..=at]
            .iter()
            .rev()
            .find_map(|line| {
                let line = line.trim_start();
                let line = match line.strip_prefix("pub(") {
                    Some(rest) => rest.split_once(") ").map_or(line, |(_, rest)| rest),
                    None => line.strip_prefix("pub ").unwrap_or(line),
                };
                let rest = line.strip_prefix("fn ")?;
                Some(
                    rest.chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect(),
                )
            })
            .unwrap_or_default()
    }

    /// The name of a constant declared on `line`, if any.
    fn constant(line: &str) -> Option<&str> {
        let line = line.trim_start();
        let rest = line
            .strip_prefix("pub(crate) const ")
            .or_else(|| line.strip_prefix("pub const "))
            .or_else(|| line.strip_prefix("const "))?;
        rest.split_once(':').map(|(name, _)| name.trim())
    }

    /// The numeric literals of `text`; factors below 1 are not spacing.
    fn numbers(text: &str) -> Vec<f32> {
        let bytes = text.as_bytes();
        let glued = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'.';
        let mut out = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            if !bytes[at].is_ascii_digit() || (at > 0 && glued(bytes[at - 1])) {
                at += 1;
                continue;
            }
            let end = (at..bytes.len())
                .find(|&k| !(bytes[k].is_ascii_digit() || bytes[k] == b'.'))
                .unwrap_or(bytes.len());
            let word =
                end < bytes.len() && (bytes[end].is_ascii_alphabetic() || bytes[end] == b'_');
            if !word
                && let Ok(value) = text[at..end].trim_end_matches('.').parse::<f32>()
                && value >= 1.0
            {
                out.push(value);
            }
            at = end;
        }
        out
    }

    /// The argument text after a call, up to its closing bracket.
    fn argument(rest: &str) -> &str {
        let mut depth = 0;
        for (at, ch) in rest.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' if depth == 0 => return &rest[..at],
                ')' => depth -= 1,
                ';' if depth == 0 => return &rest[..at],
                _ => {}
            }
        }
        rest
    }

    fn off_scale(text: &str) -> Vec<f32> {
        numbers(text)
            .into_iter()
            .filter(|value| !SCALE.contains(value))
            .collect()
    }

    #[test]
    fn spacing_stays_on_the_scale() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("ui");
        let mut files: Vec<_> = std::fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
            .collect();
        files.sort();
        let mut stray = Vec::new();
        for path in files {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if ALLOWED
                .iter()
                .any(|(file, key, _)| *file == name && *key == "*")
            {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = source.lines().collect();
            let mut test_block: Option<String> = None;
            for (at, line) in lines.iter().enumerate() {
                let trimmed = line.trim_start();
                if let Some(end) = &test_block {
                    if line.trim_end() == end {
                        test_block = None;
                    }
                    continue;
                }
                let test_module = lines
                    .get(at + 1)
                    .is_some_and(|next| next.trim_start().contains("mod "));
                if trimmed.starts_with("#[cfg(test)]") && test_module {
                    // Skip only the test module: it ends at the first `}`
                    // with the attribute's indentation.
                    let indent = &line[..line.len() - trimmed.len()];
                    test_block = Some(format!("{indent}}}"));
                    continue;
                }
                if trimmed.starts_with("//") || trimmed.starts_with('"') {
                    continue;
                }
                let mut found: Vec<(String, Vec<f32>)> = Vec::new();
                if let Some(name) = constant(line) {
                    let spacing = name.split('_').any(|part| SPACING_WORDS.contains(&part));
                    let value = line.split_once('=').map_or("", |(_, value)| value);
                    let bad = off_scale(value);
                    if spacing && !bad.is_empty() {
                        found.push((name.to_owned(), bad));
                    }
                }
                for call in CALLS {
                    if let Some(index) = line.find(call) {
                        let bad = off_scale(argument(&line[index + call.len()..]));
                        if !bad.is_empty() {
                            found.push((owner(&lines, at), bad));
                        }
                    }
                }
                for field in FIELDS {
                    let Some(rest) = trimmed.strip_prefix(field) else {
                        continue;
                    };
                    let value = rest.trim_end_matches(',');
                    if value.parse::<f32>().is_err() {
                        continue;
                    }
                    let bad = off_scale(value);
                    if bad.is_empty() {
                        continue;
                    }
                    let key = lines[at.saturating_sub(6)..at]
                        .iter()
                        .rev()
                        .find_map(|line| constant(line))
                        .map_or_else(|| owner(&lines, at), str::to_owned);
                    found.push((key, bad));
                }
                for (key, bad) in found {
                    if ALLOWED
                        .iter()
                        .any(|(file, allowed, _)| *file == name && *allowed == key)
                    {
                        continue;
                    }
                    stray.push(format!("{name}:{} {key}: {bad:?}", at + 1));
                }
            }
        }
        assert!(
            stray.is_empty(),
            "use the spacing scale (0, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64) \
             or list the reason in ALLOWED:\n{}",
            stray.join("\n")
        );
    }

    #[test]
    fn the_guard_reads_numbers_like_the_code() {
        assert_eq!(
            numbers("(rect.height() / 2.0 - 65.0).max(0.0)"),
            vec![2.0, 65.0]
        );
        assert_eq!(numbers("14, 6"), vec![14.0, 6.0]);
        assert!(numbers("theme::GAP * 0.5").is_empty());
        assert!(off_scale("16, 8").is_empty());
    }
}

#[cfg(test)]
mod primary_label {
    use crate::theme::{self, Palette};

    /// A primary button's label and icon read at 4.5:1 on its fill at
    /// rest, hovered and pressed, in every bundled theme and the two
    /// default ones; hover and press only ever darken the fill.
    #[test]
    fn primary_labels_read_on_the_button_green() {
        let mut palettes = vec![Palette::light(), Palette::dark()];
        palettes.extend(theme::presets().map(|preset| preset.palette));
        for palette in palettes {
            let luminance = |c: egui::Color32| theme::contrast(c, egui::Color32::BLACK);
            let mut previous = f32::MAX;
            for step in 0..=2 {
                let fill = palette.button_primary_step(step);
                let ink = palette.on_button_primary(fill);
                let ratio = theme::contrast(ink, fill);
                assert!(ratio >= 4.5, "label at {ratio:.2}:1 on {fill:?}");
                assert!(luminance(fill) <= previous, "step {step} lighter: {fill:?}");
                previous = luminance(fill);
            }
        }
    }

    /// The showcase's filled buttons are #008069 with white ink in both
    /// modes, at 4.5:1 or more.
    #[test]
    fn showcase_buttons_are_white_on_the_deep_green() {
        for palette in [Palette::light(), Palette::dark()] {
            let fill = palette.button_primary();
            assert_eq!(fill, egui::Color32::from_rgb(0x00, 0x80, 0x69));
            assert_eq!(palette.on_button_primary(fill), egui::Color32::WHITE);
            assert!(theme::contrast(egui::Color32::WHITE, fill) >= 4.5);
        }
    }
}

#[cfg(test)]
mod danger_menu_rows {
    use super::menu_danger_ink;
    use crate::theme::{self, Palette};

    /// A destructive menu row's label reads at 4.5:1 on the popup and on its
    /// own danger hover, in every bundled theme and the four default ones.
    #[test]
    fn danger_rows_read_on_the_popup_and_their_hover() {
        let mut palettes = vec![
            Palette::light(),
            Palette::dark(),
            Palette::messages(),
            Palette::messages_light(),
        ];
        palettes.extend(theme::presets().map(|preset| preset.palette));
        for palette in palettes {
            let ink = menu_danger_ink(&palette);
            let hover = palette.overlay.lerp_to_gamma(palette.danger, 0.12);
            for fill in [palette.overlay, hover] {
                let ratio = theme::contrast(ink, fill);
                assert!(ratio >= 4.5, "danger row at {ratio:.2}:1 on {fill:?}");
            }
        }
    }
}

#[cfg(test)]
mod dropdown_tests {
    use super::*;
    use crate::theme::{self, Palette};

    /// Every label of the dropdown list, chosen or not, option or action,
    /// starts at the same x: the check column is kept on every row.
    #[test]
    fn every_dropdown_label_starts_at_one_x() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let options = vec![
            ("Pidgin".to_owned(), false),
            ("Pidgin alert".to_owned(), true),
            ("None".to_owned(), false),
        ];
        let actions = vec!["Choose a file…".to_owned()];
        let labels = ["Pidgin", "Pidgin alert", "None", "Choose a file…"];
        for palette in [Palette::light(), Palette::dark()] {
            let mut xs = Vec::new();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 400.0))),
                    ..Default::default()
                };
                let output = ctx.run_ui(input, |ui| {
                    ui.set_width(240.0);
                    dropdown_menu(ui, &palette, &options, &actions);
                });
                let mut output = output;
                output.textures_delta.clear();
                xs = output
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) if labels.contains(&text.galley.text()) => {
                            Some((text.galley.text().to_owned(), text.pos.x))
                        }
                        _ => None,
                    })
                    .collect();
            }
            assert_eq!(xs.len(), labels.len(), "labels drawn: {xs:?}");
            let first = xs[0].1;
            for (label, x) in &xs {
                assert!((x - first).abs() < 0.5, "{label} at {x}, first at {first}");
            }
        }
    }

    /// A hovered dropdown row shows: its 1 px edge reaches 3:1 against the
    /// menu, and the text still reads at 4.5:1 on the hover fill, in every
    /// bundled theme and the two default ones.
    #[test]
    fn a_hovered_dropdown_row_shows_and_reads() {
        let mut palettes = vec![Palette::light(), Palette::dark()];
        palettes.extend(theme::presets().map(|preset| preset.palette));
        for palette in palettes {
            let edge = theme::contrast(dropdown_hover_edge(&palette), palette.popover());
            assert!(edge >= 3.0, "hover edge at {edge:.2}:1");
            let text = theme::contrast(palette.text, palette.menu_hover());
            assert!(text >= 4.5, "text on hover at {text:.2}:1");
        }
    }
}

#[cfg(test)]
mod contact_card_tests {
    use super::*;

    const BLEED: Vec2 = Vec2::new(12.0, 8.0);

    fn shown(name: &str, actions: &[&str], own: bool, width: f32) -> ContactCardShown {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let palette = Palette::dark().on_bubble(own);
        let mut last = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(width + 120.0, 400.0),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.add_space(60.0);
                    last = Some(contact_card(
                        ui,
                        &palette,
                        &ContactCard {
                            name,
                            avatar_id: "demo",
                            picture: None,
                            hint: None,
                            actions,
                            own,
                            bleed: BLEED,
                            time: vec2(44.0, 15.0),
                            id: egui::Id::unique("card"),
                        },
                        width,
                    ));
                });
            });
            output.textures_delta.clear();
        }
        last.expect("drawn")
    }

    /// The divider sits midway: the air between the time and the line is the
    /// air between the line and the label (proximity), within a pixel.
    #[test]
    fn the_divider_sits_midway_between_the_time_and_the_label() {
        let card = shown("Jordan Rivera", &["Chat", "Add contact"], true, 300.0);
        let (divider, _) = card.divider.expect("a divider");
        let above = divider - card.time.bottom();
        // The label is centred in the 44 px strip: its air is (44 - text) / 2.
        assert!((11.0..=16.0).contains(&above), "air above the line {above}");
    }

    /// The two actions share one row: same top, same bottom, side by side
    /// in equal halves, no stair-step.
    #[test]
    fn the_actions_stand_in_one_row_of_equal_halves() {
        for own in [false, true] {
            let card = shown("Jordan Rivera", &["Chat", "Add contact"], own, 300.0);
            assert_eq!(card.cells.len(), 2);
            let (a, b) = (card.cells[0], card.cells[1]);
            assert_eq!((a.top(), a.bottom()), (b.top(), b.bottom()));
            assert!((a.right() - b.left()).abs() < 0.01, "{a:?} {b:?}");
            assert!((a.width() - b.width()).abs() < 0.01, "{a:?} {b:?}");
            // The strip is 44 high; the bubble's bottom padding runs below.
            assert!((a.height() - (CONTACT_CARD_ACTION_HEIGHT + BLEED.y)).abs() < 0.01);
        }
    }

    /// The divider runs from one side of the bubble to the other, through
    /// the padding, and the strip under it does the same.
    #[test]
    fn the_divider_and_the_strip_run_edge_to_edge() {
        let card = shown("Jordan Rivera", &["Chat", "Add contact"], false, 300.0);
        let (_, span) = card.divider.expect("a divider");
        assert!((span.min - (card.rect.left() - BLEED.x)).abs() < 0.01);
        assert!((span.max - (card.rect.right() + BLEED.x)).abs() < 0.01);
        assert!((card.cells[0].left() - span.min).abs() < 0.01);
        assert!((card.cells[1].right() - span.max).abs() < 0.01);
    }

    /// One action takes the whole strip; none draws no strip.
    #[test]
    fn a_single_action_takes_the_strip_and_none_draws_none() {
        let one = shown("Jordan Rivera", &["Chat"], false, 300.0);
        assert_eq!(one.cells.len(), 1);
        assert!((one.cells[0].width() - (300.0 + 2.0 * BLEED.x)).abs() < 0.01);
        let none = shown("Jordan Rivera", &[], false, 300.0);
        assert!(none.cells.is_empty() && none.divider.is_none());
        assert!(none.rect.height() < one.rect.height());
    }

    /// A name longer than the card is cut with an ellipsis inside the card,
    /// centred on the avatar, and never reaches the time at the block's end.
    #[test]
    fn a_very_long_name_is_cut_and_stays_clear_of_the_time() {
        let long = "Maximiliano de Albuquerque Montenegro Vasconcelos Filho";
        for width in [300.0, 220.0] {
            let card = shown(long, &["Chat", "Add contact"], false, width);
            assert!(
                card.name.right() <= card.rect.right() + 0.5,
                "name ends at {} past {}",
                card.name.right(),
                card.rect.right()
            );
            assert!(
                card.name.bottom() <= card.time.top(),
                "{:?} {:?}",
                card.name,
                card.time
            );
            let axis = card.rect.top() + avatar_size::LG / 2.0;
            assert!(
                (card.name.center().y - axis).abs() <= 1.0,
                "{:?}",
                card.name
            );
            // The time sits at the block's bottom right.
            assert!((card.time.right() - card.rect.right()).abs() < 0.01);
            assert!(card.time.bottom() <= card.divider.expect("divider").0);
        }
    }
}
