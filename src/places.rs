//! Places by name: suggestions for an address being typed, the address of a
//! spot, and the map picture around it.
//!
//! Everything here is offline and pure: which address to ask, how to read the
//! answer, and which tiles make a map. The worker does the asking.
//!
//! Suggestions come from Photon, which is made for searching while typing.
//! OpenStreetMap's own Nominatim forbids that, so it is never asked. Maps are
//! OpenStreetMap tiles, credited wherever one is shown.

use std::path::PathBuf;
use std::time::Instant;

use crate::geo::Spot;

const SEARCH: &str = "https://photon.komoot.io/api";
const REVERSE: &str = "https://photon.komoot.io/reverse";
const TILES: &str = "https://tile.openstreetmap.org";

/// Who made the map, as their licence asks it to be said.
pub const CREDIT: &str = "\u{a9} OpenStreetMap";
/// Where the credit leads.
pub const CREDIT_URL: &str = "https://www.openstreetmap.org/copyright";

/// How many suggestions are asked for at a time.
const SUGGESTIONS: usize = 5;
/// The least that is worth asking about.
pub const SHORTEST_QUERY: usize = 3;
/// The typing pause before a question goes out, in seconds.
pub const TYPING_PAUSE: f64 = 0.45;
/// How long a map that failed waits before it is asked for again.
pub const MAP_RETRY: std::time::Duration = std::time::Duration::from_secs(60);

/// What a place is called, as it goes out with its spot. Either may be absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaceName {
    pub name: Option<String>,
    pub address: Option<String>,
}

impl PlaceName {
    /// The name and address on one line, or `None` when it has neither.
    pub fn line(&self) -> Option<String> {
        match (&self.name, &self.address) {
            (Some(name), Some(address)) => Some(format!("{name}, {address}")),
            (Some(one), None) | (None, Some(one)) => Some(one.clone()),
            (None, None) => None,
        }
    }
}

/// A place with the spot it stands on.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub label: PlaceName,
    pub spot: Spot,
    /// The house number that was typed but that the map does not know: the
    /// spot is then on the street, not at the door.
    pub missing_number: Option<String>,
}

/// The location dialog's search: what was typed, what came back, and which
/// one was taken.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Search {
    /// The text the rest of this belongs to.
    pub text: String,
    /// When the text last changed, in the interface's seconds.
    pub edited: f64,
    /// Whether that text has been asked about.
    pub asked: bool,
    pub waiting: bool,
    pub failed: bool,
    pub found: Vec<Place>,
    pub chosen: Option<Place>,
}

impl Search {
    /// Follows the field: any edit drops the place that was taken, so a spot
    /// is never sent under another text.
    pub fn follow(&mut self, text: &str, now: f64) {
        if self.text != text {
            *self = Self {
                text: text.to_owned(),
                edited: now,
                // The old suggestions stay until new ones come, so the list
                // does not blink at every key.
                found: if worth_asking(text) {
                    std::mem::take(&mut self.found)
                } else {
                    Vec::new()
                },
                ..Self::default()
            };
        }
    }

    /// Takes `place`; the field then reads as it does.
    pub fn choose(&mut self, place: Place) -> String {
        let text = place.label.line().unwrap_or_else(|| place.spot.text());
        *self = Self {
            text: text.clone(),
            asked: true,
            chosen: Some(place),
            ..Self::default()
        };
        text
    }
}

/// Whether `text` could name a place. A link never leaves the computer.
pub fn worth_asking(text: &str) -> bool {
    text.chars().filter(|c| c.is_alphanumeric()).count() >= SHORTEST_QUERY
        && text.chars().any(char::is_alphabetic)
        && !text.split_whitespace().any(looks_like_a_link)
}

/// A link is never looked up, even when it was pasted without its scheme.
fn looks_like_a_link(word: &str) -> bool {
    let word = word.to_ascii_lowercase();
    word.contains("://")
        || word.starts_with("www.")
        || word
            .split_once('/')
            .is_some_and(|(host, _)| host.trim_end_matches('.').contains('.'))
}

