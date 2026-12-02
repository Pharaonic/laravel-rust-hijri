---
name: hijri-development
description: Hijri (Islamic) dates in a Laravel Rust application with pharaonic-laravel-hijri - the HIJRI_* settings, the hijri MiniJinja filter, the HijriDateRule validation rule, the AsHijri model column, and converting dates in Rust. Use when showing, validating, storing or calculating Hijri dates, or when changing the Hijri adjustment, language, format or time zone.
---

# Hijri Development

## When to use this skill

Use this skill when the application shows a Hijri date in a view, accepts one in a form, stores one in a model, converts between the Hijri and Gregorian calendars, or changes how Hijri dates are adjusted, formatted or named.

## Setup

The crate is `pharaonic-laravel-hijri`, imported as `pharaonic_laravel_hijri`. Its optional features are off by default:

- `minijinja`: the `hijri` template filter.
- `database`: the `AsHijri` model column. It doesn't pick a database backend; the application's `laravel-rust` features do.

The provider must be registered in `src/app.rs`, because Laravel Rust doesn't discover packages:

```rust
use laravel::Application;
use pharaonic_laravel_hijri::HijriServiceProvider;

pub fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(HijriServiceProvider);
    })
}
```

## Configuration

| Variable | `HijriConfig` field | Default | Notes |
| --- | --- | --- | --- |
| `HIJRI_ADJUSTMENT` | `adjustment: i32` | `-1` | Days added to every conversion from a Gregorian date; `0` is the tabular calendar |
| `HIJRI_FORMAT` | `format: String` | `%-d %B %Y` | strftime directives: `%Y %y %m %-m %d %-d %e %j %B %%`; no weekday or time directives |
| `HIJRI_LANGUAGE` | `language: Language` | `en` | `ar`, `en`, `arabic`, `english`, any case |
| `HIJRI_TIMEZONE` | `timezone: String` | `UTC` | IANA name, such as `Asia/Riyadh`; used to read timestamps |

An unknown language stops the application when it's created; an invalid format or time zone stops it at boot. Change a field in code with `config.section_mut::<HijriConfig>()` inside `with_config`.

Read the settings with a `Section<HijriConfig>` handler argument, or `laravel::config().section::<HijriConfig>()` (bind the `Arc` to a variable first) in jobs and commands.

## Converting dates in Rust

The crate re-exports `HijriDate`, `Converter`, `Language` and `Error` from `pharaonic-hijri`.

```rust
use laravel::config::Section;
use laravel::time::civil::date;
use pharaonic_laravel_hijri::{HijriConfig, HijriDate};

pub async fn example(hijri: Section<HijriConfig>) -> laravel::Result<String> {
    let converter = hijri.converter(); // the configured HIJRI_ADJUSTMENT

    let ramadan = converter.to_hijri(date(2024, 3, 11))?; // 1445-09-01
    let shawwal = ramadan.checked_add_months(1)?; // 1445-10-01
    let gregorian = converter.to_gregorian(HijriDate::new(1445, 10, 1)?)?; // 2024-04-10

    Ok(format!("{} -> {gregorian}", shawwal.strftime(&hijri.format, hijri.language)?))
}
```

- `HijriDate::new(year, month, day)`, `"1445-09-01".parse::<HijriDate>()`, `year()`, `month()`, `day()`, `month_name(language)`, `strftime(format, language)`, `checked_add_days/months/years`, `days_until/months_until/years_until`, `to_gregorian()`.
- A `Timestamp` has no date: `created_at.to_zoned_datetime(TimeZone::get(&config.timezone)?).date()` first, then convert.
- `pharaonic_hijri::Error` converts into `laravel::Error`, so `?` works in handlers.

## Views

With `minijinja`:

```html
<time datetime="{{ post.created_at }}">{{ post.created_at|hijri }}</time>
{{ event.starts_on|hijri("%Y/%m/%d") }}
{{ event.starts_on|hijri(language="ar") }}
{{ event.starts_on|hijri("%-d %B", adjustment=0) }}
```

The filter reads a `civil::Date`, `civil::DateTime`, `Timestamp` (in `HIJRI_TIMEZONE`) or `ZonedDateTime` value. `none` and undefined values render nothing; anything else, such as `11/03/2024`, is a template error. Hijri strings are read as Gregorian dates, so pass Gregorian values.

## Validation

```rust
use laravel::prelude::*;
use pharaonic_laravel_hijri::{HijriDate, HijriDateRule};

#[laravel::input]
#[validate(anyone)]
pub struct StoreEvent {
    #[validate(required, HijriDateRule)]
    pub starts_on: String,
}

pub async fn store(Valid(event): Valid<StoreEvent>) -> laravel::Result<String> {
    let starts_on: HijriDate = event.starts_on.parse()?;

    Ok(starts_on.to_gregorian()?.to_string())
}
```

The rule accepts `YYYY-MM-DD` dates that exist (`1445-9-1` too), skips missing or blank fields unless `required`, and fails with "The :attribute field must be a valid Hijri date." Replace it with `HijriDateRule.message("...")`. Validated fields can't be `HijriDate` or `AsHijri`; use `String`.

## Models

With `database`, declare a `date` column as `AsHijri`:

```rust
use laravel::model::{create, model};
use pharaonic_laravel_hijri::{AsHijri, Converter, HijriDate};

#[model]
pub struct Event {
    pub id: i64,
    pub starts_on: AsHijri,
    pub ends_on: Option<AsHijri>,
}

pub async fn store(converter: Converter) -> laravel::Result<Event> {
    let starts_on = AsHijri::new(HijriDate::new(1445, 9, 1)?, converter)?;

    Ok(create!(Event { starts_on, ends_on: None }).await?)
}
```

- The database stores the Gregorian date; reading converts it with `HIJRI_ADJUSTMENT`.
- `hijri()` and `gregorian()` return the two dates; `to_string()` and JSON give the Hijri `YYYY-MM-DD`.
- Filter with `Event::starts_on.eq(as_hijri_value)`.
- Build values with `AsHijri::new(hijri, converter)` or `AsHijri::from_gregorian(date, converter)`, passing `config.converter()`.

## Pitfalls

- `HijriDate::from_gregorian()` ignores `HIJRI_ADJUSTMENT`; use `config.converter()`.
- Converting a `Timestamp` in UTC gives the wrong day near midnight for users elsewhere; set `HIJRI_TIMEZONE`.
- Without the `minijinja` feature there is no `hijri` filter; without `database` there is no `AsHijri`.
- Reading an `AsHijri` column outside the application (such as in `tokio::spawn`) is an error; use `laravel::task::spawn`.
- Weekday directives (`%A`) are not supported; format the weekday from the Gregorian date.
- The validation message is English only; Laravel Rust has no translations yet.

## Testing

- Set settings per test with `.with_env("HIJRI_ADJUSTMENT", "0")` on the test `ApplicationBuilder`.
- Assert rendered views with `app.get(...).await.assert_see("1 Ramadan 1445")`.
- Assert validation with `.assert_unprocessable().assert_invalid_messages(&[("starts_on", "valid Hijri date")])`.
- Known values: Gregorian `2024-03-11` is `1445-09-01` with the default `-1`, and `1445-09-02` with `0`; `2024-04-10` is `1445-10-01`.
