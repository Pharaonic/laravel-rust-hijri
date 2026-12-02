## Hijri dates (pharaonic-laravel-hijri)

This application uses `pharaonic-laravel-hijri` for Hijri (Islamic) dates. Use it instead of writing calendar conversions by hand, and load the `hijri-development` skill for details.

- `HijriServiceProvider` is registered in `src/app.rs`; settings come from `HIJRI_ADJUSTMENT` (default `-1`), `HIJRI_FORMAT` (`%-d %B %Y`, strftime directives), `HIJRI_LANGUAGE` (`ar` or `en`) and `HIJRI_TIMEZONE` (`UTC`). Read them with `Section<HijriConfig>`.
- Convert with the configured adjustment through `config.converter()`, not `HijriDate::from_gregorian()`, which always uses `-1`.
- Views (feature `minijinja`): `{{ post.created_at|hijri }}`, with an optional format and `language=` / `adjustment=` options.
- Forms: validate a `String` field with `#[validate(required, HijriDateRule)]`, then `field.parse::<HijriDate>()?` in the handler.
- Models (feature `database`): a `date` column declared as `AsHijri` (or `Option<AsHijri>`) stores the Gregorian date and reads a Hijri date; build values with `AsHijri::new(hijri, config.converter())?`.

```rust
use laravel::config::Section;
use laravel::time::civil::date;
use pharaonic_laravel_hijri::HijriConfig;

pub async fn ramadan(hijri: Section<HijriConfig>) -> laravel::Result<String> {
    let day = hijri.converter().to_hijri(date(2024, 3, 11))?; // 1445-09-01

    Ok(day.strftime(&hijri.format, hijri.language)?) // "1 Ramadan 1445"
}
```
