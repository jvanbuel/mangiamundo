use sqlx::migrate::Migrator;

use super::*;

/// A database as a server left it that had both migrations 0019 and crashed on the second,
/// after applying the one named `applied`.
async fn crashed_after(applied: &str) -> SqlitePool {
    let db = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let mut migrations: Vec<_> = sqlx::migrate!()
        .iter()
        .filter(|m| m.version < 19 || m.description == applied)
        .cloned()
        .collect();
    migrations.last_mut().unwrap().version = 19;
    let before = Migrator {
        migrations: migrations.into(),
        ..Migrator::DEFAULT
    };
    before.run(&db).await.unwrap();
    db
}

#[tokio::test]
async fn a_database_with_either_migration_0019_is_brought_up_to_date() {
    for applied in ["area country", "card style"] {
        let db = crashed_after(applied).await;
        // The second start finds nothing left to do.
        migrate(&db).await.unwrap();
        migrate(&db).await.unwrap();
        let versions: Vec<i64> =
            sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
                .fetch_all(&db)
                .await
                .unwrap();
        assert_eq!(versions, (1..=21).collect::<Vec<_>>(), "{applied}");
        for column in [
            "SELECT country FROM areas",
            "SELECT card_style FROM public_profiles",
        ] {
            sqlx::query(column).fetch_all(&db).await.unwrap();
        }
    }
}
