//! Updates from the redesign's GitHub releases, through fastframe-update.
//!
//! The daily check reads the redesign's own releases and only points to their
//! page. What follows is for signed releases, which the redesign has none of:
//!
//! The crate checks for a newer release, refuses package-managed copies,
//! downloads and verifies the update against the publisher signature, and
//! hands it to a helper that installs it and rolls back if it does not start.
//! ZapFast keeps its names, its key, its proxy and its interface.

pub use fastframe_update::{
    CHECK_INTERVAL, DownloadState, Installation, Kind, Prepared, Release, Source, Unsupported,
    Updater,
};
use fastframe_update::{MacConfig, Request, ReqwestTransport, Transport, UpdateConfig};
use std::io::Read;

/// ZapFast's releases and the names its installations have had.
pub const CONFIG: UpdateConfig = UpdateConfig {
    // Cask and bundle names from before the rename. This also accepts
    // fastsapp-* marker files and `fastsapp <version>` answers, which no
    // release produces.
    legacy_names: &["fastsapp"],
    macos: MacConfig {
        bundle_ids: &["me.paolino.fastsapp"],
        executable_names: &[],
        legacy_bundle_names: &["FastsApp.app"],
    },
    publisher_key: Some(include_str!("../assets/update-public-key.hex")),
    // The next release key, backed up outside GitHub. Releases stay signed
    // with the current key until installs trust this one too.
    additional_publisher_keys: &[include_str!("../assets/update-public-key-next.hex")],
    ..UpdateConfig::new(REPOSITORY, "ZapFast", "zapfast", env!("CARGO_PKG_VERSION"))
};

/// The repository this redesign publishes its releases in. Updates come from
/// here only, never from the upstream project.
const REPOSITORY: &str = "vitorbrex/zapfast";

/// The version of the redesign: the ZapFast version it is based on, then the
/// redesign's own revision. The release tag is `redesign-v` and this.
pub const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "-10");

/// Shown instead of a download button. The redesign's releases carry no
/// publisher signature, so ZapFast never installs one by itself.
pub const MANUAL_UPDATE: &str = "This update is for ZapFast Redesign, by Vitor Concei\u{e7}\u{e3}o (Brexcode). Download it from its GitHub page, close ZapFast, and replace this copy.";

/// The largest release description read.
const MAX_RELEASE_BYTES: u64 = 1024 * 1024;

#[derive(serde::Deserialize)]
struct Published {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
}

/// The numbers of an `X.Y.Z-N` redesign version. Anything else is not one.
fn revision(version: &str) -> Option<[u32; 4]> {
    let number = |text: &str| {
        text.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| text.parse().ok())
            .flatten()
    };
    let (base, revision) = version.split_once('-')?;
    let mut parts = base.split('.');
    let numbers = [
        number(parts.next()?)?,
        number(parts.next()?)?,
        number(parts.next()?)?,
        number(revision)?,
    ];
    parts.next().is_none().then_some(numbers)
}

/// The redesign's latest release, when it is newer than `current`.
fn newer_redesign(transport: &dyn Transport, current: &str) -> anyhow::Result<Option<Release>> {
    let response = transport.get(&Request {
        url: &format!("https://api.github.com/repos/{REPOSITORY}/releases/latest"),
        accept: "application/vnd.github+json",
        user_agent: &format!("ZapFast/{current}"),
    })?;
    anyhow::ensure!(
        response.status == 200,
        "GitHub answered {} for the latest release",
        response.status
    );
    let mut body = Vec::new();
    response
        .body
        .take(MAX_RELEASE_BYTES + 1)
        .read_to_end(&mut body)?;
    anyhow::ensure!(
        body.len() as u64 <= MAX_RELEASE_BYTES,
        "the release description is too large"
    );
    let latest: Published = serde_json::from_slice(&body)?;
    if latest.draft || latest.prerelease {
        return Ok(None);
    }
    let Some(version) = latest.tag_name.strip_prefix("redesign-v") else {
        return Ok(None);
    };
    if revision(version).is_none() || revision(version) <= revision(current) {
        return Ok(None);
    }
    Ok(Some(Release {
        version: version.to_owned(),
        // Built here, not taken from the answer: the button opens it.
        url: format!(
            "https://github.com/{REPOSITORY}/releases/tag/{}",
            latest.tag_name
        ),
        published_at: latest.published_at,
    }))
}

