//! The chat wallpaper: a colour, the default doodles over it, or an image of
//! the reader's own in place of both.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};

use egui::{Color32, ColorImage, Rect, TextureHandle, TextureOptions, Vec2, pos2};

/// The default doodle tile, drawn from Lucide icons (ISC, see
/// `assets/icons/LICENSE.txt`). It is embedded so the wallpaper works offline
/// and does not depend on a third-party request at runtime.
const DEFAULT_SVG: &[u8] = include_bytes!("../assets/wallpaper.svg");

/// The longest side a wallpaper image keeps, which bounds its texture to about
/// 26 MB even for a square picture while staying sharp on a 1440p display.
pub const MAX_SIDE: u32 = 2560;

/// The extensions a copied wallpaper image may have.
const EXTENSIONS: [&str; 4] = ["jpg", "png", "webp", "gif"];

#[derive(Clone, Default)]
struct Cache(Arc<Mutex<Option<TextureHandle>>>);

/// The uploaded custom image and which image it was made from.
#[derive(Clone)]
struct ImageTexture {
    generation: u64,
    texture: TextureHandle,
}

/// What the conversation shows behind its bubbles.
#[derive(Clone)]
pub struct Look {
    /// The background colour, with the Theme choice already resolved.
    pub color: Color32,
    /// Whether the doodles are drawn over the colour.
    pub doodles: bool,
    /// A decoded image of the reader's, which wins over colour and doodles.
    pub image: Option<(u64, Arc<ColorImage>)>,
    /// A ready-made background (see `PRESETS`) tiled over the colour.
    pub preset: Option<u8>,
    /// Whether the window is dark, which picks the veil and the preset's
    /// light or dark rendering.
    pub dark: bool,
}

/// The ready-made backgrounds, drawn by the app's brand work: line art on
/// near-black (about #151616), 627 px square, and repeating with almost no seam.
const PRESETS: [&[u8]; 5] = [
    include_bytes!("../assets/wallpapers/fundo-01.png"),
    include_bytes!("../assets/wallpapers/fundo-02.png"),
    include_bytes!("../assets/wallpapers/fundo-03.png"),
    include_bytes!("../assets/wallpapers/fundo-04.png"),
    include_bytes!("../assets/wallpapers/fundo-05.png"),
];

/// How many ready-made backgrounds the app ships.
pub const PRESET_COUNT: u8 = PRESETS.len() as u8;

/// The logical size one repeat of a ready-made background takes in a chat.
pub const PRESET_TILE: f32 = 418.0;

/// What the line art's flat ground measures in the source files.
const PRESET_GROUND_LUMA: f32 = 21.0;
/// The ground a ready-made background has in the light theme: WhatsApp Web's
/// light chat colour, neutral: the light chat is the dark one with another
/// colour, so its ground is the palette's white, not a warm tint.
const LIGHT_GROUND: [f32; 3] = [255.0, 255.0, 255.0];

/// The flat ground a ready-made background sits on, before its veil.
pub fn preset_ground(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(21, 22, 22)
    } else {
        Color32::from_rgb(255, 255, 255)
    }
}

/// The veil over a ready-made background. Dark: a little black keeps the line
/// art from competing with the bubbles. Light: the art is first inverted onto
/// a light ground (see `preset_texture`), then a little white calms it.
pub fn preset_veil(dark: bool) -> Color32 {
    if dark {
        Color32::from_black_alpha(26)
    } else {
        Color32::from_white_alpha(51)
    }
}

/// The veil over a picture of the reader's: strong, because nothing is known of
/// how bright or busy it is, and the text on top must stay readable in both
/// themes.
pub fn image_veil(dark: bool) -> Color32 {
    if dark {
        Color32::from_black_alpha(166)
    } else {
        Color32::from_white_alpha(199)
    }
}

/// One pixel of the art as the theme shows it: as drawn in the dark theme,
/// laid on the light ground (keeping its relief) in the light one.
fn preset_pixel(pixel: [u8; 3], dark: bool) -> Color32 {
    if dark {
        return Color32::from_rgb(pixel[0], pixel[1], pixel[2]);
    }
    let luma =
        0.2126 * f32::from(pixel[0]) + 0.7152 * f32::from(pixel[1]) + 0.0722 * f32::from(pixel[2]);
    let relief = (luma - PRESET_GROUND_LUMA).max(0.0);
    let channel = |ground: f32| (ground - relief).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(
        channel(LIGHT_GROUND[0]),
        channel(LIGHT_GROUND[1]),
        channel(LIGHT_GROUND[2]),
    )
}

/// Decodes background `id` into a texture for the dark or light theme, once
/// per window. The light rendering keeps the art's relief but lays it on a
/// light ground, with the lines darker than it.
fn preset_texture(ctx: &egui::Context, id: u8, dark: bool) -> Option<TextureHandle> {
    let key = egui::Id::unique("chat-wallpaper-preset").with((id, dark));
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return Some(texture);
    }
    let bytes = PRESETS.get(usize::from(id))?;
    let decoded = image::load_from_memory(bytes).ok()?.to_rgb8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let pixels = decoded
        .pixels()
        .map(|pixel| preset_pixel([pixel[0], pixel[1], pixel[2]], dark))
        .collect();
    let options = TextureOptions {
        wrap_mode: egui::TextureWrapMode::Repeat,
        ..TextureOptions::LINEAR
    };
    let texture = ctx.load_texture(
        format!("chat-wallpaper-preset-{id}"),
        ColorImage::new(size, pixels),
        options,
    );
    ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
    Some(texture)
}

