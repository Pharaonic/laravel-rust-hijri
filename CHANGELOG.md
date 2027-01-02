# Changelog

All notable changes to this project are documented here.

## 1.1.0 - Unreleased

### Fixed

- The `database` feature compiles with Laravel Rust 0.3 and later, which renamed `AnyRow` to `Row`.

### Compatibility

- Requires Laravel Rust 0.3.0 or later, below 2.0. Applications on 0.1 or 0.2 stay on `pharaonic-laravel-hijri` `=1.0.0`.

## 1.0.0 - 2026-12-02

### Added

- Initial release for Laravel Rust 0.1.4 up to, but not including, 2.0: `HijriServiceProvider`, the `HijriConfig` section (`HIJRI_ADJUSTMENT`, `HIJRI_FORMAT`, `HIJRI_LANGUAGE`, `HIJRI_TIMEZONE`), the `HijriDateRule` validation rule, and re-exports of `HijriDate`, `Converter`, `Language` and `Error` from `pharaonic-hijri`.
- Optional `minijinja` feature: the `hijri` template filter, such as `{{ post.created_at|hijri }}`.
- Optional `database` feature: the `AsHijri` model column, which stores the Gregorian date in a `date` column and reads it as a Hijri date with `HIJRI_ADJUSTMENT`.
- Agent resources in the crate: `resources/agents/guidelines.md` for the application's `AGENTS.md` and the `hijri-development` skill for `.agents/skills/`.
