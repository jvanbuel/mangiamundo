use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProviderKind {
    Osm,
    Demo,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind: String,
    pub database_url: String,
    pub provider: ProviderKind,
    /// Overpass servers, tried in order until one answers.
    pub overpass_urls: Vec<String>,
    pub nominatim_url: String,
    /// How long a cached area stays fresh before the provider is asked again.
    pub cache_ttl_secs: i64,
    /// Directory with the built web app, served at `/` when it exists.
    pub static_dir: Option<PathBuf>,
    /// Raw P-256 private key (base64url) for Web Push. Generated and stored when unset.
    pub vapid_private_key: Option<String>,
    /// Contact sent to push services: a `mailto:` or `https:` URL.
    pub vapid_subject: String,
    /// Seconds between two queries of the world import; 0 turns it off. See
    /// [`crate::providers::osm::run_world_imports`].
    pub world_import_gap_secs: u64,
    /// Seconds between passes over push subscriptions; 0 turns reminders off.
    pub push_interval_secs: u64,
    /// Where closed places are reported to OpenStreetMap. Unset in development, so
    /// testing locally never posts real notes.
    pub osm_notes_url: Option<String>,
    /// OAuth 2 token (`write_notes` scope) of the Mangiamundo OSM account, so notes come
    /// from it and mappers can reply. Anonymous notes when unset.
    pub osm_notes_token: Option<String>,
    /// Sign in with Apple: the app's bundle id and the web's Services ID.
    pub apple_bundle_id: String,
    pub apple_services_id: Option<String>,
    /// Google sign-in: the web client id (Android uses it too) and the iOS one.
    pub google_web_client_id: Option<String>,
    pub google_ios_client_id: Option<String>,
    /// Sends sign-in codes; without it they are only logged.
    pub resend_api_key: Option<String>,
    pub mail_from: String,
}

/// The main public instance is often overloaded, so community mirrors back it up.
const DEFAULT_OVERPASS_URLS: &str = "https://overpass-api.de/api/interpreter,\
    https://overpass.private.coffee/api/interpreter,\
    https://overpass.kumi.systems/api/interpreter";

fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.trim().is_empty())
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let provider = match var("PLACES_PROVIDER").as_deref() {
            Some("osm") | None => ProviderKind::Osm,
            Some("demo") => ProviderKind::Demo,
            Some("google") => anyhow::bail!(
                "PLACES_PROVIDER=google is no longer supported: areas are postal codes and cities, \
                 and Google has no postal-code boundaries. Use osm or demo."
            ),
            Some(other) => anyhow::bail!("unknown PLACES_PROVIDER {other:?} (osm or demo)"),
        };
        Ok(Self {
            bind: var("BIND").unwrap_or_else(|| "0.0.0.0:8080".into()),
            database_url: var("DATABASE_URL").unwrap_or_else(|| "sqlite://mangiamundo.db".into()),
            provider,
            overpass_urls: var("OVERPASS_URLS")
                .unwrap_or_else(|| DEFAULT_OVERPASS_URLS.into())
                .split(',')
                .map(|url| url.trim().to_string())
                .filter(|url| !url.is_empty())
                .collect(),
            nominatim_url: var("NOMINATIM_URL")
                .unwrap_or_else(|| "https://nominatim.openstreetmap.org".into()),
            cache_ttl_secs: var("CACHE_TTL_DAYS")
                .map(|v| v.parse::<i64>())
                .transpose()?
                .unwrap_or(7)
                * 86_400,
            vapid_private_key: var("VAPID_PRIVATE_KEY"),
            vapid_subject: var("VAPID_SUBJECT")
                .unwrap_or_else(|| "mailto:hello@mangiamundo.app".into()),
            osm_notes_url: var("OSM_NOTES_URL"),
            osm_notes_token: var("OSM_NOTES_TOKEN"),
            apple_bundle_id: var("APPLE_BUNDLE_ID").unwrap_or_else(|| "app.mangiamundo".into()),
            apple_services_id: var("APPLE_SERVICES_ID"),
            google_web_client_id: var("GOOGLE_WEB_CLIENT_ID"),
            google_ios_client_id: var("GOOGLE_IOS_CLIENT_ID"),
            resend_api_key: var("RESEND_API_KEY"),
            mail_from: var("MAIL_FROM")
                .unwrap_or_else(|| "Mangiamundo <hello@mangiamundo.com>".into()),
            world_import_gap_secs: var("WORLD_IMPORT_GAP_MINUTES")
                .map(|v| v.parse::<u64>())
                .transpose()?
                .unwrap_or(30)
                * 60,
            push_interval_secs: var("PUSH_INTERVAL_SECS")
                .map(|v| v.parse())
                .transpose()?
                .unwrap_or(600),
            static_dir: Some(PathBuf::from(
                var("STATIC_DIR").unwrap_or_else(|| "../web/build".into()),
            )),
        })
    }
}
