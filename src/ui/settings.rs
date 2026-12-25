//! The settings page.

use std::borrow::Cow;

use egui::{Align, Color32, Layout, Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::calls::DeviceKind;
use crate::i18n::Locale;
use crate::model::{Action, Dialog, Page};
use crate::privacy::{PrivacyChoice, PrivacyKind};
use crate::settings::{Settings, ThemeChoice};
use crate::theme::{self, Icon, Palette};

use super::widgets::{self, RowPlace, ThemeThumb};

/// The settings search field, which Ctrl+F focuses on this page.
pub const SEARCH_ID: &str = "settings-search";

/// A settings string with its English source, so the search finds a
/// translated setting by either wording.
#[derive(Clone, Debug, Default)]
struct Text {
    shown: Cow<'static, str>,
    source: Cow<'static, str>,
}

impl From<&'static str> for Text {
    fn from(text: &'static str) -> Self {
        Self {
            shown: text.into(),
            source: text.into(),
        }
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self {
            source: text.clone().into(),
            shown: text.into(),
        }
    }
}

/// Translates a settings string and keeps its English source for the search.
fn translated(locale: Locale, source: &'static str) -> Text {
    Text {
        shown: crate::i18n::gettext(locale, source),
        source: source.into(),
    }
}

/// The words a settings row is found by: its title and description, and for
/// rows that draw themselves, the labels of what they contain.
#[derive(Debug, Default)]
struct Row {
    title: Text,
    description: Text,
    keywords: Vec<Text>,
    /// The group of its section the row sits in.
    group: usize,
    /// The icon in the row's leading column.
    icon: Option<Icon>,
}

/// The leading icon of a settings row, by its English title. Rows that
/// draw themselves (blocks) have none. Icoonia icons first; the few
/// fastframe ones stand in where Icoonia has nothing close.
fn row_icon(source: &str) -> Option<Icon> {
    Some(match source {
        // Appearance
        "Font" => Icon::FileText,
        "Language" => Icon::MessageCircle,
        "Wallpaper" => Icon::Image,
        "Zoom" => Icon::Maximize,
        "Custom title bar" => Icon::PanelLeft,
        "Open themes folder" => Icon::Palette,
        "How to make a theme" => Icon::Lightbulb,
        // Chats
        "Enter sends" => Icon::Send,
        "Download files automatically" => Icon::Download,
        "Maps and address search" => Icon::MapPin,
        "Fetch older history" => Icon::Clock,
        "Pause other media while recording or playing" => Icon::Pause,
        "Keep chats archived" => Icon::Archive,
        // An eye: what others delete stays visible. A bin would read as
        // "this deletes something".
        "Keep deleted messages" => Icon::Eye,
        "Sync lists with WhatsApp" => Icon::ListChecks,
        "Locked chats code" => Icon::Key,
        // Notifications
        "Desktop notifications" => Icon::Bell,
        "Show message content in notifications" => Icon::MessageCircle,
        "Limit repeat notifications" => Icon::BellOff,
        "Message sound" => Icon::Music,
        "Play sounds for group messages" => Icon::Users,
        "Mention sound" => Icon::User,
        // Audio and video
        "Microphone" => Icon::Mic,
        "Speaker" => Icon::Volume2,
        "Camera" => Icon::Video,
        // Privacy
        "Last seen" => Icon::Clock,
        "Online" => Icon::CircleDashed,
        "Profile photo" => Icon::Camera,
        "About" => Icon::Contact,
        "Read receipts" => Icon::CheckCheck,
        "Send read receipts" => Icon::Eye,
        "Show when you are typing" => Icon::Keyboard,
        "Groups" => Icon::Users,
        "Calls" => Icon::Phone,
        "App lock" => Icon::Shield,
        "Lock after" => Icon::Timer,
        "Turn off…" => Icon::ShieldOff,
        "Change password…" => Icon::Key,
        "Blocked contacts" => Icon::Ban,
        // System
        "Show in the menu bar" => Icon::Monitor,
        "Keep running when the window closes" => Icon::Minimize,
        "Start at login" => Icon::Play,
        "Check for updates" => Icon::Refresh,
        "Proxy" => Icon::Link,
        "GIPHY API key" => Icon::Gif,
        // Account
        "Edit your name and About" => Icon::Pencil,
        "Add account" => Icon::UserPlus,
        "Remove this account" => Icon::UserMinus,
        "Unlink this computer" => Icon::LogOut,
        // Storage and files
        "Message archive" => Icon::Archive,
        "Downloads" => Icon::Download,
        "Open download folder" => Icon::Inbox,
        "Restore default folder" => Icon::RotateLeft,
        "Log" => Icon::FileText,
        // Help and about
        "Keyboard shortcuts" => Icon::Keyboard,
        "Source code" => Icon::Link,
        _ => return None,
    })
}

/// The settings search, folded like chat search so case and accents do not
/// matter.
struct Filter {
    needle: String,
}

impl Filter {
    fn new(query: &str) -> Self {
        Self {
            needle: crate::util::search_key(query.trim()),
        }
    }

    fn is_empty(&self) -> bool {
        self.needle.is_empty()
    }

    fn finds(&self, text: &Text) -> bool {
        crate::util::search_key(&text.shown).contains(&self.needle)
            || crate::util::search_key(&text.source).contains(&self.needle)
    }

    /// Whether a row shows. A match on the section title keeps the whole
    /// section, as a match on the row keeps the row.
    fn shows(&self, section: &Text, row: &Row) -> bool {
        self.is_empty()
            || self.finds(section)
            || self.finds(&row.title)
            || self.finds(&row.description)
            || row.keywords.iter().any(|keyword| self.finds(keyword))
    }
}

type Draw = Box<dyn FnOnce(&mut egui::Ui, &mut App)>;
/// What a switch row does with its new state.
type SetSwitch = Box<dyn FnOnce(bool, &mut App)>;
/// What a choice row does with the option picked.
type Pick = Box<dyn FnOnce(usize, &mut App)>;

enum Control {
    /// The control beside a titled row.
    Row(Draw),
    /// A switch bound to a setting.
    Toggle(fn(&mut Settings) -> &mut bool),
    /// A switch bound to the active WhatsApp account.
    AccountToggle(fn(&mut crate::settings::AccountSettings) -> &mut bool),
    /// A switch whose change goes through an action.
    Switch { on: bool, set: SetSwitch },
    /// A setting picked from a menu that the row opens, with anything
    /// `extra` draws beside the current choice.
    Choice {
        selected: String,
        options: Vec<(String, bool)>,
        /// Rows after the options that do something rather than pick one,
        /// after a divider; `pick` gets them after the options' indexes.
        actions: Vec<String>,
        enabled: bool,
        pick: Pick,
        extra: Option<Draw>,
    },
    /// A row that opens a page, a dialog, a form or a folder.
    Nav {
        value: String,
        icon: Option<Icon>,
        danger: bool,
        open: Box<dyn FnOnce(&mut App)>,
    },
    /// Something that lays itself out, like the account card.
    Block(Draw),
}

/// A titled page of settings in groups, drawn only when the search leaves
/// a row in it.
struct Section {
    title: Text,
    /// The header of each group; rows join the last group opened.
    headers: Vec<Option<Text>>,
    /// The note under each group's card.
    notes: Vec<Option<Text>>,
    entries: Vec<(Row, Control)>,
}

impl Section {
    fn new(title: Text) -> Self {
        Self {
            title,
            headers: vec![None],
            notes: vec![None],
            entries: Vec::new(),
        }
    }

    /// Starts a new group, which the rows added next join.
    fn group(&mut self, header: Option<Text>) {
        self.headers.push(header);
        self.notes.push(None);
    }

    /// Sets the note under the current group, found by the search as the
    /// rows already in the group are. Called after those rows.
    fn note(&mut self, note: impl Into<Text>) {
        let note = note.into();
        let group = self.headers.len() - 1;
        for (row, _) in self
            .entries
            .iter_mut()
            .filter(|(row, _)| row.group == group)
        {
            row.keywords.push(note.clone());
        }
        self.notes[group] = Some(note);
    }

    fn push(&mut self, title: Text, description: Text, keywords: Vec<Text>, control: Control) {
        let row = Row {
            icon: row_icon(&title.source),
            title,
            description,
            keywords,
            group: self.headers.len() - 1,
        };
        self.entries.push((row, control));
    }

    fn row(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        control: impl FnOnce(&mut egui::Ui, &mut App) + 'static,
    ) {
        self.push(
            title.into(),
            description.into(),
            Vec::new(),
            Control::Row(Box::new(control)),
        );
    }

    fn toggle(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        field: fn(&mut Settings) -> &mut bool,
    ) {
        self.push(
            title.into(),
            description.into(),
            Vec::new(),
            Control::Toggle(field),
        );
    }

    fn account_toggle(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        field: fn(&mut crate::settings::AccountSettings) -> &mut bool,
    ) {
        self.push(
            title.into(),
            description.into(),
            Vec::new(),
            Control::AccountToggle(field),
        );
    }

    fn switch(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        on: bool,
        set: impl FnOnce(bool, &mut App) + 'static,
    ) {
        let set = Box::new(set);
        self.push(
            title.into(),
            description.into(),
            Vec::new(),
            Control::Switch { on, set },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn choice(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        selected: impl Into<String>,
        options: Vec<(String, bool)>,
        enabled: bool,
        pick: impl FnOnce(usize, &mut App) + 'static,
        extra: Option<Draw>,
    ) {
        self.choice_with_actions(
            title,
            description,
            selected,
            options,
            Vec::new(),
            enabled,
            pick,
            extra,
        );
    }

    /// [`Self::choice`] whose menu ends, after a divider, in `actions`:
    /// `pick` gets the first one as `options.len()`.
    #[allow(clippy::too_many_arguments)]
    fn choice_with_actions(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        selected: impl Into<String>,
        options: Vec<(String, bool)>,
        actions: Vec<String>,
        enabled: bool,
        pick: impl FnOnce(usize, &mut App) + 'static,
        extra: Option<Draw>,
    ) {
        let control = Control::Choice {
            selected: selected.into(),
            options,
            actions,
            enabled,
            pick: Box::new(pick),
            extra,
        };
        self.push(title.into(), description.into(), Vec::new(), control);
    }

    fn nav(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        value: impl Into<String>,
        icon: Option<Icon>,
        open: impl FnOnce(&mut App) + 'static,
    ) {
        let control = Control::Nav {
            value: value.into(),
            icon,
            danger: false,
            open: Box::new(open),
        };
        self.push(title.into(), description.into(), Vec::new(), control);
    }

    /// A row that ends something, said in the danger colour.
    fn danger(&mut self, title: impl Into<Text>, open: impl FnOnce(&mut App) + 'static) {
        let control = Control::Nav {
            value: String::new(),
            icon: None,
            danger: true,
            open: Box::new(open),
        };
        self.push(title.into(), Text::default(), Vec::new(), control);
    }

    fn block(&mut self, keywords: Vec<Text>, draw: impl FnOnce(&mut egui::Ui, &mut App) + 'static) {
        self.push(
            Text::default(),
            Text::default(),
            keywords,
            Control::Block(Box::new(draw)),
        );
    }

    /// Sets the leading icon of the row added last, for rows whose title
    /// is not fixed (an account's name, an update's version).
    fn lead(&mut self, icon: Icon) {
        if let Some((row, _)) = self.entries.last_mut() {
            row.icon = Some(icon);
        }
    }

    /// The rows the search leaves, in order.
    fn visible(self, filter: &Filter) -> (Text, Vec<(Row, Control)>) {
        let entries = self
            .entries
            .into_iter()
            .filter(|(row, _)| filter.shows(&self.title, row))
            .collect();
        (self.title, entries)
    }

    /// Draws the section, returning whether anything in it matched.
    fn show(self, ui: &mut egui::Ui, app: &mut App, filter: &Filter) -> bool {
        let headers = self.headers.clone();
        let notes = self.notes.clone();
        let (title, entries) = self.visible(filter);
        if entries.is_empty() {
            return false;
        }
        let palette = app.palette;
        // A page that has its own heading passes an empty title.
        if !title.shown.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(theme::GROUP_PAD_X);
                widgets::rich_text(ui, &title.shown, theme::semibold(20.0), palette.text);
            });
            ui.add_space(16.0);
        }
        let mut entries = entries.into_iter().peekable();
        while let Some(first) = entries.next() {
            let group = first.0.group;
            let mut rows = vec![first];
            while let Some(next) = entries.next_if(|(row, _)| row.group == group) {
                rows.push(next);
            }
            let header = headers.get(group).cloned().flatten();
            let note = notes.get(group).cloned().flatten();
            let count = rows.len();
            widgets::settings_group(
                ui,
                &palette,
                header.as_ref().map(|header| header.shown.as_ref()),
                note.as_ref().map(|note| note.shown.as_ref()),
                |ui| {
                    for (index, (row, control)) in rows.into_iter().enumerate() {
                        if index > 0 {
                            widgets::group_divider(ui, &palette);
                        }
                        show_entry(ui, app, RowPlace::at(index, count), &row, control);
                    }
                },
            );
        }
        true
    }
}

