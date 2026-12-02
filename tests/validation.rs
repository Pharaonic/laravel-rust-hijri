//! `HijriDateRule` in a validated request.

mod common;

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use pharaonic_laravel_hijri::HijriDateRule;

#[laravel::input]
#[validate(anyone)]
struct StoreEvent {
    #[validate(required, HijriDateRule)]
    starts_on: String,
    #[validate(HijriDateRule.message("Enter the end as YYYY-MM-DD."))]
    ends_on: Option<String>,
}

fn configure() -> ApplicationBuilder {
    common::configure().with_routing(|routing, _| {
        routing.api(|route| {
            route.post("/events", async |Valid(event): Valid<StoreEvent>| {
                Json(json!({ "starts_on": event.starts_on, "ends_on": event.ends_on }))
            });
        });
    })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn valid_hijri_dates_pass(app: Application) {
    app.post("/api/events")
        .json(json!({ "starts_on": "1445-9-1", "ends_on": "1445-09-30" }))
        .await
        .assert_ok()
        .assert_valid(&[]);
}

#[laravel::test(app = create)]
async fn a_missing_optional_field_is_skipped(app: Application) {
    app.post("/api/events")
        .json(json!({ "starts_on": "1445-09-01" }))
        .await
        .assert_ok();
}

#[laravel::test(app = create)]
async fn invalid_dates_fail_with_the_message(app: Application) {
    for starts_on in [
        json!("1445-02-30"),
        json!("01/09/1445"),
        json!("1445-13-01"),
    ] {
        app.post("/api/events")
            .json(json!({ "starts_on": starts_on }))
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[(
                "starts_on",
                "The starts on field must be a valid Hijri date.",
            )]);
    }
}

#[laravel::test(app = create)]
async fn the_message_can_be_replaced(app: Application) {
    app.post("/api/events")
        .json(json!({ "starts_on": "1445-09-01", "ends_on": "tomorrow" }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("ends_on", "Enter the end as YYYY-MM-DD.")])
        .assert_valid(&["starts_on"]);
}

#[laravel::test(app = create)]
async fn requests_do_not_share_state(app: Application) {
    app.post("/api/events")
        .json(json!({ "starts_on": "nope" }))
        .await
        .assert_unprocessable();
    app.post("/api/events")
        .json(json!({ "starts_on": "1445-09-01" }))
        .await
        .assert_ok();
    app.post("/api/events")
        .json(json!({ "starts_on": "1445-02-30" }))
        .await
        .assert_unprocessable();
}
