//! The area cache: cities and postal codes with the places in them.

use sqlx::{Row, SqlitePool};

use crate::catalog;
use crate::geo::Shape;
use crate::providers::{AreaInfo, AreaKind, Boundary, FoundPlace};

/// A cached provider lookup for a city, postal code or country.
#[derive(Debug, Clone)]
pub struct Area {
    pub boundary: Boundary,
    pub provider: String,
    pub fetched_at: i64,
}

impl Area {
    pub fn id(&self) -> &str {
        &self.boundary.info.id
    }
}

pub(super) fn kind_name(kind: AreaKind) -> &'static str {
    match kind {
        AreaKind::City => "city",
        AreaKind::PostalCode => "postal_code",
        AreaKind::Country => "country",
        AreaKind::World => "world",
    }
}

fn kind_of(name: &str) -> Option<AreaKind> {
    match name {
        "city" => Some(AreaKind::City),
        "postal_code" => Some(AreaKind::PostalCode),
        "country" => Some(AreaKind::Country),
        "world" => Some(AreaKind::World),
        _ => None,
    }
}

/// An area as stored. One cached before areas had a country goes by its detail.
fn info_of(r: &sqlx::sqlite::SqliteRow, kind: AreaKind) -> AreaInfo {
    let detail: Option<String> = r.get("detail");
    let country = r.get::<Option<String>, _>("country").or_else(|| {
        let name = detail.as_deref()?.rsplit(',').next()?.trim();
        catalog::code_for_name(name).map(str::to_string)
    });
    AreaInfo {
        id: r.get("id"),
        name: r.get("name"),
        kind,
        detail,
        country,
        lat: r.get("lat"),
        lng: r.get("lng"),
    }
}

