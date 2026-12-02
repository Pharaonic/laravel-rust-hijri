//! A minimal application with the package registered.

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use pharaonic_laravel_hijri::HijriServiceProvider;

pub(crate) fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(HijriServiceProvider);
        })
}
