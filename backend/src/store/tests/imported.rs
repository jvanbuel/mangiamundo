use super::*;

#[tokio::test]
async fn imported_places_are_found_inside_a_box() {
    let db = connect("sqlite::memory:").await.unwrap();
    let all = Bbox {
        south: -90.0,
        west: -180.0,
        north: 90.0,
        east: 180.0,
    };
    replace_imported(
        &db,
        all,
        &[
            place("in", 50.88, 4.70, "greek"),
            place("out", 51.2, 4.4, "greek"),
            place("odd", 50.88, 4.70, "burger"),
        ],
    )
    .await
    .unwrap();
    let found = imported_in(
        &db,
        Bbox {
            south: 50.8,
            west: 4.6,
            north: 50.9,
            east: 4.8,
        },
    )
    .await
    .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "in");
    assert_eq!(found[0].countries, vec!["GR"]);
}

#[tokio::test]
async fn an_import_marks_the_areas_in_its_box_stale() {
    let db = connect("sqlite::memory:").await.unwrap();
    for (id, lat, lng) in [("leuven", 50.88, 4.70), ("paris", 48.86, 2.35)] {
        sqlx::query("INSERT INTO areas (id, name, kind, lat, lng, shape, provider, fetched_at) VALUES (?, ?, 'city', ?, ?, '[]', 'osm', 1000)")
                .bind(id)
                .bind(id)
                .bind(lat)
                .bind(lng)
                .execute(&db)
                .await
                .unwrap();
    }
    replace_imported(
        &db,
        Bbox {
            south: 49.4,
            west: 2.4,
            north: 51.6,
            east: 6.5,
        },
        &[],
    )
    .await
    .unwrap();
    let fetched: Vec<(String, i64)> =
        sqlx::query_as("SELECT id, fetched_at FROM areas ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(fetched, vec![("leuven".into(), 0), ("paris".into(), 1000)]);
}

#[tokio::test]
async fn a_suggestion_gives_way_to_the_cuisine_osm_tags() {
    let db = connect("sqlite::memory:").await.unwrap();
    let user = new_user(&db).await;
    let suggest = |country, cuisine| NewPlace {
        name: "Lalibela".into(),
        lat: 50.88,
        lng: 4.7,
        address: None,
        url: None,
        country,
        cuisine,
        suggested_for: Some("osm-node-1".into()),
    };
    let all = Bbox {
        south: 50.0,
        west: 4.0,
        north: 51.0,
        east: 5.0,
    };
    let mut tagged = place("osm-node-1", 50.88, 4.7, "eritrean");
    tagged.name = "Lalibela".into();

    // Wrong guess: OSM says Eritrean. The visit moves over, the addition goes.
    let wrong = add_place(&db, &user, &suggest("ET", "ethiopian"), 1000, 5)
        .await
        .unwrap()
        .unwrap()
        .id;
    add_visit(
        &db,
        &user,
        &wrong,
        false,
        1000,
        NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(
        replace_imported(&db, all, &[tagged.clone()]).await.unwrap(),
        1
    );
    assert!(crate::store::place(&db, &wrong, Some(&user))
        .await
        .unwrap()
        .is_none());
    assert_eq!(visits(&db, &user, "osm-node-1").await.unwrap().len(), 1);
    assert!(additions(&db, &user).await.unwrap().is_empty());

    // Right guess: confirmed as any addition.
    add_place(&db, &user, &suggest("ER", "eritrean"), 1001, 5)
        .await
        .unwrap()
        .unwrap();
    replace_imported(&db, all, &[tagged]).await.unwrap();
    let done = additions(&db, &user).await.unwrap();
    assert_eq!(done[0].status, AdditionStatus::Confirmed);
}

#[tokio::test]
async fn the_world_holds_what_is_still_listed_somewhere() {
    let db = connect("sqlite::memory:").await.unwrap();
    let all = Bbox {
        south: -90.0,
        west: -180.0,
        north: 90.0,
        east: 180.0,
    };
    let leuven = Area {
        boundary: crate::providers::Boundary {
            info: crate::providers::AreaInfo {
                id: "leuven".into(),
                name: "Leuven".into(),
                kind: crate::providers::AreaKind::City,
                detail: None,
                country: Some("BE".into()),
                lat: 50.88,
                lng: 4.70,
            },
            shape: Shape::rect(Bbox {
                south: 50.8,
                west: 4.6,
                north: 50.9,
                east: 4.8,
            }),
        },
        provider: "osm".into(),
        fetched_at: 1,
    };
    let world = Area {
        boundary: crate::providers::Boundary {
            info: crate::areas::world_info(),
            shape: Shape::rect(all),
        },
        provider: "osm".into(),
        fetched_at: 1,
    };
    let (gone, dropped) = (
        place("gone", 50.88, 4.70, "greek"),
        place("dropped", 50.88, 4.71, "thai"),
    );
    save_area(&db, &leuven, &[gone.clone(), dropped.clone()])
        .await
        .unwrap();
    replace_imported(&db, all, &[place("imported", 48.86, 2.35, "greek")])
        .await
        .unwrap();
    assert_eq!(save_world(&db, &world).await.unwrap(), 3);

    // Gone from OpenStreetMap, and dropped from Leuven by its next refresh: both keep their
    // rows for their visits, but leave the world too.
    refresh_place(&db, "gone", &crate::providers::Lookup::Gone, 2)
        .await
        .unwrap();
    save_area(&db, &leuven, &[]).await.unwrap();
    assert_eq!(save_world(&db, &world).await.unwrap(), 1);
    let rows: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM places WHERE id IN ('gone', 'dropped')")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(rows, 2);
}

#[tokio::test]
async fn the_world_import_feeds_the_world_and_a_place_belongs_to_the_job_that_found_it_last() {
    let db = connect("sqlite::memory:").await.unwrap();
    let world = Area {
        boundary: crate::providers::Boundary {
            info: crate::areas::world_info(),
            shape: Shape::rect(Bbox {
                south: -90.0,
                west: -180.0,
                north: 90.0,
                east: 180.0,
            }),
        },
        provider: "osm".into(),
        fetched_at: 1,
    };
    let both = [place("both", 13.75, 100.5, "thai;vietnamese")];
    replace_world(&db, "PE", &[place("lima", -12.05, -77.04, "peruvian")], 1)
        .await
        .unwrap();
    replace_world(&db, "TH", &both, 1).await.unwrap();
    replace_world(&db, "VN", &both, 1).await.unwrap();
    assert_eq!(save_world(&db, &world).await.unwrap(), 2);
    let peru: Vec<String> = sqlx::query_scalar(
        "SELECT place_id FROM place_countries WHERE country = 'PE' ORDER BY place_id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(peru, ["lima"], "saved as a place, with its countries");

    // The Thai run no longer drops it: the Vietnamese one found it last.
    replace_world(&db, "TH", &[], 1).await.unwrap();
    assert_eq!(save_world(&db, &world).await.unwrap(), 2);
    // Retagged Italian: the next Vietnamese run drops it, and it leaves the world.
    replace_world(&db, "VN", &[], 1).await.unwrap();
    assert_eq!(save_world(&db, &world).await.unwrap(), 1);

    // Gone from OpenStreetMap: out of the import too, so the world doesn't bring it back.
    refresh_place(&db, "lima", &crate::providers::Lookup::Gone, 2)
        .await
        .unwrap();
    assert_eq!(save_world(&db, &world).await.unwrap(), 0);
}

#[tokio::test]
async fn a_saved_place_takes_in_its_new_cuisine_from_the_world_import() {
    let db = connect("sqlite::memory:").await.unwrap();
    replace_world(&db, "TH", &[place("saigon", 10.78, 106.7, "thai")], 1)
        .await
        .unwrap();
    // Saved as a place, as the world or a nearest list does.
    nearest(&db, "TH", None, (10.78, 106.7), 5).await.unwrap();
    replace_world(&db, "VN", &[place("saigon", 10.78, 106.7, "vietnamese")], 2)
        .await
        .unwrap();
    let countries: Vec<String> =
        sqlx::query_scalar("SELECT country FROM place_countries WHERE place_id = 'saigon'")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(countries, ["VN"]);
    let cuisine: String = sqlx::query_scalar("SELECT cuisine FROM places WHERE id = 'saigon'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(cuisine, "vietnamese");
}

#[tokio::test]
async fn a_saved_place_takes_in_its_new_cuisine_from_the_local_copy() {
    let db = connect("sqlite::memory:").await.unwrap();
    let all = Bbox {
        south: -90.0,
        west: -180.0,
        north: 90.0,
        east: 180.0,
    };
    replace_imported(&db, all, &[place("saigon", 50.85, 4.35, "thai")])
        .await
        .unwrap();
    // Saved by a nearest list, in no area.
    nearest(&db, "TH", None, (50.85, 4.35), 5).await.unwrap();
    replace_imported(&db, all, &[place("saigon", 50.85, 4.35, "vietnamese")])
        .await
        .unwrap();
    let countries: Vec<String> =
        sqlx::query_scalar("SELECT country FROM place_countries WHERE place_id = 'saigon'")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(countries, ["VN"]);
}
