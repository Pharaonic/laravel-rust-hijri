## Configuration

The package reads four environment variables into its `HijriConfig` section. Each has a default, so you only set the ones you want to change.

| Variable | Field | Default | Description |
| --- | --- | --- | --- |
| `HIJRI_ADJUSTMENT` | `adjustment` | `-1` | Days added to every conversion from a Gregorian date, to follow local moon sighting |
| `HIJRI_FORMAT` | `format` | `%-d %B %Y` | The default format of the `hijri` filter |
| `HIJRI_LANGUAGE` | `language` | `en` | Month names: `ar` or `en` (also `arabic` or `english`, in any case) |
| `HIJRI_TIMEZONE` | `timezone` | `UTC` | The time zone a timestamp is read in before it becomes a date |

For an Arabic site in Saudi Arabia, your `.env` might read:

```dotenv title=".env"
HIJRI_ADJUSTMENT=0
HIJRI_LANGUAGE=ar
HIJRI_TIMEZONE=Asia/Riyadh
```

### The Day Adjustment

The calendar is tabular: it computes months instead of following moon sighting, so it can be a day or two off your local calendar. `HIJRI_ADJUSTMENT` shifts every conversion from a Gregorian date by whole days. The default `-1` matches the Laravel (PHP) package and Pharaonic Hijri; `0` uses the tabular calendar as it is.

### Formats

`HIJRI_FORMAT` uses the `strftime` directives of Pharaonic Hijri:

| Directive | Output |
| --- | --- |
| `%Y` | year, at least four digits: `1445` |
| `%y` | last two digits of the year: `45` |
| `%m` / `%-m` | month: `09` / `9` |
| `%d` / `%-d` / `%e` | day: `05` / `5` / ` 5` |
| `%j` | day of the year, three digits: `247` |
| `%B` | month name in the language: `Ramadan` |
| `%%` | a literal `%` |

Weekday directives such as `%A` aren't supported, because the weekday belongs to the Gregorian date.

### Changing Settings in Code

Package settings load before your application's, so you may change any field in `src/app.rs`:

```rust title="src/app.rs"
use laravel::Application;
use pharaonic_laravel_hijri::{HijriConfig, HijriServiceProvider, Language};

pub fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(HijriServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<HijriConfig>().language = Language::Arabic;
        })
}
```

:::warning Checked at Startup
An unknown `HIJRI_LANGUAGE` stops the application when it's created. An unsupported directive in `HIJRI_FORMAT` or an unknown `HIJRI_TIMEZONE` stops it at boot, with a message that names the variable, before it serves a request.
:::
