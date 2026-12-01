//! Places in an area, one place, and a suggestion of where to go.

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::{ApiError, ApiResult, ErrorBody, MaybeUser, Path, Query};
use crate::providers::{osm, AreaKind};
use crate::store::{self, HoursStatus, PlaceView};
use crate::{areas, catalog, game, geo, hours, AppState};

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(super) struct PlacesQuery {
    /// As for `/api/discover`.
    area: String,
    /// Only places serving this country's food (ISO 3166-1 alpha-2).
    country: Option<String>,
    /// Where the user is, for distances. Without it they are measured from the area's centre.
    lat: Option<f64>,
    lng: Option<f64>,
}

/// Places in the area: open first, then closed, then unknown hours, alphabetical
/// within each group. In a country or the world, nearest first within each group instead.
#[utoipa::path(
    get, path = "/api/places", tag = "game", params(PlacesQuery),
    security((), ("token" = [])),
    responses((status = 200, body = Vec<PlaceView>), (status = "default", description = "An error", body = ErrorBody)),
)]
pub(super) async fn places(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Query(query): Query<PlacesQuery>,
) -> ApiResult<Vec<PlaceView>> {
    let area = areas::resolve(&state, &query.area).await?;
    let country = query.country.map(|c| c.to_uppercase());
    let mut places =
        store::area_places(&state.db, area.id(), country.as_deref(), user.as_deref()).await?;
    let info = &area.boundary.info;
    let (from_lat, from_lng) = match (query.lat, query.lng) {
        (Some(lat), Some(lng)) => (lat, lng),
        _ => (info.lat, info.lng),
    };
    let now = state.now();
    for place in &mut places {
        complete(place, from_lat, from_lng, now);
    }
    // Open first, then closed, then unknown hours; alphabetical within each group, except
    // across a country or the world, where a place an hour away isn't like one round the
    // corner.
    if matches!(info.kind, AreaKind::Country | AreaKind::World) {
        places.sort_by_key(|p| (group(p), p.distance_m));
    } else {
        places.sort_by_cached_key(|p| (group(p), p.name.to_lowercase()));
    }
    Ok(Json(places))
}

/// Fills in what the store leaves empty: the distance, whether the place is open now and
/// its OSM page.
pub(super) fn complete(place: &mut PlaceView, from_lat: f64, from_lng: f64, now: i64) {
    place.osm_url = osm::link(&place.id);
    place.distance_m = geo::rounded_m(from_lat, from_lng, place.lat, place.lng);
    if let Some(h) = &mut place.hours {
        h.status = hours::status(&h.raw, place.lat, place.lng, now)
            .map(|(open, text)| HoursStatus { open, text });
    }
}

