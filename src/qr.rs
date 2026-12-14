//! Vector-painted pairing QR code for sharp output at any zoom.

use egui::{Color32, Rect, Ui, pos2, vec2};

/// QR quiet-zone width in modules.
const QUIET: usize = 4;

pub struct Qr {
    width: usize,
    dark: Vec<bool>,
}

impl Qr {
    pub fn encode(text: &str) -> Option<Self> {
        Self::from_code(qrcode::QrCode::new(text.as_bytes()).ok()?)
    }

    /// The code at the highest error correction (level H, 30 %), which
    /// still scans with a logo covering its centre.
    pub fn encode_for_logo(text: &str) -> Option<Self> {
        Self::from_code(
            qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::H)
                .ok()?,
        )
    }

    fn from_code(code: qrcode::QrCode) -> Option<Self> {
        let width = code.width();
        let dark = code
            .to_colors()
            .into_iter()
            .map(|color| color == qrcode::Color::Dark)
            .collect();
        Some(Self { width, dark })
    }

    /// Paints the code over the whole square `rect`, quiet zone included.
    /// Modules may span a fraction of a pixel; each run's edges snap to
    /// device pixels, so neighbours share an edge and no seam shows.
    pub fn paint_filling(&self, ui: &Ui, rect: Rect, dark: Color32, light: Color32) {
        let total = (self.width + 2 * QUIET) as f32;
        let ppp = ui.ctx().pixels_per_point();
        let snap = |value: f32| (value * ppp).round() / ppp;
        let side = rect.width().min(rect.height());
        let module = side / total;
        let origin = pos2(
            snap(rect.center().x - side / 2.0),
            snap(rect.center().y - side / 2.0),
        );
        let painter = ui.painter();
        painter.rect_filled(Rect::from_min_size(origin, vec2(side, side)), 4.0, light);
        let content = origin + vec2(module, module) * QUIET as f32;
        for y in 0..self.width {
            let mut x = 0;
            while x < self.width {
                if !self.dark[y * self.width + x] {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < self.width && self.dark[y * self.width + x] {
                    x += 1;
                }
                let min = pos2(
                    snap(content.x + start as f32 * module),
                    snap(content.y + y as f32 * module),
                );
                let max = pos2(
                    snap(content.x + x as f32 * module),
                    snap(content.y + (y + 1) as f32 * module),
                );
                painter.rect_filled(Rect::from_min_max(min, max), 0.0, dark);
            }
        }
    }

    /// Paints the largest centered code that fits `rect`, including a white quiet zone.
    pub fn paint(&self, ui: &Ui, rect: Rect, dark: Color32, light: Color32) {
        let total = self.width + 2 * QUIET;
        // Use whole device pixels per module to avoid seams.
        let ppp = ui.ctx().pixels_per_point();
        let module = ((rect.width().min(rect.height()) / total as f32) * ppp).floor() / ppp;
        if module <= 0.0 {
            return;
        }
        let side = module * total as f32;
        let origin = rect.center() - vec2(side, side) / 2.0;
        let painter = ui.painter();
        painter.rect_filled(Rect::from_min_size(origin, vec2(side, side)), 4.0, light);
        let content = origin + vec2(module, module) * QUIET as f32;
        for y in 0..self.width {
            let mut x = 0;
            while x < self.width {
                if !self.dark[y * self.width + x] {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < self.width && self.dark[y * self.width + x] {
                    x += 1;
                }
                let min = content + vec2(start as f32 * module, y as f32 * module);
                let max = pos2(min.x + (x - start) as f32 * module, min.y + module);
                painter.rect_filled(Rect::from_min_max(min, max), 0.0, dark);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_a_linking_string() {
        let qr = Qr::encode("2@abcdefghijklmnopqrstuvwxyz,ABCDEFGHIJKLMNOPQRSTUVWXYZ,0123456789,=")
            .expect("encodes");
        assert!(qr.width >= 21);
        assert_eq!(qr.dark.len(), qr.width * qr.width);
        // The finder-pattern corner is always dark.
        assert!(qr.dark[0]);
    }

    #[test]
    fn the_logo_code_takes_more_modules_for_its_redundancy() {
        let text = "2@abcdefghijklmnopqrstuvwxyz,ABCDEFGHIJKLMNOPQRSTUVWXYZ,0123456789,=";
        let plain = Qr::encode(text).expect("encodes");
        let logo = Qr::encode_for_logo(text).expect("encodes at level H");
        assert!(logo.width > plain.width);
        assert!(logo.dark[0]);
    }
}
