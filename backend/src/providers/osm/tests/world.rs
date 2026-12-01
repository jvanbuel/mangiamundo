use super::overpass::fake_server;
use super::*;
use crate::store;

#[tokio::test]
async fn cuisines_never_imported_go_first_then_the_oldest_once_a_week_old() {
    let db = store::connect("sqlite::memory:").await.unwrap();
    let week = 7 * 86_400;
    let now = 10 * week;
    // Every cuisine fresh but two: Peru never imported, Thailand a week ago.
    for cuisine in crate::catalog::CUISINES {
        store::set_setting(
            &db,
            &format!("world_import_at:{}", cuisine.country),
            &now.to_string(),
        )
        .await
        .unwrap();
    }
    store::set_setting(&db, "world_import_at:TH", &(now - week).to_string())
        .await
        .unwrap();
    sqlx::query("DELETE FROM settings WHERE key = 'world_import_at:PE'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(due(&db, now, |_| false).await.unwrap(), Some("PE"));
    // Peru failed and waits: Thailand goes ahead.
    assert_eq!(due(&db, now, |c| c == "PE").await.unwrap(), Some("TH"));
    store::set_setting(&db, "world_import_at:PE", &now.to_string())
        .await
        .unwrap();
    assert_eq!(due(&db, now, |_| false).await.unwrap(), Some("TH"));
    assert_eq!(
        due(&db, now - 1, |_| false).await.unwrap(),
        None,
        "not quite a week"
    );
    // Thailand failed and waits: nothing else is due.
    assert_eq!(due(&db, now, |c| c == "TH").await.unwrap(), None);
}

#[tokio::test]
async fn an_import_stores_the_places_and_a_failed_one_keeps_the_last() {
    let db = store::connect("sqlite::memory:").await.unwrap();
    let http = reqwest::Client::new();
    let ok = Overpass::new(http.clone(), vec![fake_server(200, Duration::ZERO).await]);
    assert_eq!(import_world(&db, &ok, "ET").await.unwrap(), 1);
    let marked = store::setting(&db, "world_import_at:ET").await.unwrap();
    assert!(marked.is_some());

    let failing = Overpass::new(http, vec![fake_server(504, Duration::ZERO).await]);
    assert!(import_world(&db, &failing, "ET").await.is_err());
    let rows: Vec<String> = sqlx::query_scalar("SELECT id FROM world_places WHERE job = 'ET'")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(rows, ["osm-node-1"]);
    assert_eq!(
        store::setting(&db, "world_import_at:ET").await.unwrap(),
        marked
    );
}
