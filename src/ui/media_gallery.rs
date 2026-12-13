//! The Media window: every picture, video, document and link of every chat,
//! in one large dialog with three tabs, a filter, a search and a selection
//! mode, as WhatsApp Web draws it.
//!
//! The rows are painted by hand inside fixed rectangles, so the header and
//! the rows share one column layout ([`columns`]) and only the rows on
//! screen cost anything. Nothing here has a shadow or a gradient.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{
    Align2, Color32, CornerRadius, FontId, Key, Modifiers, Pos2, Rect, Sense, Stroke, Ui, Vec2,
    pos2, vec2,
};

use crate::app::App;
use crate::model::{Action, Content, Dialog, MediaState, MediaTab};
use crate::theme::{self, Icon, Palette};
use crate::ui::widgets;

/// Space between the window's edge and its content, on both sides.
const PAD: f32 = 24.0;
/// The window's radius; what sits `INSET` inside it is rounder by no more
/// than `RADIUS - INSET`.
const RADIUS: u8 = 16;
const HEADER_H: f32 = 72.0;
const TABS_ROW_H: f32 = 48.0;
const SEARCH_H: f32 = 56.0;
const TABLE_HEAD_H: f32 = 40.0;
const ROW_H: f32 = 72.0;
const GROUP_H: f32 = 64.0;
const BAR_H: f32 = 64.0;
const GRID_GAP: f32 = 2.0;
const TILE: f32 = 40.0;
const AVATAR: f32 = widgets::avatar_size::SM;
const BUTTON: f32 = theme::button::ICON_SM;
/// Width of the two row buttons and the space between them.
const ACTIONS_W: f32 = 2.0 * BUTTON + 8.0;
const COLUMN_GAP: f32 = 16.0;
const CHECK_W: f32 = 40.0;
/// Narrower than this the tabs move to a row of their own.
const WIDE: f32 = 820.0;

/// The three tabs of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Media,
    Docs,
    Links,
}

impl From<MediaTab> for Tab {
    fn from(tab: MediaTab) -> Self {
        match tab {
            MediaTab::Media => Self::Media,
            MediaTab::Docs => Self::Docs,
            MediaTab::Links => Self::Links,
        }
    }
}

/// Whose items the filter keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sender {
    #[default]
    All,
    Me,
    Others,
}

/// The order of the items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    Newest,
    Oldest,
}

/// What an item is.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Photo,
    Video {
        seconds: Option<u32>,
    },
    Doc {
        size: u64,
        /// Upper-case type shown under the name and in the tile.
        ext: String,
        caption: Option<String>,
    },
    Link {
        title: Option<String>,
        caption: Option<String>,
    },
}

/// One item of the window.
#[derive(Clone, Debug)]
pub struct Entry {
    pub kind: Kind,
    /// The file name, or the address of a link.
    pub label: String,
    pub from_me: bool,
    pub author: String,
    pub author_id: String,
    pub timestamp: i64,
    /// The message it came from, when it is a real one: the demo's are not.
    pub origin: Option<(String, String)>,
    pub thumb: Option<Arc<[u8]>>,
    /// The downloaded file, which "Copy" puts on the clipboard as a picture.
    pub path: Option<PathBuf>,
    /// Hue of the flat tile drawn when there is no picture.
    pub hue: f32,
}

/// What the window remembers while it is open.
#[derive(Default)]
pub struct State {
    pub entries: Vec<Entry>,
    pub tab: Tab,
    pub sender: Sender,
    pub order: Order,
    pub search: bool,
    pub query: String,
    pub filter_open: bool,
    pub selecting: bool,
    pub selected: HashSet<usize>,
    /// The row menu: the item, and where it hangs.
    pub menu: Option<(usize, Pos2)>,
    /// Frame in which a menu was opened, so the click that opened it does
    /// not close it.
    menu_pass: u64,
    uris: Vec<String>,
    focus_search: bool,
}

impl State {
    /// Whether the window has no items to offer in any tab.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Opens the window on `tab`, with the items every loaded chat holds.
pub fn open(app: &mut App, tab: Tab) {
    open_with(app, collect(app), tab);
}

/// Opens the window on `tab` with these items.
pub fn open_with(app: &mut App, entries: Vec<Entry>, tab: Tab) {
    app.media_gallery = State {
        entries,
        tab,
        ..State::default()
    };
    app.dialog = Some(Dialog::MediaGallery);
}

/// Gathers the pictures, videos, documents and links of the chats that are
/// loaded in memory.
fn collect(app: &App) -> Vec<Entry> {
    let mut entries = Vec::new();
    for (chat, conversation) in &app.conversations {
        for message in &conversation.messages {
            let author = if message.from_me {
                crate::i18n::gettext(app.locale, "You").into_owned()
            } else {
                app.display_name_or(&message.sender, message.sender_name.as_deref())
            };
            let make = |kind: Kind, label: String, path: Option<PathBuf>| Entry {
                kind,
                label,
                from_me: message.from_me,
                author: author.clone(),
                author_id: message.sender.clone(),
                timestamp: message.timestamp,
                origin: Some((chat.clone(), message.id.clone())),
                thumb: message.thumbnail.as_deref().map(Arc::from),
                path,
                hue: 0.0,
            };
            match &message.content {
                Content::Image { media, .. } => {
                    let name = format!("{}.jpg", message.id);
                    entries.push(make(Kind::Photo, name, media.path.clone()));
                }
                Content::Video { media, seconds, .. } => {
                    let name = format!("{}.mp4", message.id);
                    entries.push(make(
                        Kind::Video { seconds: *seconds },
                        name,
                        media.path.clone(),
                    ));
                }
                Content::Document {
                    media,
                    file_name,
                    caption,
                    ..
                } => {
                    let ext = std::path::Path::new(file_name)
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .unwrap_or_default()
                        .to_uppercase();
                    entries.push(make(
                        Kind::Doc {
                            size: media.size,
                            ext,
                            caption: caption.clone(),
                        },
                        file_name.clone(),
                        None,
                    ));
                }
                Content::Text { text, .. } => {
                    for (url, title) in message.content.web_links() {
                        entries.push(make(
                            Kind::Link {
                                title,
                                caption: Some(text.clone()).filter(|text| text != &url),
                            },
                            url,
                            None,
                        ));
                    }
                }
                _ => {}
            }
        }
    }
    entries
}

/// Frees the thumbnails when the window is not open any more.
pub fn release(app: &mut App, ctx: &egui::Context) {
    if app.media_gallery.entries.is_empty() && app.media_gallery.uris.is_empty() {
        return;
    }
    for uri in std::mem::take(&mut app.media_gallery.uris) {
        crate::image_cache::forget(ctx, &uri);
    }
    app.media_gallery = State::default();
}

// ---- columns ----------------------------------------------------------

/// The horizontal ranges of the table's columns, relative to the left edge
/// of the content. The header and every row read them from here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Columns {
    pub check: Option<(f32, f32)>,
    pub main: (f32, f32),
    pub caption: Option<(f32, f32)>,
    pub sender: Option<(f32, f32)>,
    pub actions: (f32, f32),
}

/// Lays the columns out in `width`. The caption column goes first when the
/// room runs short, then the sender; the name's column never gives up room.
pub fn columns(width: f32, selecting: bool) -> Columns {
    let check_w = if selecting { CHECK_W } else { 0.0 };
    let check = selecting.then_some((0.0, check_w));
    let actions = (width - ACTIONS_W, width);
    let avail = width - check_w - ACTIONS_W;
    let (main_w, caption_w, sender_w) = if avail >= 760.0 {
        let main = (avail * 0.40).round();
        let caption = (avail * 0.30).round();
        (main, Some(caption), avail - main - caption)
    } else if avail >= 400.0 {
        let sender = 220.0_f32.min(avail - 220.0);
        (avail - sender, None, sender)
    } else {
        (avail, None, 0.0)
    };
    let main = (check_w, check_w + main_w);
    let mut x = main.1;
    let caption = caption_w.map(|w| {
        let range = (x, x + w);
        x += w;
        range
    });
    let sender = (sender_w > 0.0).then_some((x, x + sender_w));
    Columns {
        check,
        main,
        caption,
        sender,
        actions,
    }
}

