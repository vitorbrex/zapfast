//! Colors, typography, icons, and base widgets.
//!
//! The UI uses Inter's font weights and Lucide icons. [`Palette`] holds all
//! light and dark theme colors.

use egui::{Color32, CornerRadius, Response, Sense, Stroke, Vec2};

/// A local JSON palette, known by its filename in the themes directory.
pub type CustomTheme = fastframe_theme::CustomTheme<Palette>;

/// The palettes Settings offers: local files, the shared presets, and on
/// Linux the live Omarchy palette.
pub type Catalog = fastframe_theme::Catalog<Palette>;

/// What a normal launch adds to the catalogue. Demos and tests leave it out
/// and stay isolated from the desktop and its files.
pub const DESKTOP_THEMES: fastframe_theme::DesktopThemes = fastframe_theme::DesktopThemes {
    slug: "zapfast",
    omarchy_template: include_str!("../contrib/omarchy/zapfast.json.tpl"),
    // Every template ZapFast shipped before, so an untouched copy installed
    // by an older release is replaced with the current one.
    omarchy_previous_templates: &[include_str!(
        "../contrib/omarchy/previous/zapfast-1.json.tpl"
    )],
    presets: true,
};

/// The shared palettes, as ZapFast reads them.
pub fn presets() -> impl Iterator<Item = CustomTheme> {
    fastframe_theme::presets::themes::<Palette>()
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Palette {
    pub dark: bool,
    pub window: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub outline: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    /// Red for text and icons of a destructive action.
    pub danger: Color32,
    /// Red that fills a destructive button. White text on it reaches
    /// 4.5:1 in every palette; see `white_reads_on_every_danger_fill`.
    pub danger_fill: Color32,
    pub warning: Color32,
    pub overlay: Color32,
    pub shadow: Color32,
    /// Conversation background behind message bubbles.
    pub chat: Color32,
    /// Incoming message bubble.
    pub bubble_in: Color32,
    /// Outgoing message bubble.
    pub bubble_out: Color32,
    pub link: Color32,
    /// Read-receipt blue.
    pub read: Color32,
    /// How message bubbles are shaped. Neither palette files nor the copy
    /// of a palette cached in settings can set it, so custom themes keep
    /// WhatsApp's: only the built-in Messages palettes choose another.
    #[serde(skip)]
    pub bubbles: BubbleStyle,
    /// The design-system layout the palette belongs to, fixed by its base
    /// colours: the chat theme's bubble colour and background never move it.
    #[serde(skip)]
    pub showcase: Showcase,
    /// The colour the user picked for unread dots and counts, already
    /// adjusted to read against the list backgrounds. Unset: the brand green.
    #[serde(skip)]
    pub notify: Option<Color32>,
}

/// The design-system layout a palette belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Showcase {
    /// Neither: a custom theme or Messages.
    #[default]
    No,
    Dark,
    Light,
}

/// The shape of message bubbles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BubbleStyle {
    /// Softly rounded, lifted by a shadow, with a tail at the top of a run.
    #[default]
    WhatsApp,
    /// As macOS Messages draws them: rounder, flat, with a curled tail under
    /// the last message of a run.
    Messages,
}

impl Palette {
    /// The showcase's dark theme, in four levels of elevation: the window
    /// behind everything, the cards on it (the list, the panes), the fields
    /// and rows inside a card, and the menus and dialogs above all of them.
    /// Each level is a step lighter, so depth reads without lines or
    /// shadows (`decisoes/2026-12-12-paleta-escura-por-elevacao.md`).
    pub fn dark() -> Self {
        Self {
            dark: true,
            // Level 0: the window, around and between the cards.
            window: Color32::from_rgb(0x12, 0x13, 0x14),
            // Level 1: a card.
            panel: Color32::from_rgb(0x1b, 0x1c, 0x1e),
            // Level 2: a field, a chip or a row inside a card.
            surface: Color32::from_rgb(0x26, 0x27, 0x2a),
            surface_hover: Color32::from_rgb(0x23, 0x24, 0x27),
            surface_active: Color32::from_rgb(0x2e, 0x2f, 0x33),
            outline: Color32::from_rgb(0x2e, 0x2f, 0x33),
            text: Color32::from_rgb(0xf2, 0xf3, 0xf5),
            // 8.5:1 on a card, 6.6:1 on a selected row.
            secondary: Color32::from_rgb(0xb5, 0xb7, 0xba),
            dim: Color32::from_rgb(0xb5, 0xb7, 0xba),
            // The neutral theme's accent is the text white; its green is
            // kept for badges and unread marks (`brand`).
            accent: Color32::from_rgb(0xf2, 0xf3, 0xf5),
            // The accent at 80% over a card, the reference's hover.
            accent_hover: Color32::from_rgb(0xc6, 0xc7, 0xc9),
            on_accent: Color32::from_rgb(0x0a, 0x0a, 0x0a),
            danger: Color32::from_rgb(0xfb, 0x50, 0x61),
            danger_fill: Color32::from_rgb(0xd4, 0x2a, 0x3a),
            warning: Color32::from_rgb(0xff, 0xd2, 0x79),
            // Level 3: menus, popovers and dialogs.
            overlay: Color32::from_rgb(0x38, 0x39, 0x3e),
            shadow: Color32::from_black_alpha(140),
            // The conversation's card, a shade under the list's so the
            // bubbles stand out.
            chat: Color32::from_rgb(0x17, 0x18, 0x1a),
            bubble_in: Color32::from_rgb(0x26, 0x27, 0x2a),
            bubble_out: Color32::from_rgb(0x14, 0x4d, 0x37),
            link: Color32::from_rgb(0x21, 0xc0, 0x63),
            read: Color32::from_rgb(0x53, 0xbd, 0xeb),
            bubbles: BubbleStyle::WhatsApp,
            showcase: Showcase::Dark,
            notify: None,
        }
    }