/// Paints background `id` with its veil into `rect`, repeating every `tile`
/// logical pixels from the rectangle's top-left corner.
pub fn paint_preset(ui: &egui::Ui, rect: Rect, id: u8, dark: bool, tile: f32) {
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, 0.0, preset_ground(dark));
    if let Some(texture) = preset_texture(ui.ctx(), id, dark) {
        let uv = Rect::from_min_max(
            pos2(0.0, 0.0),
            pos2(rect.width() / tile, rect.height() / tile),
        );
        painter.image(texture.id(), rect, uv, Color32::WHITE);
    }
    painter.rect_filled(rect, 0.0, preset_veil(dark));
}

/// The sent-bubble colours the picker offers, as dark-theme bases: each takes
/// white text at 4.5:1 or better. The light theme lightens them (see
/// [`sent_fill`]). The first is the theme's own green.
pub const BUBBLES: [[u8; 3]; 32] = [
    [0x14, 0x4d, 0x37],
    [0x0f, 0x5c, 0x4d],
    [0x1a, 0x6b, 0x3a],
    [0x3d, 0x6b, 0x1f],
    [0x0e, 0x5a, 0x6e],
    [0x0d, 0x4f, 0x8b],
    [0x1f, 0x4f, 0xb0],
    [0x3b, 0x3f, 0xa6],
    [0x5b, 0x3a, 0xa6],
    [0x7a, 0x2f, 0x9e],
    [0x9a, 0x2a, 0x7a],
    [0xa3, 0x24, 0x5a],
    [0xa3, 0x2a, 0x2a],
    [0xa8, 0x48, 0x0c],
    [0x8a, 0x55, 0x10],
    [0x70, 0x62, 0x0e],
    [0x5a, 0x5a, 0x5a],
    [0x3a, 0x4a, 0x56],
    [0x4e, 0x3b, 0x2c],
    [0x6b, 0x3b, 0x2e],
    [0x08, 0x7f, 0x5b],
    [0x1c, 0x7f, 0x94],
    [0x2b, 0x63, 0xc4],
    [0x6f, 0x4f, 0xd1],
    [0xc0, 0x39, 0x2b],
    [0x9a, 0x44, 0x0a],
    [0xb8, 0x32, 0x80],
    [0x8a, 0x3e, 0xc4],
    [0x2f, 0x7d, 0x32],
    [0x0a, 0x7b, 0x83],
    [0x3a, 0x5f, 0xcd],
    [0x6b, 0x6f, 0x78],
];

/// The theme's own sent-bubble colour, which picking it again restores.
pub const DEFAULT_BUBBLE: [u8; 3] = BUBBLES[0];

/// The light theme's own sent bubble (WhatsApp's #D9FDD3).
const LIGHT_DEFAULT_BUBBLE: Color32 = Color32::from_rgb(0xd9, 0xfd, 0xd3);

/// The fill of a sent bubble for `base`: as it is in the dark theme, lightened
/// toward white in the light theme so dark text reads on it.
pub fn sent_fill(base: [u8; 3], dark: bool) -> Color32 {
    let color = Color32::from_rgb(base[0], base[1], base[2]);
    if dark {
        color
    } else if base == DEFAULT_BUBBLE {
        LIGHT_DEFAULT_BUBBLE
    } else {
        color.lerp_to_gamma(Color32::WHITE, 0.62)
    }
}

/// The fill of an unread dot for `base`, a colour of [`BUBBLES`]: the base
/// itself when it already reads at 3:1 against every background it can sit on,
/// else moved toward white on dark backgrounds or toward black on light ones
/// until it does.
pub fn dot_fill(base: [u8; 3], backgrounds: &[Color32]) -> Color32 {
    let color = Color32::from_rgb(base[0], base[1], base[2]);
    let reads = |fill: Color32| {
        backgrounds
            .iter()
            .all(|background| crate::theme::contrast(fill, *background) >= DOT_CONTRAST)
    };
    if reads(color) {
        return color;
    }
    let light_ground = backgrounds
        .iter()
        .map(|background| crate::theme::contrast(Color32::WHITE, *background))
        .sum::<f32>()
        < backgrounds.len() as f32 * 3.0;
    let toward = if light_ground {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    for step in 1..=20 {
        let fill = color.lerp_to_gamma(toward, step as f32 * 0.05);
        if reads(fill) {
            return fill;
        }
    }
    toward
}

/// The least contrast of an unread dot against the list behind it.
pub const DOT_CONTRAST: f32 = 3.0;

/// A ready-made look: a background, the doodles and a sent-bubble colour,
/// applied together.
#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub choice: crate::settings::WallpaperChoice,
    pub doodles: bool,
    pub bubble: [u8; 3],
}