/// Draws one row of a group with its control.
fn show_entry(ui: &mut egui::Ui, app: &mut App, place: RowPlace, row: &Row, control: Control) {
    let palette = app.palette;
    let title = row.title.shown.as_ref();
    let description = row.description.shown.as_ref();
    match control {
        Control::Row(draw) => {
            widgets::settings_row(
                ui,
                &palette,
                place,
                title,
                description,
                row.icon,
                false,
                |ui, _| {
                    draw(ui, app);
                },
            );
        }
        Control::Toggle(field) => {
            let mut on = *field(&mut app.settings);
            if widgets::toggle_row(ui, &palette, place, title, description, row.icon, &mut on) {
                *field(&mut app.settings) = on;
                app.actions.push(Action::SettingsChanged);
            }
        }
        Control::AccountToggle(field) => {
            let mut on = *field(&mut app.account_mut().settings);
            if widgets::toggle_row(ui, &palette, place, title, description, row.icon, &mut on) {
                *field(&mut app.account_mut().settings) = on;
                app.account_mut().mark_settings_dirty();
            }
        }
        Control::Switch { mut on, set } => {
            if widgets::toggle_row(ui, &palette, place, title, description, row.icon, &mut on) {
                set(on, app);
            }
        }
        Control::Choice {
            selected,
            options,
            actions,
            enabled,
            pick,
            extra,
        } => {
            let picked = ui
                .add_enabled_ui(enabled, |ui| {
                    widgets::choice_row(
                        ui,
                        &palette,
                        place,
                        title,
                        description,
                        row.icon,
                        &selected,
                        &options,
                        &actions,
                        |ui| {
                            if let Some(extra) = extra {
                                extra(ui, app);
                            }
                        },
                    )
                })
                .inner;
            match picked {
                Some(widgets::DropdownPick::Option(index)) => pick(index, app),
                Some(widgets::DropdownPick::Action(index)) => pick(options.len() + index, app),
                None => {}
            }
        }
        Control::Nav {
            value,
            icon,
            danger,
            open,
        } => {
            if widgets::nav_row(
                ui,
                &palette,
                place,
                title,
                description,
                row.icon,
                &value,
                icon,
                danger,
            ) {
                open(app);
            }
        }
        Control::Block(draw) => widgets::group_block(ui, |ui| draw(ui, app)),
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    super::banner(app, ui);
    if super::settings_list::applies(ui.ctx()) {
        showcase_page(app, ui);
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    // The caption buttons ZapFast draws, beside the column's title row when
    // it reaches the top-right corner, or above it when the window is narrow.
    // Measured where the row stands unscrolled, so scrolling moves it away.
    let page = ui.max_rect();
    let column_width = (page.width() - 2.0 * SIDE_MARGIN).clamp(0.0, COLUMN_WIDTH);
    let room = super::caption_room(
        ui.ctx(),
        Rect::from_min_size(
            pos2(
                page.center().x - column_width / 2.0,
                page.top() + TOP_MARGIN,
            ),
            vec2(column_width, 32.0),
        ),
        TITLE_MIN_CONTENT,
    );
    egui::ScrollArea::vertical()
        .id_salt("settings")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // The column keeps a readable width and sits in the middle of a
            // wide window instead of leaving the space on its right empty.
            let full = ui.available_width();
            let width = (full - 2.0 * SIDE_MARGIN).clamp(0.0, COLUMN_WIDTH);
            let column = Rect::from_min_size(
                ui.cursor().min + vec2((full - width) / 2.0, TOP_MARGIN),
                vec2(width, ui.available_height()),
            );
            ui.ctx()
                .data_mut(|data| data.insert_temp(column_id(), column.x_range()));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(column)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_width(width);
                    ui.add_space(room.top);
                    ui.horizontal(|ui| {
                        ui.add_space(room.left);
                        if theme::icon_button(
                            ui,
                            Icon::ArrowLeft,
                            20.0,
                            palette.secondary,
                            palette.text,
                            crate::i18n::gettext(app.locale, "Back (Esc)").as_ref(),
                        )
                        .clicked()
                        {
                            app.actions.push(Action::Open(Page::Chats));
                        }
                        theme::text(
                            ui,
                            crate::i18n::gettext(locale, "Settings"),
                            theme::bold(24.0),
                            palette.text,
                        );
                    });
                    ui.add_space(16.0);
                    if app.app_lock.page && app.settings_search.trim().is_empty() {
                        app_lock_page(ui, app);
                        return;
                    }
                    search(app, ui);
                    ui.add_space(6.0);
                    let filter = Filter::new(&app.settings_search);
                    let mut found = false;
                    for section in sections(app) {
                        found |= section.show(ui, app, &filter);
                    }
                    if !found {
                        ui.add_space(24.0);
                        theme::paragraph(
                            ui,
                            crate::i18n::gettext(locale, "No settings match “{query}”.")
                                .replace("{query}", app.settings_search.trim()),
                            theme::regular(14.0),
                            palette.secondary,
                        );
                    }
                },
            );
            ui.add_space(TOP_MARGIN);
        });
}

/// The index of a category's card in [`sections`].
fn section_index(category: super::settings_list::Category) -> usize {
    use super::settings_list::Category;
    match category {
        Category::Appearance => 0,
        Category::Chats => 1,
        Category::Notifications => 2,
        Category::Devices => 3,
        Category::Privacy => 4,
        Category::System => 5,
        Category::Account => 6,
        Category::Storage => 7,
        // Searching from the shortcuts' row shows every match from the top.
        Category::Shortcuts => 0,
        Category::Help => 8,
    }
}

/// The showcase's pane beside the settings list: the placeholder until a
/// category is picked, that category's page, or, while the search has
/// text, every setting it finds.
fn showcase_page(app: &mut App, ui: &mut egui::Ui) {
    use super::settings_list::Category;
    let palette = app.palette;
    let locale = app.locale;
    let searching = !app.settings_search.trim().is_empty();
    let category = match app.settings_category {
        // Keyboard shortcuts open as a dialog, not a page: no card here
        // belongs to them, so the pane keeps its placeholder.
        Some(Category::Shortcuts) if !searching => {
            super::settings_list::placeholder(app, ui);
            return;
        }
        Some(category) => category,
        None if searching => Category::Account,
        None => {
            super::settings_list::placeholder(app, ui);
            return;
        }
    };
    let index = section_index(category);
    egui::ScrollArea::vertical()
        .id_salt("settings")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let full = ui.available_width();
            let width = (full - 2.0 * SIDE_MARGIN).clamp(0.0, COLUMN_WIDTH);
            let column = Rect::from_min_size(
                ui.cursor().min + vec2((full - width) / 2.0, TOP_MARGIN),
                vec2(width, ui.available_height()),
            );
            ui.ctx()
                .data_mut(|data| data.insert_temp(column_id(), column.x_range()));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(column)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_width(width);
                    if app.app_lock.page && !searching {
                        app_lock_page(ui, app);
                        return;
                    }
                    let filter = Filter::new(&app.settings_search);
                    let mut found = false;
                    for (at, section) in sections(app).into_iter().enumerate() {
                        if searching || at == index {
                            found |= section.show(ui, app, &filter);
                        }
                    }
                    if !found {
                        ui.add_space(24.0);
                        theme::paragraph(
                            ui,
                            crate::i18n::gettext(locale, "No settings match “{query}”.")
                                .replace("{query}", app.settings_search.trim()),
                            theme::regular(14.0),
                            palette.secondary,
                        );
                    }
                },
            );
            ui.add_space(TOP_MARGIN);
        });
}

/// Widest the settings column grows.
const COLUMN_WIDTH: f32 = 640.0;
/// Least space beside the settings column.
const SIDE_MARGIN: f32 = 32.0;
/// Space above and below the settings column.
const TOP_MARGIN: f32 = 24.0;
/// What the title row needs beside the caption buttons ZapFast draws: Back
/// and the title.
const TITLE_MIN_CONTENT: f32 = 220.0;

/// Where the settings column was laid out, for layout tests.
pub fn column_id() -> egui::Id {
    egui::Id::unique("settings-column")
}

/// The search field above the settings. Ctrl+F focuses it.
pub(super) fn search(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let mut text = app.settings_search.clone();
    let response = widgets::search_field(
        ui,
        app.locale,
        &palette,
        egui::Id::unique(SEARCH_ID),
        &mut text,
        &crate::i18n::gettext(app.locale, "Search settings"),
        ui.available_width(),
    );
    if text != app.settings_search {
        app.actions.push(Action::SearchSettings(text));
    }
    if app.focus_settings_search {
        app.focus_settings_search = false;
        response.request_focus();
        response.scroll_to_me(Some(Align::Min));
    }
}