    /// A dark theme in the neutral greys of macOS, with bubbles shaped and
    /// coloured as a default Mac's Messages draws them: others' in its grey,
    /// yours in iMessage blue with white text, shaded down the view. The
    /// accent is the system blue, as on the Mac.
    pub fn messages() -> Self {
        Self {
            dark: true,
            window: Color32::from_rgb(0x1e, 0x1e, 0x1e),
            panel: Color32::from_rgb(0x26, 0x26, 0x27),
            surface: Color32::from_rgb(0x32, 0x32, 0x34),
            surface_hover: Color32::from_rgb(0x3a, 0x3a, 0x3c),
            surface_active: Color32::from_rgb(0x46, 0x46, 0x49),
            outline: Color32::from_rgb(0x38, 0x38, 0x3a),
            text: Color32::from_rgb(0xf5, 0xf5, 0xf7),
            secondary: Color32::from_rgb(0xae, 0xae, 0xb2),
            dim: Color32::from_rgb(0xa4, 0xa4, 0xa9),
            // `NSColor.systemBlue` in Dark Aqua, lightening on hover to
            // Messages' own lighter blue, white on it as on the Mac.
            accent: Color32::from_rgb(0x00, 0x91, 0xff),
            accent_hover: Color32::from_rgb(0x40, 0x9c, 0xff),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xff, 0x45, 0x3a),
            danger_fill: Color32::from_rgb(0xd0, 0x30, 0x2a),
            warning: Color32::from_rgb(0xff, 0xd6, 0x0a),
            overlay: Color32::from_rgb(0x2c, 0x2c, 0x2e),
            shadow: Color32::from_black_alpha(150),
            chat: Color32::from_rgb(0x1e, 0x1e, 0x1e),
            bubble_in: MESSAGES_GRAY_DARK,
            bubble_out: MESSAGES_BLUE_DARK[0],
            link: Color32::from_rgb(0x64, 0xd2, 0xff),
            read: Color32::from_rgb(0x64, 0xd2, 0xff),
            bubbles: BubbleStyle::Messages,
            showcase: Showcase::No,
            notify: None,
        }
    }

    /// The Messages theme in macOS's light greys, with Messages' light grey
    /// and its light iMessage blue, white text on it.
    pub fn messages_light() -> Self {
        Self {
            dark: false,
            window: Color32::WHITE,
            panel: Color32::from_rgb(0xf2, 0xf2, 0xf4),
            surface: Color32::from_rgb(0xe8, 0xe8, 0xea),
            surface_hover: Color32::from_rgb(0xde, 0xde, 0xe0),
            surface_active: Color32::from_rgb(0xd1, 0xd1, 0xd6),
            outline: Color32::from_rgb(0xd8, 0xd8, 0xdc),
            text: Color32::from_rgb(0x1d, 0x1d, 0x1f),
            secondary: Color32::from_rgb(0x5e, 0x5e, 0x63),
            dim: Color32::from_rgb(0x64, 0x64, 0x69),
            // `NSColor.systemBlue` in Aqua, deepening on hover to the
            // Mac's own deeper blue, `NSColor.linkColor`.
            accent: Color32::from_rgb(0x00, 0x88, 0xff),
            accent_hover: Color32::from_rgb(0x00, 0x68, 0xda),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xd7, 0x00, 0x15),
            danger_fill: Color32::from_rgb(0xd7, 0x00, 0x15),
            warning: Color32::from_rgb(0xa0, 0x5a, 0x00),
            overlay: Color32::WHITE,
            shadow: Color32::from_black_alpha(LIGHT_SHADOW_ALPHA),
            chat: Color32::WHITE,
            bubble_in: MESSAGES_GRAY_LIGHT,
            bubble_out: MESSAGES_BLUE_LIGHT[0],
            link: Color32::from_rgb(0x00, 0x66, 0xcc),
            read: Color32::from_rgb(0x00, 0x66, 0xcc),
            bubbles: BubbleStyle::Messages,
            showcase: Showcase::No,
            notify: None,
        }
    }

    /// The showcase's light theme: the dark theme's four levels of
    /// elevation in cool, neutral greys (Instagram's and Messenger's light
    /// modes), white on top. Same structure as [`Palette::dark`]: only the
    /// colours differ (`decisoes/2026-12-12-claro-igual-escuro.md`).
    pub fn light() -> Self {
        Self {
            dark: false,
            // Level 0: the window, around and between the cards.
            window: Color32::from_rgb(0xf0, 0xf1, 0xf3),
            // Level 1: a card.
            panel: Color32::from_rgb(0xf7, 0xf8, 0xf9),
            // Level 2: a field, a chip or a row inside a card.
            surface: Color32::from_rgb(0xed, 0xee, 0xf1),
            surface_hover: Color32::from_rgb(0xf2, 0xf3, 0xf5),
            surface_active: Color32::from_rgb(0xe3, 0xe5, 0xe9),
            outline: Color32::from_rgb(0xe3, 0xe5, 0xe9),
            text: Color32::from_rgb(0x1a, 0x1a, 0x1a),
            secondary: Color32::from_rgb(0x62, 0x64, 0x68),
            dim: Color32::from_rgb(0x62, 0x64, 0x68),
            // Neutral accent, the text's own near black; green stays for
            // badges (`brand`).
            accent: Color32::from_rgb(0x1a, 0x1a, 0x1a),
            accent_hover: Color32::from_rgb(0x4a, 0x4b, 0x4d),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xea, 0x00, 0x38),
            danger_fill: Color32::from_rgb(0xea, 0x00, 0x38),
            warning: Color32::from_rgb(0xff, 0xb9, 0x38),
            // Level 3: menus, popovers and dialogs.
            overlay: Color32::from_rgb(0xff, 0xff, 0xff),
            shadow: Color32::from_black_alpha(LIGHT_SHADOW_ALPHA),
            // The conversation's card.
            chat: Color32::from_rgb(0xff, 0xff, 0xff),
            bubble_in: Color32::from_rgb(0xee, 0xf0, 0xf3),
            bubble_out: Color32::from_rgb(0xd5, 0xf0, 0xe2),
            link: Color32::from_rgb(0x1b, 0x87, 0x55),
            read: Color32::from_rgb(0x00, 0x7b, 0xfc),
            bubbles: BubbleStyle::WhatsApp,
            showcase: Showcase::Light,
            notify: None,
        }
    }

    /// The fill of a card inside a bubble: a quoted reply, a link preview,
    /// a document. In the dark it is the window at 30%, a shade below the
    /// bubble. In the light the window wash vanished on the pale bubbles
    /// (1.02:1), so the card is lifted with a 70% white wash instead: it
    /// stands apart from the bubble and the secondary text on it gains
    /// contrast (5.0:1 to 5.6:1 on your own bubble). Messages keeps its own.
    pub fn bubble_inset_fill(&self) -> Color32 {
        if self.bubbles == BubbleStyle::Messages {
            self.window.gamma_multiply(0.35)
        } else if self.dark {
            self.window.gamma_multiply(0.3)
        } else {
            Color32::WHITE.gamma_multiply(0.7)
        }
    }

    /// The two ends of the gradient your own bubbles run through in the
    /// Messages style, top of the view to bottom: ChatKit draws them with a
    /// dynamic gradient (`CKUIBehavior.shouldUseDynamicGradient`, on for the
    /// Mac). [`Palette::bubble_out`] is the top, the lighter end, against
    /// which the text on the bubble is checked. `None` elsewhere.
    pub fn bubble_out_gradient(&self) -> Option<(Color32, Color32)> {
        (self.bubbles == BubbleStyle::Messages).then(|| {
            let [_, bottom] = if self.dark {
                MESSAGES_BLUE_DARK
            } else {
                MESSAGES_BLUE_LIGHT
            };
            (self.bubble_out, bottom)
        })
    }

    /// Whether this is the Messages theme's glass: a frosted header, glass
    /// pills and tints, on every platform. Whether the desktop also shows
    /// through the window is [`crate::backdrop::active`].
    pub fn vibrant(&self) -> bool {
        self.bubbles == BubbleStyle::Messages
    }

    /// The chat list's background. Over a window's material it only darkens
    /// it a little; without one, it is the panel's own colour.
    pub fn sidebar(&self) -> Color32 {
        if self.vibrant() && crate::backdrop::active() {
            self.panel.gamma_multiply(SIDEBAR_TINT)
        } else {
            self.panel
        }
    }

    /// The brand green of badges, unread counts and typing: the
    /// showcase keeps it apart from its neutral accent; other themes use
    /// their accent.
    /// The colour of unread dots and counts: the user's pick, else the brand.
    pub fn dot(&self) -> Color32 {
        self.notify.unwrap_or_else(|| self.brand())
    }

    /// The backgrounds an unread mark can sit on: the list, a hovered or
    /// selected row, and the window.
    pub fn dot_backgrounds(&self) -> [Color32; 4] {
        [
            self.panel,
            self.window,
            self.surface_hover,
            self.surface_active,
        ]
    }

    /// Ink for a count drawn on the dot: the brand's own, or white or
    /// near-black for a picked colour, whichever reads better.
    pub fn dot_ink(&self) -> Color32 {
        match self.notify {
            None => self.on_accent,
            Some(fill) => {
                // Pure black: against near-black the worst mid-tone falls to 4.3:1.
                if contrast(Color32::WHITE, fill) >= contrast(Color32::BLACK, fill) {
                    Color32::WHITE
                } else {
                    Color32::BLACK
                }
            }
        }
    }

    pub fn brand(&self) -> Color32 {
        if self.showcase_dark() {
            Color32::from_rgb(0x21, 0xc0, 0x63)
        } else if self.showcase == Showcase::Light {
            Color32::from_rgb(0x1d, 0xaa, 0x61)
        } else {
            self.accent
        }
    }

    /// Fill of every filled green button (text pill, next disc, confirm
    /// disc): the deeper green #008069 in both modes, so white reads on it at
    /// 4.9:1. Badges, rings, links and dots keep [`Palette::brand`].
    pub fn button_primary(&self) -> Color32 {
        Color32::from_rgb(0x00, 0x80, 0x69)
    }

    /// [`Palette::button_primary`] hovered (`0`) or pressed (`1`): one or
    /// two steps darker, never lighter, so its label keeps its contrast.
    pub fn button_primary_step(&self, step: u8) -> Color32 {
        let toward_black = match step {
            0 => 0.0,
            1 => 0.14,
            _ => 0.26,
        };
        self.button_primary()
            .lerp_to_gamma(Color32::BLACK, toward_black)
    }

    /// Label and icon ink on [`Palette::button_primary`] and its steps.
    pub fn on_button_primary(&self, _fill: Color32) -> Color32 {
        Color32::WHITE
    }

    /// The idle underline of every form field: a neutral grey that holds
    /// 3:1 against each surface a field sits on (window, card, row,
    /// dialog, chat) in both modes.
    pub fn input_line(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(0x8a, 0x8d, 0x91)
        } else {
            Color32::from_rgb(0x86, 0x86, 0x86)
        }
    }

    /// [`Palette::input_line`] under the pointer: one step stronger.
    pub fn input_line_hover(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(0xa6, 0xa9, 0xad)
        } else {
            Color32::from_rgb(0x66, 0x66, 0x66)
        }
    }

    /// A focused form field's 2 px underline: the brand green on the dark
    /// theme, the deeper button green on the light one (the brand green
    /// holds only 3:1 on white).
    pub fn input_focus(&self) -> Color32 {
        if self.dark {
            self.brand()
        } else {
            self.button_primary()
        }
    }

    /// Whether this is the dark showcase or a palette derived from it, such
    /// as [`Palette::on_bubble`]'s: a bubble's contents keep the showcase's
    /// rules (no raised edge, no shadow) though their greys moved.
    pub fn showcase_dark(&self) -> bool {
        self.showcase == Showcase::Dark
    }

    /// The palette with its showcase family read from its colours. Call it
    /// on a palette as the theme resolves it, before a chat theme changes the
    /// sent bubble or wallpaper: a custom theme equal to Dark or Light is
    /// that showcase.
    pub fn classified(mut self) -> Self {
        if self.same_family(&Self::dark()) {
            self.showcase = Showcase::Dark;
        } else if self.same_family(&Self::light()) {
            self.showcase = Showcase::Light;
        }
        self
    }

    /// Same theme, give or take the greys [`Palette::on_bubble`] adjusts.
    fn same_family(&self, theme: &Self) -> bool {
        self.dark == theme.dark
            && self.bubbles == theme.bubbles
            && self.chat == theme.chat
            && self.bubble_in == theme.bubble_in
            && self.bubble_out == theme.bubble_out
            && self.window == theme.window
    }

    /// A menu row's hover and the line between menu groups: a step from the
    /// popup's own fill toward the text, so it shows on any monitor (about
    /// 1.2:1 to 1.4:1 against [`Self::popover`]).
    pub fn menu_hover(&self) -> Color32 {
        blend(
            self.popover(),
            self.text,
            if self.dark { 0.12 } else { 0.10 },
        )
    }

    /// The fill of a popup (menu, list of choices, context menu): on a dark
    /// theme a step above the settings card, so a popup over a card does not
    /// melt into it; on a light theme the menu's own white.
    pub fn popover(&self) -> Color32 {
        if self.dark {
            blend(self.group_fill(), self.text, 0.07)
        } else {
            self.overlay
        }
    }

    /// The 1 px edge of a popup: at least 3:1 against the settings card and
    /// the page, so the popup's outline shows where its fill alone would not.
    /// Popups have no shadow.
    pub fn popover_edge(&self) -> Color32 {
        blend(
            self.popover(),
            self.text,
            if self.dark { 0.36 } else { 0.54 },
        )
    }

    /// A hovered or open row's card: on the dark showcase, the picked
    /// row's own level.
    pub fn highlight(&self) -> Color32 {
        if self.showcase_dark() {
            // Under the menus' level, so a menu over a picked row keeps
            // its edges.
            self.surface_active
        } else {
            self.surface_hover
        }
    }

    /// A row's card while the pointer presses it: on the dark showcase,
    /// white at 20 % (WDS `surface-pressed`).
    pub fn pressed(&self) -> Color32 {
        if self.showcase_dark() {
            Color32::from_white_alpha(51)
        } else {
            self.surface_active
        }
    }

    /// A settings group's card: a step above the page on the dark showcase,
    /// the warm grey under the white page on the light one.
    pub fn group_fill(&self) -> Color32 {
        if self.showcase_dark() {
            self.overlay
        } else if self.showcase != Showcase::No {
            self.surface
        } else {
            blend(self.panel, self.surface, 0.5)
        }
    }

    /// A settings row under the pointer: a light step over its card.
    pub fn group_hover(&self) -> Color32 {
        blend(self.group_fill(), self.surface_active, 0.25)
    }

    /// A settings row while the pointer presses it.
    pub fn group_pressed(&self) -> Color32 {
        blend(self.group_fill(), self.surface_active, 0.5)
    }

    /// A text field inside a settings group.
    pub fn field_fill(&self) -> Color32 {
        if !self.dark { self.panel } else { self.surface }
    }

    /// The picked row of a list on the sidebar: one step above it.
    pub fn list_selected(&self) -> Color32 {
        self.surface
    }

    /// A list row under the pointer: half the picked row's step.
    pub fn list_hover(&self) -> Color32 {
        blend(self.sidebar(), self.surface, 0.5)
    }

    /// Secondary text and icons: on the dark showcase, white at 70 % over
    /// whatever lies under it, the secondary text's own grey on a card.
    pub fn deemphasized(&self) -> Color32 {
        if self.showcase_dark() {
            Color32::from_white_alpha(178)
        } else {
            self.dim
        }
    }

    /// The hairline between the rail, the list and the conversation: on the
    /// dark showcase, the field level, as the cards already stand apart.
    pub fn pane_edge(&self) -> Color32 {
        self.outline
    }

    /// The navigation rail's background: the chat list's, one shade darker,
    /// so the two read as separate columns without a line between them. A
    /// translucent sidebar darkens the same way, with a little more of it
    /// opaque.
    pub fn rail(&self) -> Color32 {
        // The rail is the navigation bar's own tone.
        self.window
    }

    /// The conversation's background on a vibrant theme: mostly `color`,
    /// with a little of the material behind the window showing through.
    pub fn vibrant_chat(&self, color: Color32) -> Color32 {
        color.gamma_multiply(CHAT_TINT)
    }

    /// The veil of a vibrant header over the frosted messages under it, a
    /// light one: its name and buttons sit on pills of their own.
    pub fn vibrant_header(&self, color: Color32) -> Color32 {
        // A light veil over dark content reads as fog where a dark one
        // reads as shade, so the light palette's is thinner.
        color.gamma_multiply(if self.dark {
            HEADER_TINT
        } else {
            LIGHT_HEADER_TINT
        })
    }

    /// A glass pill under a vibrant header's name or buttons: much more of
    /// `color` than the veil, so text on it reads over any picture.
    pub fn vibrant_pill(&self, color: Color32) -> Color32 {
        // White glass reads as an opaque box well before dark glass does.
        color.gamma_multiply(if self.dark {
            PILL_TINT
        } else {
            LIGHT_PILL_TINT
        })
    }

    /// A see-through tint of the text colour, for surfaces over a vibrant
    /// window's material: white in a dark palette and black in a light one,
    /// `strength` of the way to opaque, so the blur shows through.
    pub fn tint(&self, strength: f32) -> Color32 {
        let [r, g, b, _] = self.text.to_srgba_unmultiplied();
        Color32::from_rgba_unmultiplied(r, g, b, (strength * 255.0).round() as u8)
    }

    /// Glass: what floats over a vibrant conversation, such as the header's
    /// pills, the composer and the day chips.
    pub fn glass(&self) -> Color32 {
        self.vibrant_pill(self.chat)
    }

    /// The faint edge around glass.
    pub fn glass_edge(&self) -> Stroke {
        Stroke::new(1.0, self.text.gamma_multiply(0.08))
    }

    /// The palette for a message bubble's contents. Secondary and dim text,
    /// and the read ticks, move toward the text colour just far enough to
    /// stay readable on the bubble: a grey that reads on the panel can vanish
    /// on the outgoing bubble. Works for custom themes as well.
    pub fn on_bubble(&self, own: bool) -> Self {
        let fill = if own { self.bubble_out } else { self.bubble_in };
        // A sent bubble the reader recoloured may not take the theme's text:
        // white or near-black, whichever reads better on it.
        if own && contrast(self.text, fill) < 4.5 {
            let (light, dark) = (Color32::WHITE, Color32::from_rgb(0x11, 0x14, 0x15));
            let text = if contrast(light, fill) >= contrast(dark, fill) {
                light
            } else {
                dark
            };
            return Self { text, ..*self }.on_bubble_checked(own);
        }
        self.on_bubble_checked(own)
    }

    fn on_bubble_checked(&self, own: bool) -> Self {
        let fill = if own { self.bubble_out } else { self.bubble_in };
        if self.showcase_dark() {
            // WDS `bubble-meta`: time, ticks and secondary text in white at
            // 60 % on either bubble; read ticks in `icon-ack`.
            // The text token of a recoloured bubble may be the dark one; time,
            // ticks and secondary text move toward it until they read.
            let meta = shown_on(fill, self.deemphasized());
            let meta = readable_on(fill, meta, self.text, 4.5);
            return Self {
                secondary: meta,
                dim: meta,
                read: readable_on(fill, Color32::from_rgb(0x53, 0xbd, 0xeb), self.text, 3.0),
                // The green vanishes on an orange or red bubble.
                link: readable_on(fill, self.link, self.text, 4.5),
                ..*self
            };
        }
        // Buttons and icons inside a bubble tint it with the accent, which in
        // Messages is the bubble's own blue: draw them white on your own.
        let own_messages = own && self.bubbles == BubbleStyle::Messages;
        // Light Messages draws your own bubble saturated, with white on it.
        if own_messages && !self.dark {
            let soft = Color32::WHITE.lerp_to_gamma(fill, 0.2);
            return Self {
                text: Color32::WHITE,
                secondary: readable_on(fill, soft, Color32::WHITE, 4.5),
                dim: readable_on(fill, soft, Color32::WHITE, 4.5),
                link: Color32::WHITE,
                read: Color32::WHITE,
                // Cards inside the bubble wash it with the window colour,
                // and buttons tint it with the accent: darker blue and white
                // keep both visible under white text.
                window: fill.lerp_to_gamma(Color32::BLACK, 0.55),
                accent: Color32::WHITE,
                accent_hover: Color32::WHITE,
                on_accent: fill,
                ..*self
            };
        }
        let (accent, on_accent) = if own_messages {
            (Color32::WHITE, fill)
        } else {
            (self.accent, self.on_accent)
        };
        Self {
            secondary: readable_on(fill, self.secondary, self.text, 4.5),
            dim: readable_on(fill, self.dim, self.text, 4.5),
            // Icons need 3:1 (WCAG 1.4.11).
            read: readable_on(fill, self.read, self.text, 3.0),
            accent,
            accent_hover: if own_messages {
                accent
            } else {
                self.accent_hover
            },
            on_accent,
            // The palette's cyan all but vanishes on the blue; white, as in
            // the light palette and in Messages, stands out.
            link: if own_messages {
                Color32::WHITE
            } else {
                readable_on(fill, self.link, self.text, 4.5)
            },
            ..*self
        }
    }

    /// The green of a text action inside a message bubble (a contact card's
    /// "Chat"): the palette's link colour, pushed toward the text colour
    /// just far enough to read at 4.5:1 on the bubble it sits on. Call it on
    /// the bubble's palette ([`Palette::on_bubble`]).
    pub fn bubble_action(&self, own: bool) -> Color32 {
        let fill = if own { self.bubble_out } else { self.bubble_in };
        readable_on(fill, self.link, self.text, 4.5)
    }

    /// The hairline that divides a bubble's card from its action strip.
    pub fn bubble_divider(&self) -> Stroke {
        Stroke::new(1.0, self.secondary.gamma_multiply(0.2))
    }

    /// The soft shadow that lifts message bubbles and date chips off the
    /// wallpaper: two points down with a short blur, a little denser than
    /// the palette's own shadow colour, so custom themes steer it. A shadow
    /// alone barely darkens a dark chat; [`Palette::raised_edge`] lights
    /// the top as well.
    pub fn bubble_shadow(&self) -> egui::epaint::Shadow {
        // The reference separates surfaces by fill steps and dividers only.
        egui::epaint::Shadow::NONE
    }

    /// The shadow under a surface that floats over the window for a moment:
    /// menus, toasts, the emoji picker, and egui's own popups.
    pub fn float_shadow(&self) -> egui::epaint::Shadow {
        // The reference separates surfaces by fill steps and dividers only.
        egui::epaint::Shadow::NONE
    }

    /// The deeper shadow under a modal surface that holds the window until
    /// it closes: dialogs, the update dialog, and the image preview.
    pub fn modal_shadow(&self) -> egui::epaint::Shadow {
        // The reference separates surfaces by fill steps and dividers only.
        egui::epaint::Shadow::NONE
    }

    /// The palette's shadow colour, no heavier than the light theme's: a
    /// dark palette's own shadow is meant for popups and menus, and under
    /// every bubble it weighed on an otherwise flat theme.
    pub fn lift_shadow(&self) -> Color32 {
        let [r, g, b, a] = self.shadow.to_srgba_unmultiplied();
        Color32::from_rgba_unmultiplied(r, g, b, a.min(LIGHT_SHADOW_ALPHA))
    }

    /// The faint light along the top edge of a raised surface of colour
    /// `fill`. In a dark theme the fill moves a little toward the text
    /// colour, so it follows every dark palette, mid-dark ones included; in
    /// a light one, where the text is dark, it moves toward white instead,
    /// which shows on tinted surfaces and vanishes on white ones.
    pub fn raised_edge(&self, fill: Color32) -> Color32 {
        fill
    }

    /// Group-sender color derived from the avatar hue.
    pub fn sender(&self, hue: f32) -> Color32 {
        if self.showcase_dark() {
            // WDS profile palette, content tones: green, orange, pink,
            // purple, red, sky blue, teal, yellow.
            const NAMES: [Color32; 8] = [
                Color32::from_rgb(0x25, 0xd3, 0x66),
                Color32::from_rgb(0xfc, 0x97, 0x75),
                Color32::from_rgb(0xff, 0x72, 0xa1),
                Color32::from_rgb(0xa7, 0x91, 0xff),
                Color32::from_rgb(0xfb, 0x50, 0x61),
                Color32::from_rgb(0x53, 0xbd, 0xeb),
                Color32::from_rgb(0x42, 0xc7, 0xb8),
                Color32::from_rgb(0xff, 0xd2, 0x79),
            ];
            let index = (hue.rem_euclid(360.0) / 360.0 * NAMES.len() as f32) as usize;
            return NAMES[index.min(NAMES.len() - 1)];
        }
        if self.dark {
            hsl(hue, 0.6, 0.68)
        } else {
            hsl(hue, 0.65, 0.38)
        }
    }

    /// Avatar background derived from the chat hue.
    pub fn avatar(&self, hue: f32) -> Color32 {
        let (saturation, lightness) = if self.dark {
            (0.38, 0.42)
        } else {
            (0.45, 0.62)
        };
        hsl(hue, saturation, lightness)
    }
}