/// The themes of the picker. The ready-made backgrounds come first, then the
/// flat chat colour with the classic doodles.
pub const THEMES: [Theme; 12] = {
    use crate::settings::WallpaperChoice::{Preset, Solid};
    [
        Theme {
            name: "Forest",
            choice: Preset(0),
            doodles: true,
            bubble: BUBBLES[0],
        },
        Theme {
            name: "Garden",
            choice: Preset(1),
            doodles: true,
            bubble: BUBBLES[2],
        },
        Theme {
            name: "Ocean",
            choice: Preset(2),
            doodles: true,
            bubble: BUBBLES[5],
        },
        Theme {
            name: "Ember",
            choice: Preset(3),
            doodles: true,
            bubble: BUBBLES[13],
        },
        Theme {
            name: "Violet",
            choice: Preset(4),
            doodles: true,
            bubble: BUBBLES[8],
        },
        Theme {
            name: "Lagoon",
            choice: Preset(0),
            doodles: true,
            bubble: BUBBLES[4],
        },
        Theme {
            name: "Rose",
            choice: Preset(2),
            doodles: true,
            bubble: BUBBLES[11],
        },
        Theme {
            name: "Slate",
            choice: Preset(1),
            doodles: true,
            bubble: BUBBLES[17],
        },
        Theme {
            name: "Classic",
            choice: Solid,
            doodles: true,
            bubble: BUBBLES[0],
        },
        Theme {
            name: "Midnight",
            choice: Solid,
            doodles: true,
            bubble: BUBBLES[6],
        },
        Theme {
            name: "Plum",
            choice: Solid,
            doodles: true,
            bubble: BUBBLES[9],
        },
        Theme {
            name: "Plain",
            choice: Solid,
            doodles: false,
            bubble: BUBBLES[16],
        },
    ]
};

/// Paint the wallpaper over the conversation panel.
pub fn paint(ui: &egui::Ui, look: &Look) {
    if look.image.is_none() {
        forget_image(ui.ctx());
    }
    paint_rect(ui, ui.max_rect(), look);
}

/// Paint the wallpaper into a bounded rectangle: the image cover-fitted if
/// there is one, otherwise the colour with the SVG's intrinsic 374 x 666
/// logical-pixel doodle tile repeated in both axes.
pub fn paint_rect(ui: &egui::Ui, rect: Rect, look: &Look) {
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, 0.0, look.color);
    if let Some(image) = &look.image {
        let texture = image_texture(ui.ctx(), image);
        let uv = cover_uv(texture.resolution_vec2(), rect.size());
        painter.image(texture.id(), rect, uv, Color32::WHITE);
        painter.rect_filled(rect, 0.0, image_veil(look.dark));
        return;
    }

    if let Some(id) = look.preset {
        paint_preset(ui, rect, id, look.dark, PRESET_TILE);
        return;
    }

    if !look.doodles {
        return;
    }

    let Some(texture) = texture(ui.ctx()) else {
        return;
    };

    let tile = texture.resolution_vec2();
    if tile.x <= 0.0 || tile.y <= 0.0 {
        return;
    }

    let line = doodle_ink(look.color);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let origin = pos2(0.0, 0.0);
    let first_x = origin.x + (rect.left() - origin.x).div_euclid(tile.x) * tile.x;
    let first_y = origin.y + (rect.top() - origin.y).div_euclid(tile.y) * tile.y;

    let mut y = first_y;
    while y < rect.bottom() {
        let mut x = first_x;
        while x < rect.right() {
            let tile_rect = Rect::from_min_size(pos2(x, y), tile);
            if tile_rect.intersects(rect) {
                painter.image(texture.id(), tile_rect, uv, line);
            }
            x += tile.x;
        }
        y += tile.y;
    }
}

/// How far a doodle line's luma stands below a light background, as in
/// WhatsApp Web's default light wallpaper: its beige doodle tile (ink
/// rgb(156, 105, 72)) at opacity 0.1 over #F5F1EB.
const DARK_INK_STEP: f32 = 12.8;
/// How far a doodle line's luma stands above a dark background, as in
/// WhatsApp Web's default dark wallpaper: its white doodle tile at opacity
/// 0.06 over #161717.
const LIGHT_INK_STEP: f32 = 14.0;

/// The doodles' tint over `background`: whichever of near-black or white
/// stands further from it, as opaque as it takes to differ from the
/// background by WhatsApp's own step. Any theme colour then shows the doodles
/// as faintly as WhatsApp's default wallpapers do, mid-tones included.
pub fn doodle_ink(background: Color32) -> Color32 {
    const DARK_INK: u8 = 30;
    const LIGHT_INK: u8 = 255;
    let luma = 0.2126 * f32::from(background.r())
        + 0.7152 * f32::from(background.g())
        + 0.0722 * f32::from(background.b());
    let (ink, step) = if luma - f32::from(DARK_INK) > f32::from(LIGHT_INK) - luma {
        (DARK_INK, -DARK_INK_STEP)
    } else {
        (LIGHT_INK, LIGHT_INK_STEP)
    };
    // The ink chosen is always the further one, at least half of 225 away,
    // so the alpha stays under a tenth.
    let ideal = step / (f32::from(ink) - luma) * 255.0;
    // egui stores and blends the tint premultiplied, rounded to a byte, so a
    // step this small is kept by whichever neighbouring alpha draws closer.
    let tint = |alpha: f32| Color32::from_rgba_unmultiplied(ink, ink, ink, alpha as u8);
    let drawn = |tint: Color32| f32::from(tint.r()) - f32::from(tint.a()) / 255.0 * luma;
    let (lower, upper) = (tint(ideal.floor()), tint(ideal.ceil()));
    if (drawn(lower) - step).abs() <= (drawn(upper) - step).abs() {
        lower
    } else {
        upper
    }
}

