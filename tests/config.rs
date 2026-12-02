//! The configuration section and the startup checks.

mod common;

use laravel::foundation::StartupError;
use laravel::testing::prelude::*;
use pharaonic_laravel_hijri::{HijriConfig, Language};

fn create() -> Application {
    common::configure().create()
}

#[laravel::test(app = create)]
async fn defaults_follow_laravel_hijri(app: Application) {
    let config = app.config().section::<HijriConfig>();

    assert_eq!(config.adjustment, -1);
    assert_eq!(config.format, "%-d %B %Y");
    assert_eq!(config.language, Language::English);
    assert_eq!(config.timezone, "UTC");
    app.boot().await.unwrap();
}

#[laravel::test]
async fn the_environment_sets_every_field() {
    let app = common::configure()
        .with_envs([
            ("HIJRI_ADJUSTMENT", "0"),
            ("HIJRI_FORMAT", "%Y/%m/%d"),
            ("HIJRI_LANGUAGE", "AR"),
            ("HIJRI_TIMEZONE", "Asia/Riyadh"),
        ])
        .create();
    let config = app.config().section::<HijriConfig>();

    assert_eq!(config.adjustment, 0);
    assert_eq!(config.format, "%Y/%m/%d");
    assert_eq!(config.language, Language::Arabic);
    assert_eq!(config.timezone, "Asia/Riyadh");
    app.boot().await.unwrap();
}

#[laravel::test]
async fn the_application_overrides_the_package() {
    let app = common::configure()
        .with_env("HIJRI_LANGUAGE", "en")
        .with_config(|config, _| {
            config.section_mut::<HijriConfig>().language = Language::Arabic;
        })
        .create();

    assert_eq!(
        app.config().section::<HijriConfig>().language,
        Language::Arabic
    );
    app.boot().await.unwrap();
}

#[test]
fn an_unknown_language_stops_startup() {
    let Err(error) = common::configure()
        .with_env("HIJRI_LANGUAGE", "fr")
        .try_create()
    else {
        panic!("HIJRI_LANGUAGE=fr is rejected");
    };

    assert!(matches!(error, StartupError::Env(_)), "{error}");
    assert!(error.to_string().contains("HIJRI_LANGUAGE"), "{error}");
}

#[laravel::test]
async fn an_invalid_format_stops_boot() {
    let app = common::configure()
        .with_env("HIJRI_FORMAT", "%A %Y")
        .create();
    let error = app.boot().await.unwrap_err().to_string();

    assert!(error.contains("HIJRI_FORMAT `%A %Y` is invalid"), "{error}");
}

#[laravel::test]
async fn an_invalid_time_zone_stops_boot() {
    let app = common::configure()
        .with_env("HIJRI_TIMEZONE", "Mars/Olympus")
        .create();
    let error = app.boot().await.unwrap_err().to_string();

    assert!(
        error.contains("HIJRI_TIMEZONE `Mars/Olympus` is invalid"),
        "{error}"
    );
}

#[laravel::test(app = create)]
async fn the_converter_applies_the_adjustment(app: Application) {
    let config = app.config().section::<HijriConfig>();
    let date = laravel::time::civil::date(2024, 3, 11);

    app.boot().await.unwrap();

    assert_eq!(
        config.converter().to_hijri(date).unwrap().to_string(),
        "1445-09-01"
    );
}
