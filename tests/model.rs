//! `AsHijri` as a model column, on the database in `HIJRI_TEST_DATABASE_URL`
//! (SQLite in memory when it isn't set).
//!
//! Not on Windows: Laravel Rust 0.1.4 joins its base path to an SQLite database's
//! file name and rebuilds the URL, which panics there on the drive letter
//! (`sqlite://D:\…`, `InvalidPort`) before any test runs. `AsHijri` has no
//! platform-specific code; CI covers it on Linux with SQLite, PostgreSQL and MySQL.

#![cfg(all(feature = "database", not(windows)))]

mod common;

use laravel::db;
use laravel::foundation::ApplicationBuilder;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use pharaonic_laravel_hijri::{AsHijri, Converter, HijriDate};

#[laravel::model::model]
struct Event {
    id: i64,
    name: String,
    starts_on: AsHijri,
    ends_on: Option<AsHijri>,
}

db::migrations!(fn migrations = "tests/migrations");

fn configure() -> ApplicationBuilder {
    let url =
        std::env::var("HIJRI_TEST_DATABASE_URL").unwrap_or_else(|_| "sqlite://:memory:".to_owned());

    common::configure()
        .with_env("DATABASE_URL", url)
        .with_migrations(migrations())
        .refresh_database()
}

fn create() -> Application {
    configure().create()
}

fn create_without_adjustment() -> Application {
    configure().with_env("HIJRI_ADJUSTMENT", "0").create()
}

fn ramadan() -> AsHijri {
    AsHijri::new(HijriDate::new(1445, 9, 1).unwrap(), Converter::default()).unwrap()
}

#[laravel::test(app = create)]
async fn stores_the_gregorian_date_and_reads_the_hijri_date(app: Application) {
    let _ = &app;
    let event = create!(Event {
        name: "Ramadan".to_owned(),
        starts_on: ramadan(),
        ends_on: None,
    })
    .await
    .unwrap();

    let id = event.id;
    let stored: Date = db::query!("select starts_on from events where id = {id}")
        .scalar::<Date>()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored, date(2024, 3, 11));

    let found = Event::find(event.id).await.unwrap().unwrap();
    assert_eq!(found.starts_on.hijri(), HijriDate::new(1445, 9, 1).unwrap());
    assert_eq!(found.starts_on.gregorian(), date(2024, 3, 11));
    assert_eq!(found.ends_on, None);
}

#[laravel::test(app = create)]
async fn nullable_columns_round_trip(app: Application) {
    let _ = &app;
    let ends_on = AsHijri::from_gregorian(date(2024, 4, 9), Converter::default()).unwrap();
    let event = create!(Event {
        name: "Ramadan".to_owned(),
        starts_on: ramadan(),
        ends_on: Some(ends_on),
    })
    .await
    .unwrap();

    let found = Event::find(event.id).await.unwrap().unwrap();
    assert_eq!(found.ends_on, Some(ends_on));
    assert_eq!(found.ends_on.unwrap().hijri().to_string(), "1445-09-30");
}

#[laravel::test(app = create_without_adjustment)]
async fn reading_applies_the_configured_adjustment(app: Application) {
    let _ = &app;
    let event = create!(Event {
        name: "Ramadan".to_owned(),
        starts_on: AsHijri::from_gregorian(date(2024, 3, 11), Converter::new(0)).unwrap(),
        ends_on: None,
    })
    .await
    .unwrap();

    let found = Event::find(event.id).await.unwrap().unwrap();
    assert_eq!(found.starts_on.gregorian(), date(2024, 3, 11));
    assert_eq!(found.starts_on.to_string(), "1445-09-02");
}

#[laravel::test(app = create)]
async fn filters_by_the_column(app: Application) {
    let _ = &app;
    for (name, day) in [("first", 1), ("tenth", 10)] {
        create!(Event {
            name: name.to_owned(),
            starts_on: AsHijri::new(HijriDate::new(1445, 9, day).unwrap(), Converter::default())
                .unwrap(),
            ends_on: None,
        })
        .await
        .unwrap();
    }

    let found = Event::query()
        .filter(Event::starts_on.eq(ramadan()))
        .get()
        .await
        .unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "first");
}

#[laravel::test(app = create)]
async fn serializes_as_the_hijri_date(app: Application) {
    let _ = &app;
    let event = create!(Event {
        name: "Ramadan".to_owned(),
        starts_on: ramadan(),
        ends_on: None,
    })
    .await
    .unwrap();

    let json = serde_json::to_value(&event).unwrap();

    assert_eq!(json["starts_on"], "1445-09-01");
    assert_eq!(json["ends_on"], serde_json::Value::Null);
}
