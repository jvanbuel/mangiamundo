use super::*;

#[test]
fn coverage_needs_the_whole_area_inside_the_box() {
    let b = |south, west, north, east| Bbox {
        south,
        west,
        north,
        east,
    };
    assert!(covered(b(50.84, 4.65, 50.92, 4.76))); // Leuven
    assert!(covered(b(50.58, 2.97, 50.68, 3.13))); // Lille
    assert!(!covered(b(49.3, 5.0, 49.6, 5.3))); // crosses the southern edge
    assert!(!covered(b(48.81, 2.22, 48.90, 2.47))); // Paris
}

#[test]
fn the_import_marker_names_the_box_it_was_made_for() {
    let b = IMPORT_BBOX;
    let name = format!(
        "osm_import_at:{},{},{},{}",
        b.south, b.west, b.north, b.east
    );
    assert_eq!(super::super::local_copy::IMPORTED_AT, name);
}

#[tokio::test]
async fn a_copy_of_the_old_box_answers_inside_it_until_the_new_box_is_imported() {
    let db = crate::store::connect("sqlite::memory:").await.unwrap();
    let leuven = Bbox {
        south: 50.84,
        west: 4.65,
        north: 50.92,
        east: 4.76,
    };
    // Belgium's outline reaches west of the old box, at sea.
    let belgium = Bbox {
        south: 49.497,
        west: 2.389,
        north: 51.551,
        east: 6.408,
    };
    let imported = super::super::local_copy::imported;
    assert!(!imported(&db, leuven).await.unwrap());
    crate::store::set_setting(&db, "osm_import_at", "1")
        .await
        .unwrap();
    assert!(imported(&db, leuven).await.unwrap());
    assert!(!imported(&db, belgium).await.unwrap());
    crate::store::set_setting(&db, IMPORTED_AT, "2")
        .await
        .unwrap();
    assert!(imported(&db, belgium).await.unwrap());
}