/// The part of an image of `image` size that covers `area` while keeping its
/// aspect ratio: the whole of its shorter dimension, centred on the longer.
pub fn cover_uv(image: Vec2, area: Vec2) -> Rect {
    let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    if image.x <= 0.0 || image.y <= 0.0 || area.x <= 0.0 || area.y <= 0.0 {
        return full;
    }
    let image_aspect = image.x / image.y;
    let area_aspect = area.x / area.y;
    if image_aspect > area_aspect {
        let visible = area_aspect / image_aspect;
        let left = (1.0 - visible) / 2.0;
        Rect::from_min_max(pos2(left, 0.0), pos2(left + visible, 1.0))
    } else {
        let visible = image_aspect / area_aspect;
        let top = (1.0 - visible) / 2.0;
        Rect::from_min_max(pos2(0.0, top), pos2(1.0, top + visible))
    }
}

/// A number no other image has had: the general picture and the one of a
/// conversation share the texture below.
fn next_generation() -> u64 {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    LAST.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

fn image_texture_id() -> egui::Id {
    egui::Id::unique("chat-wallpaper-image")
}

/// The custom image's texture, uploaded once per image and window.
fn image_texture(
    ctx: &egui::Context,
    (generation, image): &(u64, Arc<ColorImage>),
) -> TextureHandle {
    let cached = ctx.data(|data| data.get_temp::<ImageTexture>(image_texture_id()));
    if let Some(cached) = cached.filter(|cached| cached.generation == *generation) {
        return cached.texture;
    }
    let options = TextureOptions {
        mipmap_mode: Some(egui::TextureFilter::Linear),
        ..TextureOptions::LINEAR
    };
    let texture = ctx.load_texture("chat-wallpaper-image", Arc::clone(image), options);
    ctx.data_mut(|data| {
        data.insert_temp(
            image_texture_id(),
            ImageTexture {
                generation: *generation,
                texture: texture.clone(),
            },
        );
    });
    texture
}

/// Drops the custom image's texture, which frees it once nothing draws it.
pub fn forget_image(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<ImageTexture>(image_texture_id()));
}

/// The textures a window holds for the custom image and the doodle tile, for
/// telling them apart in painted shapes.
#[cfg(test)]
pub(crate) fn texture_ids(ctx: &egui::Context) -> (Option<egui::TextureId>, egui::TextureId) {
    let image = ctx.data(|data| data.get_temp::<ImageTexture>(image_texture_id()));
    let doodles = texture(ctx).expect("the doodle tile renders");
    (image.map(|image| image.texture.id()), doodles.id())
}

fn texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let cache = ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<Cache>(egui::Id::unique("chat-wallpaper"))
            .clone()
    });
    let mut cached = cache
        .0
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(texture) = cached.as_ref() {
        return Some(texture.clone());
    }

    let image = rasterize()?;
    let texture = ctx.load_texture("chat-wallpaper", image, TextureOptions::LINEAR);
    *cached = Some(texture.clone());
    Some(texture)
}

fn rasterize() -> Option<ColorImage> {
    // The source uses currentColor. Render a white mask once, then use the
    // painter tint to adapt the line colour and opacity to the active theme.
    let source = String::from_utf8_lossy(DEFAULT_SVG).replace("currentColor", "#ffffff");
    let tree =
        resvg::usvg::Tree::from_data(source.as_bytes(), &resvg::usvg::Options::default()).ok()?;
    let size = tree.size();
    let width = size.width().round() as u32;
    let height = size.height().round() as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect::<Vec<u8>>();
    Some(ColorImage::from_rgba_unmultiplied(
        [width as usize, height as usize],
        &rgba,
    ))
}

/// The wallpaper image named in the settings, decoded off the interface
/// thread. A file that is missing or cannot be decoded leaves the colour in
/// place and is not tried again until the setting changes.
#[derive(Default)]
pub struct CustomImage {
    /// The file last asked for.
    path: Option<PathBuf>,
    /// Bumped for every new file, so a window's texture of an earlier one is
    /// replaced even when the copy kept its name.
    generation: u64,
    image: Option<Arc<ColorImage>>,
    pending: Option<mpsc::Receiver<Result<ColorImage, String>>>,
}