/// A map picture, by the spot in its middle.
#[derive(Clone, Debug, PartialEq)]
pub enum MapState {
    Loading,
    Ready(PathBuf),
    Failed(Instant),
}

/// A spot to about a metre, so one place has one map.
pub type MapKey = (i32, i32);

pub fn map_key(spot: Spot) -> MapKey {
    let whole = |degrees: f64| (degrees * 1e5).round() as i32;
    (whole(spot.latitude), whole(spot.longitude))
}

/// The address that answers with places called something like `text`.
pub fn search_url(text: &str) -> Option<reqwest::Url> {
    let limit = SUGGESTIONS.to_string();
    reqwest::Url::parse_with_params(SEARCH, [("q", text), ("limit", limit.as_str())]).ok()
}

/// The address that answers with what stands at `spot`.
pub fn reverse_url(spot: Spot) -> Option<reqwest::Url> {
    let (longitude, latitude) = (
        format!("{:.6}", spot.longitude),
        format!("{:.6}", spot.latitude),
    );
    reqwest::Url::parse_with_params(
        REVERSE,
        [
            ("lon", longitude.as_str()),
            ("lat", latitude.as_str()),
            ("limit", "1"),
        ],
    )
    .ok()
}

/// Reads the places out of an answer to [`search_url`].
pub fn read_search(body: &[u8], query: &str) -> Option<Vec<Place>> {
    let mut places: Vec<Place> = Vec::new();
    for feature in features(body)? {
        let Some(place) = read_place(&feature, query) else {
            continue;
        };
        // One building is often mapped twice.
        if !places.iter().any(|known| known.label == place.label) {
            places.push(place);
        }
    }
    Some(places)
}

/// Reads the address out of an answer to [`reverse_url`]. A shop's name is
/// left out: the spot is near it, not it.
pub fn read_reverse(body: &[u8]) -> Option<String> {
    let feature = features(body)?.into_iter().next()?;
    let parts = Parts::of(&feature);
    let street = parts.street.clone().or_else(|| {
        (parts.is_street || parts.is_area)
            .then(|| parts.name.clone())
            .flatten()
    });
    let door = street.map(|street| parts.door(&street));
    joined(door.into_iter().chain(parts.region()))
}

fn features(body: &[u8]) -> Option<Vec<serde_json::Value>> {
    let mut answer: serde_json::Value = serde_json::from_slice(body).ok()?;
    match answer.get_mut("features")?.take() {
        serde_json::Value::Array(features) => Some(features),
        _ => None,
    }
}

/// The parts of an address this app shows.
struct Parts {
    name: Option<String>,
    street: Option<String>,
    number: Option<String>,
    district: Option<String>,
    city: Option<String>,
    state: Option<String>,
    postcode: Option<String>,
    country: Option<String>,
    number_first: bool,
    is_street: bool,
    is_area: bool,
}

impl Parts {
    fn of(feature: &serde_json::Value) -> Self {
        let text = |key: &str| {
            let value = feature.get("properties")?.get(key)?.as_str()?.trim();
            // An answer is a stranger's text: keep it to one short line.
            let line: String = value
                .chars()
                .filter(|c| !c.is_control())
                .take(120)
                .collect();
            (!line.is_empty()).then_some(line)
        };
        let key = text("osm_key");
        Self {
            name: text("name"),
            street: text("street"),
            number: text("housenumber"),
            district: text("district").or_else(|| text("locality")),
            city: text("city"),
            state: text("state"),
            postcode: text("postcode"),
            country: text("country"),
            number_first: text("countrycode").is_some_and(|code| {
                matches!(
                    code.to_ascii_uppercase().as_str(),
                    "GB" | "US" | "CA" | "AU" | "IE" | "NZ" | "FR" | "IN"
                )
            }),
            is_street: key.as_deref() == Some("highway"),
            is_area: matches!(key.as_deref(), Some("place" | "boundary")),
        }
    }