/// What the Theme row says: the themes' status or the Omarchy line, then,
/// with several accounts linked, that each keeps its own theme.
fn theme_detail(
    locale: Locale,
    status: Option<fastframe_theme::Status>,
    omarchy: bool,
    accounts: usize,
) -> Text {
    let detail = if let Some(status) = status {
        theme_status(locale, status)
    } else if omarchy {
        translated(locale, "Follow system uses your Omarchy colours.")
    } else {
        Text::default()
    };
    if accounts < 2 {
        return detail;
    }
    // Said after whatever else the row says, never instead of it.
    let note = translated(locale, "Each account keeps its own theme.");
    let join = |first: &str, note: &str| {
        if first.is_empty() {
            note.to_owned()
        } else {
            format!("{first} {note}")
        }
    };
    Text {
        shown: join(&detail.shown, &note.shown).into(),
        source: join(&detail.source, &note.source).into(),
    }
}

/// What the theme setting says under it while the catalogue loads or when
/// something went wrong. Each message is asked for by itself, so every
/// language can say it its own way, and through `translated`, so that the
/// search keeps its English words.
fn theme_status(locale: Locale, status: fastframe_theme::Status) -> Text {
    use fastframe_theme::{Problem, Status};
    match status {
        Status::Loading => translated(locale, "Loading local themes…"),
        Status::SelectedUnavailable => translated(
            locale,
            "The selected theme is not available. The last one stays in use. See the log.",
        ),
        Status::Problem(Problem::Unreadable) => {
            translated(locale, "The themes folder could not be read. See the log.")
        }
        Status::Problem(Problem::TooManyEntries) => translated(
            locale,
            "The themes folder has more than 512 files. Remove some to list your themes.",
        ),
        Status::Problem(Problem::TooManyThemes) => translated(
            locale,
            "Only 128 themes can be listed. Remove some files to see the rest.",
        ),
        Status::Problem(Problem::OmarchyUnreadable) => translated(
            locale,
            "The Omarchy colours could not be loaded. The last ones stay in use. See the log.",
        ),
        Status::Problem(Problem::LoaderFailed | _) => translated(
            locale,
            "Custom themes could not be loaded. Run zapfast reload-themes to try again.",
        ),
    }
}

