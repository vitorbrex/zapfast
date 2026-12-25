//! Asking for places and maps. What is typed, and which spot is looked at,
//! leave the computer here, so nothing about them is logged and the reader
//! can turn all of it off.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::link_preview::{client, read_body};
use crate::geo::Spot;
use crate::places::{self, Place};

/// How long one question may take, a map's tiles included.
const PATIENCE: Duration = Duration::from_secs(12);
/// The most an answer or a tile may weigh.
const LARGEST: usize = 1024 * 1024;
/// How long a map is good for before it is drawn again.
const MAP_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// How many maps are kept.
const MAPS_KEPT: usize = 200;

/// A chat full of locations asks for its maps a few at a time.
static MAPS_AT_ONCE: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

/// The places called something like `query`, or `None` when nobody answered.
pub(super) async fn find(query: &str) -> Option<Vec<Place>> {
    let body = get(places::search_url(query)?).await?;
    places::read_search(&body, query)
}

/// The address at `spot`, when there is one.
pub(super) async fn describe(spot: Spot) -> Option<String> {
    places::read_reverse(&get(places::reverse_url(spot)?).await?)
}

async fn get(url: reqwest::Url) -> Option<Vec<u8>> {
    let client = client(&url)?;
    tokio::time::timeout(PATIENCE, fetch(&client, url))
        .await
        .ok()?
}

async fn fetch(client: &reqwest::Client, url: reqwest::Url) -> Option<Vec<u8>> {
    let response = client.get(url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let (body, cut) = read_body(response, LARGEST).await?;
    (!cut).then_some(body)
}

/// The map around `spot`, from `dir` when it is there and still good. An old
/// one is better than none when the network is away.
pub(super) async fn map(dir: PathBuf, spot: Spot) -> Option<PathBuf> {
    let (latitude, longitude) = places::map_key(spot);
    let path = dir.join(format!("{latitude}_{longitude}.png"));
    if is_fresh(&path) {
        return Some(path);
    }
    let drawn = async {
        let _turn = MAPS_AT_ONCE.acquire().await.ok()?;
        let tiles = tokio::time::timeout(PATIENCE, fetch_tiles(spot))
            .await
            .ok()??;
        let target = path.clone();
        tokio::task::spawn_blocking(move || {
            let picture = compose(&tiles)?;
            save(&target, &picture).ok()
        })
        .await
        .ok()?
    }
    .await;
    (drawn.is_some() || path.exists()).then_some(path)
}

fn is_fresh(path: &Path) -> bool {
    std::fs::metadata(path)
        .and_then(|data| data.modified())
        .is_ok_and(|made| {
            SystemTime::now()
                .duration_since(made)
                .is_ok_and(|age| age < MAP_AGE)
        })
}

async fn fetch_tiles(spot: Spot) -> Option<Vec<(places::Tile, Vec<u8>)>> {
    let mut fetched = Vec::new();
    let mut same = None;
    for tile in places::tiles(spot) {
        let url = reqwest::Url::parse(&tile.url()).ok()?;
        if same.is_none() {
            same = client(&url);
        }
        fetched.push((tile, fetch(same.as_ref()?, url).await?));
    }
    Some(fetched)
}

/// Lays the tiles on one picture.
fn compose(tiles: &[(places::Tile, Vec<u8>)]) -> Option<image::RgbImage> {
    let (width, height) = places::MAP_SIZE;
    let mut picture = image::RgbImage::from_pixel(width, height, image::Rgb([242, 239, 233]));
    for (tile, bytes) in tiles {
        let mut reader =
            image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(places::TILE);
        limits.max_image_height = Some(places::TILE);
        reader.limits(limits);
        let pixels = reader.decode().ok()?.into_rgb8();
        image::imageops::replace(&mut picture, &pixels, tile.left, tile.top);
    }
    Some(picture)
}

/// Writes the map beside its place first, so half a map is never shown, and
/// lets the oldest ones go.
fn save(path: &Path, picture: &image::RgbImage) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let part = path.with_extension("part");
    picture
        .save_with_format(&part, image::ImageFormat::Png)
        .map_err(std::io::Error::other)?;
    std::fs::rename(&part, path)?;
    prune(dir, MAPS_KEPT);
    Ok(())
}

fn prune(dir: &Path, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut maps: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|kind| kind == "png"))
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .collect();
    maps.sort();
    let extra = maps.len().saturating_sub(keep);
    for (_, path) in maps.into_iter().take(extra) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPOT: Spot = Spot {
        latitude: 51.5226,
        longitude: -0.1571,
    };

    fn tile_png(shade: u8) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(places::TILE, places::TILE, image::Rgb([shade; 3]))
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn the_tiles_fill_the_whole_map() {
        let tiles: Vec<_> = places::tiles(SPOT)
            .into_iter()
            .map(|tile| (tile, tile_png(10)))
            .collect();
        let picture = compose(&tiles).unwrap();
        assert_eq!(picture.dimensions(), places::MAP_SIZE);
        assert!(picture.pixels().all(|pixel| pixel.0 == [10; 3]));
    }

    #[test]
    fn a_tile_that_is_no_picture_makes_no_map() {
        let tiles = [(places::tiles(SPOT)[0], b"<html>".to_vec())];
        assert!(compose(&tiles).is_none());
    }

    #[test]
    fn a_kept_map_is_used_without_the_network_and_the_oldest_go() {
        let dir = tempfile::tempdir().unwrap();
        let maps = dir.path().join("maps");
        let (latitude, longitude) = places::map_key(SPOT);
        let path = maps.join(format!("{latitude}_{longitude}.png"));
        let picture = image::RgbImage::new(4, 4);
        save(&path, &picture).unwrap();
        assert!(!path.with_extension("part").exists());
        let found = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(map(maps.clone(), SPOT));
        assert_eq!(found, Some(path.clone()));
        std::thread::sleep(Duration::from_millis(20));
        let newer = maps.join("1_1.png");
        save(&newer, &picture).unwrap();
        prune(&maps, 1);
        assert!(!path.exists());
        assert!(newer.exists());
    }

    /// Asks the real services. Run by hand, with `ZAPFAST_MAP_OUT` naming
    /// the folder to leave the map in.
    #[test]
    #[ignore = "asks the real map services"]
    fn the_real_services_answer() {
        let out = PathBuf::from(std::env::var("ZAPFAST_MAP_OUT").unwrap());
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let found = find("Regent's Park London").await.unwrap();
                assert!(!found.is_empty());
                println!("{:#?}", found[0]);
                println!("{:?}", describe(SPOT).await);
                println!("{:?}", map(out, SPOT).await.unwrap());
            });
    }
}
