# Maintaining This Package

This file records package-specific maintainer facts that are safe to keep in the public repository.

## Purpose

The [Laravel Rust](https://laravel.com/rust) integration of [`pharaonic-hijri`](https://github.com/Pharaonic/rust-hijri): a configuration section, a validation rule, a model column and a MiniJinja template filter. It is the Laravel Rust counterpart of `pharaonic/laravel-hijri`. Calendar logic lives in `pharaonic-hijri`, and fixes to it land there first.

## Supported lines

| Line | Status | Rust (MSRV) | Laravel Rust | pharaonic-hijri |
|---|---|---|---|---|
| `1.x` | active | 1.99 | `>=0.3.0, <2.0.0` | `^1.1.0` |

Laravel Rust is in beta. This package opened `1.x` while the framework is `0.x` (owner decision, 2026-12-02), and `1.x` accepts every framework release from `0.3.0` below `2.0.0` (from `0.1.4` until 1.1.0: framework 0.3 renamed `AnyRow` to `Row`, which the `AsHijri` column names), so applications aren't held back by the beta's `0.x` minors. Cargo picks the application's framework version, so CI only proves the newest one: on each framework release, run the gate against it and fix `1.x` without a breaking change; a framework release that forces a break in this package's public API opens the next major line, and `1.x` then caps its range below that framework release in a patch. Re-read the framework's docs and `UPGRADE.md` before each framework update.

## Public API invariants

- The environment variables `HIJRI_ADJUSTMENT` (`-1`), `HIJRI_FORMAT` (`%-d %B %Y`), `HIJRI_LANGUAGE` (`en`) and `HIJRI_TIMEZONE` (`UTC`), with those defaults, are public API. The names match `laravel-hijri`.
- An invalid `HIJRI_LANGUAGE` stops the application when it is created; an invalid `HIJRI_FORMAT` or `HIJRI_TIMEZONE` stops it at boot.
- `HijriDateRule` accepts `YYYY-MM-DD` dates that exist in the calendar, and its message is "The :attribute field must be a valid Hijri date.".
- The `hijri` filter takes an optional format and the `language` and `adjustment` options. It reads a date, a date-time, a timestamp (in `HIJRI_TIMEZONE`) or a zoned date-time (in its own time zone); `none` and undefined values render nothing, and anything else is a template error.
- `AsHijri` (feature `database`) stores the Gregorian date in a `date` column, reads it with the configured `HIJRI_ADJUSTMENT`, and serializes as the Hijri `YYYY-MM-DD`, like the `AsHijri` cast of `laravel-hijri`. Reading it outside an application context, or without the provider, is an error, never a panic.
- Deliberate differences from `laravel-hijri`: formats use `strftime` directives, not ISO tokens; the language comes from the configuration, because Laravel Rust has no application locale; the validation message is English only, replaceable with `.message(...)`; there is no Blade-style component, a `<time>` element with the filter covers it.

## Package-specific constraints

- Runtime dependencies: `laravel-rust` with `default-features = false`, and `pharaonic-hijri`. Date and time types come from `laravel::time`, not a direct `jiff` dependency.
- The `minijinja` feature only enables `laravel-rust/minijinja` and the filter. The `database` feature enables `laravel-rust/database`, `pharaonic-hijri/serde` and `serde_core`, and never a database backend. Both are off by default.
- Laravel Rust's `database` feature doesn't compile without a backend, so `cargo xtask doc` and docs.rs add `laravel-rust/database-sqlite`, and the tests get SQLite from the dev-dependency.
- The `semver` job checks the API without the `database` feature, which needs a backend that `cargo semver-checks` can't enable, so it doesn't cover `AsHijri`. Before every release, build the rustdoc JSON of the latest tag (with its `Cargo.lock`) and of the line with `--features database,minijinja,laravel-rust/database-sqlite`, and compare them with `cargo semver-checks --baseline-rustdoc <old> --current-rustdoc <new>`.
- The model tests run on SQLite by default, and on the database in `HIJRI_TEST_DATABASE_URL` with the matching `laravel-rust/database-*` feature; CI runs them on PostgreSQL and MySQL. They don't build on Windows: Laravel Rust 0.1.4 panics there while booting any SQLite connection under `refresh_database` (it joins its base path to the file name and sqlx can't rebuild `sqlite://D:\…` as a URL). Re-enable them when a framework release fixes it.
- `deny.toml` allows the permissive licenses that Laravel Rust's dependencies use, and the LLVM exception for `winx` only.
- Agent resources: `resources/agents/guidelines.md` (a `## Hijri dates` block for the application's `AGENTS.md`, kept short because it loads in every session) and `resources/agents/skills/hijri-development/SKILL.md` ([agentskills.io](https://agentskills.io) frontmatter, `name` equal to the folder). Both ship in the crate through the `include` list, because applications copy them from the installed crate (the `ai-ready` docs section); Laravel Rust has no package discovery for them. Update them with every public API change, and keep every Rust block compiling.
- No `unsafe`, no global state: the filter captures the configuration when the provider registers.

## Branch notes

`develop` follows `1.x`. Run `cargo xtask check` on stable and `cargo +1.99 test --workspace --all-features` before every release.

## Documentation

https://pharaonic.dev/packages/laravel-rust/hijri (the API reference is on https://docs.rs/pharaonic-laravel-hijri)

Keep this file factual and package-specific. General Pharaonic engineering policy belongs in the private engineering repository, not here.