/// Every settings section, in page order, with the rows this setup offers.
fn sections(app: &App) -> Vec<Section> {
    use crate::i18n::gettext;
    let locale = app.locale;
    let palette = app.palette;

    let mut appearance = Section::new(translated(locale, "Appearance"));
    let status = app
        .custom_themes
        .status(app.settings.custom_theme.as_deref());
    let detail = theme_detail(
        locale,
        status,
        app.custom_themes.follows_omarchy(),
        app.accounts.len(),
    );
    // Three cards: System, Light and Dark. Messages and the custom themes
    // stay in the settings file but are no longer offered here.
    let follows = app
        .settings
        .custom_theme
        .is_none()
        .then_some(app.settings.theme);
    let cards = [
        (
            ThemeChoice::System,
            ThemeThumb::Split,
            gettext(locale, "System"),
        ),
        (
            ThemeChoice::Light,
            ThemeThumb::Light,
            ThemeChoice::Light.said(locale),
        ),
        (
            ThemeChoice::Dark,
            ThemeThumb::Dark,
            ThemeChoice::Dark.said(locale),
        ),
    ];
    let title = translated(locale, "Theme");
    // The group's header names it, so the cards sit right under it.
    appearance.group(Some(title.clone()));
    let shown_detail = detail.shown.clone().into_owned();
    appearance.block(
        vec![
            title,
            detail,
            translated(locale, "System"),
            translated(locale, "Light"),
            translated(locale, "Dark"),
        ],
        move |ui, app| {
            let options: Vec<(&str, ThemeThumb, bool)> = cards
                .iter()
                .map(|(choice, thumb, name)| (name.as_ref(), *thumb, follows == Some(*choice)))
                .collect();
            if let Some(index) = widgets::theme_cards(ui, &palette, &options) {
                app.actions.push(Action::SetTheme(cards[index].0));
            }
            if !shown_detail.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(shown_detail)
                        .font(theme::regular(14.0))
                        .color(palette.secondary),
                );
            }
        },
    );
    let wallpaper = super::wallpaper::summary(app);
    appearance.nav(
        translated(locale, "Wallpaper"),
        translated(locale, "The background behind your chats."),
        wallpaper,
        Some(Icon::ChevronRight),
        |app| {
            app.actions
                .push(Action::SetWallpaperView(super::wallpaper::View::Theme));
            app.actions.push(Action::Open(Page::Wallpaper));
        },
    );
    appearance.nav(
        translated(locale, "Open themes folder"),
        "",
        "",
        Some(Icon::ExternalLink),
        |app| app.actions.push(Action::OpenThemesFolder),
    );
    appearance.nav(
        translated(locale, "How to make a theme"),
        "",
        "",
        Some(Icon::ExternalLink),
        |app| app.actions.push(Action::OpenUrl(THEMES_GUIDE.to_owned())),
    );
    appearance.group(Some(translated(locale, "Text and language")));
    {
        use crate::settings::FontChoice;
        // "Inter" is a name; "System" is a word.
        let label = |choice: FontChoice| match choice {
            FontChoice::System => gettext(locale, "System").into_owned(),
            FontChoice::Inter => choice.label().to_owned(),
        };
        let fonts = FontChoice::ALL
            .iter()
            .map(|&choice| (label(choice), app.settings.font == choice))
            .collect();
        let actions = FontChoice::ALL
            .iter()
            .map(|&choice| Action::SetFont(choice))
            .collect();
        appearance.choice(
            translated(locale, "Font"),
            translated(
                locale,
                "System uses your desktop's font. Inter looks the same everywhere.",
            ),
            label(app.settings.font),
            fonts,
            true,
            push_picked(actions),
            None,
        );
    }
    {
        let selected = app.settings.interface_language;
        let auto = gettext(locale, "Auto").into_owned();
        let mut languages = vec![(auto.clone(), selected.is_none())];
        let mut actions = vec![Action::SetInterfaceLanguage(None)];
        // Auto first, then each language by its own name, A to Z; the names
        // in other scripts (Cyrillic, Chinese) follow the Latin ones.
        let mut sorted = Locale::ALL;
        sorted.sort_by_key(|language| language.label().to_lowercase());
        for language in sorted {
            languages.push((language.label().to_owned(), selected == Some(language)));
            actions.push(Action::SetInterfaceLanguage(Some(language)));
        }
        let shown = selected.map_or(auto, |language| language.label().to_owned());
        appearance.choice(
            translated(locale, "Language"),
            "",
            shown,
            languages,
            true,
            push_picked(actions),
            None,
        );
    }
    appearance.row(
        translated(locale, "Zoom"),
        keyed(translated(
            locale,
            "Ctrl+Plus and Ctrl+Minus work anywhere, and Ctrl+0 resets it.",
        )),
        move |ui, app| {
            if theme::icon_button(
                ui,
                Icon::Plus,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(app.locale, "Larger"),
            )
            .clicked()
            {
                app.actions.push(Action::ZoomBy(0.1));
            }
            theme::text(
                ui,
                format!("{:.0}%", app.settings.zoom * 100.0),
                theme::medium(14.0),
                palette.text,
            );
            if theme::icon_button(
                ui,
                Icon::Minus,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(app.locale, "Smaller"),
            )
            .clicked()
            {
                app.actions.push(Action::ZoomBy(-0.1));
            }
        },
    );
    // macOS keeps its own traffic lights over ZapFast's headers.
    if cfg!(any(windows, target_os = "linux")) {
        appearance.group(Some(translated(locale, "Window")));
        appearance.switch(
            translated(locale, "Custom title bar"),
            translated(locale, "Uses ZapFast's own title bar and window buttons."),
            app.settings.custom_titlebar,
            |on, app| app.actions.push(Action::SetCustomTitlebar(on)),
        );
    }

    let mut chats = Section::new(translated(locale, "Chats"));
    chats.toggle(
        translated(locale, "Enter sends"),
        keyed(translated(locale, "When off, Ctrl+Enter sends.")),
        |settings| &mut settings.enter_sends,
    );
    chats.account_toggle(
        translated(locale, "Download files automatically"),
        translated(
            locale,
            "Files up to 64 MiB download as they come into view.",
        ),
        |settings| &mut settings.auto_download,
    );
    chats.toggle(
        translated(locale, "Maps and address search"),
        translated(
            locale,
            "Places you search or view are sent to Photon and OpenStreetMap.",
        ),
        |settings| &mut settings.show_maps,
    );
    chats.account_toggle(
        translated(locale, "Fetch older history"),
        translated(
            locale,
            "Gets older messages from your phone for the open, pinned and recent chats.",
        ),
        |settings| &mut settings.history_prefetch,
    );
    // macOS has no public API to pause other apps' media.
    if crate::media_pause::SUPPORTED {
        chats.toggle(
            translated(locale, "Pause other media while recording or playing"),
            translated(locale, "Music and videos in other apps resume afterwards."),
            |settings| &mut settings.pause_other_media,
        );
    }
    chats.switch(
        translated(locale, "Keep chats archived"),
        translated(
            locale,
            "When off, a new message brings an archived chat back to the list.",
        ),
        app.settings.keep_chats_archived,
        |keep, app| app.actions.push(Action::SetKeepChatsArchived(keep)),
    );
    chats.switch(
        translated(locale, "Keep deleted messages"),
        translated(
            locale,
            "What others delete stays here, with a mark only you see.",
        ),
        app.settings.keep_deleted_messages,
        |keep, app| app.actions.push(Action::SetKeepDeletedMessages(keep)),
    );
    chats.group(None);
    chats.row(
        translated(locale, "Sync lists with WhatsApp"),
        translated(locale, "Keeps your lists the same here and on your phone."),
        move |ui, app| {
            let mut sync = app.settings.sync_whatsapp_lists;
            let response = widgets::switch(ui, &mut sync);
            theme::reveal_focus(&response);
            let label = crate::i18n::gettext(app.locale, "Sync lists with WhatsApp");
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::CheckBox,
                    ui.is_enabled(),
                    sync,
                    label.as_ref(),
                )
            });
            if response.changed() {
                app.actions.push(Action::SetSyncWhatsAppLists(sync));
            }
        },
    );
    chats.row(
        translated(locale, "Locked chats code"),
        translated(
            locale,
            "Opens your locked chats here. It hides them but does not encrypt them.",
        ),
        move |ui, app| {
            // The buffer lives in egui memory: the hash is the only
            // stored form, so there is nothing to read it back from.
            let code_id = egui::Id::unique("settings-chat-lock-code");
            let mut code: String = ui.data_mut(|data| data.get_temp(code_id).unwrap_or_default());
            if app.settings.chat_lock_code_hash.is_some()
                && theme::soft_button(ui, &palette, None, &gettext(app.locale, "Clear"), false)
                    .clicked()
            {
                code.clear();
                app.actions.push(Action::SetChatLockCode(None));
            }
            let response = row_field(
                ui,
                &palette,
                egui::TextEdit::singleline(&mut code)
                    .desired_width(FIELD_WIDTH.min(ui.available_width()))
                    .hint_text(gettext(app.locale, "Secret code"))
                    .password(true),
            );
            if response.changed() {
                let trimmed = code.trim().to_owned();
                app.actions.push(Action::SetChatLockCode(Some(trimmed)));
            }
            ui.data_mut(|data| data.insert_temp(code_id, code));
        },
    );

    let mut notifications = Section::new(translated(locale, "Notifications"));
    notifications.account_toggle(
        translated(locale, "Desktop notifications"),
        translated(
            locale,
            "For chats you are not looking at. Muted chats stay quiet.",
        ),
        |settings| &mut settings.notifications,
    );
    if app.account().settings.notifications {
        notifications.toggle(
            translated(locale, "Show message content in notifications"),
            translated(locale, "When off, they say only “New message”."),
            |settings| &mut settings.notification_content,
        );
        {
            use crate::settings::NotificationLimit;
            let selected = app.account().settings.limit_notifications;
            let limits = NotificationLimit::ALL
                .iter()
                .map(|&limit| (limit.label(locale).into_owned(), limit == selected))
                .collect();
            notifications.choice(
                translated(locale, "Limit repeat notifications"),
                translated(
                    locale,
                    "After a notification, the chat stays quiet for 10 minutes or until you open it. Mentions and replies to you still notify.",
                ),
                selected.label(locale),
                limits,
                true,
                |index, app| {
                    if let Some(&limit) = NotificationLimit::ALL.get(index) {
                        app.account_mut().settings.limit_notifications = limit;
                        app.account_mut().mark_settings_dirty();
                    }
                },
                None,
            );
        }
        notifications.group(None);
        sound_choice(&mut notifications, app, false);
        notifications.toggle(
            translated(locale, "Play sounds for group messages"),
            translated(
                locale,
                "When off, only mentions and replies to you make a sound.",
            ),
            |settings| &mut settings.group_sounds,
        );
        sound_choice(&mut notifications, app, true);
    }

    let mut devices = Section::new(translated(locale, "Audio and video"));
    device_choice(
        &mut devices,
        app,
        DeviceKind::Microphone,
        translated(locale, "Microphone"),
        translated(locale, "For voice messages and calls."),
    );
    device_choice(
        &mut devices,
        app,
        DeviceKind::Speaker,
        translated(locale, "Speaker"),
        translated(locale, "For voice messages, videos, sounds and calls."),
    );
    device_choice(
        &mut devices,
        app,
        DeviceKind::Camera,
        translated(locale, "Camera"),
        translated(locale, "For video calls."),
    );
    devices.note(translated(
        locale,
        "A sound already playing stays on its device. A change made during a call lasts only for that call.",
    ));

    let mut privacy = Section::new(translated(locale, "Privacy"));
    // Short groups by subject, each row one line with its value and the
    // longer words in the note under the card, as iOS and WhatsApp lay out
    // their privacy pages (contratos/configuracoes.md, Privacidade).
    // The account values live on the phone: they are shown once fetched and
    // edited only while connected with a fresh snapshot.
    let editable = app.is_connected() && app.account_privacy.editable();
    let status = if app.account_privacy.fetch_failed {
        Some(gettext(
            locale,
            "Could not load your account privacy. Trying again when ZapFast reconnects.",
        ))
    } else if !app.is_connected() {
        Some(gettext(
            locale,
            "Connect to WhatsApp to change your account privacy.",
        ))
    } else if !app.account_privacy.loaded {
        Some(gettext(locale, "Loading your account privacy…"))
    } else {
        None
    };
    // Adds one account value as a row, saying whether it is an Except list.
    let privacy_row = |privacy: &mut Section, kind: PrivacyKind, description: Text| -> bool {
        let Some(current) = app.account_privacy.get(kind) else {
            return false;
        };
        let title = Text {
            shown: kind.label(locale),
            source: kind.label(Locale::English),
        };
        let choices: Vec<PrivacyChoice> = kind.choices().to_vec();
        let options = choices
            .iter()
            .map(|&choice| (choice.label(locale).into_owned(), choice == current))
            .collect();
        let enabled = editable && !app.account_privacy.pending(kind);
        privacy.choice(
            title,
            description,
            current.label(locale),
            options,
            enabled,
            move |index, app| {
                if let Some(&choice) = choices.get(index) {
                    app.actions.push(Action::SetAccountPrivacy { kind, choice });
                }
            },
            None,
        );
        current == PrivacyChoice::Except
    };
    let hint = |kind: PrivacyKind| Text {
        shown: kind.hint(locale),
        source: kind.hint(Locale::English),
    };

    privacy.group(Some(translated(locale, "Who can see")));
    if let Some(status) = status {
        privacy.block(Vec::new(), move |ui, _app| {
            widgets::rich_text(ui, &status, theme::regular(13.0), palette.secondary);
        });
    }
    let mut except = false;
    for kind in [
        PrivacyKind::LastSeen,
        PrivacyKind::Online,
        PrivacyKind::Profile,
        PrivacyKind::About,
    ] {
        except |= privacy_row(&mut privacy, kind, "".into());
    }
    // The people an Except list leaves out are chosen on the phone.
    if except {
        privacy.note(translated(locale, "Change who is excluded on your phone."));
    }

    privacy.group(Some(translated(locale, "Messages")));
    let receipts_note = if app.account_receipts_off {
        translated(locale, "Off for your account, so only groups get them.")
    } else {
        translated(locale, "Let people see when you read their messages.")
    };
    let receipts_hint = hint(PrivacyKind::ReadReceipts);
    privacy_row(
        &mut privacy,
        PrivacyKind::ReadReceipts,
        Text {
            shown: format!("{} {}", receipts_note.shown, receipts_hint.shown).into(),
            source: format!("{} {}", receipts_note.source, receipts_hint.source).into(),
        },
    );
    privacy.account_toggle(
        translated(locale, "Send read receipts"),
        translated(locale, "Only for this computer."),
        |settings| &mut settings.send_read_receipts,
    );
    privacy.account_toggle(
        translated(locale, "Show when you are typing"),
        translated(locale, "People see “typing…” while you write to them."),
        |settings| &mut settings.send_typing,
    );

    privacy.group(Some(translated(locale, "Groups and calls")));
    let groups = privacy_row(&mut privacy, PrivacyKind::GroupAdd, "".into());
    let calls = privacy_row(&mut privacy, PrivacyKind::CallAdd, "".into());
    if groups || calls {
        privacy.note(translated(locale, "Change who is excluded on your phone."));
    } else {
        privacy.note(hint(PrivacyKind::GroupAdd));
    }

    privacy.group(Some(translated(locale, "Security")));
    app_lock_rows(app, &mut privacy);
    let blocked = app
        .blocklist
        .ids
        .as_ref()
        .map(|ids| ids.len().to_string())
        .unwrap_or_default();
    privacy.nav(
        translated(locale, "Blocked contacts"),
        translated(locale, "They cannot message or call you."),
        blocked,
        Some(Icon::ChevronRight),
        |app| {
            app.actions
                .push(Action::ShowDialog(Dialog::BlockedContacts));
        },
    );
    privacy.note(translated(
        locale,
        "App lock asks for a password at start and after a while unused. It adds no encryption. If you forget the password, you must unlink this computer.",
    ));

    let mut system = Section::new(translated(locale, "System"));
    // A closed Mac app stays in the Dock, which brings its window back, so
    // on macOS the same setting decides only the menu-bar item.
    if cfg!(target_os = "macos") {
        system.toggle(
            translated(locale, "Show in the menu bar"),
            keyed(translated(
                locale,
                "Closing the window keeps ZapFast in the Dock. Quit with Ctrl+Q.",
            )),
            |settings| &mut settings.keep_running_in_background,
        );
    } else {
        system.toggle(
            translated(locale, "Keep running when the window closes"),
            keyed(translated(locale, "Quit from the tray or with Ctrl+Q.")),
            |settings| &mut settings.keep_running_in_background,
        );
    }
    if let Some(enabled) = app.start_with_system {
        system.switch(
            translated(locale, "Start at login"),
            translated(locale, "Starts in the tray, without a window."),
            enabled,
            |enabled, app| app.actions.push(Action::SetStartWithSystem(enabled)),
        );
    }
    system.toggle(
        translated(locale, "Check for updates"),
        translated(
            locale,
            "Checks GitHub once a day and sends only the app version.",
        ),
        |settings| &mut settings.check_for_updates,
    );
    system.group(None);
    let environment = app
        .settings
        .proxy
        .is_empty()
        .then(crate::proxy::for_whatsapp)
        .flatten();
    let description = match environment {
        Some(proxy) => {
            let redacted = proxy.redacted();
            let text = translated(locale, "Using {proxy} from the environment.");
            Text {
                shown: text.shown.replace("{proxy}", &redacted).into(),
                source: text.source.replace("{proxy}", &redacted).into(),
            }
        }
        None => translated(
            locale,
            "For WhatsApp, media, and updates. Empty uses ALL_PROXY or HTTPS_PROXY.",
        ),
    };
    system.row(translated(locale, "Proxy"), description, move |ui, app| {
        let id = egui::Id::unique("settings-proxy-draft");
        let mut draft = ui
            .data(|data| data.get_temp::<String>(id))
            .unwrap_or_else(|| app.settings.proxy.clone());
        let response = row_field(
            ui,
            &palette,
            egui::TextEdit::singleline(&mut draft)
                .hint_text("socks5h://127.0.0.1:9050")
                .desired_width(FIELD_WIDTH.min(ui.available_width())),
        );
        if response.lost_focus() {
            app.actions.push(Action::SetProxy(draft.clone()));
            ui.data_mut(|data| data.remove::<String>(id));
        } else if response.has_focus() {
            ui.data_mut(|data| data.insert_temp(id, draft));
        }
    });
    system.row(
        translated(locale, "GIPHY API key"),
        if crate::settings::BUILT_IN_GIPHY_KEY.is_some() {
            translated(
                locale,
                "For GIF search. Replaces the key this build includes.",
            )
        } else {
            translated(
                locale,
                "For GIF search. Get a free key at developers.giphy.com.",
            )
        },
        move |ui, app| {
            let response = row_field(
                ui,
                &palette,
                egui::TextEdit::singleline(&mut app.settings.giphy_key)
                    .desired_width(FIELD_WIDTH.min(ui.available_width())),
            );
            if response.changed() {
                app.actions.push(Action::SettingsChanged);
            }
        },
    );

    let mut account_section = Section::new(translated(locale, "Account"));
    account_section.block(
        vec![
            translated(locale, "Your name"),
            Text {
                shown: crate::i18n::pgettext(locale, "profile", "About"),
                source: "About".into(),
            },
            translated(locale, "Change profile picture"),
        ],
        profile,
    );
    if app.profile_draft.is_none() {
        let name = app.me_name.clone().unwrap_or_default();
        let about = app.me_about.clone().unwrap_or_default();
        account_section.nav(
            translated(locale, "Edit your name and About"),
            "",
            "",
            Some(Icon::ChevronRight),
            move |app| app.profile_draft = Some((name, about)),
        );
    }
    // Every linked number, the one on screen checked: picking another
    // switches to it, as the switcher under our avatar does.
    account_section.group(Some(translated(locale, "Accounts")));
    let active = app.active;
    for (index, account) in app.accounts.iter().enumerate() {
        let name = account.display_label(locale);
        let detail = if account.is_linked() {
            account
                .phone()
                .filter(|phone| *phone != name)
                .unwrap_or_default()
        } else {
            gettext(locale, "Not linked").into_owned()
        };
        let id = account.id.clone();
        let current = index == active;
        account_section.nav(
            Text {
                shown: name.clone().into(),
                source: name.into(),
            },
            Text {
                shown: detail.clone().into(),
                source: detail.into(),
            },
            "",
            current.then_some(Icon::Check),
            move |app| {
                if !current {
                    app.actions.push(Action::SwitchAccount(id));
                }
            },
        );
        account_section.lead(Icon::Contact);
    }
    account_section.nav(
        translated(locale, "Add account"),
        "",
        "",
        Some(Icon::Plus),
        |app| app.actions.push(Action::AddAccount),
    );
    account_section.group(None);
    if app.has_several_accounts() {
        let id = app.account().id.clone();
        account_section.danger(translated(locale, "Remove this account"), move |app| {
            app.actions
                .push(Action::ShowDialog(Dialog::ConfirmRemoveAccount(id)));
        });
    } else {
        account_section.danger(translated(locale, "Unlink this computer"), |app| {
            app.actions.push(Action::ShowDialog(Dialog::ConfirmUnlink));
        });
    }

    let mut files = Section::new(translated(locale, "Storage and files"));
    // The account on screen: each number keeps its own archive and media.
    let state = app.account().dirs.state.clone();
    let open_folder = gettext(locale, "Open folder").into_owned();
    files.nav(
        translated(locale, "Message archive"),
        app.account().dirs.archive_db().display().to_string(),
        open_folder,
        Some(Icon::ExternalLink),
        move |app| app.actions.push(Action::OpenFolder(state)),
    );
    let custom = app.settings.download_folder.is_some();
    let media = app
        .settings
        .download_folder
        .clone()
        .unwrap_or_else(|| app.account().dirs.media_cache_dir());
    // The downloads row says where the folder is and changes it, said as
    // only this folder changing. In a narrow window its value moves under
    // the title, as every value does, instead of covering the path.
    files.nav(
        translated(locale, "Downloads"),
        media.display().to_string(),
        gettext(locale, "Change download folder…").into_owned(),
        Some(Icon::ChevronRight),
        |app| app.actions.push(Action::PickDownloadFolder),
    );
    files.nav(
        translated(locale, "Open download folder"),
        "",
        "",
        Some(Icon::ExternalLink),
        move |app| {
            let _ = std::fs::create_dir_all(&media);
            app.actions.push(Action::OpenFolder(media));
        },
    );
    if custom {
        files.nav(
            translated(locale, "Restore default folder"),
            "",
            "",
            None,
            |app| {
                app.actions.push(Action::SetDownloadFolder(None));
            },
        );
    }
    files.group(None);
    files.block(
        vec![
            translated(locale, "Storage used"),
            translated(locale, "Media cache"),
            translated(locale, "Images"),
            translated(locale, "Videos and GIFs"),
            translated(locale, "Stickers"),
            translated(locale, "Other"),
            translated(locale, "Clear…"),
        ],
        storage_usage,
    );
    files.group(None);
    let log = app.dirs.log_file();
    files.nav(
        translated(locale, "Log"),
        log.display().to_string(),
        gettext(locale, "Open").into_owned(),
        Some(Icon::ExternalLink),
        move |app| app.actions.push(Action::OpenLog(log)),
    );

    let mut about_section = Section::new(translated(locale, "Help and about"));
    about_section.block(vec!["ZapFast".into()], about);
    if let Some(update) = &app.update {
        let label = gettext(locale, "Update to {version}").replace("{version}", &update.version);
        about_section.nav(label, "", "", Some(Icon::Download), |app| {
            app.actions.push(Action::ShowUpdate);
        });
        about_section.lead(Icon::Download);
    }
    about_section.nav(
        translated(locale, "Keyboard shortcuts"),
        "",
        "",
        Some(Icon::ChevronRight),
        |app| app.actions.push(Action::ShowDialog(Dialog::Shortcuts)),
    );
    about_section.nav(
        Text {
            shown: crate::i18n::gettext(locale, "About"),
            source: "About".into(),
        },
        "",
        "",
        Some(Icon::ChevronRight),
        |app| app.actions.push(Action::ShowDialog(Dialog::About)),
    );
    // "About" is also the privacy row for the profile text.
    about_section.lead(Icon::Info);
    about_section.nav(
        translated(locale, "Source code"),
        "",
        "",
        Some(Icon::ExternalLink),
        |app| {
            app.actions
                .push(Action::OpenUrl(env!("CARGO_PKG_REPOSITORY").to_owned()));
        },
    );
    about_section.block(Vec::new(), |ui, app| {
        if let Some(url) = widgets::credit(ui, &app.palette, app.locale) {
            app.actions.push(Action::OpenUrl(url.to_owned()));
        }
    });

    vec![
        appearance,
        chats,
        notifications,
        devices,
        privacy,
        system,
        account_section,
        files,
        about_section,
    ]
}

