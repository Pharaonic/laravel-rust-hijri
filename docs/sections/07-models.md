## Models

With the `database` feature, `AsHijri` is a model column that holds a Hijri date, the counterpart of Laravel Hijri's `AsHijri` cast. The database keeps the Gregorian date in a `date` column, so other applications and reports still read a normal date, and your model reads it back as a Hijri date.

```toml title="Cargo.toml"
[dependencies]
pharaonic-laravel-hijri = { version = "1", features = ["database"] }
```

### Declaring the Column

Create a `date` column in the migration:

```rust title="database/migrations/2026_12_02_000000_create_events_table.rs"
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("events", |table| {
            table.id();
            table.string("name");
            table.date("starts_on");
            table.date("ends_on").nullable();
        })
        .await
}
```

Then declare the field as `AsHijri`, or `Option<AsHijri>` for a nullable column:

```rust title="src/models/event.rs"
use laravel::model::model;
use pharaonic_laravel_hijri::AsHijri;

#[model]
pub struct Event {
    pub id: i64,
    pub name: String,
    pub starts_on: AsHijri,
    pub ends_on: Option<AsHijri>,
}
```

### Creating Rows

Build the value from a Hijri date with `AsHijri::new`, or from a Gregorian date with `AsHijri::from_gregorian`. Both take a converter; pass the configured one so the stored date follows `HIJRI_ADJUSTMENT`:

```rust title="src/http/controllers/events.rs"
use laravel::config::Section;
use laravel::model::{create, model};
use pharaonic_laravel_hijri::{AsHijri, HijriConfig, HijriDate};

#[model]
pub struct Event {
    pub id: i64,
    pub name: String,
    pub starts_on: AsHijri,
    pub ends_on: Option<AsHijri>,
}

pub async fn store(hijri: Section<HijriConfig>) -> laravel::Result<String> {
    let starts_on = AsHijri::new(HijriDate::new(1445, 9, 1)?, hijri.converter())?;

    let event = create!(Event {
        name: "Ramadan".to_owned(),
        starts_on,
        ends_on: None,
    })
    .await?;

    Ok(format!("Stored {}", event.starts_on.gregorian())) // "Stored 2024-03-11"
}
```

### Reading Rows

Reading a row converts the stored Gregorian date with the configured `HIJRI_ADJUSTMENT`. `hijri()` returns the `HijriDate` and `gregorian()` the stored date:

```rust title="src/http/controllers/events.rs"
use laravel::model::model;
use pharaonic_laravel_hijri::{AsHijri, Language};

#[model]
pub struct Event {
    pub id: i64,
    pub name: String,
    pub starts_on: AsHijri,
    pub ends_on: Option<AsHijri>,
}

pub async fn show(id: i64) -> laravel::Result<String> {
    let event = Event::find_or_fail(id).await?;

    assert_eq!(event.starts_on.to_string(), "1445-09-01");

    Ok(event.starts_on.hijri().strftime("%-d %B %Y", Language::English)?) // "1 Ramadan 1445"
}
```

Changing `HIJRI_ADJUSTMENT` later changes how stored rows read, never the stored dates, as with the Laravel (PHP) package.

### Filtering

Compare the column with an `AsHijri` value; the query compares the Gregorian dates:

```rust title="src/http/controllers/events.rs"
use laravel::model::model;
use pharaonic_laravel_hijri::{AsHijri, Converter, HijriDate};

#[model]
pub struct Event {
    pub id: i64,
    pub name: String,
    pub starts_on: AsHijri,
    pub ends_on: Option<AsHijri>,
}

pub async fn first_of_ramadan() -> laravel::Result<Vec<Event>> {
    let day = AsHijri::new(HijriDate::new(1445, 9, 1)?, Converter::default())?;

    Ok(Event::query().filter(Event::starts_on.eq(day)).get().await?)
}
```

### JSON and Inertia

In JSON and Inertia responses, the column is its Hijri date as `YYYY-MM-DD`, such as `"starts_on": "1445-09-01"`, the same as the `AsHijri` cast. A `None` column is `null`.

:::info Forms
Validated input fields can't be `AsHijri`. Validate the field as a `String` with [`HijriDateRule`](#validation), parse it into a `HijriDate`, then build the column with `AsHijri::new`.
:::

:::warning Inside the Application
Reading an `AsHijri` column needs the application's configuration, which every query inside a handler, job or command has. Reading one elsewhere, such as in a task started with `tokio::spawn`, returns an error. Use `laravel::task::spawn` instead.
:::