// ---- rows -------------------------------------------------------------

enum Row {
    Group { label: String, sub: String },
    Grid { items: Vec<usize> },
    Item(usize),
}

impl Row {
    fn height(&self, cell: f32) -> f32 {
        match self {
            Self::Group { .. } => GROUP_H,
            Self::Grid { .. } => cell + GRID_GAP,
            Self::Item(_) => ROW_H,
        }
    }
}

/// The items that pass the tab, the filter and the search, in order.
fn visible(state: &State) -> Vec<usize> {
    let query = state.query.trim().to_lowercase();
    let mut ids: Vec<usize> = state
        .entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            let tab = match entry.kind {
                Kind::Photo | Kind::Video { .. } => Tab::Media,
                Kind::Doc { .. } => Tab::Docs,
                Kind::Link { .. } => Tab::Links,
            };
            tab == state.tab
                && match state.sender {
                    Sender::All => true,
                    Sender::Me => entry.from_me,
                    Sender::Others => !entry.from_me,
                }
                && (query.is_empty()
                    || entry.label.to_lowercase().contains(&query)
                    || entry.author.to_lowercase().contains(&query))
        })
        .map(|(id, _)| id)
        .collect();
    ids.sort_by_key(|&id| state.entries[id].timestamp);
    if state.order == Order::Newest {
        ids.reverse();
    }
    ids
}

/// How many whole days before today a timestamp falls.
fn days_ago(timestamp: i64) -> i64 {
    let today = crate::util::today();
    crate::util::day_key(timestamp)
        .and_then(|day| today.since(day).ok())
        .map(|span| i64::from(span.get_days()))
        .unwrap_or(i64::MAX)
}

fn bucket(days: i64) -> u8 {
    match days {
        ..=0 => 0,
        1 => 1,
        2..=6 => 2,
        7..=13 => 3,
        _ => 4,
    }
}

/// Builds the rows: a heading per period, then the items under it.
fn rows(app: &App, ids: &[usize], tab: Tab, per_row: usize) -> Vec<Row> {
    let state = &app.media_gallery;
    let mut out = Vec::new();
    let mut start = 0;
    while start < ids.len() {
        let days = days_ago(state.entries[ids[start]].timestamp);
        let key = bucket(days);
        let end = ids[start..]
            .iter()
            .position(|&id| bucket(days_ago(state.entries[id].timestamp)) != key)
            .map_or(ids.len(), |offset| start + offset);
        let group = &ids[start..end];
        let (first, last) = group.iter().fold((i64::MAX, i64::MIN), |(lo, hi), &id| {
            let at = state.entries[id].timestamp;
            (lo.min(at), hi.max(at))
        });
        let label = match key {
            0 => crate::i18n::gettext(app.locale, "Today"),
            1 => crate::i18n::gettext(app.locale, "Yesterday"),
            2 => crate::i18n::gettext(app.locale, "This week"),
            3 => crate::i18n::gettext(app.locale, "Last week"),
            _ => crate::i18n::gettext(app.locale, "Older"),
        }
        .into_owned();
        let date = |at: i64| {
            crate::util::day_key(at)
                .map(|day| crate::util::short_date(app.locale, day))
                .unwrap_or_default()
        };
        let sub = if date(first) == date(last) {
            date(first)
        } else {
            format!("{} – {}", date(first), date(last))
        };
        out.push(Row::Group { label, sub });
        if tab == Tab::Media {
            for chunk in group.chunks(per_row.max(1)) {
                out.push(Row::Grid {
                    items: chunk.to_vec(),
                });
            }
        } else {
            out.extend(group.iter().map(|&id| Row::Item(id)));
        }
        start = end;
    }
    out
}

// ---- painting helpers --------------------------------------------------

/// Paints one line cut with an ellipsis at `width`, top-left at `pos`.
/// Returns the line's height.
fn line(ui: &Ui, pos: Pos2, text: &str, font: FontId, color: Color32, width: f32) -> f32 {
    if width <= 1.0 {
        return 0.0;
    }
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping {
        max_width: width,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = ui.painter().layout_job(job);
    let height = galley.size().y;
    ui.painter().galley(pos, galley, color);
    height
}

/// Lays out one line cut with an ellipsis at `width`.
fn layout_line(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(1.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    painter.layout_job(job)
}

/// Gap between the lines of a two-line cell.
const CELL_LINE_GAP: f32 = 2.0;

/// Where each line of a cell goes: the block of lines is centred on the
/// cell's height. `heights` are the lines' heights; returns each top edge.
fn cell_tops(cell: Rect, heights: &[f32]) -> Vec<f32> {
    let total: f32 =
        heights.iter().sum::<f32>() + CELL_LINE_GAP * heights.len().saturating_sub(1) as f32;
    let mut y = cell.center().y - total / 2.0;
    heights
        .iter()
        .map(|h| {
            let top = y;
            y += h + CELL_LINE_GAP;
            top
        })
        .collect()
}

/// Up to two lines in a table cell, the block centred on the cell. Each line
/// is one row cut with an ellipsis, and nothing is drawn outside `cell`. An
/// empty line takes no room.
fn cell_lines(ui: &Ui, cell: Rect, lines: &[(&str, FontId, Color32)]) {
    let painter = ui
        .painter()
        .with_clip_rect(cell.intersect(ui.painter().clip_rect()));
    let galleys: Vec<_> = lines
        .iter()
        .filter(|(text, ..)| !text.is_empty())
        .map(|(text, font, color)| layout_line(&painter, text, font.clone(), *color, cell.width()))
        .collect();
    let heights: Vec<f32> = galleys.iter().map(|g| g.size().y).collect();
    for (galley, top) in galleys.into_iter().zip(cell_tops(cell, &heights)) {
        painter.galley(pos2(cell.left(), top), galley, Color32::PLACEHOLDER);
    }
}

/// What the second line of a link cell says.
#[derive(Debug, PartialEq, Eq)]
enum LinkSecond {
    Domain(String),
    Phone,
}

/// The two lines of a link cell. Line 1 is the preview's title, or the address;
/// line 2 is the domain. A phone number shows once, with "Phone" under it.
fn link_lines(url: &str, title: Option<&str>) -> (String, LinkSecond) {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("tel:") {
        return (url[4..].trim().to_owned(), LinkSecond::Phone);
    }
    let first = match title.map(str::trim) {
        Some(title) if !title.is_empty() => title.replace('\n', " "),
        _ => url.to_owned(),
    };
    (first, LinkSecond::Domain(host(url)))
}

/// Same, with the line centred on `y`.
fn line_centered(ui: &Ui, x: f32, y: f32, text: &str, font: FontId, color: Color32, w: f32) {
    let height = ui
        .painter()
        .layout_no_wrap(text.into(), font.clone(), color)
        .size()
        .y;
    line(ui, pos2(x, y - height / 2.0), text, font, color, w);
}

enum Glyph {
    Icon(Icon),
    /// A download under way: the percentage in the button, or a dashed ring
    /// until the worker reports one.
    Progress(Option<u8>),
    Sort,
}

/// A square icon button: flat, a soft fill on hover.
fn icon_button(
    ui: &mut Ui,
    palette: &Palette,
    rect: Rect,
    glyph: Glyph,
    name: &str,
    enabled: bool,
) -> bool {
    let id = ui
        .scope_id()
        .with(("gallery-button", name, rect.min.x as i32, rect.min.y as i32));
    let response = ui.interact(
        rect,
        id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    let color = if !enabled {
        palette.dim
    } else if response.hovered() {
        palette.text
    } else {
        palette.secondary
    };
    if enabled && response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(theme::RADIUS),
            palette.list_hover(),
        );
    }
    match glyph {
        Glyph::Icon(icon) => theme::paint_icon(ui, icon, rect, 20.0, color),
        Glyph::Progress(percent) => {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
            match percent {
                Some(percent) => {
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("{percent}%"),
                        theme::TextStyle::MicroMedium.font(),
                        palette.accent,
                    );
                }
                None => theme::paint_icon(ui, Icon::CircleDashed, rect, 20.0, palette.accent),
            }
        }
        Glyph::Sort => {
            // Three bars, each shorter than the one above.
            let c = rect.center();
            for (i, half) in [9.0, 6.0, 3.0].into_iter().enumerate() {
                let y = c.y - 5.0 + 5.0 * i as f32;
                ui.painter().line_segment(
                    [pos2(c.x - 9.0, y), pos2(c.x - 9.0 + 2.0 * half, y)],
                    Stroke::new(1.75, color),
                );
            }
        }
    }
    theme::focus_outline(ui, id, rect, f32::from(theme::RADIUS));
    enabled
        && response
            .on_hover_text(name)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
}