impl CustomImage {
    /// Follows the setting: decodes a newly named file on a thread, drops the
    /// image when the setting is cleared, and collects a finished decode.
    pub fn sync(&mut self, wanted: Option<&Path>, waker: &crate::backend::Waker) {
        if self.path.as_deref() != wanted {
            self.path = wanted.map(Path::to_path_buf);
            self.generation = next_generation();
            self.image = None;
            self.pending = None;
            if let Some(path) = self.path.clone() {
                let (sender, receiver) = mpsc::channel();
                let waker = waker.clone();
                let spawned = std::thread::Builder::new()
                    .name("wallpaper-image".into())
                    .spawn(move || {
                        let _ = sender.send(decode(&path));
                        waker.wake();
                    });
                match spawned {
                    Ok(_) => self.pending = Some(receiver),
                    Err(error) => log::debug!("could not start decoding the wallpaper: {error}"),
                }
            }
        }
        let Some(pending) = &self.pending else {
            return;
        };
        match pending.try_recv() {
            Ok(Ok(image)) => {
                self.image = Some(Arc::new(image));
                self.pending = None;
            }
            Ok(Err(error)) => {
                let name = self
                    .path
                    .as_deref()
                    .and_then(Path::file_name)
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                log::debug!("wallpaper image {name} is not shown: {error}");
                self.pending = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
        }
    }

    /// Decodes the file again at the next [`Self::sync`], for a new image
    /// copied over the old one's name.
    pub fn reload(&mut self) {
        self.path = None;
    }

    /// The decoded image, if one is ready, with its generation.
    pub fn ready(&self) -> Option<(u64, Arc<ColorImage>)> {
        self.image
            .as_ref()
            .map(|image| (self.generation, Arc::clone(image)))
    }

    /// Shows `image` for `path` at once, for demos and layout tests.
    #[cfg(any(test, feature = "demo"))]
    pub fn show_now(&mut self, path: &Path, image: ColorImage) {
        self.path = Some(path.to_path_buf());
        self.generation = next_generation();
        self.image = Some(Arc::new(image));
        self.pending = None;
    }
}

/// Reads an image for display, no larger than [`MAX_SIDE`].
pub fn decode(path: &Path) -> Result<ColorImage, String> {
    let decoded = image::ImageReader::open(path)
        .and_then(image::ImageReader::with_guessed_format)
        .map_err(|error| error.to_string())?
        .decode()
        .map_err(|error| error.to_string())?;
    let rgba = bounded(decoded).to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

fn bounded(image: image::DynamicImage) -> image::DynamicImage {
    if image.width().max(image.height()) > MAX_SIDE {
        image.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle)
    } else {
        image
    }
}

/// Copies a chosen image to a new file of ZapFast's own, `wallpaper-<n>.<ext>`
/// in `state`, so the original may move or go and earlier images stay. An
/// image larger than [`MAX_SIDE`] is scaled down first and stored as JPEG, or
/// PNG when it has transparency; a smaller one is copied as it is.
pub fn import(source: &Path, state: &Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(source).map_err(|error| error.to_string())?;
    let format = image::guess_format(&bytes).map_err(|_| "not an image".to_owned())?;
    let decoded =
        image::load_from_memory_with_format(&bytes, format).map_err(|error| error.to_string())?;
    let (contents, extension) = if decoded.width().max(decoded.height()) > MAX_SIDE {
        encode(&bounded(decoded))?
    } else {
        let extension = match format {
            image::ImageFormat::Jpeg => "jpg",
            image::ImageFormat::Png => "png",
            image::ImageFormat::WebP => "webp",
            image::ImageFormat::Gif => "gif",
            _ => return Err("unsupported image format".to_owned()),
        };
        (bytes, extension)
    };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    let mut target = state.join(format!("wallpaper-{stamp}.{extension}"));
    let mut number = 0;
    while target.exists() {
        number += 1;
        target = state.join(format!("wallpaper-{stamp}-{number}.{extension}"));
    }
    fastframe_file::write(&target, contents).map_err(|error| error.to_string())?;
    Ok(target)
}

fn encode(image: &image::DynamicImage) -> Result<(Vec<u8>, &'static str), String> {
    let mut contents = Vec::new();
    let extension = if image.color().has_alpha() {
        image
            .write_to(
                &mut std::io::Cursor::new(&mut contents),
                image::ImageFormat::Png,
            )
            .map_err(|error| error.to_string())?;
        "png"
    } else {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut contents, 90)
            .encode_image(&image.to_rgb8())
            .map_err(|error| error.to_string())?;
        "jpg"
    };
    Ok((contents, extension))
}

/// Deletes one of ZapFast's copies of a wallpaper image. Only a file this
/// module could have made, directly in `state`, is touched.
pub fn remove(state: &Path, image: &Path) {
    let ours = image.parent() == Some(state)
        && image
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("wallpaper"))
        && image
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| EXTENSIONS.contains(&extension));
    if !ours {
        log::debug!("not deleting {}: not a wallpaper copy", image.display());
        return;
    }
    match std::fs::remove_file(image) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => log::debug!("could not delete the wallpaper image: {error}"),
    }
}

/// The longest side of a picture on a card of the wallpaper screen.
const THUMB_SIDE: u32 = 480;

/// Small copies of the images the reader sent in, for their cards. Each is
/// decoded off the interface thread, once, and kept as a texture while its
/// file is on the list.
#[derive(Default)]
pub struct Thumbs {
    entries: std::collections::HashMap<PathBuf, Thumb>,
}

#[derive(Default)]
struct Thumb {
    texture: Option<TextureHandle>,
    pending: Option<mpsc::Receiver<Result<ColorImage, String>>>,
    ready: Option<ColorImage>,
    failed: bool,
}

impl Thumbs {
    /// Forgets the pictures of files no longer on the list.
    pub fn retain(&mut self, paths: &[PathBuf]) {
        self.entries.retain(|path, _| paths.contains(path));
    }

    /// The texture and pixel size of `path`'s thumbnail, once it is decoded.
    /// Starts the decode on the first call.
    pub fn get(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
        waker: &crate::backend::Waker,
    ) -> Option<(egui::TextureId, Vec2)> {
        let thumb = self.entries.entry(path.to_path_buf()).or_default();
        if thumb.texture.is_none() && thumb.ready.is_none() && !thumb.failed {
            if thumb.pending.is_none() {
                let (sender, receiver) = mpsc::channel();
                let (file, waker) = (path.to_path_buf(), waker.clone());
                let spawned = std::thread::Builder::new()
                    .name("wallpaper-thumb".into())
                    .spawn(move || {
                        let _ = sender.send(decode_thumb(&file));
                        waker.wake();
                    });
                match spawned {
                    Ok(_) => thumb.pending = Some(receiver),
                    Err(_) => thumb.failed = true,
                }
            }
            match thumb.pending.as_ref().map(mpsc::Receiver::try_recv) {
                Some(Ok(result)) => {
                    thumb.pending = None;
                    match result {
                        Ok(image) => thumb.ready = Some(image),
                        Err(error) => {
                            log::debug!("wallpaper thumbnail: {error}");
                            thumb.failed = true;
                        }
                    }
                }
                Some(Err(mpsc::TryRecvError::Disconnected)) => {
                    thumb.pending = None;
                    thumb.failed = true;
                }
                _ => {}
            }
        }
        if let Some(image) = thumb.ready.take() {
            let options = TextureOptions {
                mipmap_mode: Some(egui::TextureFilter::Linear),
                ..TextureOptions::LINEAR
            };
            thumb.texture = Some(ctx.load_texture("wallpaper-thumb", image, options));
        }
        thumb
            .texture
            .as_ref()
            .map(|texture| (texture.id(), texture.resolution_vec2()))
    }

