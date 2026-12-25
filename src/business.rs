//! WhatsApp Business profiles: what a business publishes about itself, whether
//! it is open now, and the wire details of its cover photo.

use std::path::PathBuf;

use whatsapp_rust::wacore::iq::business::{
    BusinessHourMode, BusinessHours, BusinessProfile, BusinessProfileSpec, DayOfWeek,
};
use whatsapp_rust::wacore::iq::spec::IqSpec;
use whatsapp_rust::wacore::request::InfoQuery;
use whatsapp_rust::wacore_binary::{Jid, NodeRef};

const DAY: u32 = 24 * 60;

/// What a business account shows on its profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Business {
    pub description: String,
    pub categories: Vec<String>,
    pub address: Option<String>,
    pub email: Option<String>,
    pub websites: Vec<String>,
    pub hours: Option<Hours>,
    /// The downloaded cover photo.
    pub cover: Option<PathBuf>,
    /// The server's name for the cover, needed to remove it.
    pub cover_id: Option<String>,
}

/// Minutes after midnight. A `close` at or before `open` is on the next day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shift {
    pub open: u32,
    pub close: u32,
}

impl Shift {
    /// The close counted from the midnight the shift started after.
    fn end(self) -> u32 {
        if self.close <= self.open {
            self.close + DAY
        } else {
            self.close
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Day {
    #[default]
    Closed,
    AllDay,
    Appointment,
    Shifts(Vec<Shift>),
}

/// Opening hours, Monday first, in the business's own time zone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hours {
    pub timezone: Option<String>,
    pub week: [Day; 7],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenNow {
    Open,
    Closed,
    ByAppointment,
}

impl Hours {
    fn from_wire(hours: BusinessHours) -> Option<Self> {
        let config = hours.business_config.filter(|config| !config.is_empty())?;
        let mut week: [Day; 7] = Default::default();
        for entry in config {
            let Some(index) = day_index(&entry.day_of_week) else {
                continue;
            };
            let day = &mut week[index];
            match entry.mode {
                BusinessHourMode::Open24H => *day = Day::AllDay,
                BusinessHourMode::AppointmentOnly => *day = Day::Appointment,
                BusinessHourMode::SpecificHours => {
                    let (Some(open), Some(close)) = (entry.open_time, entry.close_time) else {
                        continue;
                    };
                    if open >= DAY || close > 2 * DAY {
                        continue;
                    }
                    let shift = Shift { open, close };
                    match day {
                        Day::Shifts(shifts) => shifts.push(shift),
                        Day::Closed => *day = Day::Shifts(vec![shift]),
                        Day::AllDay | Day::Appointment => {}
                    }
                }
                _ => {}
            }
        }
        for day in &mut week {
            if let Day::Shifts(shifts) = day {
                shifts.sort_by_key(|shift| shift.open);
            }
        }
        Some(Self {
            timezone: hours.timezone.filter(|zone| !zone.is_empty()),
            week,
        })
    }

    /// The weekday (Monday is 0) and minute of day at the business.
    fn local(&self, now: i64) -> Option<(usize, u32)> {
        let zone = self
            .timezone
            .as_deref()
            .and_then(|name| jiff::tz::TimeZone::get(name).ok())
            .unwrap_or_else(crate::util::zone);
        let when = jiff::Timestamp::from_second(now)
            .ok()?
            .to_zoned_datetime(zone);
        let weekday = when.weekday().to_monday_zero_offset() as usize;
        Some((weekday, when.hour() as u32 * 60 + when.minute() as u32))
    }

    /// Today's place in `week`, by the business's clock.
    pub fn today(&self, now: i64) -> usize {
        self.local(now).map_or(0, |(weekday, _)| weekday)
    }

    pub fn open_now(&self, now: i64) -> OpenNow {
        let Some((weekday, minute)) = self.local(now) else {
            return OpenNow::Closed;
        };
        // Yesterday's last shift can run past midnight.
        if let Day::Shifts(shifts) = &self.week[(weekday + 6) % 7]
            && shifts.iter().any(|shift| minute + DAY < shift.end())
        {
            return OpenNow::Open;
        }
        match &self.week[weekday] {
            Day::AllDay => OpenNow::Open,
            Day::Appointment => OpenNow::ByAppointment,
            Day::Closed => OpenNow::Closed,
            Day::Shifts(shifts) => {
                if shifts
                    .iter()
                    .any(|shift| shift.open <= minute && minute < shift.end())
                {
                    OpenNow::Open
                } else {
                    OpenNow::Closed
                }
            }
        }
    }
}

fn day_index(day: &DayOfWeek) -> Option<usize> {
    Some(match day {
        DayOfWeek::Monday => 0,
        DayOfWeek::Tuesday => 1,
        DayOfWeek::Wednesday => 2,
        DayOfWeek::Thursday => 3,
        DayOfWeek::Friday => 4,
        DayOfWeek::Saturday => 5,
        DayOfWeek::Sunday => 6,
        _ => return None,
    })
}

fn filled(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

impl From<BusinessProfile> for Business {
    fn from(profile: BusinessProfile) -> Self {
        Self {
            description: profile.description.trim().to_owned(),
            categories: profile
                .categories
                .into_iter()
                .filter_map(|category| filled(Some(category.name)))
                .collect(),
            address: filled(profile.address),
            email: filled(profile.email),
            websites: profile
                .website
                .into_iter()
                .filter_map(|site| filled(Some(site)))
                .collect(),
            hours: Hours::from_wire(profile.business_hours),
            cover: None,
            cover_id: None,
        }
    }
}

/// Where the server says a cover photo is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoverRef {
    pub id: Option<String>,
    pub url: Option<String>,
}

/// Asks for a business profile together with its cover, which the library's
/// own parser leaves out. Answers `None` for an ordinary account.
pub struct ProfileSpec(BusinessProfileSpec);

impl ProfileSpec {
    pub fn new(jid: &Jid) -> Self {
        Self(BusinessProfileSpec::new(jid))
    }
}

impl IqSpec for ProfileSpec {
    type Response = Option<(Business, Option<CoverRef>)>;
    type Error = std::convert::Infallible;

    fn build_iq(&self) -> InfoQuery<'static> {
        self.0.build_iq()
    }

    fn parse_response(&self, response: &NodeRef<'_>) -> Result<Self::Response, Self::Error> {
        let Some(profile) = self.0.parse_response(response)? else {
            return Ok(None);
        };
        let cover = response
            .get_optional_child("business_profile")
            .and_then(|node| node.get_optional_child("profile"))
            .and_then(|node| node.get_optional_child("cover_photo"))
            .map(cover_ref);
        Ok(Some((profile.into(), cover)))
    }
}

/// Reads a cover as WhatsApp Web does: the id is an attribute and the address
/// is the element's own text. An address in an attribute or a child element
/// is read too; anything else just means no cover.
fn cover_ref(node: &NodeRef<'_>) -> CoverRef {
    let field = |name: &str| {
        filled(
            node.attrs()
                .optional_string(name)
                .map(|value| value.to_string())
                .or_else(|| {
                    node.get_optional_child(name)
                        .and_then(|child| child.content_as_string())
                        .map(|value| value.to_string())
                }),
        )
    };
    CoverRef {
        id: field("id"),
        url: filled(node.content_as_string().map(|value| value.to_string()))
            .or_else(|| field("url"))
            .map(|url| url.trim().to_owned())
            .filter(|url| {
                let known = is_whatsapp_url(url);
                if !known {
                    // The address itself stays out of the log.
                    log::warn!("ignored a cover photo on an unknown host");
                }
                known
            }),
    }
}

/// Whether a URL is HTTPS on the media hosts WhatsApp serves pictures from.
fn is_whatsapp_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    [".whatsapp.net", ".fbcdn.net"]
        .iter()
        .find_map(|domain| host.strip_suffix(domain))
        .is_some_and(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'))
        })
}

