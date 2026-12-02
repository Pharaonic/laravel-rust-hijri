## Troubleshooting

### A view fails because the hijri filter is unknown

The filter is behind the `minijinja` feature. Enable it in `Cargo.toml` (`features = ["minijinja"]`) and make sure `HijriServiceProvider` is registered in `src/app.rs`.

### The application doesn't start: "HIJRI_FORMAT ... is invalid"

The format has a directive Pharaonic Hijri doesn't support, often a weekday (`%A`, `%a`) or a time (`%H`). See [Formats](#configuration) for the supported directives, and format the weekday from the Gregorian date instead.

### The application doesn't start: "HIJRI_TIMEZONE ... is invalid"

Use an IANA time zone name, such as `Asia/Riyadh`, `Africa/Cairo` or `UTC`. Abbreviations such as `AST` aren't time zone names.

### The application doesn't start because of HIJRI_LANGUAGE

`HIJRI_LANGUAGE` accepts `ar`, `en`, `arabic` or `english`, in any case. Locale tags such as `ar-SA` aren't accepted.

### Dates are one day off

Either the adjustment doesn't match your local calendar, or a timestamp is read in UTC. Set `HIJRI_ADJUSTMENT` (`0` for the tabular calendar, `-1` by default) and `HIJRI_TIMEZONE` to your users' time zone.

### "hijri expects a date, a date-time or a timestamp"

The filter received text that isn't one of the shapes in [Template Filter](#template-filter), such as `11/03/2024`, or an empty string. Pass the model's date or timestamp field itself, or use `none` for a missing date.

### A number fails with "must be a string"

Validated fields check their type before their rules. Declare the Hijri date field as `String`, and send it as text.

### "AsHijri needs pharaonic_laravel_hijri::HijriServiceProvider to be registered"

Reading an `AsHijri` column uses the package's configuration. Register `HijriServiceProvider` in `src/app.rs`.

### "AsHijri can only be read inside the application"

The query ran outside the application, such as in a task started with `tokio::spawn`. Start the task with `laravel::task::spawn`, which keeps the application's context.

### The database build fails with "non-exhaustive patterns" errors

Laravel Rust's `database` feature needs a database backend. Enable `database-postgres`, `database-mysql` or `database-sqlite` on `laravel-rust` in your application's `Cargo.toml`.