    /// Shows `image` for `path` at once, for demos and layout tests.
    #[cfg(any(test, feature = "demo"))]
    pub fn show_now(&mut self, path: &Path, image: ColorImage) {
        self.entries.insert(
            path.to_path_buf(),
            Thumb {
                ready: Some(image),
                ..Thumb::default()
            },
        );
    }
}

fn decode_thumb(path: &Path) -> Result<ColorImage, String> {
    let decoded = image::ImageReader::open(path)
        .and_then(image::ImageReader::with_guessed_format)
        .map_err(|error| error.to_string())?
        .decode()
        .map_err(|error| error.to_string())?;
    let small = if decoded.width().max(decoded.height()) > THUMB_SIDE {
        decoded.resize(
            THUMB_SIDE,
            THUMB_SIDE,
            image::imageops::FilterType::Triangle,
        )
    } else {
        decoded
    };
    let rgba = small.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppDirs;
    use egui::vec2;

    #[test]
    fn default_tile_keeps_its_intrinsic_dimensions() {
        let image = rasterize().expect("default wallpaper SVG renders");
        assert_eq!(image.resolution(), [374, 666]);
        assert!(image.pixels().iter().any(|pixel| pixel.a() != 0));
    }

    #[test]
    fn cover_fit_fills_the_area_and_crops_the_centre() {
        let close = |a: Rect, b: Rect| {
            assert!(
                (a.min - b.min).length() < 1e-5 && (a.max - b.max).length() < 1e-5,
                "{a:?} != {b:?}"
            );
        };
        let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        close(cover_uv(vec2(1600.0, 900.0), vec2(800.0, 450.0)), full);
        // A wide image in a square keeps its middle square.
        close(
            cover_uv(vec2(2000.0, 1000.0), vec2(500.0, 500.0)),
            Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0)),
        );
        // A tall image in a wide area keeps its middle band.
        close(
            cover_uv(vec2(1000.0, 2000.0), vec2(800.0, 400.0)),
            Rect::from_min_max(pos2(0.0, 0.375), pos2(1.0, 0.625)),
        );
        // The shown part always has the area's aspect ratio.
        let uv = cover_uv(vec2(1234.0, 567.0), vec2(300.0, 700.0));
        let shown = vec2(uv.width() * 1234.0, uv.height() * 567.0);
        assert!((shown.x / shown.y - 300.0 / 700.0).abs() < 1e-4);
        close(cover_uv(vec2(0.0, 10.0), vec2(10.0, 10.0)), full);
        close(cover_uv(vec2(10.0, 10.0), vec2(0.0, 0.0)), full);
    }

    fn luma(r: f32, g: f32, b: f32) -> f32 {
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// How far a doodle line's luma moves from `background` once its tint is
    /// drawn over it as egui draws it: premultiplied, blended in gamma space.
    fn doodle_step(background: Color32) -> f32 {
        let tint = doodle_ink(background);
        let alpha = f32::from(tint.a()) / 255.0;
        let over = |channel: u8, tint: u8| f32::from(tint) + f32::from(channel) * (1.0 - alpha);
        let before = luma(
            f32::from(background.r()),
            f32::from(background.g()),
            f32::from(background.b()),
        );
        let after = luma(
            over(background.r(), tint.r()),
            over(background.g(), tint.g()),
            over(background.b(), tint.b()),
        );
        after - before
    }

    #[test]
    fn doodles_show_equally_faintly_on_every_background() {
        for level in 0..=255u8 {
            for background in [
                Color32::from_rgb(level, level, level),
                Color32::from_rgb(level, 0, 0),
                Color32::from_rgb(0, level, level / 2),
            ] {
                let step = doodle_step(background);
                // Dark lines on light colours, light lines on dark ones, each
                // within the half step of alpha a byte cannot resolve.
                let light = luma(
                    f32::from(background.r()),
                    f32::from(background.g()),
                    f32::from(background.b()),
                ) > 142.5;
                let wanted = if light {
                    -DARK_INK_STEP
                } else {
                    LIGHT_INK_STEP
                };
                assert!(
                    (step - wanted).abs() <= 0.5,
                    "doodles on {background:?} move luma by {step}, not {wanted}"
                );
            }
        }
    }

    #[test]
    fn doodles_match_whatsapp_webs_default_wallpapers() {
        // WhatsApp Web's own defaults, from its doodle tiles and the opacity
        // its WAWebWallpaper module gives them: its white tile at 0.06 moves
        // luma by +13.9 over #161717 (+14.2 over the earlier #0B141A, our
        // dark theme's), its beige tile (ink rgb(156, 105, 72)) at 0.1 by
        // -12.8 over #F5F1EB.
        let close = |background: Color32, whatsapp: f32| {
            let step = doodle_step(background);
            assert!(
                (step - whatsapp).abs() <= 0.5,
                "doodles on {background:?} move luma by {step}, WhatsApp's by {whatsapp}"
            );
        };
        close(Color32::from_rgb(0x16, 0x17, 0x17), 13.9);
        close(Color32::from_rgb(0x0b, 0x14, 0x1a), 14.2);
        close(Color32::from_rgb(0xf5, 0xf1, 0xeb), -12.8);
        // Our light theme keeps WhatsApp's earlier #EFEAE2, at the same step.
        close(Color32::from_rgb(0xef, 0xea, 0xe2), -12.8);
        assert_eq!(ink_alpha(doodle_ink(Color32::from_rgb(22, 23, 23))), 15);
        assert_eq!(ink_alpha(doodle_ink(Color32::from_rgb(11, 20, 26))), 15);
        assert_eq!(ink_alpha(doodle_ink(Color32::from_rgb(245, 241, 235))), 16);
        assert_eq!(ink_alpha(doodle_ink(Color32::from_rgb(239, 234, 226))), 16);
    }

    fn ink_alpha(ink: Color32) -> u8 {
        ink.to_srgba_unmultiplied()[3]
    }

    fn write_image(path: &Path, width: u32, height: u32) {
        let image = image::RgbImage::from_fn(width, height, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 128])
        });
        image.save(path).unwrap();
    }

    #[test]
    fn every_chosen_image_is_kept_and_removed_on_its_own() {
        let root = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(&root.path().join("app"));
        dirs.ensure().unwrap();
        let chosen = root.path().join("holiday.png");
        write_image(&chosen, 64, 32);

        let small = import(&chosen, &dirs.state).unwrap();
        assert_eq!(small.parent(), Some(dirs.state.as_path()));
        assert_eq!(
            std::fs::read(&small).unwrap(),
            std::fs::read(&chosen).unwrap()
        );
        assert_eq!(decode(&small).unwrap().resolution(), [64, 32]);
        assert!(chosen.exists(), "the original stays where it was");

        // The same picture sent again is a second file, not a replacement.
        let again = import(&chosen, &dirs.state).unwrap();
        assert_ne!(again, small);
        assert!(small.exists() && again.exists());

        // A large photo is scaled to the bound and keeps its shape; the
        // earlier ones stay.
        let large = root.path().join("panorama.jpg");
        write_image(&large, 4000, 1000);
        let copy = import(&large, &dirs.state).unwrap();
        assert!(copy.extension().is_some_and(|extension| extension == "jpg"));
        assert!(small.exists() && again.exists());
        let (width, height) = image::image_dimensions(&copy).unwrap();
        assert_eq!((width, height), (MAX_SIDE, 640));
        assert_eq!(decode(&copy).unwrap().resolution(), [2560, 640]);

        // Something that is not an image is refused and the copies survive.
        let text = root.path().join("notes.png");
        std::fs::write(&text, "not a picture").unwrap();
        assert!(import(&text, &dirs.state).is_err());
        assert!(copy.exists());

        // Removing one leaves the others; a file that is not ours is safe.
        remove(&dirs.state, &small);
        assert!(!small.exists());
        assert!(again.exists() && copy.exists());
        remove(&dirs.state, &chosen);
        assert!(chosen.exists(), "only copies in the data folder go");
        remove(&dirs.state, &again);
        remove(&dirs.state, &copy);
        remove(&dirs.state, &copy);
        assert!(
            std::fs::read_dir(&dirs.state).unwrap().next().is_none(),
            "nothing is left behind"
        );
    }

    #[test]
    fn a_missing_or_damaged_image_falls_back_to_the_colour() {
        let root = tempfile::tempdir().unwrap();
        let damaged = root.path().join("wallpaper.png");
        std::fs::write(&damaged, "damaged").unwrap();
        let waker = crate::backend::Waker::default();
        for path in [damaged, root.path().join("missing.jpg")] {
            let mut custom = CustomImage::default();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            custom.sync(Some(&path), &waker);
            while custom.pending.is_some() && std::time::Instant::now() < deadline {
                std::thread::yield_now();
                custom.sync(Some(&path), &waker);
            }
            assert!(custom.pending.is_none());
            assert!(custom.ready().is_none());
        }
    }

    #[test]
    fn the_image_follows_the_setting() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("wallpaper.png");
        write_image(&path, 20, 10);
        let waker = crate::backend::Waker::default();
        let mut custom = CustomImage::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        custom.sync(Some(&path), &waker);
        while custom.ready().is_none() && std::time::Instant::now() < deadline {
            std::thread::yield_now();
            custom.sync(Some(&path), &waker);
        }
        let (generation, image) = custom.ready().expect("decoded");
        assert_eq!(image.resolution(), [20, 10]);
        custom.reload();
        custom.sync(Some(&path), &waker);
        assert!(custom.ready().is_none_or(|(next, _)| next > generation));
        custom.sync(None, &waker);
        assert!(custom.ready().is_none());
    }
}