/// Width of a text field in a settings row.
const FIELD_WIDTH: f32 = 240.0;

/// A text field in a settings row: the design system's line field (the
/// row names it, so no floating label), [`FIELD_WIDTH`] wide at most.
fn row_field(ui: &mut egui::Ui, palette: &Palette, edit: egui::TextEdit<'_>) -> egui::Response {
    let width = FIELD_WIDTH.min(ui.available_width());
    ui.allocate_ui_with_layout(
        vec2(width, widgets::LINE_FIELD_HEIGHT),
        Layout::top_down(Align::Min),
        |ui| {
            ui.set_width(width);
            widgets::line_field(ui, palette, edit, theme::regular(14.0), 0.0, None)
        },
    )
    .inner
}

/// Widest a stacked form field in a settings page may grow.
const FORM_WIDTH: f32 = 400.0;

/// A choice that pushes the action at the picked index.
fn push_picked(actions: Vec<Action>) -> impl FnOnce(usize, &mut App) {
    move |index, app| {
        if let Some(action) = actions.into_iter().nth(index) {
            app.actions.push(action);
        }
    }
}

/// The app lock row: whether it is on, and the way into its page.
fn app_lock_rows(app: &App, privacy: &mut Section) {
    use crate::i18n::gettext;
    let locale = app.locale;
    let value = if app.settings.app_lock_hash.is_some() {
        gettext(locale, "On")
    } else {
        gettext(locale, "Off")
    };
    privacy.nav(
        translated(locale, "App lock"),
        // What the lock does is the Security group's note.
        "",
        value,
        Some(Icon::ChevronRight),
        |app| app.actions.push(Action::AppLockPage(true)),
    );
}

/// The App lock page, in place of the settings: Back and its title, a
/// large lock with what the lock does, then the password form or, with the
/// lock on and no form open, the rows that tune it.
fn app_lock_page(ui: &mut egui::Ui, app: &mut App) {
    use crate::app_lock::FormMode;
    use crate::i18n::gettext;
    let palette = app.palette;
    let locale = app.locale;
    let enabled = app.settings.app_lock_hash.is_some();
    let mode = app.app_lock.form.as_ref().map(|form| form.mode);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if theme::icon_button(
            ui,
            Icon::ArrowLeft,
            20.0,
            palette.secondary,
            palette.text,
            gettext(locale, "Back (Esc)").as_ref(),
        )
        .clicked()
        {
            app.actions.push(Action::AppLockPage(false));
        }
        widgets::rich_text(
            ui,
            &gettext(locale, "App lock"),
            theme::semibold(20.0),
            palette.text,
        );
    });
    ui.add_space(32.0);
    let title = match mode {
        Some(FormMode::Set) => gettext(locale, "Set an app lock password"),
        Some(FormMode::Change) => gettext(locale, "Change the app lock password"),
        Some(FormMode::TurnOff) => gettext(locale, "Turn off the app lock"),
        None if enabled => gettext(locale, "App lock is on"),
        None => gettext(locale, "App lock is off"),
    };
    ui.vertical_centered(|ui| {
        ui.set_max_width(FORM_WIDTH.min(ui.available_width()));
        let (rect, _) = ui.allocate_exact_size(vec2(88.0, 88.0), egui::Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 44.0, palette.accent.gamma_multiply(0.16));
        theme::paint_icon(ui, Icon::Lock, rect, 40.0, palette.accent);
        ui.add_space(16.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(title.as_ref())
                    .font(theme::semibold(18.0))
                    .color(palette.text),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(
                    gettext(
                        locale,
                        "Keeps other people on this computer out of your chats.",
                    )
                    .as_ref(),
                )
                .font(theme::regular(14.0))
                .color(palette.secondary),
            )
            .wrap(),
        );
    });
    ui.add_space(8.0);
    if mode.is_some() {
        // The form keeps its readable width in the middle of the column.
        let width = FORM_WIDTH.min(ui.available_width());
        let left = ui.cursor().min.x + (ui.available_width() - width) / 2.0;
        let rect = Rect::from_min_size(pos2(left, ui.cursor().min.y), vec2(width, f32::INFINITY));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| app_lock_form(ui, app),
        );
        return;
    }
    ui.add_space(24.0);
    if !enabled {
        ui.vertical_centered(|ui| {
            if widgets::ds_primary_button(ui, &palette, &gettext(locale, "Turn on")).clicked() {
                app.actions.push(Action::AppLockForm(Some(FormMode::Set)));
            }
        });
        return;
    }
    use crate::settings::AutoLock;
    let mut rows = Section::new(Text::default());
    let selected = app.settings.app_lock_after;
    let options = AutoLock::ALL
        .iter()
        .map(|&after| (after.label(locale).into_owned(), after == selected))
        .collect();
    let actions = AutoLock::ALL
        .iter()
        .map(|&after| Action::SetAutoLock(after))
        .collect();
    rows.choice(
        translated(locale, "Lock after"),
        keyed(translated(
            locale,
            "Time without using ZapFast, even in the tray. Ctrl+Shift+L locks it now.",
        )),
        selected.label(locale),
        options,
        true,
        push_picked(actions),
        None,
    );
    rows.nav(
        translated(locale, "Change password…"),
        "",
        "",
        Some(Icon::ChevronRight),
        |app| {
            app.actions
                .push(Action::AppLockForm(Some(FormMode::Change)));
        },
    );
    rows.danger(translated(locale, "Turn off…"), |app| {
        app.actions
            .push(Action::AppLockForm(Some(FormMode::TurnOff)));
    });
    rows.show(ui, app, &Filter::new(""));
}

