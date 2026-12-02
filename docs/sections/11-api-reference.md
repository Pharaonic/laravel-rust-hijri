## API Reference

Everything below is exported from the crate root, `pharaonic_laravel_hijri`. The full reference is on [docs.rs](https://docs.rs/pharaonic-laravel-hijri).

### HijriServiceProvider

| Item | Description |
| --- | --- |
| `HijriServiceProvider` | Unit struct implementing `laravel::foundation::ServiceProvider`. Register it with `providers.add(HijriServiceProvider)` |
| `config()` | Loads `HijriConfig` from the environment |
| `register()` | With `minijinja`, registers the `hijri` filter |
| `boot()` | Fails startup when `HIJRI_FORMAT` or `HIJRI_TIMEZONE` is invalid |

### HijriConfig

A `#[non_exhaustive]` configuration section (`Debug`, `Clone`, `Default`). Read it with `Section<HijriConfig>` or `config().section::<HijriConfig>()`, and change it with `section_mut::<HijriConfig>()`.

| Field / Method | Type | Description |
| --- | --- | --- |
| `adjustment` | `i32` | `HIJRI_ADJUSTMENT`, default `-1` |
| `format` | `String` | `HIJRI_FORMAT`, default `%-d %B %Y` |
| `language` | `Language` | `HIJRI_LANGUAGE`, default `Language::English` |
| `timezone` | `String` | `HIJRI_TIMEZONE`, default `UTC` |
| `converter(&self)` | `Converter` | A converter with the configured adjustment |

### HijriDateRule

| Item | Description |
| --- | --- |
| `HijriDateRule` | Unit struct implementing `laravel::validation::ValidationRule`. Accepts `YYYY-MM-DD` Hijri dates that exist; message "The :attribute field must be a valid Hijri date." |

### hijri Filter

| Usage | Description |
| --- | --- |
| `value\|hijri` | Formats with `HIJRI_FORMAT`, `HIJRI_LANGUAGE` and `HIJRI_ADJUSTMENT` |
| `value\|hijri("%Y/%m/%d")` | Another format |
| `value\|hijri(language="ar")` | Another language: `ar`, `en`, `arabic`, `english` |
| `value\|hijri(adjustment=0)` | Another adjustment |

### AsHijri

With the `database` feature. A `Copy` value (`Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, `Display`, `Serialize`) for a `date` column.

| Method | Description | Returns |
| --- | --- | --- |
| `AsHijri::new(hijri, converter)` | From a Hijri date; finds the Gregorian date with the converter | `Result<AsHijri, Error>` |
| `AsHijri::from_gregorian(date, converter)` | From a Gregorian date (`impl Into<civil::Date>`) | `Result<AsHijri, Error>` |
| `hijri(self)` | The Hijri date | `HijriDate` |
| `gregorian(self)` | The stored Gregorian date | `civil::Date` |
| `to_string()` | The Hijri date as `YYYY-MM-DD` | `String` |

`AsHijri` converts into `HijriDate` and `civil::Date` with `From`. Rows decode with the configured `HIJRI_ADJUSTMENT`, and JSON serializes the Hijri `YYYY-MM-DD`.

### Re-exports from Pharaonic Hijri

| Type | Description |
| --- | --- |
| `HijriDate` | A Hijri date: conversion, date math, `strftime`, parsing |
| `Converter` | Converts between calendars with an adjustment |
| `Language` | `Arabic` or `English`; parses from `ar`/`en` |
| `Error` | `InvalidDate`, `OutOfRange`, `Parse`, `UnknownDirective`, `UnknownLanguage` |

Their methods are documented in the [Pharaonic Hijri API reference](https://pharaonic.dev/packages/rust/hijri).