impl fastframe_theme::Palette for Palette {
    fn base(base: fastframe_theme::Base) -> Self {
        match base {
            fastframe_theme::Base::Dark => Self::dark(),
            fastframe_theme::Base::Light => Self::light(),
        }
    }

    fn set(&mut self, name: &str, color: Color32) -> bool {
        match name {
            "window" => self.window = color,
            "panel" => self.panel = color,
            "surface" => self.surface = color,
            "surface_hover" => self.surface_hover = color,
            "surface_active" => self.surface_active = color,
            "outline" => self.outline = color,
            "text" => self.text = color,
            "secondary" => self.secondary = color,
            "dim" => self.dim = color,
            "accent" => self.accent = color,
            "accent_hover" => self.accent_hover = color,
            "on_accent" => self.on_accent = color,
            "danger" => self.danger = color,
            "danger_fill" => self.danger_fill = color,
            "warning" => self.warning = color,
            "overlay" => self.overlay = color,
            "shadow" => self.shadow = color,
            "chat" => self.chat = color,
            "bubble_in" => self.bubble_in = color,
            "bubble_out" => self.bubble_out = color,
            "link" => self.link = color,
            "read" => self.read = color,
            _ => return false,
        }
        true
    }

    /// Spotifast palettes share the sixteen interface colours. Derive the
    /// chat-only colours when importing one, while keeping explicit ZapFast
    /// overrides.
    fn derive(&mut self, given: &std::collections::BTreeSet<&str>) {
        if given.contains("window") && !given.contains("chat") {
            self.chat = self.window;
        }
        // Bubbles stand a little further from the chat than the interface's
        // surfaces do, keeping text on them at 4.5:1 in every shared palette.
        if given.contains("surface") && !given.contains("bubble_in") {
            self.bubble_in = self.surface.lerp_to_gamma(self.text, 0.05);
        }
        if given.contains("accent") {
            if !given.contains("bubble_out") {
                // Less of the accent where that much would leave the text
                // under 4.5:1 (Catppuccin Frappe's mauve).
                let mut tint = 0.24;
                self.bubble_out = self.surface.lerp_to_gamma(self.accent, tint);
                while tint > 0.1 && contrast(self.text, self.bubble_out) < 4.5 {
                    tint -= 0.02;
                    self.bubble_out = self.surface.lerp_to_gamma(self.accent, tint);
                }
            }
            if !given.contains("link") {
                self.link = self.accent;
            }
            if !given.contains("read") {
                self.read = self.accent;
            }
        }
        if given.contains("panel") && !given.contains("overlay") {
            self.overlay = self.panel;
        }
        if given.contains("danger") && !given.contains("danger_fill") {
            self.danger_fill = fill_for_white(self.danger);
        }
    }
}

/// How strong the tint of a field over a vibrant window is, and of a row
/// under the pointer and a selected one.
pub const TINT_FIELD: f32 = 0.08;
pub const TINT_HOVER: f32 = 0.06;
pub const TINT_SELECTED: f32 = 0.12;
// Messages' balloon colours, as ChatKit's asset catalogue defines them
// (`/System/iOSSupport/System/Library/PrivateFrameworks/ChatKit.framework/
// Resources/Assets.car`, macOS 27 build 26A428, `assetutil --info`) and
// `CKUITheme` resolves them for light and dark. Others' balloons are
// `gray_balloonColors`, flat. Your own are iMessage blue, `blue_balloonColors`
// (`CKBlueBalloonColor0` to `CKBlueBalloonColor1`) in their default
// appearances, as a Mac with default settings draws them. White text on
// them is Apple's choice and falls short of WCAG AA (about 1.9:1 at the
// light top, 3.3:1 at the dark bottom); see `own_messages_bubbles_follow_apple`.
/// Messages' grey for others' balloons in the light appearance.
pub const MESSAGES_GRAY_LIGHT: Color32 = Color32::from_rgb(0xe9, 0xe9, 0xeb);
/// Messages' grey for others' balloons in the dark appearance.
pub const MESSAGES_GRAY_DARK: Color32 = Color32::from_rgb(0x3b, 0x3b, 0x3d);
/// iMessage blue, top and bottom, in the light appearance.
pub const MESSAGES_BLUE_LIGHT: [Color32; 2] = [
    Color32::from_rgb(0x5a, 0xc8, 0xfa),
    Color32::from_rgb(0x00, 0x88, 0xff),
];
/// iMessage blue, top and bottom, in the dark appearance.
pub const MESSAGES_BLUE_DARK: [Color32; 2] = [
    Color32::from_rgb(0x40, 0x9c, 0xff),
    Color32::from_rgb(0x00, 0x91, 0xff),
];

/// How opaque a vibrant theme's header is over the messages under it.
const HEADER_TINT: f32 = 0.3;
/// The same in a light palette, where a veil over dark content reads as fog.
const LIGHT_HEADER_TINT: f32 = 0.2;
/// How opaque the glass pills under a vibrant header's name and buttons are.
const PILL_TINT: f32 = 0.72;
/// The same in a light palette.
const LIGHT_PILL_TINT: f32 = 0.5;
/// How opaque a vibrant theme's conversation background is.
const CHAT_TINT: f32 = 0.82;
/// How much of the panel colour tints a vibrant sidebar.
const SIDEBAR_TINT: f32 = 0.35;
/// The light palette's shadow opacity, the most a raised surface casts.
const LIGHT_SHADOW_ALPHA: u8 = 50;
/// How thick the raised edge is, in points.
pub const RAISED_EDGE: f32 = 1.0;

/// Converts HSL to color bytes for non-egui drawing.
pub fn hsl_rgb(hue: f32, saturation: f32, lightness: f32) -> [u8; 3] {
    let color = hsl(hue, saturation, lightness);
    [color.r(), color.g(), color.b()]
}

fn hsl(hue: f32, saturation: f32, lightness: f32) -> Color32 {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let sector = hue / 60.0;
    let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = lightness - chroma / 2.0;
    let channel = |value: f32| ((value + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(channel(r), channel(g), channel(b))
}

pub const RADIUS: u8 = 8;
pub const RADIUS_SMALL: u8 = 4;
pub const FOCUS_STROKE_WIDTH: f32 = 1.0;
pub const ROW_HEIGHT: f32 = 76.0;
pub const TOP_BAR_HEIGHT: f32 = 60.0;

// Settings groups (contratos/configuracoes.md, v2).
/// Corner of a settings group's card.
pub const GROUP_RADIUS: u8 = 16;
/// Space inside a group's card on either side of its rows.
pub const GROUP_PAD_X: f32 = 16.0;
/// Space between two groups.
pub const GROUP_GAP: f32 = 32.0;
/// Space between a group's header and its card.
pub const GROUP_HEADER_GAP: f32 = 8.0;
/// Least height of a settings row.
pub const SETTING_ROW_MIN: f32 = 56.0;
/// Space above and below a settings row's text.
pub const SETTING_ROW_PAD_Y: f32 = 12.0;
/// Corner of a filled settings field.
pub const FIELD_RADIUS: u8 = 10;

pub fn regular(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::Regular.font_id(size)
}

pub fn medium(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::Medium.font_id(size)
}

pub fn semibold(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::SemiBold.font_id(size)
}

pub fn bold(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::Bold.font_id(size)
}

/// Semantic type roles. Text picks a role, never a size: each role fixes
/// size, weight and line height on the ten-step scale (11, 12, 12.5, 13,
/// 13.5, 14, 16, 18, 22, 32). Line heights sit on the 4 px grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextStyle {
    /// 32 regular: the title of the sign-in screen.
    Display,
    /// 32 bold: a pairing code to read out.
    Code,
    /// 22 bold: the title of a page or a panel ("Chats", a call peer).
    TitlePage,
    /// 22 medium: the title of a dialog or of a sign-in step.
    TitleDialog,
    /// 22 regular: a large light line (the wordmark, a poll question).
    Headline,
    /// 22 regular: an emoji shown on its own (suggestions, reactions).
    Emoji,
    /// 18 bold: the title of a section or of a small dialog.
    TitleSection,
    /// 18 semibold: the title in a header bar.
    TitleHeader,
    /// 18 regular: a lead line (sign-in steps, showcase names).
    Lead,
    /// 16 bold: the title of a sub-page in the chat list (Archived).
    TitleSubpage,
    /// 16 semibold: a strong name (an unread chat, a card title).
    TitleCard,
    /// 16 medium: the name in a list row or a chat header.
    ListTitle,
    /// 16 regular: large body text and the value of a text field.
    BodyLarge,
    /// 14 semibold: body text with emphasis.
    BodyStrong,
    /// 14 medium: the label of a button, a tab or a menu item.
    LabelButton,
    /// 14 regular: body text, message text, the second line of a row.
    Body,
    /// 13.5 semibold: a compact title (a quote, a reply card).
    CompactStrong,
    /// 13.5 medium: a compact label (toasts, poll buttons).
    CompactMedium,
    /// 13.5 regular: compact body text (cards, previews, pickers).
    Compact,
    /// 13 semibold: a small title (call strips, tabs, shortcuts).
    SecondaryStrong,
    /// 13 medium: a small label (choices, section heads).
    SecondaryMedium,
    /// 13 regular: secondary text, help and hints.
    Secondary,
    /// 12.5 semibold: a caption title (section labels, strip titles).
    CaptionStrong,
    /// 12.5 medium: a caption label.
    CaptionMedium,
    /// 12.5 regular: a caption under or beside content.
    Caption,
    /// 12 semibold: a count badge or a strong pill.
    Badge,
    /// 12 medium: the label of a chip or a pill.
    MetaMedium,
    /// 12 regular: metadata (timestamps, counts, sizes).
    Meta,
    /// 11 bold: a tiny tag on a thumbnail (a file type).
    Tag,
    /// 11 medium: a tiny label (message footers, speed pills).
    MicroMedium,
    /// 11 regular: the smallest text (message times, fine print).
    Micro,
}

impl TextStyle {
    /// Every role, largest first.
    pub const ALL: [TextStyle; 31] = [
        TextStyle::Display,
        TextStyle::Code,
        TextStyle::TitlePage,
        TextStyle::TitleDialog,
        TextStyle::Headline,
        TextStyle::Emoji,
        TextStyle::TitleSection,
        TextStyle::TitleHeader,
        TextStyle::Lead,
        TextStyle::TitleSubpage,
        TextStyle::TitleCard,
        TextStyle::ListTitle,
        TextStyle::BodyLarge,
        TextStyle::BodyStrong,
        TextStyle::LabelButton,
        TextStyle::Body,
        TextStyle::CompactStrong,
        TextStyle::CompactMedium,
        TextStyle::Compact,
        TextStyle::SecondaryStrong,
        TextStyle::SecondaryMedium,
        TextStyle::Secondary,
        TextStyle::CaptionStrong,
        TextStyle::CaptionMedium,
        TextStyle::Caption,
        TextStyle::Badge,
        TextStyle::MetaMedium,
        TextStyle::Meta,
        TextStyle::Tag,
        TextStyle::MicroMedium,
        TextStyle::Micro,
    ];

    /// The ten sizes of the scale.
    pub const SIZES: [f32; 10] = [11.0, 12.0, 12.5, 13.0, 13.5, 14.0, 16.0, 18.0, 22.0, 32.0];

    /// Size, weight and line height of the role.
    pub const fn spec(self) -> (f32, fastframe_fonts::Weight, f32) {
        use fastframe_fonts::Weight::{Bold, Medium, Regular, SemiBold};
        match self {
            TextStyle::Display => (32.0, Regular, 40.0),
            TextStyle::Code => (32.0, Bold, 40.0),
            TextStyle::TitlePage => (22.0, Bold, 28.0),
            TextStyle::TitleDialog => (22.0, Medium, 28.0),
            TextStyle::Headline | TextStyle::Emoji => (22.0, Regular, 28.0),
            TextStyle::TitleSection => (18.0, Bold, 24.0),
            TextStyle::TitleHeader => (18.0, SemiBold, 24.0),
            TextStyle::Lead => (18.0, Regular, 24.0),
            TextStyle::TitleSubpage => (16.0, Bold, 20.0),
            TextStyle::TitleCard => (16.0, SemiBold, 20.0),
            TextStyle::ListTitle => (16.0, Medium, 20.0),
            TextStyle::BodyLarge => (16.0, Regular, 20.0),
            TextStyle::BodyStrong => (14.0, SemiBold, 20.0),
            TextStyle::LabelButton => (14.0, Medium, 20.0),
            TextStyle::Body => (14.0, Regular, 20.0),
            TextStyle::CompactStrong => (13.5, SemiBold, 20.0),
            TextStyle::CompactMedium => (13.5, Medium, 20.0),
            TextStyle::Compact => (13.5, Regular, 20.0),
            TextStyle::SecondaryStrong => (13.0, SemiBold, 16.0),
            TextStyle::SecondaryMedium => (13.0, Medium, 16.0),
            TextStyle::Secondary => (13.0, Regular, 16.0),
            TextStyle::CaptionStrong => (12.5, SemiBold, 16.0),
            TextStyle::CaptionMedium => (12.5, Medium, 16.0),
            TextStyle::Caption => (12.5, Regular, 16.0),
            TextStyle::Badge => (12.0, SemiBold, 16.0),
            TextStyle::MetaMedium => (12.0, Medium, 16.0),
            TextStyle::Meta => (12.0, Regular, 16.0),
            TextStyle::Tag => (11.0, Bold, 16.0),
            TextStyle::MicroMedium => (11.0, Medium, 16.0),
            TextStyle::Micro => (11.0, Regular, 16.0),
        }
    }

    pub const fn size(self) -> f32 {
        self.spec().0
    }

    pub const fn weight(self) -> fastframe_fonts::Weight {
        self.spec().1
    }

    /// Height of one line of the role, on the 4 px grid. Row geometry and
    /// wrapped paragraphs use it; a `FontId` alone does not carry it.
    pub const fn line_height(self) -> f32 {
        self.spec().2
    }

    /// The font of the role.
    pub fn font(self) -> egui::FontId {
        self.weight().font_id(self.size())
    }

    /// The role in the tabular face, for counting timers: its figures are
    /// all one width, so a timer does not shift as it counts.
    pub fn tabular(self) -> egui::FontId {
        egui::FontId::new(self.size(), tabular_family(self.weight()))
    }

    /// The role's line height for a font of the same size, if the size is
    /// on the scale.
    pub fn line_height_for(font: &egui::FontId) -> Option<f32> {
        TextStyle::ALL
            .iter()
            .find(|style| style.size() == font.size)
            .map(|style| style.line_height())
    }
}

/// The face for counting timers (recording, playback positions): Inter at
/// `weight`, whose figures are all one width, so a timer does not shift as
/// it counts. San Francisco and Segoe UI draw proportional figures.
pub fn tabular(weight: fastframe_fonts::Weight, size: f32) -> egui::FontId {
    egui::FontId::new(size, tabular_family(weight))
}

fn tabular_family(weight: fastframe_fonts::Weight) -> egui::FontFamily {
    egui::FontFamily::Name(format!("zapfast-tabular-{}", weight.name()).into())
}

/// Width of a scroll bar at full size (hovered or dragged).
const SCROLL_BAR_WIDTH: f32 = 8.0;
/// Room between a scroll bar and the edge of its area.
const SCROLL_BAR_OUTER: f32 = 2.0;
/// Room between scrolling content and its bar.
pub const SCROLL_GAP: f32 = 8.0;
/// The lane a scroll area keeps for its bar along the edge it scrolls on,
/// while it has more to show: the bar, its outer margin and [`SCROLL_GAP`].
/// The design system's rule is that a scroll bar never lies over content;
/// the bar floats in this lane and the content ends before it. Code that
/// lays out by hand inside a scroll area subtracts it from widths it took
/// outside the area.
pub const SCROLL_LANE: f32 = SCROLL_BAR_WIDTH + SCROLL_BAR_OUTER + SCROLL_GAP;

/// Installs fonts, icons, and base style.
pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    // A size-bounded image loader on top of egui_extras', so a received
    // thumbnail or photo declaring absurd dimensions cannot allocate past a
    // ceiling (a zero-click DoS otherwise); see `crate::bounded_image`.
    crate::bounded_image::install(ctx);
    // Served by a loader that never forgets them, so `reduce_texture_memory`
    // below cannot leave an icon drawn at two sizes without bytes.
    fastframe_icons::install::<Icon>(ctx);
    // The drawn caption buttons' fallback glyphs.
    fastframe_titlebar::install(ctx);
    // Drop the raw bytes and the decoded pixels once a texture is on the GPU.
    // egui keeps all three copies of every image otherwise, and only ever
    // evicts the textures of SVGs.
    ctx.options_mut(|options| options.reduce_texture_memory = true);
}

