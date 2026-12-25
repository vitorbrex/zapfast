//! WhatsApp Business profiles: reading one, and changing our own cover.
//!
//! A cover is uploaded like any media, to one of the hosts WhatsApp names,
//! and the receipt that host answers with is what sets it. The upload's
//! address carries the session's upload key, so it is never logged nor shown
//! in an error.

use super::*;
use crate::business::{self, Business, CoverRef, ProfileSpec, Receipt};
use rand::RngExt;
use whatsapp_rust::http::HttpRequest;
use whatsapp_rust::wacore::iq::business::CoverPhotoUpload;

/// Widest cover sent, in pixels. A smaller picture keeps its size.
const COVER_WIDTH: u32 = 1280;
/// The upload ids WhatsApp Web picks from.
const MEDIA_IDS: std::ops::Range<u64> = 0..281_474_976_710_655;

impl Worker {
    /// Where an account's cover is kept, beside its profile picture.
    fn cover_file(&self, id: &str) -> PathBuf {
        self.avatar_file(&format!("{id}-cover"), false)
    }

    /// Reads the business profile of `id`, answered by `Event::Business`.
    pub(super) fn fetch_business(&self, id: String) {
        let connected = self
            .client
            .clone()
            .filter(|client| client.is_socket_connected());
        let (Some(client), Some(jid)) = (connected, Self::jid_of(&id)) else {
            self.emit(Event::Business {
                id,
                profile: Err(()),
                cover_changed: false,
            });
            return;
        };
        let path = self.cover_file(&id);
        let events = self.events.clone();
        let waker = self.waker.clone();
        tokio::spawn(async move {
            let (profile, cover_changed) = match client.execute(ProfileSpec::new(&jid)).await {
                Ok(Some((mut profile, cover))) => {
                    let changed = load_cover(&mut profile, cover, path).await;
                    (Ok(Some(Box::new(profile))), changed)
                }
                Ok(None) => (Ok(None), false),
                Err(error) => {
                    log::debug!("business profile not fetched: {error}");
                    (Err(()), false)
                }
            };
            let _ = events.send(Event::Business {
                id,
                profile,
                cover_changed,
            });
            waker.wake();
        });
    }

    /// Asks for a picture to frame as our cover.
    pub(super) fn pick_cover_photo(&self) {
        let title = crate::i18n::gettext(self.locale, "Choose a cover photo");
        self.pick_avatar(title.into_owned(), crate::model::AvatarTarget::Cover);
    }

    /// Makes a framed picture our cover.
    pub(super) fn set_cover_photo(&self, jpeg: Vec<u8>) {
        let Some(client) = self.cover_client() else {
            return;
        };
        let me = self.me();
        let path = self.cover_file(&me);
        self.change_cover(async move {
            let receipt = upload_cover(&client, &jpeg).await?;
            let id = receipt.id.clone();
            client
                .business()
                .set_cover_photo(CoverPhotoUpload {
                    id: receipt.id,
                    token: receipt.token,
                    timestamp: receipt.timestamp,
                })
                .await
                .map_err(|error| error.to_string())?;
            // Shown from our own copy: it is the picture just accepted.
            store_avatar(&path, &jpeg).await?;
            Ok((me, Some((path, id))))
        });
    }

    /// Takes our cover off.
    pub(super) fn remove_cover_photo(&self, cover: String) {
        let Some(client) = self.cover_client() else {
            return;
        };
        let me = self.me();
        self.change_cover(async move {
            client
                .business()
                .remove_cover_photo(&cover)
                .await
                .map_err(|error| error.to_string())?;
            Ok((me, None))
        });
    }

    fn cover_client(&self) -> Option<Arc<Client>> {
        let client = self.client.clone();
        if client.is_none() {
            self.emit(Event::Error(
                crate::i18n::gettext(
                    self.locale,
                    "Connect to WhatsApp to change your cover photo.",
                )
                .into_owned(),
            ));
        }
        client
    }