/// Paints the picture cropped to fill `rect`, or a flat tile. The picture is
/// the message's own JPEG preview, kept in the image cache by `uri`.
fn picture(ui: &Ui, palette: &Palette, rect: Rect, entry: &Entry, uri: Option<&str>, radius: u8) {
    let fallback = || {
        let tint = Color32::from(egui::ecolor::Hsva::new(entry.hue, 0.35, 0.55, 1.0));
        let fill = theme::blend(palette.surface, tint, 0.45);
        ui.painter()
            .rect_filled(rect, CornerRadius::same(radius), fill);
        let icon = if matches!(entry.kind, Kind::Video { .. }) {
            Icon::Video
        } else {
            Icon::Image
        };
        theme::paint_icon(ui, icon, rect, 24.0, palette.secondary);
    };
    let (Some(bytes), Some(uri)) = (&entry.thumb, uri) else {
        fallback();
        return;
    };
    crate::image_cache::include(ui.ctx(), uri, bytes);
    let image = egui::Image::new(uri.to_owned());
    let Ok(egui::load::TexturePoll::Ready { texture }) = image.load_for_size(ui.ctx(), rect.size())
    else {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(radius), palette.surface);
        return;
    };
    let (width, height) = (texture.size.x.max(1.0), texture.size.y.max(1.0));
    let uv = if width > height {
        let cut = (1.0 - height / width) / 2.0;
        Rect::from_min_max(pos2(cut, 0.0), pos2(1.0 - cut, 1.0))
    } else {
        let cut = (1.0 - width / height) / 2.0;
        Rect::from_min_max(pos2(0.0, cut), pos2(1.0, 1.0 - cut))
    };
    image
        .uv(uv)
        .corner_radius(CornerRadius::same(radius))
        .paint_at(ui, rect);
}

/// The file's tile: its type on a flat tint.
fn file_tile(ui: &Ui, palette: &Palette, rect: Rect, ext: &str) {
    let (fill, ink) = match ext {
        "PDF" => (
            theme::blend(palette.panel, palette.danger, 0.16),
            palette.danger,
        ),
        "ZIP" | "RAR" | "7Z" => (palette.surface_active, palette.secondary),
        "DOC" | "DOCX" | "TXT" => (
            theme::blend(palette.panel, palette.link, 0.16),
            palette.link,
        ),
        "XLS" | "XLSX" | "CSV" => (
            theme::blend(palette.panel, palette.accent, 0.16),
            palette.accent,
        ),
        _ => (palette.surface, palette.secondary),
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(theme::RADIUS), fill);
    let label = if ext.is_empty() { "FILE" } else { ext };
    let label: String = label.chars().take(4).collect();
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::TextStyle::Tag.font(),
        ink,
    );
}

fn host(url: &str) -> String {
    super::info::domain(url)
}

// ---- the window -------------------------------------------------------

/// Draws the window as a modal over the app.
pub fn show(app: &mut App, ctx: &egui::Context) {
    let palette = app.palette;
    let screen = ctx.content_rect();
    let width = (screen.width() - 64.0).clamp(280.0, 1000.0);
    let height = (screen.height() - 64.0).clamp(300.0, 680.0);
    // Escape first closes what is open on top of the list.
    {
        let state = &mut app.media_gallery;
        let open_layer =
            state.filter_open || state.menu.is_some() || state.selecting || state.search;
        if open_layer && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if state.filter_open || state.menu.is_some() {
                state.filter_open = false;
                state.menu = None;
            } else if state.selecting {
                state.selecting = false;
                state.selected.clear();
            } else {
                state.search = false;
                state.query.clear();
            }
        }
    }
    let frame = egui::Frame::new()
        .fill(palette.panel)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(egui::Margin::ZERO)
        .shadow(egui::epaint::Shadow::NONE);
    let response = egui::Modal::new(super::dialogs::modal_id())
        .frame(frame)
        .backdrop_color(palette.shadow)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            window(app, ui, rect);
        });
    if response.should_close() {
        app.actions.push(Action::CloseDialog);
    }
}

fn tab_name(app: &App, tab: Tab) -> String {
    match tab {
        Tab::Media => super::info::tab_label(app, MediaTab::Media),
        Tab::Docs => crate::i18n::gettext(app.locale, "Documents").into_owned(),
        Tab::Links => super::info::tab_label(app, MediaTab::Links),
    }
}

fn window(app: &mut App, ui: &mut Ui, rect: Rect) {
    let palette = app.palette;
    let wide = rect.width() >= WIDE;
    let inner = Rect::from_min_max(
        pos2(rect.left() + PAD, rect.top()),
        pos2(rect.right() - PAD, rect.bottom()),
    );
    let mut y = rect.top();

    // Header: title, tabs, buttons.
    let header = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER_H));
    let subtitle = match app.media_gallery.tab {
        Tab::Media => crate::i18n::gettext(app.locale, "Photos and videos from all chats"),
        Tab::Docs => crate::i18n::gettext(app.locale, "Documents from all chats"),
        Tab::Links => crate::i18n::gettext(app.locale, "Links from all chats"),
    };
    let title = crate::i18n::pgettext(app.locale, "info tab", "Media");
    let right_reserved = if app.media_gallery.selecting {
        104.0
    } else {
        160.0
    };
    let title_w = if wide {
        220.0
    } else {
        inner.width() - right_reserved - 8.0
    };
    line(
        ui,
        pos2(inner.left(), header.top() + 16.0),
        &title,
        theme::TextStyle::TitleHeader.font(),
        palette.text,
        title_w,
    );
    line(
        ui,
        pos2(inner.left(), header.top() + 42.0),
        &subtitle,
        theme::TextStyle::Secondary.font(),
        palette.secondary,
        title_w,
    );
    header_buttons(app, ui, header, inner);
    y += HEADER_H;
    let tabs_rect = if wide {
        Rect::from_min_size(
            pos2(rect.center().x - 168.0, header.top()),
            vec2(336.0, HEADER_H),
        )
    } else {
        let row = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), TABS_ROW_H));
        y += TABS_ROW_H;
        row
    };
    tabs(app, ui, tabs_rect);
    ui.painter()
        .hline(rect.x_range(), y, Stroke::new(1.0, palette.outline));
    y += 1.0;

    if app.media_gallery.search {
        let field = Rect::from_min_size(
            pos2(inner.left(), y + 8.0),
            vec2(inner.width(), SEARCH_H - 16.0),
        );
        search_field(app, ui, field);
        y += SEARCH_H;
    }

    let tab = app.media_gallery.tab;
    let selecting = app.media_gallery.selecting;
    let table = tab != Tab::Media;
    let cols = columns(inner.width(), selecting);
    if table {
        head(app, ui, inner, y, &cols);
        y += TABLE_HEAD_H;
        ui.painter()
            .hline(rect.x_range(), y, Stroke::new(1.0, palette.outline));
    }
    let bar = if selecting { BAR_H } else { 0.0 };
    let body_bottom = rect.bottom() - bar - if selecting { 0.0 } else { 8.0 };
    let body = Rect::from_min_max(pos2(rect.left(), y), pos2(rect.right(), body_bottom));
    list(app, ui, body, inner, &cols);
    if selecting {
        let bar_rect = Rect::from_min_max(pos2(rect.left(), rect.bottom() - BAR_H), rect.max);
        selection_bar(app, ui, bar_rect, inner);
    }
    filter_menu(app, ui, header);
    row_menu(app, ui);
}