/// Applies the palette to egui widgets.
pub fn apply(ctx: &egui::Context, palette: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    let visuals = &mut style.visuals;
    *visuals = if palette.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = palette.dark;
    // Hinting, sub-pixel positions and glyph coverage as the desktop draws
    // them. On Linux coverage stays linear in both themes, as FreeType and
    // cairo draw it; egui's dark curve (2c - c²) made text heavier than GTK's.
    text_rendering().apply_to_visuals(visuals);
    visuals.panel_fill = palette.panel;
    visuals.window_fill = palette.overlay;
    visuals.extreme_bg_color = palette.surface;
    visuals.faint_bg_color = palette.surface;
    visuals.code.bg_color = palette.surface;
    visuals.override_text_color = Some(palette.text);
    visuals.weak_text_color = Some(palette.secondary);
    visuals.hyperlink_color = palette.link;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
    visuals.selection.stroke = Stroke::new(FOCUS_STROKE_WIDTH, palette.accent);
    // Menus and dialogs on the dark showcase stand a level above what lies
    // under them by their fill alone, as the reference draws them.
    visuals.window_stroke = Stroke::NONE;
    visuals.window_corner_radius = CornerRadius::same(RADIUS + 2);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS);
    visuals.window_shadow = palette.modal_shadow();
    visuals.popup_shadow = palette.float_shadow();
    let corner = CornerRadius::same(RADIUS_SMALL + 2);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = corner;
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke = Stroke::new(1.0, palette.text);
        widget.expansion = 0.0;
    }
    visuals.widgets.noninteractive.corner_radius = corner;
    visuals.widgets.noninteractive.bg_fill = palette.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.outline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.bg_fill = palette.surface;
    visuals.widgets.inactive.weak_bg_fill = palette.surface;
    visuals.widgets.hovered.bg_fill = palette.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.surface_hover;
    visuals.widgets.active.bg_fill = palette.surface_active;
    visuals.widgets.active.weak_bg_fill = palette.surface_active;
    visuals.widgets.open.bg_fill = palette.surface_hover;
    visuals.widgets.open.weak_bg_fill = palette.surface_hover;
    visuals.text_cursor.stroke = Stroke::new(2.0, palette.accent);
    visuals.grid.striped = false;
    visuals.table.striped = false;
    visuals.slider_trailing_fill = true;
    visuals.handle_shape = egui::style::HandleShape::Circle;

    use egui::FontFamily::{Monospace, Proportional};
    use egui::{FontId, TextStyle};
    style.text_styles = [
        (TextStyle::Small, FontId::new(11.0, Proportional)),
        (TextStyle::Body, FontId::new(14.0, Proportional)),
        (TextStyle::Button, FontId::new(14.0, Proportional)),
        (TextStyle::Heading, FontId::new(22.0, Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, Monospace)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size = Vec2::new(40.0, 28.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: SCROLL_BAR_WIDTH,
        floating_width: 6.0,
        floating_allocated_width: SCROLL_LANE,
        handle_min_length: 28.0,
        bar_inner_margin: 3.0,
        bar_outer_margin: SCROLL_BAR_OUTER,
        dormant_background_opacity: 0.0,
        dormant_handle_opacity: 0.0,
        active_background_opacity: 0.0,
        active_handle_opacity: 0.55,
        interact_handle_opacity: 0.85,
        foreground_color: true,
        ..egui::style::ScrollStyle::floating()
    };
    style.interaction.selectable_labels = false;
    style.interaction.tooltip_delay = 0.4;
    style.animation_time = 0.12;
    style.url_in_tooltip = false;
    ctx.set_global_style(style);
    crate::ui::look::install(ctx, palette);
}

/// Whether the interface is drawn in the bundled Inter instead of the
/// platform's font (Settings, Appearance, Font).
static INTER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Chooses the interface's typeface and installs it. Call it before
/// [`install`] with the saved choice, and again when the choice changes.
pub fn set_font(ctx: &egui::Context, font: crate::settings::FontChoice) {
    let inter = font == crate::settings::FontChoice::Inter;
    if INTER.swap(inter, std::sync::atomic::Ordering::AcqRel) != inter {
        install_fonts(ctx);
    }
}

/// Whether Inter is the chosen typeface.
#[cfg(test)]
pub fn inter_chosen() -> bool {
    INTER.load(std::sync::atomic::Ordering::Acquire)
}

/// The typeface the interface is asked to draw with: the setting's, and
/// always Inter in tests, so layouts do not depend on the machine.
fn primary_font() -> fastframe_fonts::Primary {
    if cfg!(test) || INTER.load(std::sync::atomic::Ordering::Acquire) {
        fastframe_fonts::Primary::Inter
    } else {
        fastframe_fonts::Primary::System
    }
}

/// The chosen interface font at four weights (the platform's, or Inter
/// where there is none), egui's own fonts behind it, and installed fonts
/// for the scripts it lacks, hinted as the desktop asks. Inter also draws
/// the [`tabular`] timers.
fn install_fonts(ctx: &egui::Context) {
    let primary = primary_font();
    let mut fonts = fastframe_fonts::FontSetup::default()
        .primary(primary)
        .definitions();
    if !cfg!(test) {
        add_showcase_face(&mut fonts);
    }
    add_tabular(&mut fonts);
    text_rendering().apply_to(&mut fonts);
    ctx.set_fonts(fonts);
    crate::markup::fonts_changed(ctx);
}

/// Roboto (variable, `wdth` and `wght` axes; SIL OFL 1.1, from
/// github.com/google/fonts `ofl/roboto`), the reference's interface face.
static ROBOTO: &[u8] = include_bytes!("../assets/fonts/Roboto.ttf");

/// Leads each interface weight family with Roboto at that weight; the chosen
/// face stays behind it for the scripts Roboto lacks. Tests keep Inter so
/// layouts do not depend on this branch's face.
fn add_showcase_face(fonts: &mut egui::FontDefinitions) {
    use fastframe_fonts::Weight;
    for weight in Weight::ALL {
        let name = format!("zapfast-roboto-{}", weight.name());
        let mut data = egui::FontData::from_static(ROBOTO);
        data.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight.value())]);
        fonts
            .font_data
            .insert(name.clone(), std::sync::Arc::new(data));
        fonts
            .families
            .entry(weight.family())
            .or_default()
            .insert(0, name);
    }
}

/// Registers Inter at each weight as the [`tabular`] families, each falling
/// back like the interface family of the same weight.
fn add_tabular(fonts: &mut egui::FontDefinitions) {
    use fastframe_fonts::Weight;
    for weight in Weight::ALL {
        let name = format!("zapfast-tabular-{}", weight.name());
        let mut data = egui::FontData::from_static(fastframe_fonts::INTER);
        data.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight.value())]);
        fonts
            .font_data
            .insert(name.clone(), std::sync::Arc::new(data));
        let mut family = vec![name];
        if let Some(behind) = fonts.families.get(&weight.family()) {
            family.extend(behind.iter().cloned());
        }
        fonts.families.insert(tabular_family(weight), family);
    }
}

/// The desktop's text rendering: read once, on the first window, and kept
/// current by [`follow_text_rendering`].
static TEXT_RENDERING: std::sync::Mutex<Option<fastframe_text::TextRendering>> =
    std::sync::Mutex::new(None);

/// Set when the desktop's text rendering changed and no window has applied
/// it yet.
static TEXT_RENDERING_CHANGED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// How the desktop draws text. The first call reads its settings, which can
/// block for about a second on Linux when the desktop portal does not answer;
/// tests use the platform's defaults, so the machine does not decide them.
pub fn text_rendering() -> fastframe_text::TextRendering {
    *TEXT_RENDERING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get_or_insert_with(|| {
            if cfg!(test) {
                fastframe_text::TextRendering::platform_default()
            } else {
                fastframe_text::detect()
            }
        })
}

/// Follows changes to the desktop's font settings (the desktop portal on
/// Linux) and calls `wake` so a window picks them up through
/// [`apply_text_rendering_change`]. Elsewhere, and without a portal, the
/// settings read at start stay.
pub fn follow_text_rendering(wake: impl Fn() + Send + 'static) {
    let current = text_rendering();
    let watched = fastframe_text::watch::watch(current, move |rendering| {
        *TEXT_RENDERING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(rendering);
        TEXT_RENDERING_CHANGED.store(true, std::sync::atomic::Ordering::Release);
        wake();
    });
    if let Err(error) = watched {
        log::debug!("not following the desktop's font settings: {error}");
    }
}

/// Reinstalls the fonts when the desktop's text rendering changed since the
/// last call. Returns whether it did, so the caller reapplies its visuals.
pub fn apply_text_rendering_change(ctx: &egui::Context) -> bool {
    let changed = TEXT_RENDERING_CHANGED.swap(false, std::sync::atomic::Ordering::AcqRel);
    if changed {
        install_fonts(ctx);
    }
    changed
}

fastframe_icons::icons! {
    /// Every icon the interface draws. Icons Spotifast ships too come from
    /// fastframe-icons (`lucide`); the rest are ZapFast's own files.
    pub enum Icon {
        prefix: "zapfast-icon-",
        directory: "../assets/icons/",
        Archive => "archive",
        ArrowDown => "arrow-down",
        ArrowLeft => "arrow-left",
        ArrowUpRight => "arrow-up-right",
        Ban => "ban",
        Bell => "bell",
        BellOff => "bell-off",
        Calendar => "calendar",
        Camera => "camera",
        Check => "checkmark",
        CheckCheck => "check-check",
        /// Icoonia's single check, cut from its double check: the mark of a
        /// picked round check.
        CheckMark => "check",
        ChevronDown => "chevron-down",
        ChevronLeft => "chevron-left",
        ChevronRight => "chevron-right",
        ChevronUp => "chevron-up",
        ListChecks => "list-checks",
        CircleAlert => "circle-alert",
        CircleCheck => "circle-check",
        CircleHelp => "circle-help",
        CircleMinus => "circle-minus",
        CircleDashed => "circle-dashed",
        CircleX => "circle-x",
        Clock => "clock",
        Contact => "contact",
        Copy => "copy",
        Delete => "delete",
        Dialpad => "dialpad",
    Status => "status",
        Crop => "crop",
        Download => "download",
        Timer => "timer",
        Ellipsis => "ellipsis",
        EllipsisVertical => "ellipsis-vertical",
        Eraser => "eraser",
        ExternalLink => "external-link",
        Eye => "eye",
        EyeOff => "eye-off",
        FileText => "file-text",
        Forward => "forward",
        Gif => "gif",
        Grid => "grid-3x3",
        Heart => "heart",
        Highlighter => "highlighter",
        Image => "image",
        Inbox => "inbox",
        Info => "info",
        Keyboard => "keyboard",
        Key => "key",
        Lightbulb => "lightbulb",
        Link => "link",
        Lock => "lock",
        LockOpen => "lock-open",
        LogOut => "log-out",
        Mail => "mail",
        MapPin => "map-pin",
        Maximize => "maximize",
        MessageCircle => "message-circle",
        Mic => "mic",
        MicOff => "mic-off",
        Minimize => "minimize",
        Minus => "minus",
        Monitor => "monitor",
        Moon => "moon",
        Music => "music",
        Palette => "palette",
        PanelLeft => "panel-left",
        Paperclip => "paperclip",
        Pause => "pause",
        Pencil => "pencil",
        Phone => "phone",
        PhoneIncoming => "phone-incoming",
        PhoneMissed => "phone-missed",
        PhoneOff => "phone-off",
        PhoneOutgoing => "phone-outgoing",
        PhonePlus => "phone-plus",
        Pin => "pin",
        PinOff => "pin-off",
        Play => "play",
        Plus => "plus",
        QrCode => "qr-code",
        Redo => "redo-2",
        Refresh => "refresh",
        RotateLeft => "rotate-ccw",
        RotateRight => "rotate-cw",
        Reply => "reply",
        Search => "search",
        Send => "send",
        Settings => "settings",
        Shield => "shield",
        ShieldOff => "shield-off",
        Smartphone => "smartphone",
        Smile => "smile",
        SmilePlus => "smile-plus",
        Square => lucide "square",
        SquarePen => "square-pen",
        Star => "star",
        StarFill => "star-fill",
        StarOff => "star-off",
        Sticker => "sticker",
        Sun => "sun",
        Tag => "tag",
        Trash => "trash",
        Undo => "undo-2",
        User => "user",
        UserMinus => "user-minus",
        UserClock => "user-clock",
        UserPlus => "user-plus",
        Users => "users",
        Video => "video",
        VideoOff => "video-off",
        ViewOnce => "view-once",
        Volume2 => "volume-2",
        VolumeX => "volume-x",
        WifiOff => "wifi-off",
        X => "x",
    }
}

