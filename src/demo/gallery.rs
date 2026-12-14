//! Invented items for the Media window's demo pages: made-up people, stock
//! pictures, and example.com links. Nothing here comes from a real chat.

use std::sync::Arc;

use crate::ui::media_gallery::{Entry, Kind};

const DAY: i64 = 86_400;

/// Authors of the sample items; the first is "you".
const PEOPLE: [(&str, &str); 5] = [
    ("You", "5555-0100"),
    ("Ada Lovelace", "5555-0101"),
    ("Grace Hopper", "5555-0102"),
    ("Alan Turing", "5555-0103"),
    ("Katherine Johnson", "5555-0104"),
];

const DOCS: [(&str, u64, &str, Option<&str>); 9] = [
    ("quarterly-report.pdf", 2_411_000, "PDF", None),
    (
        "budget-2027.xlsx",
        184_000,
        "XLSX",
        Some("Numbers for Monday"),
    ),
    ("meeting-notes.docx", 48_000, "DOCX", None),
    (
        "brand-assets.zip",
        18_400_000,
        "ZIP",
        Some("All logos in one file"),
    ),
    (
        "contract-draft.pdf",
        912_000,
        "PDF",
        Some("Please review page 3"),
    ),
    ("roadmap.pdf", 1_250_000, "PDF", None),
    ("invoice-0042.pdf", 76_000, "PDF", None),
    ("readme.txt", 2_100, "TXT", None),
    (
        "design-review.pdf",
        3_700_000,
        "PDF",
        Some("Notes from the review"),
    ),
];

const LINKS: [(&str, &str, &str); 9] = [
    (
        "https://www.instagram.com/p/DemoPost2026aB3dE/?utm_source=ig_web_copy_link",
        "Demo Person no Instagram: \"A very long preview title that cannot fit in one line of the table cell, with a second sentence\"",
        "Look at this one",
    ),
    (
        "tel:+15550100123",
        "tel:+15550100123",
        "Call me when you can",
    ),
    (
        "https://example.com/blog/shipping-faster",
        "Shipping faster with small changes",
        "Worth a read before the meeting",
    ),
    (
        "https://docs.example.com/guide/getting-started",
        "Getting started guide",
        "Here is the setup guide",
    ),
    (
        "https://example.com/events/spring-meetup",
        "Spring meetup",
        "",
    ),
    (
        "https://news.example.com/2026/12/launch-recap",
        "Launch recap",
        "The recap of last week",
    ),
    ("https://example.com/pricing", "Pricing", ""),
    (
        "https://maps.example.com/place/venue",
        "The venue on the map",
        "See you there",
    ),
    (
        "https://example.com/careers/designer",
        "Designer, open role",
        "",
    ),
];

fn author(index: usize) -> (bool, String, String) {
    let (name, id) = PEOPLE[index % PEOPLE.len()];
    (index.is_multiple_of(PEOPLE.len()), name.into(), id.into())
}

fn entry(kind: Kind, label: &str, who: usize, age: i64) -> Entry {
    let (from_me, author, author_id) = author(who);
    Entry {
        kind,
        label: label.into(),
        from_me,
        author,
        author_id,
        timestamp: crate::util::now() - age,
        origin: None,
        thumb: None,
        path: None,
        hue: (who as f32 * 0.17 + age as f32 * 1e-6).fract(),
    }
}

/// Pictures, videos, documents and links spread over the last weeks.
pub fn entries() -> Vec<Entry> {
    use crate::demo::stock;
    let photos = [
        stock::ENGINE,
        stock::LAUNCH,
        stock::VENUE,
        stock::DUSK,
        stock::SPACEWALK,
    ];
    let mut out = Vec::new();
    for i in 0..30usize {
        let photo = photos[i % photos.len()];
        let age = DAY / 4 + (i as i64) * DAY * 2 / 5 + (i as i64 % 3) * 3_000;
        let kind = if i % 5 == 3 {
            Kind::Video {
                seconds: Some(4 + (i as u32 % 4) * 11),
            }
        } else {
            Kind::Photo
        };
        let mut item = entry(kind, &format!("IMG-{:04}.jpg", 100 + i), i % 5, age);
        item.thumb = Some(Arc::from(photo.bytes));
        out.push(item);
    }
    for (i, (name, size, ext, caption)) in DOCS.into_iter().enumerate() {
        let age = DAY / 3 + (i as i64) * DAY * 3 / 2;
        out.push(entry(
            Kind::Doc {
                size,
                ext: ext.into(),
                caption: caption.map(str::to_owned),
            },
            name,
            i % 5,
            age,
        ));
    }
    for (i, (url, title, caption)) in LINKS.into_iter().enumerate() {
        let age = DAY / 2 + (i as i64) * DAY * 2;
        out.push(entry(
            Kind::Link {
                title: Some(title.into()),
                caption: Some(caption.to_owned()).filter(|text| !text.is_empty()),
            },
            url,
            (i + 1) % 5,
            age,
        ));
    }
    out
}