/// The password form of the App lock page: the password fields of the
/// design system, its two buttons, and a line on what the password does. Its fields belong to the view; the
/// passwords leave them only for the checking thread. A problem with what
/// was typed shows under its field once the person leaves that field or
/// sends the form, and goes as soon as they change it.
fn app_lock_form(ui: &mut egui::Ui, app: &mut App) {
    use crate::app_lock::{FormError, FormMode, MIN_PASSWORD_CHARS};
    use crate::i18n::gettext;
    const CURRENT: &str = "app-lock-current";
    const NEW: &str = "app-lock-new";
    const CONFIRM: &str = "app-lock-confirm";
    let palette = app.palette;
    let locale = app.locale;
    let Some(form) = app.app_lock.form.as_mut() else {
        return;
    };
    let mode = form.mode;
    let busy = form.busy;
    let mut submit = false;
    let count = MIN_PASSWORD_CHARS.to_string();
    let width = FORM_WIDTH.min(ui.available_width());
    let support = match mode {
        FormMode::Set => gettext(locale, "Use at least {count} characters. ZapFast asks for it at start and after the time you choose.")
            .replace("{count}", &count),
        FormMode::Change => gettext(locale, "Type your current password, then a new one with at least {count} characters.")
            .replace("{count}", &count),
        FormMode::TurnOff => gettext(locale, "Type your password to turn the lock off.").into_owned(),
    };
    let error = form.error;
    let message = error.map(|error| match error {
        FormError::TooShort => gettext(locale, "The password needs at least {count} characters.")
            .replace("{count}", &count),
        FormError::Mismatch => gettext(locale, "The two new passwords are different.").into_owned(),
        FormError::WrongCurrent => gettext(locale, "Wrong password. Try again.").into_owned(),
    });
    // Each problem sits under the field it is about.
    let owner = error.map(|error| match error {
        FormError::WrongCurrent => CURRENT,
        FormError::TooShort => NEW,
        FormError::Mismatch => CONFIRM,
    });
    let mut fields: Vec<(&mut String, String, &'static str)> = Vec::new();
    if mode != FormMode::Set {
        fields.push((
            &mut form.current,
            gettext(locale, "Current password").into_owned(),
            CURRENT,
        ));
    }
    if mode != FormMode::TurnOff {
        fields.push((
            &mut form.new,
            gettext(locale, "New password").into_owned(),
            NEW,
        ));
        fields.push((
            &mut form.confirm,
            gettext(locale, "Confirm new password").into_owned(),
            CONFIRM,
        ));
    }
    let focus_first = ui.memory(|memory| memory.focused().is_none());
    let mut left = None;
    let mut changed = None;
    for (index, (text, label, key)) in fields.into_iter().enumerate() {
        let id = egui::Id::unique(key);
        // TextEdit surrenders focus on Enter; take the key before drawing it.
        submit |= ui.memory(|memory| memory.has_focus(id))
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        ui.add_space(16.0);
        let field_error = (owner == Some(key)).then_some(message.as_deref()).flatten();
        let response = ui
            .add_enabled_ui(!busy, |ui| {
                widgets::ds_password_field(
                    ui,
                    &palette,
                    locale,
                    id,
                    text,
                    &label,
                    field_error,
                    Some(width),
                )
            })
            .inner;
        if index == 0 && focus_first && !busy {
            response.request_focus();
        }
        if response.changed() {
            changed = Some(key);
        }
        if widgets::ds_field_left(ui, &response) && !text.is_empty() {
            left = Some(key);
        }
    }
    // A problem goes once its field changes; leaving a field checks it.
    if changed.is_some() && changed == owner {
        form.error = None;
    }
    let too_short = form.new.chars().count() < MIN_PASSWORD_CHARS;
    match left {
        Some(NEW) if too_short => form.error = Some(FormError::TooShort),
        Some(CONFIRM) if !too_short && form.confirm != form.new => {
            form.error = Some(FormError::Mismatch);
        }
        _ => {}
    }
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let confirm = match mode {
            FormMode::Set => gettext(locale, "Turn on"),
            FormMode::Change => gettext(locale, "Change password"),
            FormMode::TurnOff => gettext(locale, "Turn off"),
        };
        submit |= ui
            .add_enabled_ui(!busy, |ui| {
                widgets::ds_primary_button(ui, &palette, &confirm)
            })
            .inner
            .clicked();
        if busy {
            theme::spinner(ui, 16.0, palette.accent);
        } else if widgets::ds_secondary_button(ui, &palette, &gettext(locale, "Cancel")).clicked() {
            // Without a password there is nothing else on the page.
            app.actions.push(if mode == FormMode::Set {
                Action::AppLockPage(false)
            } else {
                Action::AppLockForm(None)
            });
        }
    });
    ui.add_space(16.0);
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.add(
            egui::Label::new(
                egui::RichText::new(support)
                    .font(theme::regular(13.0))
                    .color(palette.secondary),
            )
            .wrap(),
        );
    });
    if submit && !busy {
        app.actions.push(Action::SubmitAppLockForm);
    }
}

/// A translated description that names keys, with Cmd and Option on macOS.
/// The search still finds it by its English source.
fn keyed(text: Text) -> Text {
    Text {
        shown: super::keys::label(&text.shown).into(),
        source: text.source,
    }
}

/// The website's page on writing a theme.
const THEMES_GUIDE: &str = "https://zapfast.rocks/themes/";

/// Colours of the storage kinds, in the bar and beside the legend: tokens
/// of the palette that stand apart from the card in both themes.
fn storage_colors(palette: &Palette) -> [Color32; 4] {
    [palette.link, palette.read, palette.text, palette.dim]
}

/// Height of the storage bar.
const STORAGE_BAR: f32 = 8.0;
/// Space between two kinds in the storage bar.
const STORAGE_BAR_GAP: f32 = 2.0;
/// Height of one line of the storage legend.
const STORAGE_LEGEND_ROW: f32 = 28.0;
/// Side of the dot that names a kind's colour in the legend.
const STORAGE_DOT: f32 = 8.0;

/// The space this account's media cache takes: the total, large, one bar
/// split by kind, a legend with each kind's files and size, and the button
/// that empties it.
fn storage_usage(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    let locale = app.locale;
    let stats = app.storage_stats.unwrap_or_default();
    let measured = app.storage_stats.is_some();
    let total = stats.bytes_total();
    theme::text(
        ui,
        crate::i18n::gettext(locale, "Storage used"),
        theme::medium(14.0),
        palette.secondary,
    );
    ui.add_space(4.0);
    // A reading that never arrived shows no size rather than zero.
    let size = if measured {
        crate::util::bytes(total)
    } else {
        String::new()
    };
    let label = crate::i18n::gettext(locale, "Clear…");
    let button = theme::soft_button_width(ui, &label, true);
    let size_width = ui
        .painter()
        .layout_no_wrap(size.clone(), theme::semibold(28.0), palette.text)
        .size()
        .x;
    // The button stays beside the total while both fit, and goes under it
    // in a window too narrow for that.
    let beside = size_width + 16.0 + button <= ui.available_width();
    let clearing = app.storage_clearing;
    let clear = |ui: &mut egui::Ui| {
        ui.add_enabled_ui(measured && total > 0 && !clearing, |ui| {
            theme::soft_button(ui, &palette, Some(Icon::Trash), &label, false)
        })
        .inner
        .clicked()
    };
    let mut clicked = false;
    if beside {
        ui.horizontal(|ui| {
            theme::text(ui, &size, theme::semibold(28.0), palette.text);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                clicked = clear(ui);
            });
        });
    } else {
        theme::text(ui, &size, theme::semibold(28.0), palette.text);
        ui.add_space(8.0);
        clicked = clear(ui);
    }
    if clicked {
        let id = app.account().id.clone();
        app.actions
            .push(Action::ShowDialog(Dialog::ConfirmClearMediaCache(id)));
    }
    ui.add_space(12.0);
    let kinds = [
        (
            crate::i18n::gettext(locale, "Images"),
            stats.images,
            stats.image_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Videos and GIFs"),
            stats.videos,
            stats.video_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Stickers"),
            stats.stickers,
            stats.sticker_bytes,
            true,
        ),
        // Other only shows when there is something in it.
        (
            crate::i18n::gettext(locale, "Other"),
            stats.other,
            stats.other_bytes,
            false,
        ),
    ];
    let colors = storage_colors(&palette);
    let parts: Vec<(u64, Color32)> = kinds
        .iter()
        .zip(colors)
        .map(|((_, _, bytes, _), color)| (*bytes, color))
        .collect();
    storage_bar(ui, &palette, &parts, total);
    ui.add_space(12.0);
    if measured {
        for ((label, count, bytes, always), color) in kinds.iter().zip(colors) {
            if *always || *count > 0 {
                storage_legend_row(ui, &palette, color, label, *count, *bytes);
            }
        }
        ui.add_space(8.0);
    }
    // Each account has a cache of its own; the help says what clearing does.
    let hint = widgets::line(
        ui,
        &crate::i18n::gettext(
            locale,
            "Attachments downloaded to this computer. Clearing keeps your messages.",
        ),
        theme::regular(13.0),
        palette.secondary,
        ui.available_width(),
        usize::MAX,
    );
    let (rect, _) = ui.allocate_exact_size(hint.size(), Sense::hover());
    if ui.is_rect_visible(rect) {
        hint.paint(ui, rect.min, palette.secondary);
    }
}

/// One bar split by kind, each part as wide as its share of `total` and in
/// its own colour, apart by a thin gap. An empty cache shows the bare track.
fn storage_bar(ui: &mut egui::Ui, palette: &Palette, parts: &[(u64, Color32)], total: u64) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), STORAGE_BAR), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let radius = STORAGE_BAR / 2.0;
    let shown: Vec<&(u64, Color32)> = parts.iter().filter(|(bytes, _)| *bytes > 0).collect();
    if total == 0 || shown.is_empty() {
        ui.painter().rect_filled(rect, radius, palette.outline);
        return;
    }
    let gaps = STORAGE_BAR_GAP * (shown.len() - 1) as f32;
    let track = (rect.width() - gaps).max(0.0);
    let mut x = rect.left();
    for (index, (bytes, color)) in shown.iter().enumerate() {
        let last = index + 1 == shown.len();
        // A part too small to see keeps a sliver, so its colour still shows.
        let width = if last {
            rect.right() - x
        } else {
            crate::model::StorageStats::bar_width(*bytes, total, track).max(STORAGE_BAR_GAP)
        };
        let corners = egui::CornerRadius {
            nw: if index == 0 { radius as u8 } else { 1 },
            sw: if index == 0 { radius as u8 } else { 1 },
            ne: if last { radius as u8 } else { 1 },
            se: if last { radius as u8 } else { 1 },
        };
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(x, rect.top()), vec2(width.max(0.0), rect.height())),
            corners,
            *color,
        );
        x += width + STORAGE_BAR_GAP;
    }
}

/// One line of the storage legend: the kind's colour, its name, and on the
/// right how many files it has and how much they weigh.
fn storage_legend_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    color: Color32,
    label: &str,
    count: u64,
    bytes: u64,
) {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), STORAGE_LEGEND_ROW),
        Sense::hover(),
    );
    if !ui.is_rect_visible(rect) {
        return;
    }
    let centre = rect.center().y;
    ui.painter().circle_filled(
        pos2(rect.left() + STORAGE_DOT / 2.0, centre),
        STORAGE_DOT / 2.0,
        color,
    );
    let size =
        ui.painter()
            .layout_no_wrap(crate::util::bytes(bytes), theme::medium(14.0), palette.text);
    let size_left = rect.right() - size.size().x;
    let files = ui.painter().layout_no_wrap(
        format!("{count} · "),
        theme::regular(14.0),
        palette.secondary,
    );
    let files_left = size_left - files.size().x;
    let text_left = rect.left() + STORAGE_DOT + 8.0;
    let mut name = egui::text::LayoutJob::simple_singleline(
        label.to_owned(),
        theme::regular(14.0),
        palette.text,
    );
    name.wrap =
        egui::text::TextWrapping::truncate_at_width((files_left - 12.0 - text_left).max(0.0));
    let name = ui.painter().layout_job(name);
    for (galley, left, color) in [
        (name, text_left, palette.text),
        (files, files_left, palette.secondary),
        (size, size_left, palette.text),
    ] {
        let top = centre - galley.size().y / 2.0;
        ui.painter().galley(pos2(left, top), galley, color);
    }
}

