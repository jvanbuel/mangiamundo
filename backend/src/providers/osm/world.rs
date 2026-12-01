//! The world import: places serving each national cuisine anywhere in the world, for the
//! world area and the nearest places of a country. One slow query per cuisine, spaced far
//! apart and refreshed weekly, so the public servers barely notice.

use std::collections::HashMap;
use std::time::Duration;

use sqlx::SqlitePool;

use super::elements::places;
use super::queries::world_query;
use super::Overpass;
use crate::catalog::CUISINES;
use crate::store;

/// At most this many places per cuisine. Enough to light up the country and give most
/// players somewhere within reach; Italian or Chinese have tens of thousands, which neither
/// the server's memory nor the world area's lists should hold.
pub const WORLD_LIMIT: usize = 1000;
/// How often each cuisine is refreshed.
const REFRESH_EVERY_SECS: i64 = 7 * 86_400;
/// How long the import pauses after a failure, doubled after each one in a row up to
/// [`MAX_PAUSE`]: a failing server shouldn't get the next heavy query straight away.
const PAUSE: Duration = Duration::from_hours(1);
const MAX_PAUSE: Duration = Duration::from_hours(16);
const TIMEOUT_SECS: u64 = 300;
/// How long a cuisine whose import failed waits, while the others go ahead: one too heavy
/// for the servers mustn't hold up the rest.
const DEFER_SECS: i64 = 86_400;

/// When a cuisine was last imported, by its country's code.
fn imported_at_key(code: &str) -> String {
    format!("world_import_at:{code}")
}

/// The cuisine to import next, by its country's code: one never imported, else the one
/// imported longest ago, once that is a week ago, leaving out those `waiting` (after a
/// failure). `None` while every one is fresh or waiting.
pub async fn due(
    db: &SqlitePool,
    now: i64,
    waiting: impl Fn(&str) -> bool,
) -> sqlx::Result<Option<&'static str>> {
    let mut next: Option<(i64, &'static str)> = None;
    for cuisine in CUISINES {
        if waiting(cuisine.country) {
            continue;
        }
        let at = store::setting(db, &imported_at_key(cuisine.country))
            .await?
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);
        if now - at >= REFRESH_EVERY_SECS && next.is_none_or(|(oldest, _)| at < oldest) {
            next = Some((at, cuisine.country));
        }
    }
    Ok(next.map(|(_, code)| code))
}

/// Imports the places serving one country's food, wherever they are. Never asks a second
/// server while the first works on it: that would only double a heavy query.
pub async fn import_world(
    db: &SqlitePool,
    overpass: &Overpass,
    code: &str,
) -> anyhow::Result<usize> {
    let found = overpass
        .fetch_any_with(
            &world_query(code, TIMEOUT_SECS, WORLD_LIMIT),
            Duration::from_secs(TIMEOUT_SECS + 30),
            None,
            &|| (),
            places,
        )
        .await?;
    store::replace_world(db, code, &found, store::now()).await?;
    store::set_setting(db, &imported_at_key(code), &store::now().to_string()).await?;
    Ok(found.len())
}

/// Imports one cuisine every `gap` while any is due, and pauses on a failure. A cuisine that
/// failed waits a day while the others go ahead. Runs for the life of the server. Starts
/// with a wait, so frequent restarts don't add queries.
pub async fn run_world_imports(db: SqlitePool, overpass: Overpass, gap: Duration) {
    let mut failures = 0;
    let mut deferred = HashMap::new();
    loop {
        let wait = if failures == 0 {
            gap
        } else {
            (PAUSE * 2u32.pow(failures - 1)).min(MAX_PAUSE)
        };
        tokio::time::sleep(wait).await;
        let now = store::now();
        deferred.retain(|_, until| now < *until);
        let result = match due(&db, now, |code| deferred.contains_key(code)).await {
            Ok(Some(code)) => match import_world(&db, &overpass, code).await {
                Ok(count) => {
                    tracing::info!(
                        code,
                        count,
                        capped = count >= WORLD_LIMIT,
                        "world import finished"
                    );
                    Ok(())
                }
                Err(error) => {
                    deferred.insert(code, now + DEFER_SECS);
                    Err(error.context(format!("cuisine of {code}")))
                }
            },
            Ok(None) => Ok(()),
            Err(error) => Err(error.into()),
        };
        match result {
            Ok(()) => failures = 0,
            Err(error) => {
                failures = (failures + 1).min(8);
                tracing::warn!(
                    error = format!("{error:#}"),
                    failures,
                    "world import failed, pausing"
                );
            }
        }
    }
}