/// A static icon.
pub fn icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> Response {
    ui.add(icon.image(color, size))
}

/// Paints a centered icon in `rect` without allocating space.
pub fn paint_icon(ui: &egui::Ui, icon: Icon, rect: egui::Rect, size: f32, color: Color32) {
    let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(size));
    icon.image(color, size).paint_at(ui, icon_rect);
}

/// The room an icon button keeps around its icon: one is this much wider
/// than its icon.
pub const ICON_BUTTON_PAD: f32 = 12.0;

/// Frameless icon button with hover color: fastframe-ui's button drawn
/// with its [`FramelessIcon`](fastframe_ui::button_styles::FramelessIcon)
/// style, named for screen readers by its tooltip.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
) -> Response {
    let style = fastframe_ui::button_styles::FramelessIcon { color, hover };
    let response = ui.add(
        fastframe_ui::Button::icon_only(icon.image(color, size))
            .style(&style)
            .icon_size(size)
            // An icon-only button has no name of its own: the tooltip is
            // its name.
            .accessibility_label(tooltip),
    );
    reveal_focus(&response);
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// The button scale: every button's side and the glyph inside it, on the
/// 4/8 grid, measured against WhatsApp Web (`01-design-system/botao-escala.md`).
pub mod button {
    /// A small icon button: closing a bar, clearing a field.
    pub const ICON_SM: f32 = 32.0;
    /// The icon button of headers and bars: its round hover is this wide.
    pub const ICON_MD: f32 = 40.0;
    /// The glyph in a small icon button.
    pub const GLYPH_SM: f32 = 16.0;
    /// The glyph beside the rail's plates.
    pub const GLYPH_MD: f32 = 20.0;
    /// The glyph in a header's buttons and in round buttons.
    pub const GLYPH_LG: f32 = 24.0;
    /// A round filled button: New chat, the newest message.
    pub const CIRCLE_MD: f32 = 40.0;
    /// A large round action: confirming a step.
    pub const CIRCLE_LG: f32 = 48.0;
    /// A small text button.
    pub const TEXT_SM: f32 = 32.0;
    /// A text button.
    pub const TEXT_MD: f32 = 40.0;
    /// The room each side of a text button's label.
    pub const TEXT_PAD: f32 = 16.0;
}

/// Measures of voice messages: the recording bar and the bubble's waveform.
pub mod voice {
    /// The height of a waveform's tallest bar.
    pub const BAR_HEIGHT: f32 = 28.0;
    /// The distance from one waveform bar to the next.
    pub const PITCH: f32 = 3.0;
    /// The width of a waveform bar.
    pub const BAR_WIDTH: f32 = 2.0;
    /// The radius of the knob on a waveform.
    pub const KNOB_RADIUS: f32 = 6.0;
    /// The room between the controls of a voice message.
    pub const GAP: f32 = 10.0;
    /// The room the recording light takes.
    pub const LIGHT_SLOT: f32 = 12.0;
    /// The radius of the recording light.
    pub const LIGHT_RADIUS: f32 = 5.0;
}

/// Frameless icon button `side` wide and tall around a `glyph`-wide icon:
/// [`icon_button`] on the [`button`] scale rather than its icon's size.
pub fn icon_button_sized(
    ui: &mut egui::Ui,
    icon: Icon,
    side: f32,
    glyph: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
) -> Response {
    let style = fastframe_ui::button_styles::FramelessIcon { color, hover };
    let response = ui.add(
        fastframe_ui::Button::icon_only(icon.image(color, glyph))
            .style(&style)
            .icon_size(glyph)
            .height(side)
            .accessibility_label(tooltip),
    );
    reveal_focus(&response);
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Round filled button `diameter` wide around a `glyph`-wide icon:
/// [`circle_button`] with its glyph on the [`button`] scale.
#[allow(clippy::too_many_arguments)]
pub fn circle_button_sized(
    ui: &mut egui::Ui,
    icon: Icon,
    diameter: f32,
    glyph: f32,
    fill: Color32,
    fill_hover: Color32,
    icon_color: Color32,
    tooltip: &str,
) -> Response {
    let response = ui.add(
        fastframe_ui::Button::icon_only(icon.image(icon_color, glyph))
            .height(diameter)
            .icon_size(glyph)
            .colors(fastframe_ui::ButtonColors {
                background: fill,
                foreground: icon_color,
                hover_background: fill_hover,
                hover_foreground: icon_color,
            })
            .accessibility_label(tooltip),
    );
    reveal_focus(&response);
    focus_outline_on_fill(ui, response.id, response.rect, diameter / 2.0, fill);
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Round filled icon button: fastframe-ui's button in its own colours,
/// as round as it is tall, named for screen readers by its tooltip.
pub fn circle_button(
    ui: &mut egui::Ui,
    icon: Icon,
    diameter: f32,
    fill: Color32,
    fill_hover: Color32,
    icon_color: Color32,
    tooltip: &str,
) -> Response {
    let icon_size = diameter * 0.46;
    let response = ui.add(
        fastframe_ui::Button::icon_only(icon.image(icon_color, icon_size))
            .height(diameter)
            .icon_size(icon_size)
            .colors(fastframe_ui::ButtonColors {
                background: fill,
                foreground: icon_color,
                hover_background: fill_hover,
                hover_foreground: icon_color,
            })
            .accessibility_label(tooltip),
    );
    reveal_focus(&response);
    focus_outline_on_fill(ui, response.id, response.rect, diameter / 2.0, fill);
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Draws the app's mark as it ships: the round-3 lightning z on the dark
/// rounded square of `packaging/icons/zapfast.svg`, rendered once per pixel size.
pub fn mark(ui: &egui::Ui, center: egui::Pos2, diameter: f32) {
    let ctx = ui.ctx();
    let pixels = (diameter * ctx.pixels_per_point()).round().max(1.0) as usize;
    let id = egui::Id::unique(("zapfast-mark", pixels));
    let texture = match ctx.data_mut(|data| data.get_temp::<egui::TextureHandle>(id)) {
        Some(texture) => texture,
        None => {
            let rgba = crate::util::app_icon_rgba(pixels);
            let image = egui::ColorImage::from_rgba_unmultiplied([pixels, pixels], &rgba);
            let texture = ctx.load_texture(
                format!("zapfast-mark-{pixels}"),
                image,
                egui::TextureOptions::LINEAR,
            );
            ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
            texture
        }
    };
    let rect = egui::Rect::from_center_size(center, Vec2::splat(diameter));
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    ui.painter().image(texture.id(), rect, uv, Color32::WHITE);
}

/// The official round-3 logo: the lightning z beside the word zapfast,
/// `height` points tall, in the variant that reads on the current theme.
pub fn wordmark(ui: &mut egui::Ui, palette: &Palette, height: f32) -> Response {
    // The SVG's viewBox is 193.07 × 48.
    let size = Vec2::new(height * 193.07 / 48.0, height);
    let source = if palette.dark {
        egui::include_image!("../assets/brand/logo-horizontal-escuro.svg")
    } else {
        egui::include_image!("../assets/brand/logo-horizontal-claro.svg")
    };
    ui.add(egui::Image::new(source).fit_to_exact_size(size))
}

/// A pill-shaped text button: the design system's [`text_pill`], brand
/// green for the primary action and the text variant otherwise.
///
/// [`text_pill`]: crate::ui::widgets::text_pill
pub fn pill_button(ui: &mut egui::Ui, palette: &Palette, label: &str, primary: bool) -> Response {
    crate::ui::widgets::text_pill(ui, palette, label, primary)
}

/// Subtle button with an optional icon and label: fastframe-ui's ghost
/// button, which the look draws on the surface colour.
pub fn soft_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    active: bool,
) -> Response {
    let mut button = fastframe_ui::Button::new(label)
        .style(&fastframe_ui::button_styles::Ghost)
        .size(fastframe_ui::Size::Medium)
        .selected(active);
    if let Some(icon) = icon {
        button = button
            .icon(icon.image(palette.text, SOFT_ICON))
            .icon_size(SOFT_ICON);
    }
    let response = ui.add(button);
    reveal_focus(&response);
    // A filter that is off says so, which fastframe's button leaves unsaid.
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), active, label)
    });
    focus_outline(ui, response.id, response.rect, response.rect.height() / 2.0);
    response
}

/// The icon in a [`soft_button`].
const SOFT_ICON: f32 = 16.0;

/// Calculates [`soft_button`] width before layout.
pub fn soft_button_width(ui: &egui::Ui, label: &str, icon: bool) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        self::TextStyle::SecondaryMedium.font(),
        Color32::WHITE,
    );
    let icon_width = if icon { SOFT_ICON + 6.0 } else { 0.0 };
    (galley.size().x + icon_width + 24.0).ceil()
}

/// Whether focus last moved by keyboard, like the web's `:focus-visible`.
pub fn keyboard_focus_id() -> egui::Id {
    egui::Id::unique("keyboard-focus")
}

/// The visible control may be larger than its text editor, or circular rather
/// than rectangular. Keep its outline geometry with the current frame only.
#[derive(Clone, Copy, Debug)]
pub struct FocusOutline {
    pub rect: egui::Rect,
    pub radius: f32,
    pub clip: egui::Rect,
    pub frame: u64,
    pub fill: Color32,
}

pub fn focus_outline(ui: &egui::Ui, id: egui::Id, rect: egui::Rect, radius: f32) {
    focus_outline_on_fill(ui, id, rect, radius, Color32::TRANSPARENT);
}

fn focus_outline_on_fill(
    ui: &egui::Ui,
    id: egui::Id,
    rect: egui::Rect,
    radius: f32,
    fill: Color32,
) {
    let outline = FocusOutline {
        rect,
        radius,
        clip: ui.clip_rect(),
        frame: ui.ctx().cumulative_frame_nr(),
        fill,
    };
    ui.ctx()
        .data_mut(|data| data.insert_temp(id.with("focus-outline"), outline));
}

/// Leaves the focused widget to show its focus itself when it lies in
/// `ui`'s layer, as a fastframe-ui menu's rows do by their highlight: the
/// central ring then skips it.
pub fn no_focus_ring_in_layer(ui: &egui::Ui) {
    let ctx = ui.ctx();
    let Some(id) = ctx.memory(|memory| memory.focused()) else {
        return;
    };
    if ctx
        .read_response(id)
        .is_some_and(|response| response.layer_id == ui.layer_id())
    {
        focus_outline(ui, id, egui::Rect::NOTHING, 0.0);
    }
}

/// Scrolls a widget that keyboard focus reached into view. egui does not do
/// this itself, and a scroll target only counts when set while the widget's
/// scroll area is being laid out, so each focusable widget calls this.
pub fn reveal_focus(response: &Response) {
    reveal_focus_aligned(response, None);
}

/// [`reveal_focus`] for a widget in `ui`'s scroll area that may be too short
/// for the margin egui keeps around a scroll target (ours, and the item
/// spacing at each end): there egui would line the margin up with the top
/// and leave the widget's foot cut off, so the widget is centred instead.
pub fn reveal_focus_in(ui: &egui::Ui, response: &Response) {
    let margin = 2.0 * (FOCUS_SCROLL_MARGIN + ui.spacing().item_spacing.y);
    let short = response.rect.height() + margin > ui.clip_rect().height();
    reveal_focus_aligned(response, short.then_some(egui::Align::Center));
}

/// Room kept around a widget [`reveal_focus`] scrolls into view.
const FOCUS_SCROLL_MARGIN: f32 = 4.0;

fn reveal_focus_aligned(response: &Response, align: Option<egui::Align>) {
    let keyboard = response
        .ctx
        .data(|data| data.get_temp::<bool>(keyboard_focus_id()).unwrap_or(false));
    // Once per focus change: scrolling again before the first scroll lands
    // would overshoot.
    if keyboard && response.gained_focus() && response.interact_rect != response.rect {
        // Jump rather than glide: the focus should be visible at once.
        // A small margin avoids subpixel clipping when scroll offsets round to
        // device pixels, and leaves room for the focus stroke.
        let mut target = response.clone();
        target.rect = target.rect.expand(FOCUS_SCROLL_MARGIN);
        target.scroll_to_me_animation(align, egui::style::ScrollAnimation::none());
    }
}

/// Animated busy indicator: fastframe-ui's stepped spinner, one spoke lit
/// with the others fading behind it, ten frames a second.
pub fn spinner(ui: &mut egui::Ui, size: f32, color: Color32) -> Response {
    progress(ui, size, None, color)
}

/// Paints a centered spinner `size` points across in `rect` without
/// allocating space: fastframe-ui's stepped spinner.
pub fn paint_spinner(ui: &egui::Ui, rect: egui::Rect, size: f32, color: Color32) {
    paint_progress(ui, rect, size, None, color);
}

/// A ring `size` points across in the middle of `rect`, filled to
/// `fraction` of the way round, or a stepped spinner while how far it has
/// got is unknown, painted without allocating space: fastframe-ui's
/// progress circle.
pub fn paint_progress(
    ui: &egui::Ui,
    rect: egui::Rect,
    size: f32,
    fraction: Option<f32>,
    color: Color32,
) {
    let ring = egui::Rect::from_center_size(rect.center(), Vec2::splat(size));
    fastframe_ui::Progress::new()
        .style(&fastframe_ui::progress_styles::Circular)
        .value(fraction.map(|fraction| fraction * 100.0))
        .color(color)
        .paint_at(ui, ring);
}

/// A ring `size` points across filled to `fraction`, or a [`spinner`] while
/// how far it has got is unknown: fastframe-ui's progress circle in space
/// of its own.
pub fn progress(ui: &mut egui::Ui, size: f32, fraction: Option<f32>, color: Color32) -> Response {
    ui.add(
        fastframe_ui::Progress::new()
            .style(&fastframe_ui::progress_styles::Circular)
            .value(fraction.map(|fraction| fraction * 100.0))
            .width(size)
            .color(color),
    )
}

