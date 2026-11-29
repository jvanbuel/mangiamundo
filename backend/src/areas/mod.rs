//! The areas the game is played in, and the restaurants cached for each: cities and
//! postal codes, and around them their country and the world.
//!
//! Callers ask for an area by id and get it with its places in the store. Whether that
//! took a provider request, a read of the local copy or nothing at all is decided here,
//! as is what a progress wheel shows meanwhile.

use crate::geo::{Bbox, Shape};
use crate::providers::{AreaInfo, AreaKind, Boundary};
use crate::store::{self, Area};
use crate::{catalog, limits, AppState};

mod loads;

pub use loads::{LoadDone, Loads};

/// The largest city or postal code served, in degrees of latitude and longitude: a big
/// city fits, a region doesn't. Countries are fetched in one query of their own.
const MAX_AREA_DEGREES: f64 = 1.5;

/// The id of the world: every place the server knows.
pub const WORLD: &str = "world";

/// How long the world is kept before it takes in the places loaded since. It takes no
/// remote server, only the store.
const WORLD_TTL_SECS: i64 = 3600;

/// A country's area id: `country-be`.
pub fn country_id(code: &str) -> String {
    format!("country-{}", code.to_lowercase())
}

/// The country an id names, as its upper-case code: `country-be` is `BE`.
pub fn country_of_id(id: &str) -> Option<String> {
    let code = id.strip_prefix("country-")?.to_uppercase();
    catalog::country(&code).map(|_| code)
}

/// A country as an area, named and centred as the catalog has it.
pub fn country_info(code: &str) -> Option<AreaInfo> {
    let country = catalog::country(code)?;
    Some(AreaInfo {
        id: country_id(code),
        name: country.name.clone(),
        kind: AreaKind::Country,
        detail: None,
        country: Some(country.code.clone()),
        lat: country.lat,
        lng: country.lng,
    })
}

pub fn world_info() -> AreaInfo {
    AreaInfo {
        id: WORLD.into(),
        name: "World".into(),
        kind: AreaKind::World,
        detail: None,
        country: None,
        lat: 0.0,
        lng: 0.0,
    }
}

/// The areas around one, narrowest first: a city's country and the world.
pub fn wider(area: &AreaInfo) -> Vec<AreaInfo> {
    let country = match area.kind {
        AreaKind::City | AreaKind::PostalCode => area.country.as_deref().and_then(country_info),
        AreaKind::Country | AreaKind::World => None,
    };
    let world = (area.kind != AreaKind::World).then(world_info);
    country.into_iter().chain(world).collect()
}

/// Why an area can't be served.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid area")]
    Invalid,
    #[error("area not found")]
    NotFound,
    #[error("{0} is too large; pick a postal code or a smaller town")]
    TooLarge(String),
    #[error("the places provider is unavailable")]
    Upstream(#[source] anyhow::Error),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 100
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Returns the cached area, asking the provider when the cache is missing or stale. A
/// stale cache is still used when the provider is down.
pub async fn resolve(state: &AppState, id: &str) -> Result<Area, Error> {
    if !valid_id(id) {
        return Err(Error::Invalid);
    }
    if let Some(area) = store::find_area(&state.db, id).await? {
        if fresh(state, &area) {
            return Ok(area);
        }
    }
    // In a task of its own and one at a time per area: a client that gives up doesn't
    // cancel a slow load (a country can take minutes), and whoever asks next gets it.
    // The client asking is still the one its lookups count against.
    let (state, id, client) = (state.clone(), id.to_string(), limits::client());
    tokio::spawn(async move {
        let gate = state.loads.gate(&id);
        let _fetching = gate.lock().await;
        match client {
            Some(client) => limits::as_client(client, fetch(&state, &id)).await,
            None => fetch(&state, &id).await,
        }
    })
    .await
    .map_err(|e| Error::Upstream(e.into()))?
}

/// [`resolve`] once it holds the area's gate.
async fn fetch(state: &AppState, id: &str) -> Result<Area, Error> {
    // Whoever held the gate before may have just fetched it.
    let cached = store::find_area(&state.db, id).await?;
    if let Some(area) = &cached {
        if fresh(state, area) {
            return Ok(area.clone());
        }
    }
    if id == WORLD {
        return world(state).await;
    }

    let _done = state.loads.begin(id);
    // The outline rarely changes; keep it for refreshes.
    let boundary = if let Some(area) = &cached {
        area.boundary.clone()
    } else {
        state.loads.step(id, 0.0, 15.0, "Finding the area", 2.0);
        let mut boundary = state
            .areas
            .boundary(id)
            .await
            .map_err(Error::Upstream)?
            .ok_or(Error::NotFound)?;
        // A country is named and centred the same whatever the directory calls it.
        if let Some(info) = country_of_id(id).as_deref().and_then(country_info) {
            boundary.info = info;
        }
        let b = boundary.shape.bbox();
        let city = boundary.info.kind != AreaKind::Country;
        if city && (b.north - b.south > MAX_AREA_DEGREES || b.east - b.west > MAX_AREA_DEGREES) {
            return Err(Error::TooLarge(boundary.info.name));
        }
        boundary
    };
    let expected = state.places.expected_secs(&boundary);
    state
        .loads
        .step(id, 15.0, 95.0, "Looking for restaurants", expected);
    // Another server starts the estimate over from where the wheel is.
    let next_server = || state.loads.restart(id, "Trying another server", expected);
    match state.places.search(&boundary, &next_server).await {
        Ok(found) => {
            state.loads.step(id, 95.0, 100.0, "Counting countries", 0.5);
            let area = Area {
                boundary,
                provider: state.places.name().into(),
                fetched_at: state.now(),
            };
            store::save_area(&state.db, &area, &found).await?;
            tracing::info!(area = area.id(), places = found.len(), "area refreshed");
            Ok(area)
        }
        Err(error) => match cached {
            Some(area) => {
                tracing::warn!(
                    error = format!("{error:#}"),
                    "provider failed, serving stale area"
                );
                Ok(area)
            }
            None => Err(Error::Upstream(error)),
        },
    }
}

/// The area when it is already cached, or `None`. For background work, which must never
/// wait on a remote server: a stale area is refreshed from the provider's local copy when
/// it has one, and served as it is otherwise.
pub async fn cached(state: &AppState, id: &str) -> anyhow::Result<Option<Area>> {
    let Some(area) = store::find_area(&state.db, id).await? else {
        return Ok(None);
    };
    if fresh(state, &area) {
        return Ok(Some(area));
    }
    if id == WORLD {
        return Ok(Some(world(state).await?));
    }
    let Some(found) = state.places.local(&area.boundary).await? else {
        return Ok(Some(area));
    };
    let area = Area {
        fetched_at: state.now(),
        ..area
    };
    store::save_area(&state.db, &area, &found).await?;
    Ok(Some(area))
}

/// The world, refreshed from the store: every place in a cached area or the local copy.
async fn world(state: &AppState) -> Result<Area, Error> {
    let area = Area {
        boundary: Boundary {
            info: world_info(),
            shape: Shape::rect(Bbox {
                south: -90.0,
                west: -180.0,
                north: 90.0,
                east: 180.0,
            }),
        },
        provider: state.places.name().into(),
        fetched_at: state.now(),
    };
    let places = store::save_world(&state.db, &area).await?;
    tracing::info!(places, "world refreshed");
    Ok(area)
}

fn fresh(state: &AppState, area: &Area) -> bool {
    let ttl = if area.id() == WORLD {
        WORLD_TTL_SECS
    } else {
        state.cache_ttl_secs
    };
    state.now() - area.fetched_at < ttl
}