    /// The street with its number, in the order the country writes them.
    fn door(&self, street: &str) -> String {
        match &self.number {
            Some(number) if self.number_first => format!("{number} {street}"),
            Some(number) => format!("{street}, {number}"),
            None => street.to_owned(),
        }
    }

    /// Everything wider than the street, narrowest first.
    fn region(&self) -> impl Iterator<Item = String> {
        [
            &self.district,
            &self.city,
            &self.state,
            &self.postcode,
            &self.country,
        ]
        .into_iter()
        .flatten()
        .cloned()
        .collect::<Vec<_>>()
        .into_iter()
    }
}

/// Joins the parts of an address, each once: a city can name its state too.
fn joined(parts: impl Iterator<Item = String>) -> Option<String> {
    let mut kept: Vec<String> = Vec::new();
    for part in parts {
        if !kept.contains(&part) {
            kept.push(part);
        }
    }
    (!kept.is_empty()).then(|| kept.join(", "))
}

fn read_place(feature: &serde_json::Value, query: &str) -> Option<Place> {
    let at = feature.get("geometry")?.get("coordinates")?;
    let spot = Spot {
        longitude: at.get(0)?.as_f64()?,
        latitude: at.get(1)?.as_f64()?,
    };
    if !spot.is_on_earth() {
        return None;
    }
    let mut parts = Parts::of(feature);
    let door = parts.street.as_deref().map(|street| parts.door(street));
    let (name, door) = match (parts.name.clone(), door) {
        (Some(name), door) => (name, door),
        (None, Some(door)) => (door, None),
        (None, None) => return None,
    };
    let region = parts.region().filter(|part| *part != name);
    let address = joined(door.filter(|door| *door != name).into_iter().chain(region));
    let missing_number = (parts.is_street && parts.number.is_none())
        .then(|| typed_number(query, &name, address.as_deref().unwrap_or_default()))
        .flatten();
    // The typed number still goes with the place: whoever gets it reads the
    // door, though the pin is only on its street.
    let name = if missing_number.is_some() {
        parts.number.clone_from(&missing_number);
        parts.door(&name)
    } else {
        name
    };
    Some(Place {
        label: PlaceName {
            name: Some(name),
            address,
        },
        spot,
        missing_number,
    })
}

/// The house number in `query`, unless the street or its postcode has it.
fn typed_number(query: &str, name: &str, address: &str) -> Option<String> {
    // Whole words: a postcode that only holds the number's digits is not it.
    let words = |text: &'_ str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .map(str::to_owned)
            .collect()
    };
    let known = [words(name), words(address)].concat();
    query
        .split(|c: char| !c.is_alphanumeric())
        .find(|word| {
            word.starts_with(|c: char| c.is_ascii_digit())
                && word.len() <= 5
                && !known.iter().any(|part| part == word)
        })
        .map(str::to_owned)
}

/// The size of a map picture, sharp on the card's 300 points.
pub const MAP_SIZE: (u32, u32) = (480, 270);
/// A tile's side.
pub const TILE: u32 = 256;
const ZOOM: u32 = 16;
/// Where the square world map ends.
const LAST_LATITUDE: f64 = 85.0511;

/// One tile of a map picture, and where its corner lands on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub x: u32,
    pub y: u32,
    pub left: i64,
    pub top: i64,
}

impl Tile {
    pub fn url(self) -> String {
        format!("{TILES}/{ZOOM}/{}/{}.png", self.x, self.y)
    }
}