fn header_buttons(app: &mut App, ui: &mut Ui, header: Rect, inner: Rect) {
    let palette = app.palette;
    let selecting = app.media_gallery.selecting;
    let cy = header.top() + HEADER_H / 2.0;
    let slot = |index: f32| {
        Rect::from_center_size(
            pos2(inner.right() - BUTTON / 2.0 - index * (BUTTON + 8.0), cy),
            Vec2::splat(BUTTON),
        )
    };
    let l = |text: &'static str| crate::i18n::gettext(app.locale, text).into_owned();
    let (close, select, sort, search) = if selecting {
        (
            None,
            None,
            slot(0.0).translate(vec2(-72.0, 0.0)),
            slot(1.0).translate(vec2(-72.0, 0.0)),
        )
    } else {
        (Some(slot(0.0)), Some(slot(1.0)), slot(2.0), slot(3.0))
    };
    if let Some(rect) = close
        && icon_button(ui, &palette, rect, Glyph::Icon(Icon::X), &l("Close"), true)
    {
        app.actions.push(Action::CloseDialog);
    }
    if let Some(rect) = select
        && icon_button(
            ui,
            &palette,
            rect,
            Glyph::Icon(Icon::ListChecks),
            &l("Select"),
            true,
        )
    {
        app.media_gallery.selecting = true;
        app.media_gallery.menu = None;
        app.media_gallery.filter_open = false;
    }
    if icon_button(ui, &palette, sort, Glyph::Sort, &l("Filter and sort"), true) {
        app.media_gallery.filter_open = !app.media_gallery.filter_open;
        app.media_gallery.menu = None;
        app.media_gallery.menu_pass = ui.ctx().cumulative_pass_nr();
    }
    if icon_button(
        ui,
        &palette,
        search,
        Glyph::Icon(Icon::Search),
        &l("Search"),
        true,
    ) {
        let state = &mut app.media_gallery;
        state.search = !state.search;
        state.focus_search = state.search;
        if !state.search {
            state.query.clear();
        }
    }
    let sort_id = ui.make_persistent_id(egui::IdSalt::new("gallery-sort-rect"));
    ui.ctx().data_mut(|data| data.insert_temp(sort_id, sort));
    if selecting {
        let cancel = Rect::from_min_max(
            pos2(inner.right() - 72.0, cy - BUTTON / 2.0),
            pos2(inner.right(), cy + BUTTON / 2.0),
        );
        let response = ui.interact(cancel, ui.scope_id().with("gallery-cancel"), Sense::click());
        theme::reveal_focus(&response);
        let label = l("Cancel");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
        let color = if response.hovered() {
            palette.text
        } else {
            palette.secondary
        };
        ui.painter().text(
            cancel.right_center(),
            Align2::RIGHT_CENTER,
            &label,
            theme::TextStyle::LabelButton.font(),
            color,
        );
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            app.media_gallery.selecting = false;
            app.media_gallery.selected.clear();
        }
    }
}

fn tabs(app: &mut App, ui: &mut Ui, area: Rect) {
    let palette = app.palette;
    let tab_list = [Tab::Media, Tab::Docs, Tab::Links];
    let each = area.width() / 3.0;
    for (index, tab) in tab_list.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(area.left() + each * index as f32, area.top()),
            vec2(each, area.height()),
        );
        let id = ui.scope_id().with(("gallery-tab", index));
        let response = ui.interact(rect, id, Sense::click());
        theme::reveal_focus(&response);
        let name = tab_name(app, tab);
        let active = app.media_gallery.tab == tab;
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, active, &name));
        let color = if active || response.hovered() {
            palette.text
        } else {
            palette.secondary
        };
        let galley =
            ui.painter()
                .layout_no_wrap(name.clone(), theme::TextStyle::ListTitle.font(), color);
        let text_rect = Rect::from_center_size(rect.center(), galley.size());
        ui.painter().galley(text_rect.min, galley, color);
        if active {
            // The underline is as wide as the label, in the text colour.
            let bottom = rect.bottom();
            ui.painter().rect_filled(
                Rect::from_min_max(
                    pos2(text_rect.left() - 12.0, bottom - 2.0),
                    pos2(text_rect.right() + 12.0, bottom),
                ),
                CornerRadius::ZERO,
                palette.text,
            );
        }
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
            && !active
        {
            let state = &mut app.media_gallery;
            state.tab = tab;
            state.selected.clear();
            state.menu = None;
        }
    }
}

fn search_field(app: &mut App, ui: &mut Ui, rect: Rect) {
    let palette = app.palette;
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(theme::FIELD_RADIUS),
        palette.field_fill(),
    );
    let icon = Rect::from_min_size(
        rect.min + vec2(8.0, 0.0),
        vec2(rect.height(), rect.height()),
    );
    theme::paint_icon(ui, Icon::Search, icon, 18.0, palette.secondary);
    let edit_rect = Rect::from_min_max(
        pos2(icon.right(), rect.top()),
        pos2(rect.right() - 12.0, rect.bottom()),
    );
    let hint = crate::i18n::gettext(app.locale, "Search");
    let focus = std::mem::take(&mut app.media_gallery.focus_search);
    let response = ui.put(
        edit_rect,
        egui::TextEdit::singleline(&mut app.media_gallery.query)
            .frame(egui::Frame::NONE)
            .hint_text(hint.as_ref())
            .font(theme::TextStyle::Body.font())
            .align(egui::Align2::LEFT_CENTER)
            .desired_width(edit_rect.width()),
    );
    if focus {
        response.request_focus();
    }
}

/// The header of the table: the same columns as the rows.
fn head(app: &App, ui: &mut Ui, inner: Rect, y: f32, cols: &Columns) {
    let palette = app.palette;
    let (main, caption) = match app.media_gallery.tab {
        Tab::Docs => ("Document", "Caption"),
        _ => ("Link", "Message text"),
    };
    let cy = y + TABLE_HEAD_H / 2.0;
    let x = inner.left();
    let label = |range: (f32, f32), text: &'static str| {
        let text = crate::i18n::gettext(app.locale, text);
        line_centered(
            ui,
            x + range.0,
            cy,
            &text,
            theme::TextStyle::SecondaryMedium.font(),
            palette.text,
            range.1 - range.0 - COLUMN_GAP,
        );
    };
    label(cols.main, main);
    if let Some(range) = cols.caption {
        label(range, caption);
    }
    if let Some(range) = cols.sender {
        label(range, "Sent by");
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    None,
    Toggle,
    Open,
    Menu,
    Primary,
}

