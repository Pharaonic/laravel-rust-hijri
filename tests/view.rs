//! The `hijri` filter in a rendered view.

#![cfg(feature = "minijinja")]

mod common;

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;

fn configure() -> ApplicationBuilder {
    common::configure()
        .with_views(|views, _| {
            views.namespace("test", "tests/views");
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/dates/{date}", async |Params(date): Params<String>| {
                    view("test::date", data! { date => date, none => None::<String> })
                });
            });
        })
}

#[laravel::test]
async fn the_filter_uses_the_configuration() {
    let app = configure().create();

    app.get("/dates/2024-03-11")
        .await
        .assert_ok()
        .assert_see("<time datetime=\"2024-03-11\">1 Ramadan 1445</time>|1445/09/01|");
}

#[laravel::test]
async fn timestamps_are_read_in_the_configured_time_zone() {
    let app = configure()
        .with_envs([
            ("HIJRI_TIMEZONE", "Asia/Riyadh"),
            ("HIJRI_FORMAT", "%Y-%m-%d"),
        ])
        .create();

    app.get("/dates/2024-03-10T23:30:00Z")
        .await
        .assert_ok()
        .assert_see(">1445-09-01<");
}

#[laravel::test]
async fn an_invalid_date_is_a_server_error() {
    let app = configure().create();

    app.get("/dates/tomorrow")
        .await
        .assert_internal_server_error();
}
