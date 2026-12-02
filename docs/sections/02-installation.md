## Installation

Add the package with Cargo, then register its service provider.

### Requirements

- Rust 1.99 or newer (the package's `rust-version`, the same as the framework's)
- [Laravel Rust](https://laravel.com/rust) 0.1.4 or later, below 2.0
- MiniJinja views, only for the `hijri` template filter

### Cargo Installation

Applications that render MiniJinja views enable the `minijinja` feature, which adds the template filter:

```bash title="Terminal" no-line-numbers
cargo add pharaonic-laravel-hijri --features minijinja
```

Inertia applications that don't render MiniJinja views leave it out:

```bash title="Terminal" no-line-numbers
cargo add pharaonic-laravel-hijri
```

Add the `database` feature for [model columns](#models):

```bash title="Terminal" no-line-numbers
cargo add pharaonic-laravel-hijri --features minijinja,database
```

Or add the dependency to `Cargo.toml` yourself:

```toml title="Cargo.toml"
[dependencies]
pharaonic-laravel-hijri = { version = "1", features = ["minijinja", "database"] }
```

### Register the Service Provider

Laravel Rust doesn't discover packages automatically. Add the provider in `src/app.rs`:

```rust title="src/app.rs"
use laravel::Application;
use pharaonic_laravel_hijri::HijriServiceProvider;

pub fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(HijriServiceProvider);
        })
}
```

:::success Installation Complete
You're all set! The defaults work without any configuration: English month names, the `-1` day adjustment, and UTC. See [Configuration](#configuration) to change them.
:::