fn list(app: &mut App, ui: &mut Ui, body: Rect, inner: Rect, cols: &Columns) {
    let palette = app.palette;
    let tab = app.media_gallery.tab;
    let ids = visible(&app.media_gallery);
    if ids.is_empty() {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
        let (icon, title, text) =
            if app.media_gallery.is_empty() || app.media_gallery.query.is_empty() {
                match tab {
                    Tab::Media => (
                        Icon::Image,
                        "No media",
                        "Photos and videos shared in your chats will show here.",
                    ),
                    Tab::Docs => (
                        Icon::FileText,
                        "No documents",
                        "Files shared in your chats will show here.",
                    ),
                    Tab::Links => (
                        Icon::Link,
                        "No links",
                        "Links shared in your chats will show here.",
                    ),
                }
            } else {
                (Icon::Search, "No results", "Try another word.")
            };
        widgets::empty_state(
            &mut child,
            &palette,
            icon,
            &crate::i18n::gettext(app.locale, title),
            &crate::i18n::gettext(app.locale, text),
        );
        return;
    }
    // Square cells, as many as fit with the cell at least 150 wide.
    let columns_n = (((inner.width() + GRID_GAP) / (150.0 + GRID_GAP)).floor() as usize).max(2);
    let cell = ((inner.width() - GRID_GAP * (columns_n as f32 - 1.0)) / columns_n as f32).floor();
    let rows = rows(app, &ids, tab, columns_n);
    let heights: Vec<f32> = rows.iter().map(|row| row.height(cell)).collect();
    let total: f32 = heights.iter().sum();
    let mut picked: Vec<(usize, Pick)> = Vec::new();
    let mut menu_at: Option<(usize, Pos2)> = None;
    let selecting = app.media_gallery.selecting;

    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    egui::ScrollArea::vertical()
        .id_salt(("gallery-list", tab as u8))
        .auto_shrink([false, false])
        .show_viewport(&mut child, |ui, viewport| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let origin = ui.cursor().min;
            ui.allocate_exact_size(vec2(body.width() - 12.0, total), Sense::hover());
            let left = inner.left();
            let mut top = 0.0;
            for (row, height) in rows.iter().zip(&heights) {
                let bottom = top + height;
                if bottom >= viewport.top() && top <= viewport.bottom() {
                    let y = origin.y + top;
                    match row {
                        Row::Group { label, sub } => {
                            line(
                                ui,
                                pos2(left, y + 20.0),
                                label,
                                theme::TextStyle::TitleCard.font(),
                                palette.text,
                                inner.width(),
                            );
                            line(
                                ui,
                                pos2(left, y + 40.0),
                                sub,
                                theme::TextStyle::Secondary.font(),
                                palette.secondary,
                                inner.width(),
                            );
                        }
                        Row::Grid { items } => {
                            for (column, &id) in items.iter().enumerate() {
                                let cell_rect = Rect::from_min_size(
                                    pos2(left + column as f32 * (cell + GRID_GAP), y),
                                    Vec2::splat(cell),
                                );
                                let pick = grid_cell(app, ui, cell_rect, id);
                                match pick {
                                    Pick::Menu => menu_at = Some((id, cell_rect.left_bottom())),
                                    Pick::None => {}
                                    other => picked.push((id, other)),
                                }
                            }
                        }
                        Row::Item(id) => {
                            let row_rect = Rect::from_min_size(
                                pos2(left - 8.0, y),
                                vec2(inner.width() + 16.0, ROW_H),
                            );
                            let (pick, menu) = table_row(app, ui, row_rect, *id, cols);
                            if let Some(at) = menu {
                                menu_at = Some((*id, at));
                            }
                            if pick != Pick::None {
                                picked.push((*id, pick));
                            }
                        }
                    }
                }
                top = bottom;
            }
        });
    let _ = selecting;
    if let Some((id, at)) = menu_at {
        let state = &mut app.media_gallery;
        state.menu = Some((id, at));
        state.menu_pass = ui.ctx().cumulative_pass_nr();
        state.filter_open = false;
    }
    for (id, pick) in picked {
        apply_pick(app, id, pick);
    }
}

fn apply_pick(app: &mut App, id: usize, pick: Pick) {
    let Some(entry) = app.media_gallery.entries.get(id).cloned() else {
        return;
    };
    match pick {
        Pick::Toggle => {
            let selected = &mut app.media_gallery.selected;
            if !selected.remove(&id) {
                selected.insert(id);
            }
        }
        Pick::Open => open_message(app, &entry),
        Pick::Primary => match entry.kind {
            Kind::Link { .. } => app.actions.push(Action::OpenUrl(entry.label.clone())),
            _ => match live(app, &entry) {
                Live::Saved(path) => app.actions.push(Action::OpenFile(path)),
                Live::Downloading(_) => {}
                Live::Remote => {
                    if let Some((chat, message)) = &entry.origin {
                        app.actions.push(Action::Download {
                            manual: true,
                            card: None,
                            chat: chat.clone(),
                            message: message.clone(),
                        });
                    }
                }
            },
        },
        Pick::Menu | Pick::None => {}
    }
}

/// Where an entry's file stands now. The entries are a snapshot, so the
/// download state is read from the loaded conversation on every frame.
#[derive(Clone, Debug, PartialEq)]
enum Live {
    /// Not on disk and not coming.
    Remote,
    /// On its way; the percentage when the worker has reported one.
    Downloading(Option<u8>),
    /// Saved at this path.
    Saved(PathBuf),
}

fn live(app: &App, entry: &Entry) -> Live {
    let Some((chat, id)) = &entry.origin else {
        return Live::Remote;
    };
    let media = app
        .conversations
        .get(chat)
        .and_then(|conversation| conversation.message(id))
        .and_then(|message| message.content.media());
    match media {
        Some(media) => match (&media.path, &media.state) {
            (Some(path), _) => Live::Saved(path.clone()),
            (None, MediaState::Downloading) => Live::Downloading(
                app.download_progress
                    .get(chat)
                    .and_then(|chat| chat.get(id))
                    .copied(),
            ),
            _ => Live::Remote,
        },
        None => Live::Remote,
    }
}

fn open_message(app: &mut App, entry: &Entry) {
    if let Some((chat, message)) = &entry.origin {
        app.actions.push(Action::CloseDialog);
        app.actions.push(Action::OpenMessage {
            chat: chat.clone(),
            message: message.clone(),
        });
    }
}

fn grid_cell(app: &mut App, ui: &mut Ui, rect: Rect, id: usize) -> Pick {
    let palette = app.palette;
    let selecting = app.media_gallery.selecting;
    let checked = app.media_gallery.selected.contains(&id);
    let entry = &app.media_gallery.entries[id];
    let uri = format!("bytes://zapfast-gallery/{id}");
    let response = ui.interact(
        rect,
        ui.scope_id().with(("gallery-cell", id)),
        Sense::click(),
    );
    theme::reveal_focus(&response);
    let what = if matches!(entry.kind, Kind::Video { .. }) {
        "Video"
    } else {
        "Photo"
    };
    let name = format!(
        "{}, {}",
        crate::i18n::gettext(app.locale, what),
        entry.author
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    picture(
        ui,
        &palette,
        rect,
        entry,
        entry.thumb.as_ref().map(|_| uri.as_str()),
        0,
    );
    if entry.thumb.is_some() && !app.media_gallery.uris.contains(&uri) {
        app.media_gallery.uris.push(uri);
    }
    let entry = &app.media_gallery.entries[id];
    // A flat band under the picture carries the length and the author.
    let video = match entry.kind {
        Kind::Video { seconds } => Some(seconds),
        _ => None,
    };
    let band_h = if video.is_some() { 44.0 } else { 24.0 };
    let band = Rect::from_min_max(pos2(rect.left(), rect.bottom() - band_h), rect.max);
    ui.painter()
        .rect_filled(band, CornerRadius::ZERO, Color32::from_black_alpha(120));
    let mut y = band.top() + 4.0;
    if let Some(seconds) = video {
        let icon = Rect::from_min_size(pos2(band.left() + 8.0, y), Vec2::splat(16.0));
        theme::paint_icon(ui, Icon::Video, icon, 16.0, Color32::WHITE);
        if let Some(seconds) = seconds {
            line_centered(
                ui,
                icon.right() + 8.0,
                icon.center().y,
                &crate::util::duration(seconds),
                theme::TextStyle::MetaMedium.font(),
                Color32::WHITE,
                rect.width() - 40.0,
            );
        }
        y += 20.0;
    }
    line_centered(
        ui,
        band.left() + 8.0,
        y + 8.0,
        &entry.author,
        theme::TextStyle::Badge.font(),
        Color32::WHITE,
        rect.width() - 16.0,
    );
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::ZERO, Color32::from_white_alpha(20));
    }
    let mut pick = Pick::None;
    if selecting {
        let check = Rect::from_min_size(rect.min + vec2(8.0, 8.0), Vec2::splat(24.0));
        if checked {
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_white_alpha(28));
        }
        // The check box sits on the picture: a dark disc keeps it legible.
        ui.painter()
            .circle_filled(check.center(), 13.0, Color32::from_black_alpha(110));
        widgets::round_check(
            ui,
            &palette,
            check,
            &format!("gallery-{id}"),
            checked,
            true,
            &name,
        );
    }
    if response.clicked() {
        pick = if selecting { Pick::Toggle } else { Pick::Open };
    }
    if response.secondary_clicked() {
        pick = Pick::Menu;
        let _ = response.interact_pointer_pos();
    }
    pick
}