    /// Runs a cover change and tells the window how it ended.
    fn change_cover(
        &self,
        change: impl Future<Output = Result<(String, Option<(PathBuf, String)>), String>>
        + Send
        + 'static,
    ) {
        let events = self.events.clone();
        let waker = self.waker.clone();
        let locale = self.locale;
        tokio::spawn(async move {
            let event = match change.await {
                Ok((id, cover)) => Event::CoverChanged { id, cover },
                Err(error) => Event::Error(
                    crate::i18n::gettext(locale, "Could not change your cover photo: {error}")
                        .replace("{error}", &error),
                ),
            };
            let _ = events.send(event);
            waker.wake();
        });
    }
}

/// Points `profile` at its cover on disk, downloading it when it can be, and
/// reports whether the file changed. A download that fails keeps the copy
/// from before.
async fn load_cover(profile: &mut Business, cover: Option<CoverRef>, path: PathBuf) -> bool {
    let Some(cover) = cover else {
        let _ = tokio::fs::remove_file(&path).await;
        return false;
    };
    profile.cover_id = cover.id;
    let mut changed = false;
    if let Some(url) = cover.url {
        match download_avatar(url, path.clone()).await {
            Ok((_, new)) => changed = new,
            Err(_) => log::debug!("cover photo not downloaded"),
        }
    }
    profile.cover = path.is_file().then_some(path);
    changed
}

/// Uploads a cover to the first host that takes it.
async fn upload_cover(client: &Client, jpeg: &[u8]) -> Result<Receipt, String> {
    let token = business::upload_token(jpeg);
    let mut failure = String::from("no upload host");
    // A second round with a new key, for one that ran out meanwhile.
    for renew in [false, true] {
        let media = client
            .refresh_media_conn(renew)
            .await
            .map_err(|error| error.to_string())?;
        for host in &media.hosts {
            let media_id = rand::rng().random_range(MEDIA_IDS);
            let url = business::upload_url(&host.hostname, &media.auth, &token, media_id);
            let request = HttpRequest::post(url)
                .with_header("Content-Type", "application/octet-stream")
                .with_header("Origin", "https://web.whatsapp.com")
                .with_body(jpeg.to_vec());
            match client.http_client().execute(request).await {
                Ok(answer) if (200..300).contains(&answer.status_code) => {
                    if let Some(receipt) = Receipt::parse(&answer.body) {
                        return Ok(receipt);
                    }
                    failure = "unexpected answer".to_owned();
                }
                Ok(answer) => failure = format!("HTTP {}", answer.status_code),
                // The error may name the address, which carries the key.
                Err(_) => failure = "upload failed".to_owned(),
            }
        }
    }
    Err(failure)
}

/// Crops a picture to `(left, top, width, height)`, scales it down to the
/// widest cover sent, and encodes it as JPEG.
pub(super) fn cover_picture_jpeg(
    image: &image::DynamicImage,
    (left, top, width, height): (u32, u32, u32, u32),
) -> Result<Vec<u8>, String> {
    let width = width.clamp(1, image.width());
    let height = height.clamp(1, image.height());
    let left = left.min(image.width() - width);
    let top = top.min(image.height() - height);
    let cropped = image.crop_imm(left, top, width, height);
    if width <= COVER_WIDTH {
        return encode_jpeg(&cropped, 85);
    }
    let scaled = (u64::from(height) * u64::from(COVER_WIDTH) / u64::from(width)).max(1) as u32;
    let resized = cropped.resize_exact(COVER_WIDTH, scaled, image::imageops::FilterType::Lanczos3);
    encode_jpeg(&resized, 85)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cover_is_cropped_wide_and_scaled_down() {
        let image = image::DynamicImage::new_rgb8(3200, 2400);
        let jpeg = cover_picture_jpeg(&image, (0, 300, 3200, 1800)).unwrap();
        let cover = image::load_from_memory(&jpeg).unwrap();
        assert_eq!((cover.width(), cover.height()), (1280, 720));
        // A small one keeps its size, and a frame past the edge is pulled in.
        let jpeg = cover_picture_jpeg(&image, (3000, 2300, 640, 360)).unwrap();
        let cover = image::load_from_memory(&jpeg).unwrap();
        assert_eq!((cover.width(), cover.height()), (640, 360));
    }
}