/// Truncated single-line text.
pub fn text(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    ui.add(
        egui::Label::new(egui::RichText::new(text).font(font).color(color))
            .truncate()
            .selectable(false),
    )
}

/// Selectable text label.
pub fn selectable_text(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(color)).selectable(true))
}

/// Wrapping text label.
pub fn paragraph(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .line_height(TextStyle::line_height_for(&font))
                .font(font)
                .color(color),
        )
        .wrap()
        .selectable(false),
    )
}

/// Clickable single-line text with a hover underline.
pub fn link(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    let response = ui.add(
        egui::Label::new(egui::RichText::new(text).font(font).color(color))
            .truncate()
            .selectable(false)
            .sense(Sense::click()),
    );
    if response.hovered() {
        let rect = response.rect;
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, color));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn section_title(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    text(
        ui,
        label,
        self::TextStyle::TitleSection.font(),
        palette.text,
    )
}

pub fn subtle(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    text(
        ui,
        label,
        self::TextStyle::Secondary.font(),
        palette.secondary,
    )
}

/// Mixes two colors; `t = 1` returns `b`.
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// `color`, darkened only as far as white text on it needs to reach 4.5:1:
/// a destructive button's fill from a theme's red.
pub fn fill_for_white(color: Color32) -> Color32 {
    let mut step = 0.0;
    let mut fill = color;
    while step < 1.0 && contrast(Color32::WHITE, fill) < 4.5 {
        step += 0.02;
        fill = color.lerp_to_gamma(Color32::BLACK, step);
    }
    fill
}

/// WCAG contrast ratio between two opaque colours, from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(color: Color32) -> f32 {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `color`, blended toward `toward` only as far as needed to reach `target`
/// contrast on `background`.
pub fn readable_on(background: Color32, color: Color32, toward: Color32, target: f32) -> Color32 {
    let mut step = 0.0;
    loop {
        let candidate = blend(color, toward, step);
        if step >= 1.0 || contrast(candidate, background) >= target {
            return candidate;
        }
        step = (step + 0.05_f32).min(1.0);
    }
}

/// Colour of the microphone badge and the resting knob of a voice note: the
/// read ticks' colour once heard (the text's where the two would look
/// alike); until then the accent on theirs, which
/// waits for us, and the secondary colour on ours. Each is pushed toward the
/// bubble's text colour only as far as needed to stand 3:1 off the bubble.
pub fn voice_badge_fill(palette: &Palette, own: bool, heard: bool) -> Color32 {
    let bubble = if own {
        palette.bubble_out
    } else {
        palette.bubble_in
    };
    let ink = palette.on_bubble(own);
    // Toward the bubble's text, or the extreme that stands furthest from it.
    let toward = [ink.text, Color32::WHITE, Color32::BLACK]
        .into_iter()
        .find(|color| contrast(*color, bubble) >= 3.0)
        .unwrap_or(Color32::BLACK);
    let shown = |color| readable_on(bubble, color, toward, 3.0);
    // A theme whose accent is the read ticks' colour would show both states
    // alike.
    let waiting = if own || near(ink.accent, ink.read) {
        shown(ink.secondary)
    } else {
        shown(ink.accent)
    };
    if !heard {
        return waiting;
    }
    // On a saturated bubble both may end up the same; heard is then the
    // stronger one, the text's own colour.
    let played = shown(ink.read);
    if near(played, waiting) {
        toward
    } else {
        played
    }
}

/// Whether two colours are too close to tell two states apart.
fn near(a: Color32, b: Color32) -> bool {
    let apart = |a: u8, b: u8| u32::from(a.abs_diff(b));
    apart(a.r(), b.r()) + apart(a.g(), b.g()) + apart(a.b(), b.b()) < 90
}

/// `color` as it shows over the opaque `under`: a translucent colour
/// blended in, an opaque one as it is.
pub fn shown_on(under: Color32, color: Color32) -> Color32 {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let over = Color32::from_rgb(r, g, b);
    blend(under, over, f32::from(a) / 255.0)
}

/// The hairline around a menu that opens over a panel: the palette's outline
/// darkened (or lightened) only as far as it takes to read at 3:1 against
/// both the menu and what is behind it.
pub fn menu_outline(palette: &Palette) -> Color32 {
    let mut step = 0.0;
    loop {
        let candidate = blend(palette.outline, palette.text, step);
        if step >= 1.0
            || (contrast(candidate, palette.overlay) >= 3.0
                && contrast(candidate, palette.panel) >= 3.0)
        {
            return candidate;
        }
        step = (step + 0.05_f32).min(1.0);
    }
}

/// Native macOS layout, also selectable in offline layout previews.
pub fn macos_chrome(ctx: &egui::Context) -> bool {
    #[cfg(any(test, feature = "demo"))]
    if ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::unique("macos-preview"))
            .unwrap_or(false)
    }) {
        return true;
    }
    let _ = ctx;
    cfg!(target_os = "macos")
}

#[cfg(any(test, feature = "demo"))]
pub fn preview_macos(ctx: &egui::Context) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique("macos-preview"), true));
}

/// Horizontal clearance for the window's buttons at the left of its top
/// edge: the traffic lights on macOS, which do not scale with UI zoom, or the
/// caption buttons ZapFast draws where the desktop puts them on the left.
pub fn traffic_light_inset(ctx: &egui::Context) -> f32 {
    if cfg!(target_os = "macos") {
        fastframe_titlebar::footprint(ctx, TOP_BAR_HEIGHT).left
    } else if macos_chrome(ctx) && !ctx.input(|input| input.viewport().fullscreen.unwrap_or(false))
    {
        // The demo's preview of the macOS layout on other platforms.
        fastframe_titlebar::TRAFFIC_LIGHTS_WIDTH / ctx.zoom_factor()
    } else {
        caption_footprint(ctx).left
    }
}

/// Whether ZapFast draws the window's title bar itself: on Windows and
/// Linux when Settings > Appearance > Custom title bar is on
/// (fastframe-titlebar), or in a layout test's preview of it.
pub fn drawn_titlebar(ctx: &egui::Context) -> bool {
    #[cfg(any(test, feature = "demo"))]
    if ctx.data(|data| {
        data.get_temp::<fastframe_titlebar::Footprint>(titlebar_preview_id())
            .is_some()
    }) {
        return true;
    }
    let _ = ctx;
    fastframe_titlebar::enabled()
}

/// Whether the headers run to the window's top edge and share it with the
/// window's buttons: macOS's hidden title bar, or the one ZapFast draws.
/// Status banners then go under the open chat's header, not across the top.
pub fn chrome_in_headers(ctx: &egui::Context) -> bool {
    macos_chrome(ctx) || drawn_titlebar(ctx)
}

/// The room the caption buttons ZapFast draws take at each end of the top
/// edge, beside a header [`TOP_BAR_HEIGHT`] tall. Zero on macOS (the traffic
/// lights are [`traffic_light_inset`]), under the desktop's own title bar,
/// and in full screen.
pub fn caption_footprint(ctx: &egui::Context) -> fastframe_titlebar::Footprint {
    #[cfg(any(test, feature = "demo"))]
    if let Some(preview) =
        ctx.data(|data| data.get_temp::<fastframe_titlebar::Footprint>(titlebar_preview_id()))
    {
        let fullscreen = ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
        return if fullscreen {
            fastframe_titlebar::Footprint::default()
        } else {
            preview
        };
    }
    if cfg!(target_os = "macos") {
        return fastframe_titlebar::Footprint::default();
    }
    fastframe_titlebar::footprint(ctx, TOP_BAR_HEIGHT)
}

#[cfg(any(test, feature = "demo"))]
fn titlebar_preview_id() -> egui::Id {
    egui::Id::unique("titlebar-preview")
}

/// Lays the window out around drawn caption buttons taking `footprint`, for
/// layout tests. The buttons themselves follow the process-wide choice
/// (`fastframe_titlebar::set_enabled`), which tests running side by side
/// must not change, so only the room they take is previewed here; the demo
/// binary's `--demo-titlebar` makes the choice for real.
#[cfg(any(test, feature = "demo"))]
pub fn preview_titlebar(ctx: &egui::Context, footprint: fastframe_titlebar::Footprint) {
    ctx.data_mut(|data| data.insert_temp(titlebar_preview_id(), footprint));
}

/// Traffic-light strip used only while linking, before the chat header exists.
pub fn titlebar_inset(ctx: &egui::Context) -> f32 {
    if macos_chrome(ctx) && !ctx.input(|input| input.viewport().fullscreen.unwrap_or(false)) {
        28.0 / ctx.zoom_factor()
    } else {
        0.0
    }
}

/// Colors of the emoji, GIF and sticker panel, measured from the WDS panel.
#[derive(Clone, Copy)]
pub struct PickerColors {
    pub frame: Color32,
    pub search_focus_fill: Color32,
    pub search_focus_border: Color32,
    pub search_idle_fill: Color32,
    pub icon_idle: Color32,
    pub icon_active: Color32,
    pub indicator: Color32,
    pub seg_line: Color32,
    pub seg_active_fill: Color32,
    pub seg_idle_text: Color32,
}

