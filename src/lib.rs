//! Hijri (Islamic) dates for [Laravel Rust](https://laravel.com/rust): a
//! configured day adjustment, format, language and time zone, a validation
//! rule, and a `hijri` template filter.
//!
//! This is the Laravel Rust counterpart of
//! [`laravel-hijri`](https://github.com/Pharaonic/laravel-hijri). The calendar
//! itself comes from [`pharaonic-hijri`](https://docs.rs/pharaonic-hijri), whose
//! main types are re-exported here.
//!
//! Register the provider in your application's `src/app.rs`:
//!
//! ```
//! use laravel::Application;
//!
//! # let _ =
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(pharaonic_laravel_hijri::HijriServiceProvider);
//!     })
//! # ;
//! ```
//!
//! Then convert dates with the configured adjustment:
//!
//! ```
//! use laravel::config::Section;
//! use laravel::time::civil::date;
//! use pharaonic_laravel_hijri::HijriConfig;
//!
//! async fn ramadan(config: Section<HijriConfig>) -> laravel::Result<String> {
//!     let hijri = config.converter().to_hijri(date(2024, 3, 11))?;
//!
//!     Ok(hijri.strftime(&config.format, config.language)?)
//! }
//! ```
//!
//! # Features
//!
//! - `database`: [`AsHijri`], a model column that holds a Hijri date. Off by
//!   default.
//! - `minijinja`: registers the `hijri` filter for `MiniJinja` views, such as
//!   `{{ post.created_at|hijri }}`. Off by default.

mod config;
#[cfg(feature = "database")]
mod model;
mod provider;
mod validation;
#[cfg(feature = "minijinja")]
mod view;

pub use config::HijriConfig;
#[cfg(feature = "database")]
pub use model::AsHijri;
pub use pharaonic_hijri::{Converter, Error, HijriDate, Language};
pub use provider::HijriServiceProvider;
pub use validation::HijriDateRule;
