## Dates in Your Code

The package re-exports the Pharaonic Hijri types, `HijriDate`, `Converter`, `Language` and `Error`, so you don't need a second dependency to work with Hijri dates in handlers, jobs and commands.

### Reading the Configuration

Take the configuration as a `Section<HijriConfig>` argument in a handler, or read it with `laravel::config().section::<HijriConfig>()` anywhere else, such as in a job or a command. `converter()` returns a `Converter` with the configured adjustment:

```rust title="src/support/calendar.rs"
use laravel::time::civil::Date;
use pharaonic_laravel_hijri::{Error, HijriConfig};

pub fn hijri_label(date: Date) -> Result<String, Error> {
    let config = laravel::config();
    let hijri = config.section::<HijriConfig>();
    let hijri_date = hijri.converter().to_hijri(date)?;

    hijri_date.strftime(&hijri.format, hijri.language)
}
```

`HijriDate::from_gregorian()` always uses the default adjustment of `-1`. Use the configured converter when `HIJRI_ADJUSTMENT` matters.

### Timestamps

A `Timestamp`, such as a model's `created_at`, is an instant without a date. Read it in your time zone first, then convert the date:

```rust title="src/http/controllers/posts.rs"
use laravel::time::Timestamp;
use laravel::time::tz::TimeZone;
use pharaonic_laravel_hijri::{HijriConfig, HijriDate};

pub fn published_on(config: &HijriConfig, created_at: Timestamp) -> laravel::Result<HijriDate> {
    let time_zone = TimeZone::get(&config.timezone)?;
    let date = created_at.to_zoned_datetime(time_zone).date();

    Ok(config.converter().to_hijri(date)?)
}
```

### Errors

The Pharaonic Hijri `Error` converts into `laravel::Error`, so `?` works in handlers. Its variants are `InvalidDate`, `OutOfRange`, `Parse`, `UnknownDirective` and `UnknownLanguage`; see the [Pharaonic Hijri docs](https://pharaonic.dev/packages/rust/hijri) for when each happens, and for Hijri date math and formatting.