fn group(place: &PlaceView) -> u8 {
    match place.hours.as_ref().and_then(|h| h.status.as_ref()) {
        Some(HoursStatus { open: true, .. }) => 0,
        Some(HoursStatus { open: false, .. }) => 1,
        None => 2,
    }
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(super) struct SuggestionQuery {
    /// As for `/api/discover`.
    area: String,
    /// As for `/api/places`.
    lat: Option<f64>,
    lng: Option<f64>,
    /// Comma-separated place ids not to suggest, such as the ones spun before.
    exclude: Option<String>,
    /// `false` also suggests places that are closed now or have unknown hours. Defaults to `true`.
    open: Option<bool>,
}

/// One restaurant to try and the country the globe lands on.
#[derive(Serialize, ToSchema)]
pub(super) struct Suggestion {
    /// One of the place's `countries`.
    country: String,
    place: PlaceView,
}

/// A random place in the area the user hasn't checked in at, open now unless `open=false`.
/// Countries not tasted yet and nearer places are more likely. A 404 with code
/// `nothing_open` or `nothing_left` when nothing qualifies.
#[utoipa::path(
    get, path = "/api/suggestion", tag = "game", params(SuggestionQuery),
    security((), ("token" = [])),
    responses((status = 200, body = Suggestion), (status = "default", description = "An error", body = ErrorBody)),
)]
pub(super) async fn suggestion(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Query(query): Query<SuggestionQuery>,
) -> ApiResult<Suggestion> {
    let area = areas::resolve(&state, &query.area).await?;
    let exclude = query.exclude.unwrap_or_default();
    let exclude: Vec<&str> = exclude.split(',').collect();
    let tasted = match &user {
        Some(user) => store::visited_countries(&state.db, user).await?,
        None => Vec::new(),
    };
    let info = &area.boundary.info;
    let (from_lat, from_lng) = (query.lat.unwrap_or(info.lat), query.lng.unwrap_or(info.lng));
    let now = state.now();
    let mut unvisited: Vec<PlaceView> =
        store::area_places(&state.db, area.id(), None, user.as_deref())
            .await?
            .into_iter()
            .filter(|p| {
                p.visits.is_empty() && !p.countries.is_empty() && !exclude.contains(&p.id.as_str())
            })
            .collect();
    if unvisited.is_empty() {
        return Err(ApiError::NothingLeft);
    }
    for place in &mut unvisited {
        complete(place, from_lat, from_lng, now);
    }
    if query.open.unwrap_or(true) {
        unvisited.retain(|p| group(p) == 0);
        if unvisited.is_empty() {
            return Err(ApiError::NothingOpen);
        }
    }
    let candidates: Vec<game::Candidate> = unvisited
        .iter()
        .map(|p| game::Candidate {
            countries: &p.countries,
            distance_m: p.distance_m,
        })
        .collect();
    let (index, country) = game::suggest(&candidates, &tasted).ok_or(ApiError::NothingLeft)?;
    let mut place = unvisited.swap_remove(index);
    place.countries.sort_by_key(|c| *c != country);
    Ok(Json(Suggestion { country, place }))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(super) struct PlaceQuery {
    /// Where the user is, for the distance. Without it the distance is 0.
    pub(super) lat: Option<f64>,
    pub(super) lng: Option<f64>,
}

/// One place with all of the user's visits, newest first. Works for any place id, whatever
/// area it is in, so links such as `?place=osm-node-123` can open it directly.
#[utoipa::path(
    get, path = "/api/places/{place_id}", tag = "game",
    params(("place_id" = String, Path, description = "A place id from `/api/places`."), PlaceQuery),
    security((), ("token" = [])),
    responses((status = 200, body = PlaceView), (status = "default", description = "An error", body = ErrorBody)),
)]
pub(super) async fn place(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Path(place_id): Path<String>,
    Query(query): Query<PlaceQuery>,
) -> ApiResult<PlaceView> {
    let mut place = store::place(&state.db, &place_id, user.as_deref())
        .await?
        .ok_or(ApiError::NotFound("place"))?;
    let (from_lat, from_lng) = match (query.lat, query.lng) {
        (Some(lat), Some(lng)) => (lat, lng),
        _ => (place.lat, place.lng),
    };
    let now = state.now();
    complete(&mut place, from_lat, from_lng, now);
    if let Some(h) = &mut place.hours {
        h.week = hours::week(&h.raw, place.lat, place.lng, now);
    }
    Ok(Json(place))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(super) struct NearestQuery {
    /// Where the user is, or the centre of their area.
    lat: f64,
    lng: f64,
    /// How many places, 1 to 50. Defaults to 10.
    limit: Option<usize>,
}

/// The places serving a country's food nearest to a point, nearest first, whatever area
/// they are in: for a country with nothing in the user's area, or to look further afield.
/// Places come from the cached areas, the daily import of Belgium and a weekly worldwide import
/// of up to 1,000 places per national cuisine, so for a common cuisine the nearest far-away
/// places may be missing. An unknown country is a 404; one with no known place an empty list.
#[utoipa::path(
    get, path = "/api/countries/{code}/nearest", tag = "game",
    params(("code" = String, Path, description = "ISO 3166-1 alpha-2, as in `/api/countries`."), NearestQuery),
    security((), ("token" = [])),
    responses((status = 200, body = Vec<PlaceView>), (status = "default", description = "An error", body = ErrorBody)),
)]
pub(super) async fn nearest(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Path(code): Path<String>,
    Query(query): Query<NearestQuery>,
) -> ApiResult<Vec<PlaceView>> {
    let code = code.to_uppercase();
    let country = catalog::country(&code).ok_or(ApiError::NotFound("country"))?;
    if !(-90.0..=90.0).contains(&query.lat) || !(-180.0..=180.0).contains(&query.lng) {
        return Err(ApiError::BadRequest(
            "lat and lng must be a position on Earth".into(),
        ));
    }
    let limit = query.limit.unwrap_or(10).clamp(1, 50);
    let mut places = store::nearest(
        &state.db,
        &country.code,
        user.as_deref(),
        (query.lat, query.lng),
        limit,
    )
    .await?;
    let now = state.now();
    for place in &mut places {
        complete(place, query.lat, query.lng, now);
    }
    Ok(Json(places))
}