#[cfg(test)]
mod contrast_tests {
    use super::*;
    use crate::theme::{Palette, contrast};

    /// `veil` laid over an opaque `under`, as the painter blends it.
    fn veiled(under: Color32, veil: Color32) -> Color32 {
        let alpha = f32::from(veil.a()) / 255.0;
        // The veils are premultiplied black or white; their colour is the
        // channel value over alpha.
        let tone = if veil.r() == 0 { 0.0 } else { 255.0 };
        let mix = |under: u8| (f32::from(under) * (1.0 - alpha) + tone * alpha).round() as u8;
        Color32::from_rgb(mix(under.r()), mix(under.g()), mix(under.b()))
    }

    fn palettes() -> [(&'static str, Palette); 2] {
        [("dark", Palette::dark()), ("light", Palette::light())]
    }

    #[test]
    fn sent_bubble_text_reads_at_4_5_to_1_in_both_themes() {
        for (name, palette) in palettes() {
            let mut worst = f32::MAX;
            for base in BUBBLES {
                let mut themed = palette;
                themed.bubble_out = sent_fill(base, palette.dark);
                let themed = themed.on_bubble(true);
                let ratio = contrast(themed.text, themed.bubble_out);
                worst = worst.min(ratio);
                assert!(ratio >= 4.5, "{name} bubble {base:02x?}: {ratio:.2}");
            }
            let received = palette.on_bubble(false);
            let received_ratio = contrast(received.text, received.bubble_in);
            assert!(
                received_ratio >= 4.5,
                "{name} received: {received_ratio:.2}"
            );
            println!(
                "CONTRAST bubble text {name}: worst sent {worst:.2}, received {received_ratio:.2}"
            );
        }
    }

    /// Inside a sent bubble of any grid colour, in both modes: the text and
    /// the time read at 4.5:1 and the read ticks at 3:1 (WCAG 1.4.3, 1.4.11).
    #[test]
    fn everything_inside_a_sent_bubble_reads_for_every_colour_and_mode() {
        let mut failures = Vec::new();
        for (name, palette) in palettes() {
            for base in BUBBLES {
                let mut themed = palette;
                themed.bubble_out = sent_fill(base, palette.dark);
                let themed = themed.on_bubble(true);
                let fill = themed.bubble_out;
                for (what, colour, need) in [
                    ("text", themed.text, 4.5),
                    ("time", themed.secondary, 4.5),
                    ("dim", themed.dim, 4.5),
                    ("link", themed.link, 4.5),
                    ("ticks", themed.read, 3.0),
                ] {
                    let ratio = contrast(crate::theme::shown_on(fill, colour), fill);
                    if ratio < need {
                        failures.push(format!("{name} {base:02x?} {what}: {ratio:.2} < {need}"));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn the_notification_dot_reads_at_3_to_1_in_every_theme() {
        let themes = [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages dark", Palette::messages()),
            ("messages light", Palette::messages_light()),
        ];
        for (name, palette) in themes {
            let grounds = palette.dot_backgrounds();
            let mut worst_dot = f32::MAX;
            let mut worst_ink = f32::MAX;
            for base in BUBBLES {
                let fill = dot_fill(base, &grounds);
                let mut themed = palette;
                themed.notify = Some(fill);
                for ground in grounds {
                    let ratio = contrast(themed.dot(), ground);
                    worst_dot = worst_dot.min(ratio);
                    assert!(
                        ratio >= 3.0,
                        "{name} dot {base:02x?} on {ground:?}: {ratio:.2}"
                    );
                }
                let ink = contrast(themed.dot_ink(), themed.dot());
                worst_ink = worst_ink.min(ink);
                assert!(ink >= 4.5, "{name} count on {base:02x?}: {ink:.2}");
            }
            let default = contrast(palette.dot_ink(), palette.dot());
            println!(
                "CONTRAST dot {name}: worst {worst_dot:.2}, worst count ink {worst_ink:.2}, default count {default:.2}"
            );
        }
    }

    #[test]
    fn text_reads_on_every_veiled_background_in_both_themes() {
        for (name, palette) in palettes() {
            let dark = palette.dark;
            for (id, bytes) in PRESETS.iter().enumerate() {
                let decoded = image::load_from_memory(bytes).unwrap().to_rgb8();
                let mut worst = f32::MAX;
                let mut brightest = Color32::BLACK;
                for pixel in decoded.pixels() {
                    let shown = veiled(
                        preset_pixel([pixel[0], pixel[1], pixel[2]], dark),
                        preset_veil(dark),
                    );
                    let ratio = contrast(palette.text, shown);
                    if ratio < worst {
                        worst = ratio;
                        brightest = shown;
                    }
                }
                println!(
                    "CONTRAST preset {} {name}: text {worst:.2} at worst pixel {brightest:?}",
                    id + 1
                );
                assert!(worst >= 4.5, "preset {} {name}: {worst:.2}", id + 1);
            }
            // The solid ground and the worst picture there can be: pure white
            // in the dark theme, pure black in the light one.
            let ground = veiled(preset_ground(dark), preset_veil(dark));
            println!(
                "CONTRAST preset ground {name}: text {:.2}",
                contrast(palette.text, ground)
            );
            let worst_picture = if dark { Color32::WHITE } else { Color32::BLACK };
            let shown = veiled(worst_picture, image_veil(dark));
            let ratio = contrast(palette.text, shown);
            println!("CONTRAST upload worst pixel {name}: text {ratio:.2} on {shown:?}");
            assert!(ratio >= 4.5, "upload {name}: {ratio:.2}");
        }
    }

    #[test]
    fn bubbles_stand_apart_from_the_veiled_background() {
        // Informative: the bubble edge against the busiest background.
        for (name, palette) in palettes() {
            let dark = palette.dark;
            let ground = veiled(preset_ground(dark), preset_veil(dark));
            let worst = BUBBLES
                .iter()
                .map(|base| contrast(sent_fill(*base, dark), ground))
                .fold(f32::MAX, f32::min);
            println!(
                "CONTRAST sent bubble vs ground {name}: worst {worst:.2}; received {:.2}",
                contrast(palette.bubble_in, ground)
            );
        }
    }
}