impl Palette {
    /// Panel tokens for the current theme. The light set is approximated.
    pub fn picker_colors(&self) -> PickerColors {
        if self.dark {
            PickerColors {
                frame: Color32::from_rgb(0x38, 0x39, 0x3e),
                search_focus_fill: Color32::from_rgb(0x1b, 0x1c, 0x1e),
                search_focus_border: Color32::from_rgb(0xfa, 0xfa, 0xfa),
                search_idle_fill: Color32::from_rgb(0x44, 0x45, 0x4a),
                icon_idle: Color32::from_rgb(0xae, 0xba, 0xc1),
                icon_active: Color32::from_rgb(0xfa, 0xfa, 0xfa),
                indicator: Color32::from_rgb(0xfa, 0xfa, 0xfa),
                seg_line: Color32::from_rgb(0x44, 0x45, 0x4a),
                seg_active_fill: Color32::from_rgb(0x26, 0x27, 0x2a),
                seg_idle_text: Color32::from_rgb(0xa5, 0xa5, 0xa5),
            }
        } else {
            PickerColors {
                frame: Color32::WHITE,
                search_focus_fill: Color32::WHITE,
                search_focus_border: Color32::from_rgb(0x0a, 0x0a, 0x0a),
                search_idle_fill: Color32::from_rgb(0xf0, 0xf0, 0xf0),
                icon_idle: Color32::from_rgb(0x66, 0x77, 0x81),
                icon_active: Color32::from_rgb(0x0a, 0x0a, 0x0a),
                indicator: Color32::from_rgb(0x0a, 0x0a, 0x0a),
                seg_line: Color32::from_rgb(0xe4, 0xe4, 0xe4),
                seg_active_fill: Color32::from_rgb(0xf0, 0xf0, 0xf0),
                seg_idle_text: Color32::from_rgb(0x66, 0x66, 0x66),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The border of a menu opened over the call's chat panel reads at 3:1
    /// against the menu and against the panel behind it, in both themes.
    #[test]
    fn a_menu_outline_reads_at_three_to_one_in_both_themes() {
        for palette in [Palette::dark(), Palette::light()] {
            let line = menu_outline(&palette);
            assert!(contrast(line, palette.overlay) >= 3.0);
            assert!(contrast(line, palette.panel) >= 3.0);
        }
    }

    /// The design-system layout never depends on the chat theme: whichever
    /// theme of the list, and every bubble colour, recolours the sent bubble
    /// only, so the showcase stays what the base palette made it.
    #[test]
    fn a_chat_theme_keeps_the_design_system_layout() {
        let bases = [
            (Palette::dark(), Showcase::Dark),
            (Palette::light(), Showcase::Light),
        ];
        let mut colours: Vec<[u8; 3]> = crate::wallpaper::THEMES.iter().map(|t| t.bubble).collect();
        colours.extend(crate::wallpaper::BUBBLES);
        for (base, family) in bases {
            // A palette read back from settings carries no family.
            let base = Palette {
                showcase: Showcase::No,
                ..base
            }
            .classified();
            assert_eq!(base.showcase, family);
            for colour in &colours {
                let mut palette = base;
                palette.bubble_out = crate::wallpaper::sent_fill(*colour, palette.dark);
                assert_eq!(palette.showcase_dark(), family == Showcase::Dark);
                // The bubble's own contents keep it too.
                assert_eq!(palette.on_bubble(true).showcase, family);
                assert_eq!(palette.rail(), base.rail());
            }
        }
    }

    /// The design system's scroll rule: a scroll bar never lies over
    /// content. Each scroll area keeps a lane for its bar while it has more
    /// to show, at least the full bar and its margin plus [`SCROLL_GAP`].
    #[test]
    fn scroll_bars_keep_a_lane_of_their_own() {
        let ctx = egui::Context::default();
        apply(&ctx, &Palette::dark());
        let scroll = ctx.global_style().spacing.scroll;
        assert!(scroll.floating);
        assert!(
            scroll.allocated_width() >= scroll.bar_width + scroll.bar_outer_margin + SCROLL_GAP,
            "lane {} for bar {} + margin {} + gap {SCROLL_GAP}",
            scroll.allocated_width(),
            scroll.bar_width,
            scroll.bar_outer_margin,
        );
    }

    /// Content that runs to the right edge of a vertical scroll area ends
    /// [`SCROLL_GAP`] before the bar at its full width, and takes the whole
    /// width back when nothing scrolls.
    #[test]
    fn content_ends_before_the_scroll_bar() {
        let ctx = egui::Context::default();
        apply(&ctx, &Palette::dark());
        let mut seen = (
            egui::Rect::NOTHING,
            egui::Rect::NOTHING,
            egui::Rect::NOTHING,
            egui::Rect::NOTHING,
        );
        for _ in 0..3 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let outer = ui.available_rect_before_wrap();
                let tall = egui::ScrollArea::vertical()
                    .id_salt("tall")
                    .max_height(200.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 1000.0),
                            egui::Sense::hover(),
                        );
                        rect
                    });
                let short = egui::ScrollArea::vertical()
                    .id_salt("short")
                    .max_height(200.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 40.0),
                            egui::Sense::hover(),
                        );
                        rect
                    });
                seen = (outer, tall.inner, short.inner, short.inner_rect);
            });
            // Headless tests apply font-atlas updates themselves.
            output.textures_delta.clear();
        }
        let (outer, tall, short, _) = seen;
        let scroll = ctx.global_style().spacing.scroll;
        let bar_left = outer.right() - scroll.bar_outer_margin - scroll.bar_width;
        assert!(
            tall.right() <= bar_left - SCROLL_GAP + 0.01,
            "content ends at {}, the bar starts at {bar_left}",
            tall.right()
        );
        assert!((short.right() - outer.right()).abs() < 0.01);
    }

    /// The light theme is the dark one with other colours: every relation
    /// between its levels, every shadow and every edge exists in both, and
    /// only the colours differ (`revisao-de-captura.md`: "claro = escuro com
    /// outra cor; nenhuma forma existe em um so modo").
    #[test]
    fn light_has_the_shape_of_dark() {
        fn shape(p: &Palette) -> Vec<(&'static str, bool)> {
            let levels = [
                ("window", p.window),
                ("panel", p.panel),
                ("surface", p.surface),
                ("overlay", p.overlay),
            ];
            let mut shape = Vec::new();
            // Four levels, four different fills: a card, a field and a menu
            // each stand apart from what lies under them.
            for (i, (a, x)) in levels.iter().enumerate() {
                for (b, y) in &levels[i + 1..] {
                    let name: &'static str = Box::leak(format!("{a} != {b}").into_boxed_str());
                    shape.push((name, x != y));
                }
            }
            let steps = [
                ("hover != panel", p.surface_hover != p.panel),
                ("hover != surface", p.surface_hover != p.surface),
                ("active != surface", p.surface_active != p.surface),
                ("active != hover", p.surface_active != p.surface_hover),
                ("group != panel", p.group_fill() != p.panel),
                ("field != group", p.field_fill() != p.group_fill()),
                ("rail != panel", p.rail() != p.panel),
                ("selected != sidebar", p.list_selected() != p.sidebar()),
                ("menu hover != overlay", p.menu_hover() != p.overlay),
                ("highlight != panel", p.highlight() != p.panel),
                ("pressed != highlight", p.pressed() != p.highlight()),
                ("bubble in != chat", p.bubble_in != p.chat),
                ("bubble out != chat", p.bubble_out != p.chat),
                ("outline opaque", p.outline.a() == 255),
                ("window opaque", p.window.a() == 255),
                ("edge is the fill", p.raised_edge(p.panel) == p.panel),
                (
                    "no bubble shadow",
                    p.bubble_shadow() == egui::epaint::Shadow::NONE,
                ),
                (
                    "no float shadow",
                    p.float_shadow() == egui::epaint::Shadow::NONE,
                ),
                (
                    "no modal shadow",
                    p.modal_shadow() == egui::epaint::Shadow::NONE,
                ),
                ("whatsapp bubbles", p.bubbles == BubbleStyle::WhatsApp),
                ("showcase", p.showcase != Showcase::No),
            ];
            shape.extend(steps);
            shape
        }
        let (dark, light) = (shape(&Palette::dark()), shape(&Palette::light()));
        assert_eq!(dark.len(), light.len());
        for ((name, in_dark), (_, in_light)) in dark.iter().zip(&light) {
            assert!(*in_dark, "dark lost `{name}`");
            assert_eq!(in_dark, in_light, "`{name}` exists in one mode only");
        }
    }

    /// A sized icon button is as wide and tall as its step on the scale,
    /// whatever its glyph, and a sized round one as its diameter.
    #[test]
    fn light_is_readable_and_neutral() {
        let p = Palette::light();
        let surfaces = [
            ("window", p.window),
            ("panel", p.panel),
            ("surface", p.surface),
            ("hover", p.surface_hover),
            ("active", p.surface_active),
            ("overlay", p.overlay),
            ("chat", p.chat),
            ("rail", p.rail()),
            ("group", p.group_fill()),
            ("field", p.field_fill()),
            ("selected", p.list_selected()),
            ("menu hover", p.menu_hover()),
            ("bubble in", p.bubble_in),
        ];
        for (name, fill) in surfaces {
            assert_readable(name, &[("text", p.text, fill)], 4.5);
            assert_readable(name, &[("secondary", p.secondary, fill)], 4.5);
            assert_readable(name, &[("dim", p.dim, fill)], 4.5);
            assert_readable(name, &[("icon", p.deemphasized(), fill)], 3.0);
            assert_readable(name, &[("accent icon", p.accent, fill)], 3.0);
            // Neutral or cool: blue never trails red by more than a hair.
            let [r, g, b, _] = fill.to_array();
            assert!(
                b.saturating_add(1) >= r && b.saturating_add(1) >= g && b.abs_diff(r) <= 8,
                "{name} {fill:?} is not a neutral or cool grey"
            );
        }
    }

    /// A sized icon button is as wide and tall as its step on the scale,
    /// whatever its glyph, and a sized round one as its diameter.
    #[test]
    fn sized_buttons_take_their_step_on_the_scale() {
        let ctx = egui::Context::default();
        crate::ui::look::install(&ctx, &Palette::dark());
        let mut rects = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for (side, glyph) in [
                (button::ICON_SM, button::GLYPH_SM),
                (button::ICON_MD, button::GLYPH_MD),
                (button::ICON_MD, button::GLYPH_LG),
            ] {
                let response =
                    icon_button_sized(ui, Icon::X, side, glyph, Color32::WHITE, Color32::WHITE, "");
                rects.push((side, response.rect));
            }
            let response = circle_button_sized(
                ui,
                Icon::Plus,
                button::CIRCLE_LG,
                button::GLYPH_LG,
                Color32::BLACK,
                Color32::BLACK,
                Color32::WHITE,
                "",
            );
            rects.push((button::CIRCLE_LG, response.rect));
        });
        output.textures_delta.clear();
        for (side, rect) in rects {
            assert_eq!(rect.size(), egui::Vec2::splat(side), "{side}");
        }
    }

    /// Timers count in Inter's tabular figures whatever face draws the
    /// rest, and fall back like the interface text of their weight.
    #[test]
    fn timers_count_in_figures_of_one_width() {
        use fastframe_fonts::Weight;
        let mut fonts = fastframe_fonts::FontSetup::default().definitions();
        add_tabular(&mut fonts);
        for weight in Weight::ALL {
            let family = &fonts.families[&tabular_family(weight)];
            assert_eq!(family[0], format!("zapfast-tabular-{}", weight.name()));
            assert_eq!(family[1..], fonts.families[&weight.family()][..]);
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts);
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        let widths: Vec<f32> = ["0:00", "1:11", "8:48"]
            .into_iter()
            .map(|time| {
                ctx.fonts_mut(|fonts| {
                    fonts
                        .layout_no_wrap(
                            time.into(),
                            tabular(Weight::Medium, 14.0),
                            egui::Color32::WHITE,
                        )
                        .size()
                        .x
                })
            })
            .collect();
        ctx.tex_manager().write().take_delta().clear();
        assert!(
            widths.iter().all(|width| (width - widths[0]).abs() < 0.01),
            "{widths:?}"
        );
    }

    #[test]
    fn surfaces_are_separated_by_fill_steps_never_by_shadow_or_edge() {
        let preset = |name: &str| {
            crate::theme::presets()
                .find(|theme| theme.filename == name)
                .unwrap()
                .palette
        };
        let mut mid = Palette::dark();
        mid.chat = Color32::from_rgb(0x3a, 0x3f, 0x4b);
        let palettes = [
            Palette::dark(),
            preset("Catppuccin.json"),
            mid,
            Palette::light(),
            preset("Catppuccin Latte.json"),
            Palette::messages(),
        ];
        for palette in palettes {
            for fill in [palette.bubble_in, palette.bubble_out, palette.panel] {
                assert_eq!(palette.raised_edge(fill), fill);
            }
            for shadow in [
                palette.bubble_shadow(),
                palette.float_shadow(),
                palette.modal_shadow(),
            ] {
                assert_eq!(shadow, egui::epaint::Shadow::NONE);
            }
        }
    }

    /// The palette decides the theme, and the desktop's rendering its text
    /// options: linear coverage in both themes on Linux, as GTK draws it.
    #[test]
    fn text_follows_the_desktop_rendering_in_both_themes() {
        let rendering = text_rendering();
        for palette in [Palette::dark(), Palette::light()] {
            let ctx = egui::Context::default();
            apply(&ctx, &palette);
            let options = ctx.global_style().visuals.text_options;
            assert_eq!(
                options.color_transfer_function,
                rendering.color_transfer_function(palette.dark),
                "dark: {}",
                palette.dark
            );
            assert_eq!(options.subpixel_binning, rendering.subpixel_positioning);
            #[cfg(target_os = "linux")]
            assert_eq!(
                options.color_transfer_function,
                egui::epaint::FontColorTransferFunction::Off
            );
        }
    }

    fn assert_readable(name: &str, pairs: &[(&str, Color32, Color32)], target: f32) {
        for (what, color, background) in pairs {
            let ratio = contrast(*color, *background);
            assert!(
                ratio >= target,
                "{name}: {what} is {ratio:.2}:1, needs {target}:1"
            );
        }
    }

    /// A popover (menu, dropdown) is its own surface over the card: opaque,
    /// edged, and with a hover the eye can find.
    #[test]
    fn popovers_stand_out_from_the_card_beneath_them() {
        for (name, p) in [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages", Palette::messages()),
            ("messages light", Palette::messages_light()),
        ] {
            // The 1 px edge carries the separation (WCAG non-text 3:1).
            let edge = contrast(p.popover_edge(), p.group_fill());
            assert!(edge >= 3.0, "{name}: popover edge {edge:.2}:1 on the card");
            // The hovered row reads against the popover it sits in.
            let hover = contrast(p.menu_hover(), p.popover());
            assert!(
                hover >= 1.2,
                "{name}: menu hover {hover:.2}:1 on the popover"
            );
            assert_eq!(p.popover().a(), 255, "{name}: the popover is opaque");
        }
    }

    /// Secondary and dim carry real content: previews, times, numbers,
    /// hints. They must reach WCAG AA wherever the built-in themes put them.
    #[test]
    fn built_in_text_colours_reach_aa() {
        for (name, p) in [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages", Palette::messages()),
            ("messages light", Palette::messages_light()),
        ] {
            let mut pairs = Vec::new();
            for (surface, background) in [
                ("window", p.window),
                ("panel", p.panel),
                ("surface", p.surface),
                ("menu", p.overlay),
                ("popover", p.popover()),
            ] {
                pairs.push((
                    "secondary on ".to_owned() + surface,
                    p.secondary,
                    background,
                ));
                pairs.push(("dim on ".to_owned() + surface, p.dim, background));
            }
            // The Messages palettes take the Mac's system blue as their
            // accent, with white labels on it, exactly as macOS draws its
            // own controls; Apple accepts under 4.5:1 there, so they are
            // checked against Apple's colours in `messages_accent_is_apples`
            // instead. Their text colours above still reach AA.
            if p.bubbles != BubbleStyle::Messages {
                pairs.push(("accent text on panel".into(), p.accent, p.panel));
                pairs.push(("button label on accent".into(), p.on_accent, p.accent));
            }
            let pairs: Vec<_> = pairs
                .iter()
                .map(|(what, color, background)| (what.as_str(), *color, *background))
                .collect();
            assert_readable(name, &pairs, 4.5);
        }
        let light = Palette::light();
        assert_readable(
            "light",
            &[
                ("secondary on chat", light.secondary, light.chat),
                ("dim on chat", light.dim, light.chat),
            ],
            4.5,
        );
    }

    /// Links in others' Messages bubbles reach WCAG AA, as does their
    /// secondary text.
    #[test]
    fn links_read_on_messages_bubbles() {
        for palette in [Palette::messages(), Palette::messages_light()] {
            let fill = palette.bubble_in;
            let inside = palette.on_bubble(false);
            for (what, color) in [("link", inside.link), ("secondary", inside.secondary)] {
                let ratio = contrast(color, fill);
                assert!(ratio >= 4.5, "dark {}, {what}: {ratio:.2}:1", palette.dark);
            }
        }
    }

    /// The Messages palettes' accent is the Mac's system blue
    /// (`NSColor.systemBlue`, macOS 27: `#0088FF` in Aqua, `#0091FF` in
    /// Dark Aqua), with white on it, as macOS draws its controls.
    #[test]
    fn messages_accent_is_apples() {
        let light = Palette::messages_light();
        assert_eq!(light.accent, Color32::from_rgb(0x00, 0x88, 0xff));
        assert_eq!(light.on_accent, Color32::WHITE);
        let dark = Palette::messages();
        assert_eq!(dark.accent, Color32::from_rgb(0x00, 0x91, 0xff));
        assert_eq!(dark.on_accent, Color32::WHITE);
    }

    /// Your own Messages bubbles follow a default Mac exactly rather than
    /// WCAG: iMessage blue with white text, links and ticks on it, which
    /// Apple accepts at under 4.5:1 (about 1.9:1 at the light gradient's
    /// cyan top). Their colours are Apple's, and everything on them is
    /// white, the most any colour reaches on that blue.
    #[test]
    fn own_messages_bubbles_follow_apple() {
        for (palette, blue) in [
            (Palette::messages(), MESSAGES_BLUE_DARK),
            (Palette::messages_light(), MESSAGES_BLUE_LIGHT),
        ] {
            assert_eq!(palette.bubble_out_gradient(), Some((blue[0], blue[1])));
            let inside = palette.on_bubble(true);
            let white = |c: Color32| {
                contrast(c, palette.bubble_out)
                    >= contrast(Color32::WHITE, palette.bubble_out) * 0.9
            };
            assert!(white(inside.text), "dark {}: text", palette.dark);
            assert!(white(inside.link), "dark {}: link", palette.dark);
            assert_eq!(inside.accent, Color32::WHITE);
        }
    }

    /// The bubble style never comes from a stored palette, so a cached or
    /// edited one cannot turn a custom theme into the Messages style.
    #[test]
    fn stored_palettes_keep_whatsapp_bubbles() {
        let mut stored = serde_json::to_value(Palette::messages()).unwrap();
        stored["bubbles"] = "messages".into();
        let palette: Palette = serde_json::from_value(stored).unwrap();
        assert_eq!(palette.bubbles, BubbleStyle::WhatsApp);
    }

    /// Bubble contents stay readable for every palette, custom ones included.
    #[test]
    fn bubble_text_is_readable_in_every_palette() {
        let palettes = [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages", Palette::messages()),
            ("messages light", Palette::messages_light()),
        ]
        .into_iter()
        .map(|(name, palette)| (name.to_owned(), palette))
        .chain(presets().map(|theme| (theme.filename.clone(), theme.palette)));
        for (name, palette) in palettes {
            for own in [false, true] {
                // Your own Messages bubbles are Apple's white on iMessage
                // blue: see `own_messages_bubbles_follow_apple`.
                if own && palette.bubbles == BubbleStyle::Messages {
                    continue;
                }
                let fill = if own {
                    palette.bubble_out
                } else {
                    palette.bubble_in
                };
                let bubble = palette.on_bubble(own);
                let name = format!("{name}, {} bubble", if own { "own" } else { "their" });
                assert_readable(
                    &name,
                    &[
                        ("text", bubble.text, fill),
                        ("secondary", bubble.secondary, fill),
                        ("dim", bubble.dim, fill),
                        ("text action", bubble.bubble_action(own), fill),
                    ],
                    4.5,
                );
                assert_readable(&name, &[("read ticks", bubble.read, fill)], 3.0);
            }
        }
    }

    /// The numbers behind the contact card's green: the link colour as the
    /// palette has it, and the action token on the same bubble.
    /// Run with `--nocapture` to read them.
    #[test]
    fn the_text_action_green_reads_on_the_default_bubbles() {
        for (name, palette) in [("dark", Palette::dark()), ("light", Palette::light())] {
            for own in [false, true] {
                let fill = if own {
                    palette.bubble_out
                } else {
                    palette.bubble_in
                };
                let bubble = palette.on_bubble(own);
                let raw = contrast(palette.link, fill);
                let action = contrast(bubble.bubble_action(own), fill);
                println!(
                    "{name} {}: link {raw:.2}:1, action {action:.2}:1",
                    if own { "sent" } else { "received" }
                );
                assert!(action >= 4.5, "{name} own={own}: {action:.2}");
            }
        }
    }

    /// The microphone badge on a voice note's avatar, and the glyph on it
    /// (the bubble colour), stand 3:1 off the bubble in every palette.
    #[test]
    fn the_voice_badge_reads_against_its_bubble_in_every_palette() {
        let palettes = [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages", Palette::messages()),
            ("messages light", Palette::messages_light()),
        ]
        .into_iter()
        .map(|(name, palette)| (name.to_owned(), palette))
        .chain(presets().map(|theme| (theme.filename.clone(), theme.palette)));
        for (name, palette) in palettes {
            for own in [false, true] {
                let bubble = if own {
                    palette.bubble_out
                } else {
                    palette.bubble_in
                };
                for heard in [false, true] {
                    let fill = voice_badge_fill(&palette, own, heard);
                    let ratio = contrast(fill, bubble);
                    assert!(
                        ratio >= 3.0,
                        "{name}, own {own}, heard {heard}: badge {ratio:.2}:1"
                    );
                }
                assert_ne!(
                    voice_badge_fill(&palette, own, false),
                    voice_badge_fill(&palette, own, true),
                    "{name}, own {own}: heard and unheard look alike"
                );
            }
        }
    }

    /// WCAG contrast ratio between two opaque colours.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |color: Color32| {
            let linear = egui::Rgba::from(color);
            0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
        };
        let (light, dark) = {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b), a.min(b))
        };
        (light + 0.05) / (dark + 0.05)
    }

    #[test]
    fn spotifast_palettes_also_colour_the_conversation() {
        let themes: Vec<_> = presets().collect();
        assert_eq!(themes.len(), 12);
        for theme in themes {
            let palette = theme.palette;
            assert_eq!(palette.chat, palette.window);
            assert_eq!(
                palette.bubble_in,
                palette.surface.lerp_to_gamma(palette.text, 0.05)
            );
            assert_ne!(palette.bubble_out, palette.bubble_in);
            assert_eq!(palette.link, palette.accent);
            // Bubbles stand out from the chat more than surfaces do, and
            // their text stays readable.
            let name = &theme.filename;
            assert!(
                contrast(palette.bubble_in, palette.chat) > contrast(palette.surface, palette.chat),
                "{name}: incoming bubbles stand out"
            );
            assert!(
                contrast(palette.bubble_out, palette.chat) > 1.35,
                "{name}: outgoing bubbles stand out"
            );
            for bubble in [palette.bubble_in, palette.bubble_out] {
                assert!(
                    contrast(palette.text, bubble) >= 4.5,
                    "{name}: text on {bubble:?} is readable"
                );
            }
            assert_eq!(
                palette.dark,
                !matches!(
                    theme.filename.as_str(),
                    "Alucard.json" | "Catppuccin Latte.json" | "Rose Pine Dawn.json"
                )
            );
        }
    }

    #[test]
    fn rose_pine_dawn_hovered_primary_buttons_keep_readable_content() {
        let palette = presets()
            .find(|theme| theme.filename == "Rose Pine Dawn.json")
            .unwrap()
            .palette;
        let ratio = contrast(palette.on_accent, palette.accent_hover);
        assert!(ratio >= 4.5, "hover contrast is only {ratio:.2}:1");
    }

    /// Every colour ZapFast has can be set by name, including the chat
    /// colours Spotifast's palettes lack; explicit ones win over derived ones.
    #[test]
    fn palette_files_set_every_colour_and_keep_explicit_chat_colours() {
        let palette: Palette = fastframe_theme::parse_palette(
            r##"{"base":"light","colors":{"window":"#101010","accent":"#203040","chat":"#010203","bubble_out":"#040506","shadow":"#00000080"}}"##,
        )
        .unwrap();
        assert!(!palette.dark);
        assert_eq!(palette.chat, Color32::from_rgb(1, 2, 3));
        assert_eq!(palette.bubble_out, Color32::from_rgb(4, 5, 6));
        assert_eq!(palette.link, Color32::from_rgb(0x20, 0x30, 0x40));
        assert_eq!(palette.shadow, Color32::from_black_alpha(128));
        assert_eq!(palette.panel, Palette::light().panel);
        for name in [
            "window",
            "panel",
            "surface",
            "surface_hover",
            "surface_active",
            "outline",
            "text",
            "secondary",
            "dim",
            "accent",
            "accent_hover",
            "on_accent",
            "danger",
            "danger_fill",
            "warning",
            "overlay",
            "shadow",
            "chat",
            "bubble_in",
            "bubble_out",
            "link",
            "read",
        ] {
            let mut palette = Palette::dark();
            assert!(
                fastframe_theme::Palette::set(&mut palette, name, Color32::RED),
                "{name}"
            );
        }
        assert!(
            fastframe_theme::parse_palette::<Palette>(r##"{"colors":{"typo":"#ffffff"}}"##)
                .is_err()
        );
    }

    /// ZapFast's Omarchy template adds the chat colours to the base ones and
    /// renders as Omarchy's own renderer does.
    #[test]
    fn the_omarchy_template_renders_like_omarchy_in_light_and_dark_themes() {
        const TEMPLATE: &str = include_str!("../contrib/omarchy/zapfast.json.tpl");
        for (colors, expected) in [
            (
                include_str!("../tests/fixtures/omarchy/catppuccin.tsv"),
                include_str!("../tests/fixtures/omarchy/catppuccin.json"),
            ),
            (
                include_str!("../tests/fixtures/omarchy/catppuccin-latte.tsv"),
                include_str!("../tests/fixtures/omarchy/catppuccin-latte.json"),
            ),
        ] {
            let actual =
                fastframe_theme::omarchy::render_seed::<Palette>(TEMPLATE, colors).unwrap();
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&actual).unwrap(),
                serde_json::from_str::<serde_json::Value>(expected).unwrap()
            );
        }
        assert_eq!(DESKTOP_THEMES.omarchy_template, TEMPLATE);
        // A copy of the current template is never taken for an outdated one.
        assert!(
            !DESKTOP_THEMES
                .omarchy_previous_templates
                .contains(&TEMPLATE)
        );
    }

    /// The hook packages install must be the one fastframe-theme describes.
    /// A Windows checkout may turn its line endings into CRLF.
    #[test]
    fn the_shipped_omarchy_hook_has_not_drifted() {
        assert_eq!(
            include_str!("../contrib/omarchy/zapfast-theme").replace("\r\n", "\n"),
            fastframe_theme::omarchy::hook_script("zapfast")
        );
    }

    /// A destructive button's label is white on its fill, at 4.5:1 or
    /// more, in every palette: the built-in ones, and a theme file that
    /// gives only a light red, whose fill is derived darker.
    #[test]
    fn white_reads_on_every_danger_fill() {
        let custom: Palette =
            fastframe_theme::parse_palette(r##"{"base":"dark","colors":{"danger":"#ff8080"}}"##)
                .unwrap();
        let explicit: Palette = fastframe_theme::parse_palette(
            r##"{"base":"dark","colors":{"danger":"#ff8080","danger_fill":"#a01020"}}"##,
        )
        .unwrap();
        assert_eq!(explicit.danger_fill, Color32::from_rgb(0xa0, 0x10, 0x20));
        for (name, palette) in [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages", Palette::messages()),
            ("messages light", Palette::messages_light()),
            ("custom", custom),
        ] {
            let ratio = contrast(Color32::WHITE, palette.danger_fill);
            assert!(ratio >= 4.5, "{name}: {ratio:.2}");
            for darker in [0.12, 0.24] {
                let state = palette.danger_fill.lerp_to_gamma(Color32::BLACK, darker);
                assert!(contrast(Color32::WHITE, state) >= ratio, "{name} {darker}");
            }
        }
    }

    #[test]
    fn readable_on_leaves_a_readable_colour_alone() {
        let light = Palette::light();
        assert_eq!(
            readable_on(light.bubble_in, light.secondary, light.text, 4.5),
            light.secondary
        );
    }

    #[test]
    fn hsl_hits_the_primaries() {
        assert_eq!(hsl(0.0, 1.0, 0.5), Color32::from_rgb(255, 0, 0));
        assert_eq!(hsl(120.0, 1.0, 0.5), Color32::from_rgb(0, 255, 0));
        assert_eq!(hsl(240.0, 1.0, 0.5), Color32::from_rgb(0, 0, 255));
    }
}