/// The name an upload goes by: the picture's SHA-256 in URL-safe base64.
pub fn upload_token(picture: &[u8]) -> String {
    use base64::Engine;
    use sha2::Digest;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(picture))
}

/// The address a cover photo uploads to. It carries the media credential, so
/// it must never reach a log or an error message.
pub fn upload_url(host: &str, auth: &str, token: &str, media_id: u64) -> String {
    let auth = crate::util::percent_encode(auth);
    format!(
        "https://{host}/pps/biz-cover-photo/{token}?auth={auth}&token={token}&media_id={media_id}"
    )
}

/// The server's receipt for an uploaded cover, handed back to publish it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub id: String,
    pub token: String,
    pub timestamp: i64,
}

impl Receipt {
    /// Numbers may arrive as JSON numbers or as text.
    pub fn parse(body: &[u8]) -> Option<Self> {
        let json: serde_json::Value = serde_json::from_slice(body).ok()?;
        let field = |name: &str| match json.get(name)? {
            serde_json::Value::String(text) => filled(Some(text.clone())),
            serde_json::Value::Number(number) => Some(number.to_string()),
            _ => None,
        };
        Some(Self {
            id: field("fbid")?,
            token: field("meta_hmac")?,
            timestamp: field("ts")?.parse().ok()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatsapp_rust::NodeBuilder;
    use whatsapp_rust::wacore::iq::business::BusinessHoursConfig;

    /// Monday 2026-01-05 at 00:00 UTC.
    const MONDAY: i64 = 1_767_571_200;

    fn at(day: i64, hour: i64, minute: i64) -> i64 {
        MONDAY + ((day * 24 + hour) * 60 + minute) * 60
    }

    fn hours(timezone: &str, days: &[(usize, Day)]) -> Hours {
        let mut hours = Hours {
            timezone: Some(timezone.into()),
            ..Default::default()
        };
        for (index, day) in days {
            hours.week[*index] = day.clone();
        }
        hours
    }

    fn shift(open: u32, close: u32) -> Shift {
        Shift {
            open: open * 60,
            close: close * 60,
        }
    }

    #[test]
    fn a_business_is_open_between_its_hours() {
        let hours = hours(
            "UTC",
            &[(0, Day::Shifts(vec![shift(9, 12), shift(13, 18)]))],
        );
        assert_eq!(hours.open_now(at(0, 8, 59)), OpenNow::Closed);
        assert_eq!(hours.open_now(at(0, 9, 0)), OpenNow::Open);
        assert_eq!(hours.open_now(at(0, 12, 30)), OpenNow::Closed);
        assert_eq!(hours.open_now(at(0, 17, 59)), OpenNow::Open);
        assert_eq!(hours.open_now(at(0, 18, 0)), OpenNow::Closed);
        assert_eq!(hours.open_now(at(1, 10, 0)), OpenNow::Closed);
    }

    #[test]
    fn a_shift_can_run_past_midnight() {
        // Sunday night into Monday also crosses the end of the week.
        for close in [2, 26] {
            let hours = hours("UTC", &[(6, Day::Shifts(vec![shift(20, close)]))]);
            assert_eq!(hours.open_now(at(6, 23, 0)), OpenNow::Open);
            assert_eq!(hours.open_now(at(0, 1, 59)), OpenNow::Open);
            assert_eq!(hours.open_now(at(0, 2, 0)), OpenNow::Closed);
        }
    }

    #[test]
    fn opening_hours_follow_the_business_time_zone() {
        let hours = hours("America/Sao_Paulo", &[(0, Day::Shifts(vec![shift(9, 18)]))]);
        assert_eq!(hours.open_now(at(0, 11, 0)), OpenNow::Closed);
        assert_eq!(hours.open_now(at(0, 12, 0)), OpenNow::Open);
        assert_eq!(hours.today(at(0, 1, 0)), 6);
        assert_eq!(hours.today(at(0, 12, 0)), 0);
    }

    #[test]
    fn all_day_and_appointment_days_have_their_own_answer() {
        let hours = hours("UTC", &[(0, Day::AllDay), (1, Day::Appointment)]);
        assert_eq!(hours.open_now(at(0, 3, 0)), OpenNow::Open);
        assert_eq!(hours.open_now(at(1, 3, 0)), OpenNow::ByAppointment);
    }

    #[test]
    fn two_entries_for_a_day_become_two_shifts() {
        let mut wire = BusinessHours::default();
        wire.business_config = Some(vec![
            BusinessHoursConfig::with_hours(
                DayOfWeek::Monday,
                BusinessHourMode::SpecificHours,
                780,
                1080,
            ),
            BusinessHoursConfig::with_hours(
                DayOfWeek::Monday,
                BusinessHourMode::SpecificHours,
                540,
                720,
            ),
            BusinessHoursConfig::new(DayOfWeek::Sunday, BusinessHourMode::Open24H),
        ]);
        let hours = Hours::from_wire(wire).unwrap();
        assert_eq!(
            hours.week[0],
            Day::Shifts(vec![shift(9, 12), shift(13, 18)])
        );
        assert_eq!(hours.week[1], Day::Closed);
        assert_eq!(hours.week[6], Day::AllDay);
        assert!(Hours::from_wire(BusinessHours::default()).is_none());
    }

    fn parse(profile: whatsapp_rust::wacore_binary::Node) -> Option<(Business, Option<CoverRef>)> {
        let response = NodeBuilder::new("iq")
            .children([NodeBuilder::new("business_profile")
                .children([profile])
                .build()])
            .build();
        let jid: Jid = "15550100@s.whatsapp.net".parse().unwrap();
        ProfileSpec::new(&jid)
            .parse_response(&response.as_node_ref())
            .unwrap()
    }

    /// The shape WhatsApp Web's own parser reads.
    #[test]
    fn a_cover_address_is_the_text_of_its_element() {
        let url = "https://media.cdn.whatsapp.net/cover.jpg?oh=1&oe=2";
        let cover = NodeBuilder::new("cover_photo")
            .attr("id", "7")
            .string_content(url)
            .build();
        let (_, cover) =
            parse(NodeBuilder::new("profile").children([cover]).build()).expect("a business");
        let cover = cover.expect("a cover");
        assert_eq!(cover.id.as_deref(), Some("7"));
        assert_eq!(cover.url.as_deref(), Some(url));
    }

    #[test]
    fn a_cover_is_read_from_attributes_or_children() {
        let url = "https://media.cdn.whatsapp.net/cover.jpg";
        let attributes = NodeBuilder::new("cover_photo")
            .attr("id", "7")
            .attr("url", url)
            .build();
        let children = NodeBuilder::new("cover_photo")
            .children([
                NodeBuilder::new("id").string_content("7").build(),
                NodeBuilder::new("url").string_content(url).build(),
            ])
            .build();
        for cover in [attributes, children] {
            let (_, cover) =
                parse(NodeBuilder::new("profile").children([cover]).build()).expect("a business");
            let cover = cover.expect("a cover");
            assert_eq!(cover.id.as_deref(), Some("7"));
            assert_eq!(cover.url.as_deref(), Some(url));
        }
        let (_, none) = parse(NodeBuilder::new("profile").build()).expect("a business");
        assert_eq!(none, None);
    }

    #[test]
    fn an_ordinary_account_has_no_business_profile() {
        let response = NodeBuilder::new("iq").build();
        let jid: Jid = "15550100@s.whatsapp.net".parse().unwrap();
        let parsed = ProfileSpec::new(&jid)
            .parse_response(&response.as_node_ref())
            .unwrap();
        assert_eq!(parsed, None);
    }

    #[test]
    fn only_whatsapp_hosts_serve_a_cover() {
        assert!(is_whatsapp_url("https://pps.whatsapp.net/a.jpg?x=1"));
        assert!(is_whatsapp_url("https://scontent.example.fbcdn.net/a.jpg"));
        for url in [
            "http://pps.whatsapp.net/a.jpg",
            "https://example.com/a.jpg",
            "https://example.com/.whatsapp.net",
            "https://evilwhatsapp.net/a.jpg",
            "https://user@pps.whatsapp.net/a.jpg",
            "https://example.com\\.whatsapp.net/a.jpg",
            "https://.whatsapp.net/a.jpg",
            "https://evilfbcdn.net/a.jpg",
            "https://fbcdn.net.example.com/a.jpg",
        ] {
            assert!(!is_whatsapp_url(url), "{url}");
        }
    }

    #[test]
    fn an_upload_address_escapes_the_credential() {
        let token = upload_token(b"picture");
        assert_eq!(token.len(), 43);
        assert!(!token.contains(['+', '/', '=']));
        assert_eq!(
            upload_url("mmg.whatsapp.net", "a+b/c=", "tok", 42),
            "https://mmg.whatsapp.net/pps/biz-cover-photo/tok?auth=a%2Bb%2Fc%3D&token=tok&media_id=42"
        );
    }

    #[test]
    fn a_receipt_reads_numbers_and_text() {
        let expected = Receipt {
            id: "12".into(),
            token: "h".into(),
            timestamp: 5,
        };
        for body in [
            r#"{"fbid":12,"meta_hmac":"h","ts":5}"#,
            r#"{"fbid":"12","meta_hmac":"h","ts":"5"}"#,
        ] {
            assert_eq!(Receipt::parse(body.as_bytes()), Some(expected.clone()));
        }
        assert_eq!(Receipt::parse(b"{}"), None);
        assert_eq!(Receipt::parse(b"<html>"), None);
    }
}
