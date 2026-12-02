## Cargo Features

| Feature | Default | Enables |
| --- | --- | --- |
| `database` | off | The [`AsHijri`](#models) model column, and the framework's `database` feature |
| `minijinja` | off | The `hijri` template filter, and the framework's `minijinja` feature |

Without features, the package still registers its configuration, checks it at startup, and provides `HijriDateRule` and the re-exported types. Turn on the features your application uses:

```toml title="Cargo.toml"
[dependencies]
pharaonic-laravel-hijri = { version = "1", features = ["database", "minijinja"] }
```

The package itself depends on Laravel Rust with its default features off, so it never adds Inertia or MiniJinja to your application unless you ask for them. `database` doesn't pick a database either: your application's `database-postgres`, `database-mysql` or `database-sqlite` feature does.
