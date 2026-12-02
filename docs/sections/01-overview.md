:::badges
- Laravel Rust Package {color=blue}
- {release.label} {color=green}
- {package.license} License {color=purple}
- AI Ready {color=violet}
:::

# Hijri

Hijri (Islamic) dates for [Laravel Rust](https://laravel.com/rust) applications. Register one service provider, set the day adjustment, format, language and time zone with `HIJRI_*` environment variables, and print Hijri dates in your MiniJinja views with the `hijri` filter. Forms validate Hijri dates with `HijriDateRule`, models store Hijri dates with the `AsHijri` column, and handlers convert dates with the same settings. The calendar comes from the [Pharaonic Hijri](https://pharaonic.dev/packages/rust/hijri) crate, and the package is the Laravel Rust counterpart of [Laravel Hijri](https://pharaonic.dev/packages/laravel/hijri).

:::success AI Ready
Hijri ships an agent guideline for your `AGENTS.md` and a `hijri-development` skill for `.agents/skills/`, so Claude Code, Cursor, Codex or Amp write correct Hijri filters, rules, model columns and conversions. See [AI Ready](#ai-ready).
:::

:::features
### Template Filter {icon="document"}
`{{ post.created_at|hijri }}` prints a Hijri date in any MiniJinja view.

### Validation Rule {icon="shield-check"}
Accept only `YYYY-MM-DD` Hijri dates that exist in the calendar.

### Environment Configuration {icon="switch"}
Adjustment, format, language and time zone, each with a default.

### Arabic and English Months {icon="translate"}
Month names in Arabic or English, per application or per date.

### AI Ready {icon="bot"}
An agent guideline and a `hijri-development` skill, bundled in the crate.

### Model Columns {icon="database"}
`AsHijri` stores the Gregorian date and reads it back as Hijri.
:::

:::info Quick Tip
Laravel Rust works in UTC. If your users live in Riyadh or Cairo, set `HIJRI_TIMEZONE`, so a post created at 23:30 UTC shows the Hijri date of their day, not of the day in London.
:::