fn table_row(
    app: &mut App,
    ui: &mut Ui,
    rect: Rect,
    id: usize,
    cols: &Columns,
) -> (Pick, Option<Pos2>) {
    let palette = app.palette;
    let selecting = app.media_gallery.selecting;
    let checked = app.media_gallery.selected.contains(&id);
    let entry = app.media_gallery.entries[id].clone();
    let x0 = rect.left() + 8.0;
    let cy = rect.center().y;
    let row = ui.interact(
        rect,
        ui.scope_id().with(("gallery-row", id)),
        Sense::click(),
    );
    theme::reveal_focus(&row);
    let name = entry.label.clone();
    row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    if checked {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(theme::RADIUS),
            palette.list_selected(),
        );
    } else if row.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(theme::RADIUS),
            palette.list_hover(),
        );
    }
    // Hairline between rows, inside the side margins.
    ui.painter().hline(
        (x0)..=(rect.right() - 8.0),
        rect.bottom() - 0.5,
        Stroke::new(1.0, palette.outline),
    );
    let mut pick = Pick::None;
    if let Some(range) = cols.check {
        let check = Rect::from_center_size(pos2(x0 + range.0 + 12.0, cy), Vec2::splat(24.0));
        if widgets::round_check(
            ui,
            &palette,
            check,
            &format!("gallery-{id}"),
            checked,
            true,
            &name,
        ) {
            pick = Pick::Toggle;
        }
    }
    // Main column: the tile, the name, and its details.
    let main_x = x0 + cols.main.0;
    let tile = Rect::from_min_size(pos2(main_x, cy - TILE / 2.0), Vec2::splat(TILE));
    let text_x = tile.right() + 12.0;
    let text_w = cols.main.1 - cols.main.0 - COLUMN_GAP - TILE - 12.0;
    let (title, detail) = match &entry.kind {
        Kind::Doc { size, ext, .. } => {
            file_tile(ui, &palette, tile, ext);
            let kind = if ext.is_empty() { "FILE" } else { ext.as_str() };
            (
                entry.label.clone(),
                format!("{} • {kind}", crate::util::bytes(*size)),
            )
        }
        Kind::Link { title, .. } => {
            let uri = format!("bytes://zapfast-gallery/{id}");
            if entry.thumb.is_some() {
                picture(ui, &palette, tile, &entry, Some(&uri), theme::RADIUS);
                if !app.media_gallery.uris.contains(&uri) {
                    app.media_gallery.uris.push(uri);
                }
            } else {
                ui.painter()
                    .rect_filled(tile, CornerRadius::same(theme::RADIUS), palette.surface);
                theme::paint_icon(ui, Icon::Link, tile, 20.0, palette.secondary);
            }
            let (first, second) = link_lines(&entry.label, title.as_deref());
            let second = match second {
                LinkSecond::Domain(domain) => domain,
                LinkSecond::Phone => crate::i18n::gettext(app.locale, "Phone").into_owned(),
            };
            (first, second)
        }
        _ => (entry.label.clone(), String::new()),
    };
    // The two lines never leave this cell: each is cut with an ellipsis at
    // its width and the painter clips to the cell besides.
    let cell = Rect::from_min_size(
        pos2(text_x, rect.top()),
        vec2(text_w.max(0.0), rect.height()),
    );
    cell_lines(
        ui,
        cell,
        &[
            (&title, theme::TextStyle::LabelButton.font(), palette.text),
            (
                &detail,
                theme::TextStyle::Secondary.font(),
                palette.secondary,
            ),
        ],
    );
    if matches!(entry.kind, Kind::Link { .. } | Kind::Doc { .. }) && cell.width() > 1.0 {
        ui.interact(
            cell,
            ui.scope_id().with(("gallery-tip", id)),
            Sense::hover(),
        )
        .on_hover_text(&entry.label);
    }
    // Caption column.
    if let Some(range) = cols.caption {
        let caption = match &entry.kind {
            Kind::Doc { caption, .. } | Kind::Link { caption, .. } => caption.clone(),
            _ => None,
        };
        let w = range.1 - range.0 - COLUMN_GAP;
        match caption {
            Some(text) => line_centered(
                ui,
                x0 + range.0,
                cy,
                &text.replace('\n', " "),
                theme::TextStyle::Secondary.font(),
                palette.secondary,
                w,
            ),
            None => {
                let text = crate::i18n::gettext(app.locale, "No caption");
                line_centered(
                    ui,
                    x0 + range.0,
                    cy,
                    &text,
                    theme::TextStyle::Secondary.font(),
                    palette.dim,
                    w,
                );
            }
        }
    }
    // Sender column.
    if let Some(range) = cols.sender {
        let avatar =
            Rect::from_min_size(pos2(x0 + range.0, cy - AVATAR / 2.0), Vec2::splat(AVATAR));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(avatar));
        widgets::avatar(
            &mut child,
            &palette,
            &entry.author,
            &entry.author_id,
            AVATAR,
            None,
        );
        let w = range.1 - range.0 - COLUMN_GAP - AVATAR - 12.0;
        let sx = avatar.right() + 12.0;
        line_centered(
            ui,
            sx,
            cy - 9.0,
            &entry.author,
            theme::TextStyle::LabelButton.font(),
            palette.text,
            w,
        );
        let stamp = crate::util::chat_stamp(app.locale, entry.timestamp);
        line_centered(
            ui,
            sx,
            cy + 10.0,
            &stamp,
            theme::TextStyle::Meta.font(),
            palette.secondary,
            w,
        );
    }
    // Row buttons: the quick action and the menu.
    let state = live(app, &entry);
    let (quick, quick_name) = match (&entry.kind, &state) {
        (Kind::Link { .. }, _) => (Icon::ExternalLink, "Open"),
        (_, Live::Saved(_)) => (Icon::ExternalLink, "Open"),
        (_, Live::Downloading(_)) => (Icon::Download, "Downloading…"),
        _ => (Icon::Download, "Download"),
    };
    let quick_rect = Rect::from_center_size(
        pos2(x0 + cols.actions.0 + BUTTON / 2.0, cy),
        Vec2::splat(BUTTON),
    );
    let menu_rect = Rect::from_center_size(
        pos2(x0 + cols.actions.1 - BUTTON / 2.0, cy),
        Vec2::splat(BUTTON),
    );
    let busy = matches!(state, Live::Downloading(_));
    let quick_ok =
        !selecting && !busy && (entry.origin.is_some() || matches!(entry.kind, Kind::Link { .. }));
    let quick_label = crate::i18n::gettext(app.locale, quick_name);
    let quick_glyph = match state {
        Live::Downloading(percent) => Glyph::Progress(percent),
        _ => Glyph::Icon(quick),
    };
    let mut menu = None;
    if !selecting {
        if icon_button(
            ui,
            &palette,
            quick_rect,
            quick_glyph,
            &quick_label,
            quick_ok,
        ) {
            pick = Pick::Primary;
        }
        let more = crate::i18n::gettext(app.locale, "More");
        if icon_button(
            ui,
            &palette,
            menu_rect,
            Glyph::Icon(Icon::ChevronDown),
            &more,
            true,
        ) {
            menu = Some(pos2(menu_rect.right(), menu_rect.bottom() + 4.0));
        }
    }
    if pick == Pick::None && row.clicked() {
        pick = if selecting { Pick::Toggle } else { Pick::Open };
    }
    if row.secondary_clicked() {
        menu = Some(row.interact_pointer_pos().unwrap_or(rect.center()));
    }
    (pick, menu)
}

// ---- menus ------------------------------------------------------------

fn flat_menu(palette: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.overlay)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(4))
        .shadow(egui::epaint::Shadow::NONE)
}