pub async fn find_area(db: &SqlitePool, id: &str) -> sqlx::Result<Option<Area>> {
    let row = sqlx::query("SELECT * FROM areas WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?;
    Ok(row.and_then(|r| {
        let kind = kind_of(r.get("kind"))?;
        let shape: Shape = serde_json::from_str(r.get("shape")).ok()?;
        Some(Area {
            boundary: Boundary {
                info: info_of(&r, kind),
                shape,
            },
            provider: r.get("provider"),
            fetched_at: r.get("fetched_at"),
        })
    }))
}

/// Replaces the contents of an area with a fresh provider result. Places that dropped
/// out of the result stay in `places` so existing visits are never lost, and places users
/// added stay in the area.
pub async fn save_area(db: &SqlitePool, area: &Area, places: &[FoundPlace]) -> sqlx::Result<()> {
    let info = &area.boundary.info;
    let mut tx = db.begin().await?;
    upsert_area(&mut tx, area).await?;
    sqlx::query(
        "DELETE FROM area_places WHERE area_id = ?
         AND place_id NOT IN (SELECT id FROM places WHERE added_by IS NOT NULL)",
    )
    .bind(&info.id)
    .execute(&mut *tx)
    .await?;
    // An area cached after a place was added still needs it.
    let b = area.boundary.shape.bbox();
    let added = sqlx::query(
        "SELECT id, lat, lng FROM places WHERE added_by IS NOT NULL AND lat BETWEEN ? AND ? AND lng BETWEEN ? AND ?",
    )
    .bind(b.south)
    .bind(b.north)
    .bind(b.west)
    .bind(b.east)
    .fetch_all(&mut *tx)
    .await?;
    for r in added
        .iter()
        .filter(|r| area.boundary.shape.contains(r.get("lat"), r.get("lng")))
    {
        sqlx::query("INSERT OR IGNORE INTO area_places (area_id, place_id) VALUES (?, ?)")
            .bind(&info.id)
            .bind(r.get::<String, _>("id"))
            .execute(&mut *tx)
            .await?;
    }

    for place in places {
        upsert_place(&mut tx, place, area.fetched_at).await?;
        sqlx::query("INSERT OR IGNORE INTO area_places (area_id, place_id) VALUES (?, ?)")
            .bind(&info.id)
            .bind(&place.id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}

async fn upsert_area(tx: &mut sqlx::SqliteConnection, area: &Area) -> sqlx::Result<()> {
    let info = &area.boundary.info;
    let shape = serde_json::to_string(&area.boundary.shape).expect("a shape serializes");
    sqlx::query(
        "INSERT INTO areas (id, name, kind, detail, country, lat, lng, shape, provider, fetched_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, kind = excluded.kind,
             detail = excluded.detail, country = excluded.country, lat = excluded.lat,
             lng = excluded.lng, shape = excluded.shape, fetched_at = excluded.fetched_at",
    )
    .bind(&info.id)
    .bind(&info.name)
    .bind(kind_name(info.kind))
    .bind(&info.detail)
    .bind(&info.country)
    .bind(info.lat)
    .bind(info.lng)
    .bind(shape)
    // Never read back for anything, but the column is NOT NULL without a default.
    .bind(&area.provider)
    .bind(area.fetched_at)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// Saves the world: every place still listed somewhere, in a cached area, the local copy or
/// the world import, and the places users added. Places only in a copy are saved as places
/// first.
/// A place gone from OpenStreetMap, or dropped from its city, keeps its row for its visits
/// but leaves the world as it left its areas. Returns how many places the world holds.
pub async fn save_world(db: &SqlitePool, area: &Area) -> sqlx::Result<i64> {
    let mut tx = db.begin().await?;
    upsert_area(&mut tx, area).await?;
    for table in ["osm_places", "world_places"] {
        let imported = sqlx::query(&format!(
            "SELECT * FROM {table} WHERE id NOT IN (SELECT id FROM places)"
        ))
        .fetch_all(&mut *tx)
        .await?;
        for place in imported.iter().filter_map(super::imported::found) {
            upsert_place(&mut tx, &place, area.fetched_at).await?;
        }
    }
    sqlx::query("DELETE FROM area_places WHERE area_id = ?1")
        .bind(area.id())
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO area_places (area_id, place_id)
         SELECT ?1, p.id FROM places p
         WHERE p.added_by IS NOT NULL
            OR EXISTS (SELECT 1 FROM osm_places WHERE id = p.id)
            OR EXISTS (SELECT 1 FROM world_places WHERE id = p.id)
            OR EXISTS (SELECT 1 FROM area_places WHERE place_id = p.id AND area_id != ?1)",
    )
    .bind(area.id())
    .execute(&mut *tx)
    .await?;
    let count = sqlx::query_scalar("SELECT COUNT(*) FROM area_places WHERE area_id = ?")
        .bind(area.id())
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(count)
}

pub(super) async fn upsert_place(
    tx: &mut sqlx::SqliteConnection,
    place: &FoundPlace,
    at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO places (id, name, lat, lng, address, url, cuisine, opening_hours, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, lat = excluded.lat,
             lng = excluded.lng, address = excluded.address, url = excluded.url,
             cuisine = excluded.cuisine, opening_hours = excluded.opening_hours,
             updated_at = excluded.updated_at",
    )
    .bind(&place.id)
    .bind(&place.name)
    .bind(place.lat)
    .bind(place.lng)
    .bind(&place.address)
    .bind(&place.url)
    .bind(&place.cuisine)
    .bind(&place.opening_hours)
    .bind(at)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM place_countries WHERE place_id = ?")
        .bind(&place.id)
        .execute(&mut *tx)
        .await?;
    for country in &place.countries {
        sqlx::query("INSERT OR IGNORE INTO place_countries (place_id, country) VALUES (?, ?)")
            .bind(&place.id)
            .bind(country)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

/// The cached areas a place is in.
pub async fn areas_of_place(db: &SqlitePool, place_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar("SELECT area_id FROM area_places WHERE place_id = ? ORDER BY area_id")
        .bind(place_id)
        .fetch_all(db)
        .await
}

/// The cached cities and postal codes whose outline holds a point, by id. Countries and
/// the world are left out: they hold every point of a city.
pub async fn areas_containing(db: &SqlitePool, lat: f64, lng: f64) -> sqlx::Result<Vec<Boundary>> {
    // Cities are at most 1.5° across, so any city holding the point is centred within that.
    let near = sqlx::query(
        "SELECT id, name, kind, detail, country, lat, lng, shape FROM areas
         WHERE kind IN ('city', 'postal_code') AND lat BETWEEN ? AND ? AND lng BETWEEN ? AND ? ORDER BY id",
    )
    .bind(lat - 1.5)
    .bind(lat + 1.5)
    .bind(lng - 1.5)
    .bind(lng + 1.5)
    .fetch_all(db)
    .await?;
    Ok(near
        .into_iter()
        .filter_map(|r| {
            let kind = kind_of(r.get("kind"))?;
            let shape: Shape = serde_json::from_str(r.get("shape")).ok()?;
            shape.contains(lat, lng).then(|| Boundary {
                info: info_of(&r, kind),
                shape,
            })
        })
        .collect())
}