/// The tiles of the map with `spot` exactly in its middle.
pub fn tiles(spot: Spot) -> Vec<Tile> {
    let count = 1_i64 << ZOOM;
    let side = i64::from(TILE);
    let world = (count * side) as f64;
    let latitude = spot
        .latitude
        .clamp(-LAST_LATITUDE, LAST_LATITUDE)
        .to_radians();
    let x = (spot.longitude + 180.0) / 360.0 * world;
    let y = (1.0 - latitude.tan().asinh() / std::f64::consts::PI) / 2.0 * world;
    let left = x.round() as i64 - i64::from(MAP_SIZE.0 / 2);
    let top = y.round() as i64 - i64::from(MAP_SIZE.1 / 2);
    let columns = left.div_euclid(side)..=(left + i64::from(MAP_SIZE.0) - 1).div_euclid(side);
    let rows = top.div_euclid(side)..=(top + i64::from(MAP_SIZE.1) - 1).div_euclid(side);
    rows.filter(|row| (0..count).contains(row))
        .flat_map(|row| {
            columns.clone().map(move |column| Tile {
                // The map goes round the date line.
                x: column.rem_euclid(count) as u32,
                y: row as u32,
                left: column * side - left,
                top: row * side - top,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(properties: &str) -> Vec<u8> {
        format!(
            r#"{{"features":[{{"geometry":{{"coordinates":[-46.65,-23.56]}},"properties":{properties}}}]}}"#
        )
        .into_bytes()
    }

    #[test]
    fn a_shop_keeps_its_name_over_its_address() {
        let body = answer(
            r#"{"name":"Example Museum","street":"Example Avenue","housenumber":"15","city":"S\u00e3o Paulo","state":"S\u00e3o Paulo","countrycode":"BR","osm_key":"tourism"}"#,
        );
        let places = read_search(&body, "example museum").unwrap();
        assert_eq!(places[0].label.name.as_deref(), Some("Example Museum"));
        assert_eq!(
            places[0].label.address.as_deref(),
            Some("Example Avenue, 15, S\u{e3}o Paulo"),
            "a city that names its state is said once"
        );
        assert_eq!(places[0].spot.latitude, -23.56);
        assert_eq!(places[0].spot.longitude, -46.65);
    }

    #[test]
    fn a_house_is_named_by_its_street_and_number() {
        let house = |country: &str| {
            let body = answer(&format!(
                r#"{{"street":"Example Street","housenumber":"15","countrycode":"{country}"}}"#
            ));
            read_search(&body, "x").unwrap()[0].label.name.clone()
        };
        assert_eq!(house("BR").as_deref(), Some("Example Street, 15"));
        assert_eq!(house("GB").as_deref(), Some("15 Example Street"));
    }

    #[test]
    fn a_number_the_map_does_not_know_is_said() {
        let street = answer(
            r#"{"name":"Rua Exemplo 2","city":"Recife","postcode":"01310-200","osm_key":"highway"}"#,
        );
        let missing = |query: &str| {
            read_search(&street, query).unwrap()[0]
                .missing_number
                .clone()
        };
        assert_eq!(missing("rua exemplo 2, 1578").as_deref(), Some("1578"));
        assert_eq!(missing("rua exemplo 2"), None);
        assert_eq!(missing("rua exemplo 2 01310-200"), None);
        // The postcode holds these digits, but not as a number of its own.
        assert_eq!(missing("rua exemplo 2, 310").as_deref(), Some("310"));
    }

    #[test]
    fn a_number_the_map_does_not_know_is_sent_with_the_street() {
        let name = |country: &str, query: &str| {
            let body = answer(&format!(
                r#"{{"name":"Example Street","city":"Recife","countrycode":"{country}","osm_key":"highway"}}"#
            ));
            read_search(&body, query).unwrap()[0].label.name.clone()
        };
        assert_eq!(
            name("BR", "example street 647").as_deref(),
            Some("Example Street, 647")
        );
        assert_eq!(
            name("GB", "647 example street").as_deref(),
            Some("647 Example Street")
        );
        assert_eq!(
            name("BR", "example street").as_deref(),
            Some("Example Street")
        );
    }

    #[test]
    fn the_address_of_a_spot_leaves_the_shop_out() {
        let body = answer(
            r#"{"name":"Example Shop","street":"Example Street","housenumber":"15","city":"Recife","osm_key":"shop"}"#,
        );
        assert_eq!(
            read_reverse(&body).as_deref(),
            Some("Example Street, 15, Recife")
        );
    }

    #[test]
    fn a_broken_answer_is_no_answer() {
        assert_eq!(read_search(b"<html>", "x"), None);
        assert_eq!(read_search(br#"{"features":[]}"#, "x"), Some(Vec::new()));
        assert_eq!(
            read_search(br#"{"features":[{"properties":{"name":"A"}}]}"#, "x"),
            Some(Vec::new()),
            "a place without a spot is dropped"
        );
        assert_eq!(read_reverse(br#"{"features":[]}"#), None);
    }

    #[test]
    fn only_words_are_asked_about() {
        assert!(worth_asking("Rua Exemplo"));
        assert!(!worth_asking("Ru"));
        assert!(!worth_asking("-23.5505, -46"));
        assert!(!worth_asking("https://maps.example.com/place"));
        assert!(!worth_asking("maps.app.goo.gl/abc123"));
        assert!(!worth_asking("see WWW.example.com"));
        assert!(worth_asking("Av. Exemplo, s/n"));
    }

    #[test]
    fn an_edit_drops_the_place_that_was_taken() {
        let place = Place {
            label: PlaceName {
                name: Some("Example Museum".into()),
                address: Some("Recife".into()),
            },
            spot: Spot {
                latitude: 1.0,
                longitude: 2.0,
            },
            missing_number: None,
        };
        let mut search = Search::default();
        let text = search.choose(place);
        assert_eq!(text, "Example Museum, Recife");
        search.follow(&text, 1.0);
        assert!(search.chosen.is_some(), "its own text keeps it");
        search.follow("Example Museum, Recif", 2.0);
        assert!(search.chosen.is_none());
        assert!(!search.asked);
    }

    #[test]
    fn a_map_is_covered_with_the_spot_in_the_middle() {
        let spot = Spot {
            latitude: 51.5226,
            longitude: -0.1571,
        };
        let tiles = tiles(spot);
        let (width, height) = (i64::from(MAP_SIZE.0), i64::from(MAP_SIZE.1));
        let side = i64::from(TILE);
        for (x, y) in [
            (0, 0),
            (width - 1, 0),
            (0, height - 1),
            (width - 1, height - 1),
            (width / 2, height / 2),
        ] {
            let covering = tiles
                .iter()
                .filter(|tile| {
                    (tile.left..tile.left + side).contains(&x)
                        && (tile.top..tile.top + side).contains(&y)
                })
                .count();
            assert_eq!(covering, 1, "{x},{y}");
        }
        // The middle pixel, read back through the tile under it.
        let middle = tiles
            .iter()
            .find(|tile| {
                (tile.left..tile.left + side).contains(&(width / 2))
                    && (tile.top..tile.top + side).contains(&(height / 2))
            })
            .unwrap();
        let world = f64::from(1_u32 << ZOOM) * f64::from(TILE);
        let x = i64::from(middle.x) * side + width / 2 - middle.left;
        let longitude = x as f64 / world * 360.0 - 180.0;
        assert!((longitude - spot.longitude).abs() < 1e-4, "{longitude}");
    }

    #[test]
    fn a_map_at_the_edge_of_the_world_asks_for_real_tiles() {
        for (latitude, longitude) in [(0.0, 180.0), (0.0, -180.0), (90.0, 0.0), (-90.0, 0.0)] {
            let tiles = tiles(Spot {
                latitude,
                longitude,
            });
            assert!(!tiles.is_empty());
            assert!(tiles.iter().all(|t| t.x < 1 << ZOOM && t.y < 1 << ZOOM));
        }
    }
}