/// Closes the layer on a click outside it, but not on the click that
/// opened it.
fn dismissed(ctx: &egui::Context, rect: Rect, opened: u64) -> bool {
    ctx.cumulative_pass_nr() != opened
        && ctx.input(|i| i.pointer.any_pressed())
        && ctx
            .input(|i| i.pointer.interact_pos())
            .is_some_and(|at| !rect.contains(at))
}

/// One radio row of the filter menu.
fn radio_row(ui: &mut Ui, palette: &Palette, width: f32, label: &str, on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, label));
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), palette.list_hover());
    }
    let center = pos2(rect.left() + 20.0, rect.center().y);
    ui.painter().circle_stroke(
        center,
        9.0,
        Stroke::new(1.5, if on { palette.text } else { palette.secondary }),
    );
    if on {
        ui.painter().circle_filled(center, 5.0, palette.text);
    }
    line_centered(
        ui,
        rect.left() + 40.0,
        rect.center().y,
        label,
        theme::TextStyle::Body.font(),
        palette.text,
        width - 52.0,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn filter_menu(app: &mut App, ui: &mut Ui, header: Rect) {
    if !app.media_gallery.filter_open {
        return;
    }
    let palette = app.palette;
    let ctx = ui.ctx().clone();
    let sort_id = ui.make_persistent_id(egui::IdSalt::new("gallery-sort-rect"));
    let anchor: Rect = ctx.data(|data| data.get_temp(sort_id)).unwrap_or(header);
    let width = 232.0;
    let left = (anchor.right() - width).max(header.left() + 8.0);
    let l = |text: &'static str| crate::i18n::gettext(app.locale, text).into_owned();
    let mut sender = app.media_gallery.sender;
    let mut order = app.media_gallery.order;
    let area = egui::Area::new(ui.make_persistent_id(egui::IdSalt::new("gallery-filter-menu")))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos2(left, anchor.bottom() + 4.0))
        .show(&ctx, |ui| {
            flat_menu(&palette).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.set_width(width - 8.0);
                let w = width - 8.0;
                let heading = |ui: &mut Ui, text: &str| {
                    let (rect, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
                    line_centered(
                        ui,
                        rect.left() + 12.0,
                        rect.center().y,
                        text,
                        theme::TextStyle::SecondaryStrong.font(),
                        palette.secondary,
                        w - 24.0,
                    );
                };
                heading(ui, &l("Sent by"));
                for (choice, text) in [
                    (Sender::All, "All"),
                    (Sender::Me, "You"),
                    (Sender::Others, "Others"),
                ] {
                    if radio_row(ui, &palette, w, &l(text), sender == choice) {
                        sender = choice;
                    }
                }
                widgets::menu_separator(ui, &palette);
                heading(ui, &l("Sort by"));
                for (choice, text) in [(Order::Newest, "Newest"), (Order::Oldest, "Oldest")] {
                    if radio_row(ui, &palette, w, &l(text), order == choice) {
                        order = choice;
                    }
                }
            });
        });
    app.media_gallery.sender = sender;
    app.media_gallery.order = order;
    if dismissed(
        &ctx,
        area.response.rect.union(anchor),
        app.media_gallery.menu_pass,
    ) {
        app.media_gallery.filter_open = false;
    }
}

/// What the Copy item of a menu puts on the clipboard.
fn copy_action(entry: &Entry) -> Option<Action> {
    match (&entry.kind, &entry.path) {
        (Kind::Photo, Some(path)) => Some(Action::CopyImage(path.clone())),
        _ => Some(Action::CopyText(entry.label.clone())),
    }
}

fn row_menu(app: &mut App, ui: &mut Ui) {
    let Some((id, at)) = app.media_gallery.menu else {
        return;
    };
    let Some(entry) = app.media_gallery.entries.get(id).cloned() else {
        app.media_gallery.menu = None;
        return;
    };
    let palette = app.palette;
    let ctx = ui.ctx().clone();
    let l = |text: &'static str| crate::i18n::gettext(app.locale, text).into_owned();
    let link = matches!(entry.kind, Kind::Link { .. });
    let saved = match live(app, &entry) {
        Live::Saved(path) => Some(path),
        _ => None,
    };
    let width = 200.0;
    let left = (at.x
        - if link || at.x > ctx.content_rect().center().x {
            width
        } else {
            0.0
        })
    .max(8.0);
    let mut chosen: Option<Action> = None;
    let mut go = false;
    let area = egui::Area::new(ui.make_persistent_id(egui::IdSalt::new("gallery-row-menu")))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos2(left, at.y))
        .show(&ctx, |ui| {
            flat_menu(&palette).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.set_width(width - 8.0);
                if link && widgets::menu_item(ui, &palette, Some(Icon::ExternalLink), &l("Open")) {
                    chosen = Some(Action::OpenUrl(entry.label.clone()));
                }
                let copy = if link { l("Copy link") } else { l("Copy") };
                if widgets::menu_item(ui, &palette, Some(Icon::Copy), &copy) {
                    chosen = copy_action(&entry);
                }
                if let (Some((chat, message)), Some(path)) = (&entry.origin, &saved)
                    && widgets::menu_item(ui, &palette, Some(Icon::FileText), &l("Show in folder"))
                {
                    chosen = Some(Action::ShowFileInFolder {
                        chat: chat.clone(),
                        message: message.clone(),
                        path: path.clone(),
                    });
                }
                if widgets::menu_item_enabled(
                    ui,
                    &palette,
                    Some(Icon::MessageCircle),
                    &l("Go to message"),
                    entry.origin.is_some(),
                ) {
                    go = true;
                }
            });
        });
    let rect = area.response.rect;
    let close = chosen.is_some() || go || dismissed(&ctx, rect, app.media_gallery.menu_pass);
    if let Some(action) = chosen {
        app.actions.push(action);
    }
    if go {
        open_message(app, &entry);
    }
    if close {
        app.media_gallery.menu = None;
    }
}

// ---- selection bar ----------------------------------------------------