/// The profile picture's side in Settings > Account.
const PROFILE_AVATAR: f32 = 80.0;

/// Our WhatsApp profile: the picture, which changes on a click, the name,
/// number and About, and the fields that edit them while a draft is open.
fn profile(ui: &mut egui::Ui, app: &mut App) {
    use crate::i18n::{gettext, pgettext};
    let palette = app.palette;
    let locale = app.locale;
    let name = app.me_name.clone().unwrap_or_default();
    let me = app.me.clone().unwrap_or_default();
    let phone = crate::model::phone_of(&me)
        .map(crate::util::phone)
        .unwrap_or_else(|| me.clone());
    ui.vertical_centered(|ui| {
        super::info::business::own_cover(app, ui, PROFILE_AVATAR);
        let picture = app.avatar_full(&me).or_else(|| app.avatar(&me));
        let change_picture = gettext(locale, "Change profile picture");
        if widgets::clickable_avatar(
            ui,
            &palette,
            &name,
            &me,
            PROFILE_AVATAR,
            picture.as_deref(),
            &change_picture,
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(change_picture.as_ref())
        .clicked()
        {
            app.actions.push(Action::PickProfilePicture);
        }
        ui.add_space(12.0);
        if app.profile_draft.is_some() {
            return;
        }
        let shown = if name.is_empty() {
            gettext(locale, "Linked device")
        } else {
            name.clone().into()
        };
        // The whole name, wrapped: a long one is never cut.
        theme::paragraph(ui, shown, theme::semibold(20.0), palette.text);
        ui.add_space(2.0);
        theme::text(ui, &phone, theme::regular(14.0), palette.secondary);
        if let Some(about) = &app.me_about {
            ui.add_space(6.0);
            theme::paragraph(ui, about, theme::regular(14.0), palette.secondary);
        }
    });
    let Some((mut draft_name, mut draft_about)) = app.profile_draft.take() else {
        return;
    };
    let mut submitted = profile_field(
        ui,
        &palette,
        &mut draft_name,
        &gettext(locale, "Your name"),
        25,
    );
    ui.add_space(widgets::FIELD_GAP);
    submitted |= profile_field(
        ui,
        &palette,
        &mut draft_about,
        &pgettext(locale, "profile", "About"),
        139,
    );
    ui.add_space(widgets::FIELD_GAP);
    let mut done = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let name = draft_name.trim();
        let about = draft_about.trim();
        let changed_name =
            (!name.is_empty() && app.me_name.as_deref() != Some(name)).then(|| name.to_owned());
        let changed_about =
            (app.me_about.as_deref().unwrap_or_default() != about).then(|| about.to_owned());
        if widgets::text_pill(ui, &palette, &gettext(locale, "Save"), true).clicked() || submitted {
            if changed_name.is_some() || changed_about.is_some() {
                app.actions.push(Action::SetProfile {
                    name: changed_name,
                    about: changed_about,
                });
            }
            done = true;
        }
        if widgets::text_pill(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
            done = true;
        }
    });
    if !done {
        app.profile_draft = Some((draft_name, draft_about));
    }
}

/// A single-line profile text field with its caption above it. Returns
/// whether Enter submitted it.
fn profile_field(
    ui: &mut egui::Ui,
    palette: &Palette,
    value: &mut String,
    label: &str,
    limit: usize,
) -> bool {
    let empty = value.is_empty();
    let response = widgets::form_field(
        ui,
        palette,
        widgets::Field {
            label,
            ..widgets::Field::default()
        },
        egui::TextEdit::singleline(value)
            .id(egui::Id::unique("profile-field").with(label))
            .char_limit(limit),
        None,
    );
    widgets::form_field_empty(ui, &response, empty);
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

/// The logo, the version, and what ZapFast is.
fn about(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        let (logo, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
        theme::mark(ui, logo.center(), 44.0);
        ui.vertical(|ui| {
            theme::text(
                ui,
                format!("ZapFast Redesign {}", crate::updates::VERSION),
                theme::semibold(16.0),
                palette.text,
            );
            theme::paragraph(
                ui,
                crate::i18n::gettext(
                    app.locale,
                    "A native WhatsApp client built with Rust, egui, and whatsapp-rust.",
                ),
                theme::regular(13.0),
                palette.secondary,
            );
        });
    });
}

/// Title and description of the sound for new messages or for mentions and
/// replies to us, as Pidgin plays one sound for messages and alerts when a
/// chat says your name.
fn sound_text(locale: Locale, mention: bool) -> (Text, Text) {
    if mention {
        (
            translated(locale, "Mention sound"),
            translated(locale, "When a group mentions you or replies to you."),
        )
    } else {
        (
            translated(locale, "Message sound"),
            translated(locale, "When a new message arrives."),
        )
    }
}

/// The sound menu, with a button beside it that plays the current choice.
/// Its last option picks a file instead.
fn sound_choice(section: &mut Section, app: &App, mention: bool) {
    use crate::i18n::{gettext, pgettext};
    use crate::settings::NotificationSound;
    let locale = app.locale;
    let current = if mention {
        app.settings.mention_sound.clone()
    } else {
        app.settings.message_sound.clone()
    };
    // The row's own default first (Pidgin for messages, Pidgin alert for
    // mentions), then the other Pidgin sound, the system's, and none.
    let (default, other) = if mention {
        (
            (NotificationSound::Alert, gettext(locale, "Pidgin alert")),
            (NotificationSound::Receive, "Pidgin".into()),
        )
    } else {
        (
            (NotificationSound::Receive, "Pidgin".into()),
            (NotificationSound::Alert, gettext(locale, "Pidgin alert")),
        )
    };
    let choices = [
        default,
        other,
        (NotificationSound::System, gettext(locale, "System default")),
        // Translators: no notification sound.
        (NotificationSound::None, pgettext(locale, "sound", "None")),
    ];
    let selected = match &current {
        NotificationSound::Custom(path) => path.file_name().map_or_else(
            || gettext(locale, "Custom").into_owned(),
            |name| name.to_string_lossy().into_owned(),
        ),
        sound => choices
            .iter()
            .find(|(choice, _)| choice == sound)
            .map(|(_, name)| name.to_string())
            .unwrap_or_default(),
    };
    let mut options: Vec<(String, bool)> = choices
        .iter()
        .map(|(sound, name)| (name.to_string(), *sound == current))
        .collect();
    let actions = vec![gettext(locale, "Choose a file…").into_owned()];
    let mut sounds: Vec<NotificationSound> = choices.into_iter().map(|(sound, _)| sound).collect();
    // A file of one's own shows checked, by its name, last among the
    // choices, as the chat's sound menu shows it.
    if matches!(current, NotificationSound::Custom(_)) {
        options.push((selected.clone(), true));
        sounds.push(current.clone());
    }
    let extra: Option<Draw> =
        (!matches!(current, NotificationSound::System | NotificationSound::None)).then(|| {
            let current = current.clone();
            Box::new(move |ui: &mut egui::Ui, app: &mut App| {
                let palette = app.palette;
                if theme::icon_button(
                    ui,
                    Icon::Play,
                    16.0,
                    palette.secondary,
                    palette.text,
                    &gettext(app.locale, "Play"),
                )
                .clicked()
                {
                    app.actions.push(Action::PreviewSound(current));
                }
            }) as Draw
        });
    let (title, description) = sound_text(locale, mention);
    section.choice_with_actions(
        title,
        description,
        selected,
        options,
        actions,
        true,
        move |index, app| match sounds.into_iter().nth(index) {
            Some(sound) => app
                .actions
                .push(Action::SetNotificationSound { mention, sound }),
            None => app.actions.push(Action::PickNotificationSound { mention }),
        },
        extra,
    );
}

/// The devices of one kind the machine reports, as `(id, name)`.
fn listed_devices(app: &App, kind: DeviceKind) -> Vec<(String, String)> {
    let list = &app.call_devices;
    match kind {
        DeviceKind::Microphone => list
            .microphones
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
        DeviceKind::Speaker => list
            .speakers
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
        DeviceKind::Camera => list
            .cameras
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
    }
}

/// What a device picker shows for the current choice: the device's name, the
/// default, or, for a device that is not plugged in now, the name saved when
/// it was picked or last seen (its id, for a choice saved before names were)
/// and that it is not connected.
fn device_label(
    locale: Locale,
    devices: &crate::settings::DevicePreferences,
    kind: DeviceKind,
    listed: &[(String, String)],
) -> String {
    let Some(id) = devices.get(kind) else {
        return default_device_label(locale, kind);
    };
    if let Some((_, name)) = listed.iter().find(|(known, _)| known == id) {
        return name.clone();
    }
    let saved = devices.name(kind).unwrap_or(id).to_owned();
    // An empty list means discovery has not answered yet, not that nothing is
    // plugged in.
    if listed.is_empty() {
        return saved;
    }
    format!(
        "{saved} ({})",
        crate::i18n::gettext(locale, "not connected")
    )
}

/// The picker's first entry: the system default for sound, the first camera
/// for video, since a camera has no system default.
fn default_device_label(locale: Locale, kind: DeviceKind) -> String {
    match kind {
        DeviceKind::Camera => crate::i18n::gettext(locale, "First camera").into_owned(),
        DeviceKind::Microphone | DeviceKind::Speaker => {
            crate::i18n::gettext(locale, "System default").into_owned()
        }
    }
}