/// Asks GitHub for a newer release of the redesign.
pub fn check() -> anyhow::Result<Option<Release>> {
    newer_redesign(&transport()?, VERSION)
}

/// The proxy-aware reqwest client.
fn transport() -> anyhow::Result<ReqwestTransport> {
    crate::proxy::https_ready();
    let mut builder = reqwest::blocking::Client::builder();
    if let Some(proxy) = crate::proxy::reqwest_proxy() {
        builder = builder.proxy(proxy);
    }
    Ok(ReqwestTransport::new(builder)?)
}

/// An updater on the proxy-aware reqwest client.
pub fn updater() -> anyhow::Result<Updater> {
    Ok(Updater::new(CONFIG, transport()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fastframe_update::Response;

    #[test]
    fn update_config_is_valid() {
        CONFIG.validate().unwrap();
        assert_eq!(CONFIG.current_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(CONFIG.slug, "zapfast");
    }

    #[test]
    fn the_updater_starts_on_github() {
        assert!(updater().unwrap().source().is_github());
    }

    struct Answer(u16, String);

    impl Transport for Answer {
        fn get(&self, request: &Request<'_>) -> anyhow::Result<Response> {
            assert_eq!(
                request.url,
                "https://api.github.com/repos/vitorbrex/zapfast/releases/latest"
            );
            let mut response = Response::ok(std::io::Cursor::new(self.1.clone().into_bytes()));
            response.status = self.0;
            Ok(response)
        }
    }

    fn found(tag: &str, extra: &str) -> Option<Release> {
        let body = format!(
            r#"{{"tag_name":"{tag}","html_url":"https://example.invalid","published_at":null{extra}}}"#
        );
        newer_redesign(&Answer(200, body), "0.22.2-9").unwrap()
    }

    #[test]
    fn the_running_version_is_a_redesign_version() {
        assert!(revision(VERSION).is_some());
    }

    #[test]
    fn only_a_newer_redesign_release_is_offered() {
        for (tag, version) in [
            ("redesign-v0.22.2-10", "0.22.2-10"),
            ("redesign-v0.23.0-1", "0.23.0-1"),
        ] {
            let release = found(tag, "").unwrap();
            assert_eq!(release.version, version);
            assert_eq!(
                release.url,
                format!("https://github.com/vitorbrex/zapfast/releases/tag/{tag}")
            );
        }
        for tag in [
            "redesign-v0.22.2-9",
            "redesign-v0.22.2-8",
            "redesign-v0.22.1-12",
            "v99.0.0",
            "redesign-v99.0.0",
            "redesign-v99.0-1",
            "redesign-v99.0.0.0-1",
            "redesign-v99.0.0-+1",
            "redesign-v99.0.0-1/../x",
        ] {
            assert_eq!(found(tag, ""), None, "{tag}");
        }
        assert_eq!(found("redesign-v99.0.0-1", r#","draft":true"#), None);
        assert_eq!(found("redesign-v99.0.0-1", r#","prerelease":true"#), None);
    }

    #[test]
    fn a_bad_answer_is_an_error_and_never_an_update() {
        assert!(newer_redesign(&Answer(404, "{}".into()), VERSION).is_err());
        assert!(newer_redesign(&Answer(200, "no json".into()), VERSION).is_err());
        let huge = " ".repeat(MAX_RELEASE_BYTES as usize + 1);
        assert!(newer_redesign(&Answer(200, huge), VERSION).is_err());
    }
}
