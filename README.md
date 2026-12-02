<p align="center"><a href="https://pharaonic.dev/packages/laravel-rust/hijri" target="_blank"><img src="https://raw.githubusercontent.com/Pharaonic/laravel-rust-hijri/develop/docs/cover.webp"></a></p>

<p align="center">
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-1.99%2B-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust Version"></a>
  <a href="https://laravel.com/rust"><img src="https://img.shields.io/badge/Laravel%20Rust-0.1.4%20%E2%80%93%201.x-F05340?style=flat-square&logo=laravel&logoColor=white" alt="Laravel Rust Version"></a>
  <a href="https://pharaonic.dev/packages/laravel-rust/hijri#ai-ready" target="_blank"><img src="https://img.shields.io/static/v1?label=AI%20Ready&message=Agent%20Skills&color=8B5CF6&style=flat-square" alt="AI Ready: Agent Skills"></a>
  <a href="LICENSE"><img src="https://img.shields.io/crates/l/pharaonic-laravel-hijri?style=flat-square&color=brightgreen" alt="License"></a>
  <a href="https://github.com/Pharaonic/laravel-rust-hijri/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/Pharaonic/laravel-rust-hijri/build.yml?branch=develop&style=flat-square&label=build" alt="Build"></a>
  <br>
  <a href="https://crates.io/crates/pharaonic-laravel-hijri"><img src="https://img.shields.io/crates/v/pharaonic-laravel-hijri?style=flat-square&label=crates.io&color=DEA584" alt="Crates.io Version"></a>
  <a href="https://crates.io/crates/pharaonic-laravel-hijri"><img src="https://img.shields.io/crates/d/pharaonic-laravel-hijri?style=flat-square&label=downloads&color=007EC6" alt="Downloads"></a>
  <a href="https://docs.rs/pharaonic-laravel-hijri"><img src="https://img.shields.io/docsrs/pharaonic-laravel-hijri?style=flat-square&label=docs.rs" alt="Documentation"></a>
</p>

<h3 align="center">Hijri (Islamic) dates for Laravel Rust, powered by Pharaonic Hijri.</h3>
<br>

## Installation

```bash
cargo add pharaonic-laravel-hijri --features minijinja
```

Leave out `minijinja` if your application doesn't render MiniJinja views. Then register the provider in `src/app.rs`:

```rust
use laravel::Application;
use pharaonic_laravel_hijri::HijriServiceProvider;

pub fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(HijriServiceProvider);
    })
}
```

## Usage

```dotenv
HIJRI_ADJUSTMENT=-1
HIJRI_LANGUAGE=ar
HIJRI_TIMEZONE=Asia/Riyadh
```

```html
<time datetime="{{ post.created_at }}">{{ post.created_at|hijri }}</time>
```

```rust
use pharaonic_laravel_hijri::HijriDateRule;

#[laravel::input]
#[validate(anyone)]
pub struct StoreEvent {
    #[validate(required, HijriDateRule)]
    starts_on: String,
}
```

## Documentation

Full documentation: [Laravel Rust Hijri Documentation](https://pharaonic.dev/packages/laravel-rust/hijri), and the API reference on [docs.rs](https://docs.rs/pharaonic-laravel-hijri).

## Support & Security

See [SUPPORT.md](SUPPORT.md) and [SECURITY.md](SECURITY.md). Contributions are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT. See [LICENSE](LICENSE).