/// The row that picks the microphone, speaker or camera every recording,
/// sound and call uses: the default first, then what the machine reports. A
/// picked device that is not plugged in stays in the list, checked, so the
/// menu never looks as if nothing were chosen.
fn device_choice(
    section: &mut Section,
    app: &App,
    kind: DeviceKind,
    title: Text,
    description: Text,
) {
    let listed = listed_devices(app, kind);
    let current = app.settings.devices.get(kind);
    let selected = device_label(app.locale, &app.settings.devices, kind, &listed);
    let mut options = vec![(default_device_label(app.locale, kind), current.is_none())];
    let mut ids = vec![None];
    for (id, name) in &listed {
        options.push((name.clone(), current == Some(id.as_str())));
        ids.push(Some(id.clone()));
    }
    if let Some(id) = current
        && !listed.iter().any(|(known, _)| known == id)
    {
        options.push((selected.clone(), true));
        ids.push(Some(id.to_owned()));
    }
    section.choice(
        title,
        description,
        selected,
        options,
        true,
        move |index, app| {
            if let Some(id) = ids.into_iter().nth(index) {
                app.actions.push(Action::SetPreferredDevice(kind, id));
            }
        },
        None,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picked device that is not plugged in shows the name saved for it,
    /// or its id when it was picked before names were saved; one that is
    /// listed shows its name now, and before the list arrives nothing is
    /// called unplugged.
    #[test]
    fn an_unplugged_device_is_shown_by_its_saved_name() {
        let locale = Locale::English;
        let listed = vec![("0".to_owned(), "Integrated Camera".to_owned())];
        let mut devices = crate::settings::DevicePreferences {
            camera: Some("usb-webcam".into()),
            camera_name: Some("USB Webcam".into()),
            ..Default::default()
        };
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "USB Webcam (not connected)"
        );
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &[]),
            "USB Webcam"
        );
        devices.camera_name = None;
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "usb-webcam (not connected)"
        );
        devices.camera = Some("0".into());
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "Integrated Camera"
        );
    }

    fn app(directory: &std::path::Path) -> App {
        App::headless(
            crate::paths::AppDirs::under(directory),
            crate::settings::Settings::default(),
        )
        .0
    }

    /// Each category of the list opens its own card, whatever is added
    /// between them: a row only that card has is in it.
    #[test]
    fn every_category_opens_its_own_page() {
        use crate::ui::settings_list::Category;
        let root = tempfile::tempdir().expect("a temporary directory");
        let app = app(root.path());
        for (category, row) in [
            (Category::Appearance, "Wallpaper"),
            (Category::Chats, "Enter sends"),
            (Category::Notifications, "Desktop notifications"),
            (Category::Devices, "Microphone"),
            (Category::Privacy, "App lock"),
            (Category::System, "Check for updates"),
            (Category::Storage, "Log"),
        ] {
            let section = sections(&app)
                .into_iter()
                .nth(section_index(category))
                .expect("a card for every category");
            let sources: Vec<_> = section
                .entries
                .iter()
                .map(|(row, _)| row.title.source.to_string())
                .collect();
            assert!(
                sources.iter().any(|source| source == row),
                "{category:?} has no {row}: {sources:?}"
            );
        }
    }

    /// Every named row leads with an icon, so its text lines up with the
    /// rows around it.
    #[test]
    fn every_named_row_has_an_icon() {
        let root = tempfile::tempdir().expect("a temporary directory");
        let app = app(root.path());
        let bare: Vec<_> = sections(&app)
            .into_iter()
            .flat_map(|section| section.entries)
            .filter(|(row, _)| !row.title.source.is_empty() && row.icon.is_none())
            .map(|(row, _)| row.title.source.to_string())
            .collect();
        assert!(bare.is_empty(), "rows without an icon: {bare:?}");
    }

    /// Every row, section title, and category reads in the picked language:
    /// a sentence that comes back in English is missing from its catalog.
    #[test]
    fn every_setting_is_translated_in_every_language() {
        use crate::i18n::Locale;
        use crate::ui::settings_list::Category;
        let root = tempfile::tempdir().expect("a temporary directory");
        let mut app = app(root.path());
        let mut english = Vec::new();
        // Some rows take text that is already translated as their source, as
        // an account's name: only real English sentences are compared.
        app.locale = Locale::English;
        let sources: std::collections::HashSet<String> = sections(&app)
            .into_iter()
            .flat_map(|section| section.entries)
            .flat_map(|(row, _)| [row.title.source, row.description.source])
            .map(|source| source.to_string())
            .collect();
        for locale in Locale::ALL {
            app.locale = locale;
            for section in sections(&app) {
                for (row, _) in section.entries {
                    for text in [row.title, row.description] {
                        // One word may be the same in both languages.
                        if locale != Locale::English
                            && text.source.contains(' ')
                            && text.source != "GIPHY API key"
                            // The same words in Italian and in Dutch.
                            && text.source != "Account 1"
                            && sources.contains(text.source.as_ref())
                            && text.shown == text.source
                        {
                            english.push(format!("{locale:?}: {}", text.source));
                        }
                    }
                }
            }
            for category in Category::ALL {
                let shown = category.description(locale);
                if locale != Locale::English && shown == category.description(Locale::English) {
                    english.push(format!("{locale:?}: {shown}"));
                }
            }
        }
        assert!(english.is_empty(), "still in English: {english:#?}");
    }

    /// The options of a device row: the default, what is plugged in, and a
    /// picked device that is not, still checked. Picking one asks for it.
    #[test]
    fn a_device_row_keeps_an_unplugged_choice_and_saves_a_pick() {
        let root = tempfile::tempdir().expect("a temporary directory");
        let mut app = app(root.path());
        app.call_devices.cameras = vec![crate::calls::CameraDevice {
            id: "0".into(),
            label: "Integrated Camera".into(),
        }];
        app.settings.devices.camera = Some("usb-webcam".into());
        app.settings.devices.camera_name = Some("USB Webcam".into());
        let row = |app: &App| {
            let mut section = Section::new("Audio and video".into());
            device_choice(
                &mut section,
                app,
                DeviceKind::Camera,
                "Camera".into(),
                "".into(),
            );
            match section.entries.pop() {
                Some((
                    _,
                    Control::Choice {
                        selected,
                        options,
                        pick,
                        ..
                    },
                )) => (selected, options, pick),
                _ => panic!("a device is picked from a menu"),
            }
        };
        let (selected, options, pick) = row(&app);
        assert_eq!(selected, "USB Webcam (not connected)");
        assert_eq!(
            options,
            [
                ("First camera".to_owned(), false),
                ("Integrated Camera".to_owned(), false),
                ("USB Webcam (not connected)".to_owned(), true),
            ]
        );
        app.actions.clear();
        pick(1, &mut app);
        assert!(matches!(
            app.actions.last(),
            Some(Action::SetPreferredDevice(DeviceKind::Camera, Some(id))) if id == "0"
        ));
        app.settings.devices.camera = None;
        let (selected, options, pick) = row(&app);
        assert_eq!(selected, "First camera");
        assert_eq!(options.len(), 2);
        assert!(options[0].1);
        pick(0, &mut app);
        assert!(matches!(
            app.actions.last(),
            Some(Action::SetPreferredDevice(DeviceKind::Camera, None))
        ));
    }

    fn titles(section: Section, filter: &Filter) -> Vec<String> {
        let (_, rows) = section.visible(filter);
        rows.into_iter()
            .map(|(row, _)| row.title.shown.into_owned())
            .collect()
    }

    fn window(locale: Locale) -> Section {
        let mut window = Section::new(translated(locale, "Notifications"));
        window.toggle("Check for updates", "Ask GitHub once a day.", |settings| {
            &mut settings.check_for_updates
        });
        let (title, description) = sound_text(locale, false);
        window.row(title, description, |_, _| {});
        window.toggle(
            translated(locale, "Play sounds for group messages"),
            "",
            |settings| &mut settings.group_sounds,
        );
        window
    }

    #[test]
    fn an_empty_search_shows_every_row() {
        let filter = Filter::new("  ");
        assert!(filter.is_empty());
        assert_eq!(window(Locale::English).visible(&filter).1.len(), 3);
    }

    #[test]
    fn the_search_matches_titles_and_descriptions_ignoring_case_and_accents() {
        let rows = |query| titles(window(Locale::English), &Filter::new(query));
        assert_eq!(
            rows("SOUND"),
            ["Message sound", "Play sounds for group messages"]
        );
        assert_eq!(rows("github"), ["Check for updates"]);
        assert!(rows("proxy").is_empty(), "an empty section is left out");
        // German folds its umlauts, so "tone" finds "Töne".
        let german = |query| titles(window(Locale::German), &Filter::new(query));
        assert_eq!(german("tone"), ["Töne für Gruppennachrichten abspielen"]);
    }

    #[test]
    fn a_translated_setting_is_found_in_english_too() {
        let german = |query| titles(window(Locale::German), &Filter::new(query));
        assert_eq!(german("Nachrichtenton"), ["Nachrichtenton"]);
        assert_eq!(german("message sound"), ["Nachrichtenton"]);
    }

    /// What the theme setting says of a status is found in English too. It is
    /// asked for through `translated`, as the rows are: text asked for
    /// through `gettext` keeps no English words for the search.
    #[test]
    fn a_theme_status_is_found_in_english_too() {
        const SOURCE: &str = include_str!("settings.rs");
        // A checkout may hold the file's lines ended with CRLF.
        let source = SOURCE.replace("\r\n", "\n");
        let said = source
            .split("fn theme_status(")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .expect("the function that says them");
        assert!(
            !said.contains("gettext("),
            "asked for through gettext, a status loses its English words: {said}"
        );
        let text = theme_status(Locale::German, fastframe_theme::Status::Loading);
        assert_eq!(text.source, "Loading local themes…");
        assert_eq!(
            text.shown,
            crate::i18n::gettext(Locale::German, "Loading local themes…")
        );
    }

    /// With several accounts linked the Theme row says each keeps its own
    /// theme, after the themes' status or the Omarchy line rather than in
    /// their place, and in English too for the search.
    #[test]
    fn the_theme_row_says_each_account_keeps_its_own_theme() {
        use fastframe_theme::Status;
        let note = "Each account keeps its own theme.";
        let loading = "Loading local themes…";
        let omarchy = "Follow system uses your Omarchy colours.";
        let german =
            |source: &'static str| crate::i18n::gettext(Locale::German, source).into_owned();

        let one = theme_detail(Locale::German, None, false, 1);
        assert!(one.shown.is_empty() && one.source.is_empty());
        let one = theme_detail(Locale::German, Some(Status::Loading), false, 1);
        assert_eq!(one.source, loading);

        let two = theme_detail(Locale::German, None, false, 2);
        assert_eq!(two.source, note);
        assert_eq!(two.shown, german(note));

        let two = theme_detail(Locale::German, Some(Status::Loading), false, 2);
        assert_eq!(two.source, format!("{loading} {note}"));
        assert_eq!(two.shown, format!("{} {}", german(loading), german(note)));

        let two = theme_detail(Locale::German, None, true, 2);
        assert_eq!(two.source, format!("{omarchy} {note}"));
        assert_eq!(two.shown, format!("{} {}", german(omarchy), german(note)));
    }

    #[test]
    fn a_matching_section_title_keeps_all_its_rows() {
        let rows = titles(window(Locale::German), &Filter::new("notifications"));
        assert_eq!(rows.len(), 3);
        let rows = titles(window(Locale::German), &Filter::new("benachrichtigungen"));
        assert_eq!(rows.len(), 3);
        let rows = titles(window(Locale::Turkish), &Filter::new("bildirimler"));
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn blocks_are_found_by_their_keywords() {
        let mut account = Section::new(translated(Locale::English, "Account"));
        account.block(
            vec![translated(Locale::English, "Unlink this computer")],
            |_, _| {},
        );
        assert_eq!(account.visible(&Filter::new("unlink")).1.len(), 1);
        let mut account = Section::new(translated(Locale::English, "Account"));
        account.block(Vec::new(), |_, _| {});
        assert!(account.visible(&Filter::new("unlink")).1.is_empty());
    }
}