fn selection_bar(app: &mut App, ui: &mut Ui, bar: Rect, inner: Rect) {
    let palette = app.palette;
    ui.painter().rect_filled(
        bar,
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: RADIUS,
            se: RADIUS,
        },
        palette.surface,
    );
    ui.painter()
        .hline(bar.x_range(), bar.top(), Stroke::new(1.0, palette.outline));
    let mut ids: Vec<usize> = app.media_gallery.selected.iter().copied().collect();
    ids.sort_unstable_by_key(|&id| app.media_gallery.entries[id].timestamp);
    let entries: Vec<&Entry> = ids
        .iter()
        .map(|&id| &app.media_gallery.entries[id])
        .collect();
    let count = ids.len();
    // Forward and delete take one chat's messages, so they need a selection
    // made in a single chat; the rest work message by message.
    let origins: Vec<&(String, String)> =
        entries.iter().filter_map(|e| e.origin.as_ref()).collect();
    let real = count > 0 && origins.len() == count;
    let one_chat = real && origins.iter().all(|(chat, _)| *chat == origins[0].0);
    let cy = bar.center().y;
    let slot = |from_right: f32| {
        Rect::from_center_size(
            pos2(
                inner.right() - BUTTON / 2.0 - from_right * (BUTTON + 8.0),
                cy,
            ),
            Vec2::splat(BUTTON),
        )
    };
    let l = |text: &'static str| crate::i18n::gettext(app.locale, text).into_owned();
    let mut actions: Vec<Action> = Vec::new();
    // Right, first: delete; the count stands alone on the left.
    let trash = slot(4.0);
    if icon_button(
        ui,
        &palette,
        trash,
        Glyph::Icon(Icon::Trash),
        &l("Delete"),
        one_chat,
    ) {
        actions.push(Action::ShowDialog(Dialog::ConfirmDeleteSelection {
            chat: origins[0].0.clone(),
            messages: origins.iter().map(|(_, message)| message.clone()).collect(),
            for_everyone: false,
        }));
    }
    // Left: how many are picked.
    let text = if count == 1 {
        l("1 item selected")
    } else {
        l("{} items selected").replace("{}", &count.to_string())
    };
    let color = if count == 0 {
        palette.dim
    } else {
        palette.text
    };
    // The label keeps to the space left of the icon group; in a narrow
    // window it is cut with "…" instead of running into the icons.
    let free_left = inner.left();
    let free_right = trash.left() - 8.0;
    let mut job = egui::text::LayoutJob::simple(
        text,
        theme::TextStyle::Body.font(),
        color,
        (free_right - free_left).max(0.0),
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let label_x = free_left;
    ui.painter()
        .galley(pos2(label_x, cy - galley.size().y / 2.0), galley, color);
    // Right: forward, download, favourite, copy.
    if icon_button(
        ui,
        &palette,
        slot(0.0),
        Glyph::Icon(Icon::Forward),
        &l("Forward"),
        one_chat,
    ) {
        actions.push(Action::ShowDialog(Dialog::Forward {
            chat: origins[0].0.clone(),
            messages: origins.iter().map(|(_, message)| message.clone()).collect(),
        }));
    }
    if icon_button(
        ui,
        &palette,
        slot(1.0),
        Glyph::Icon(Icon::Download),
        &l("Download"),
        real,
    ) {
        for (chat, message) in &origins {
            actions.push(Action::Download {
                manual: true,
                card: None,
                chat: chat.clone(),
                message: message.clone(),
            });
        }
    }
    if icon_button(
        ui,
        &palette,
        slot(2.0),
        Glyph::Icon(Icon::Star),
        &l("Star"),
        real,
    ) {
        for (chat, message) in &origins {
            actions.push(Action::SetStar {
                chat: chat.clone(),
                message: message.clone(),
                starred: true,
            });
        }
    }
    let copy = copy_selection(&entries);
    if icon_button(
        ui,
        &palette,
        slot(3.0),
        Glyph::Icon(Icon::Copy),
        &l("Copy"),
        copy.is_some(),
    ) {
        actions.extend(copy);
    }
    app.actions.extend(actions);
    if count > 0 {
        // Picking is over once something left the window.
        if app
            .actions
            .iter()
            .any(|a| matches!(a, Action::ShowDialog(_)))
        {
            app.media_gallery.selecting = false;
        }
    }
}

/// What Copy does with a selection: links go one to a line, a lone picture
/// goes as a picture, and the rest as names, one to a line.
fn copy_selection(entries: &[&Entry]) -> Option<Action> {
    match entries {
        [] => None,
        [one] => copy_action(one),
        many => Some(Action::CopyText(
            many.iter()
                .map(|entry| entry.label.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_and_sender_leave_before_the_name_is_cut() {
        let wide = columns(900.0, false);
        assert!(wide.caption.is_some() && wide.sender.is_some());
        let medium = columns(560.0, false);
        assert!(medium.caption.is_none() && medium.sender.is_some());
        let narrow = columns(330.0, false);
        assert!(narrow.caption.is_none() && narrow.sender.is_none());
        // The name's column never shrinks as the others go.
        assert!(medium.main.1 - medium.main.0 >= 220.0);
        assert!(narrow.main.1 - narrow.main.0 >= 200.0);
    }

    #[test]
    fn columns_do_not_overlap_and_end_at_the_buttons() {
        for width in [330.0, 560.0, 900.0] {
            for selecting in [false, true] {
                let cols = columns(width, selecting);
                let mut edge = 0.0;
                for (a, b) in [cols.check, Some(cols.main), cols.caption, cols.sender]
                    .into_iter()
                    .flatten()
                {
                    assert!(a >= edge - 0.01, "{a} < {edge} at {width}");
                    edge = b;
                }
                assert!(cols.actions.0 >= edge - 0.01);
                assert_eq!(cols.actions.1, width);
            }
        }
    }

    /// Runs `body` with a painter that has the app's fonts.
    fn with_painter(body: impl FnOnce(&egui::Painter)) {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let mut body = Some(body);
        // Fonts are installed at the start of the first pass.
        for pass in 0..2 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                if pass == 1
                    && let Some(body) = body.take()
                {
                    body(ui.painter());
                }
            });
            output.textures_delta.clear();
        }
    }

    #[test]
    fn link_cell_text_stays_inside_the_cell_in_two_lines() {
        let long_title = "Fulano no Instagram: uma legenda muito comprida que não cabe \
            em nenhuma célula de tabela, nem larga nem estreita, e ainda segue"
            .repeat(2);
        let long_url = format!(
            "https://www.instagram.com/p/{}/?utm_source=ig_web",
            "a1B2".repeat(40)
        );
        let (first, second) = link_lines(&long_url, Some(&long_title));
        assert_eq!(first, long_title);
        let LinkSecond::Domain(domain) = second else {
            panic!("a web link has a domain")
        };
        assert_eq!(domain, "instagram.com");
        for width in [60.0, 140.0, 260.0, 520.0] {
            let cell = Rect::from_min_size(pos2(100.0, 0.0), vec2(width, ROW_H));
            with_painter(|painter| {
                let galleys = [
                    layout_line(painter, &first, theme::medium(14.0), Color32::WHITE, width),
                    layout_line(
                        painter,
                        &long_url,
                        theme::medium(14.0),
                        Color32::WHITE,
                        width,
                    ),
                    layout_line(
                        painter,
                        &domain,
                        theme::regular(13.0),
                        Color32::WHITE,
                        width,
                    ),
                ];
                for g in &galleys {
                    assert_eq!(g.rows.len(), 1, "one row at {width}");
                    assert!(g.size().x <= width + 0.5, "{} > {width}", g.size().x);
                }
                // Two lines, centred: both tops and bottoms inside the cell.
                let heights = [galleys[0].size().y, galleys[2].size().y];
                let tops = cell_tops(cell, &heights);
                assert_eq!(tops.len(), 2);
                assert!(tops[0] >= cell.top());
                assert!(tops[1] >= tops[0] + heights[0]);
                assert!(tops[1] + heights[1] <= cell.bottom());
                // Centred: the same room above the first and below the last.
                let above = tops[0] - cell.top();
                let below = cell.bottom() - (tops[1] + heights[1]);
                assert!((above - below).abs() < 0.01);
            });
        }
    }

    #[test]
    fn a_phone_link_shows_the_number_once() {
        let (first, second) = link_lines("tel:+5511999990000", None);
        assert_eq!(first, "+5511999990000");
        assert_eq!(second, LinkSecond::Phone);
        // A preview title does not bring it back a second time.
        let (first, second) = link_lines("TEL:+5511999990000", Some("tel:+5511999990000"));
        assert_eq!(first, "+5511999990000");
        assert_eq!(second, LinkSecond::Phone);
    }

    #[test]
    fn a_link_without_a_title_shows_the_address_then_the_domain() {
        let (first, second) = link_lines("https://www.example.com/a/b", None);
        assert_eq!(first, "https://www.example.com/a/b");
        assert_eq!(second, LinkSecond::Domain("example.com".into()));
        let (first, _) = link_lines("https://example.com", Some("  "));
        assert_eq!(first, "https://example.com");
    }

    #[test]
    fn periods_group_by_distance_from_today() {
        assert_eq!(bucket(0), 0);
        assert_eq!(bucket(1), 1);
        assert_eq!(bucket(5), 2);
        assert_eq!(bucket(9), 3);
        assert_eq!(bucket(40), 4);
    }

    #[test]
    fn selecting_links_copies_one_address_per_line() {
        let link = |url: &str| Entry {
            kind: Kind::Link {
                title: None,
                caption: None,
            },
            label: url.into(),
            from_me: false,
            author: String::new(),
            author_id: String::new(),
            timestamp: 0,
            origin: None,
            thumb: None,
            path: None,
            hue: 0.0,
        };
        let (a, b) = (link("https://example.com/a"), link("https://example.com/b"));
        let Some(Action::CopyText(text)) = copy_selection(&[&a, &b]) else {
            panic!("copies text");
        };
        assert_eq!(text, "https://example.com/a\nhttps://example.com/b");
    }
}