#[cfg(test)]
mod input_line {
    use super::{Palette, contrast};

    /// A form field's underline reads at 3:1 or more on every surface a
    /// field sits on in both showcase modes, idle, hovered and focused;
    /// hover is a step stronger than idle.
    #[test]
    fn the_input_line_reads_on_every_surface() {
        for palette in [Palette::light(), Palette::dark()] {
            assert_ne!(palette.showcase, super::Showcase::No);
            let surfaces = [
                ("window", palette.window),
                ("panel", palette.panel),
                ("surface", palette.surface),
                ("overlay", palette.overlay),
                ("chat", palette.chat),
            ];
            for (name, surface) in surfaces {
                for (state, line) in [
                    ("idle", palette.input_line()),
                    ("hover", palette.input_line_hover()),
                    ("focus", palette.input_focus()),
                ] {
                    let ratio = contrast(line, surface);
                    assert!(ratio >= 3.0, "{state} line at {ratio:.2}:1 on {name}");
                }
                assert!(
                    contrast(palette.input_line_hover(), surface)
                        > contrast(palette.input_line(), surface),
                    "hover not stronger on {name}"
                );
            }
        }
    }
}

/// The type scale holds: every text in the app takes a [`TextStyle`] role,
/// never a raw size.
#[cfg(test)]
mod type_scale {
    use super::TextStyle;
    use std::path::{Path, PathBuf};

    /// Calls that build a font from a raw size.
    const CALLS: [&str; 8] = [
        "theme::regular(",
        "theme::medium(",
        "theme::semibold(",
        "theme::bold(",
        "theme::tabular(",
        "FontId::new(",
        "FontId::proportional(",
        "FontId::monospace(",
    ];

    /// Raw sizes that stay, each with its reason. `("file", "fn")`; `"*"`
    /// takes the whole file.
    const ALLOWED: &[(&str, &str, &str)] = &[
        ("info.rs", "*", "with the info and pane task"),
        ("pane.rs", "*", "with the info and pane task"),
        ("settings.rs", "*", "with the settings task"),
        (
            "call.rs",
            "chat_panel",
            "15 pt matches the composer draft, off the scale on purpose",
        ),
        (
            "widgets.rs",
            "country_row",
            "15 pt country name matches the field it fills",
        ),
        (
            "widgets.rs",
            "paint_avatar_shaped",
            "initials scale with the avatar diameter",
        ),
        (
            "login.rs",
            "showcase",
            "17 pt step text is measured for its cap span",
        ),
        ("settings_list.rs", "*", "with the settings task"),
        ("conversation.rs", "composer", "with the composer task"),
        (
            "conversation.rs",
            "composer_field",
            "with the composer task",
        ),
        (
            "conversation.rs",
            "parked_composer",
            "with the composer task",
        ),
        ("conversation.rs", "edit_body", "with the composer task"),
        (
            "conversation.rs",
            "recording_strip",
            "with the composer task",
        ),
        (
            "conversation.rs",
            "unsent_voice_strip",
            "with the audio task",
        ),
        ("conversation.rs", "speed_pill", "with the audio task"),
        ("conversation.rs", "voice_player", "with the audio task"),
        ("conversation.rs", "video_controls", "with the audio task"),
        ("conversation.rs", "video_note", "with the audio task"),
        ("widgets.rs", "recording_bar", "with the audio task"),
        ("markup.rs", "*", "the caller gives the size"),
        ("picker.rs", "emoji_grid", "a glyph, not text"),
        (
            "widgets.rs",
            "paint_avatar",
            "initials scale with the avatar",
        ),
        ("widgets.rs", "badge", "the badge size follows the theme"),
        (
            "widgets.rs",
            "icon_badge",
            "the count follows the badge size",
        ),
        (
            "conversation.rs",
            "reply_card_width",
            "measures the reply card's own lines",
        ),
        (
            "widgets.rs",
            "form_field",
            "the label moves between two roles",
        ),
    ];

    fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }

    /// The name of the last `fn` that starts at or above `at`.
    fn owner(lines: &[&str], at: usize) -> String {
        lines[..=at]
            .iter()
            .rev()
            .find_map(|line| {
                let rest = line.split_once("fn ")?.1;
                let name: String = rest
                    .chars()
                    .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
                    .collect();
                (!name.is_empty()).then_some(name)
            })
            .unwrap_or_default()
    }

    #[test]
    fn text_takes_a_role_not_a_size() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        sources(&root, &mut files);
        files.sort();
        let mut stray = Vec::new();
        for path in files {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name == "theme.rs" {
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
                    let indent = &line[..line.len() - trimmed.len()];
                    test_block = Some(format!("{indent}}}"));
                    continue;
                }
                if trimmed.starts_with("//") || !CALLS.iter().any(|call| line.contains(call)) {
                    continue;
                }
                let function = owner(&lines, at);
                let allowed = ALLOWED
                    .iter()
                    .any(|(file, key, _)| *file == name && (*key == "*" || *key == function));
                if !allowed {
                    stray.push(format!("{name}:{} in {function}: {trimmed}", at + 1));
                }
            }
        }
        assert!(
            stray.is_empty(),
            "pick a theme::TextStyle role instead of a raw size:\n{}",
            stray.join("\n")
        );
    }

    #[test]
    fn roles_stay_on_the_scale() {
        for style in TextStyle::ALL {
            assert!(
                TextStyle::SIZES.contains(&style.size()),
                "{style:?} is off the size scale"
            );
            assert_eq!(
                style.line_height() % 4.0,
                0.0,
                "{style:?} line height is off the 4 grid"
            );
            assert!(style.line_height() >= style.size(), "{style:?} clips");
        }
    }
}
