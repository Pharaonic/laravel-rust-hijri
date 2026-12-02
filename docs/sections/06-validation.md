## Validation

`HijriDateRule` accepts a Hijri date in the `YYYY-MM-DD` format that exists in the calendar, such as `1445-09-01` or `1445-9-1`. Put it on a `String` field of a validated struct:

```rust title="src/http/requests.rs"
use pharaonic_laravel_hijri::HijriDateRule;

#[laravel::input]
#[validate(anyone)]
pub struct StoreEvent {
    #[validate(required, HijriDateRule)]
    pub starts_on: String,
    #[validate(HijriDateRule)]
    pub ends_on: Option<String>,
}
```

It rejects `1445-02-30` (Safar 1445 has 29 days), `1445-13-01` and `01/09/1445`. Like most rules, it skips a missing or blank field, so add `required` when the date must be there.

### Reading the Date

The handler receives the validated text. Parse it into a `HijriDate`; the rule already checked it, so parsing succeeds:

```rust title="src/http/controllers/events.rs"
use laravel::prelude::*;
use pharaonic_laravel_hijri::{HijriDate, HijriDateRule};

#[laravel::input]
#[validate(anyone)]
pub struct StoreEvent {
    #[validate(required, HijriDateRule)]
    pub starts_on: String,
}

pub async fn store(Valid(event): Valid<StoreEvent>) -> laravel::Result<String> {
    let starts_on: HijriDate = event.starts_on.parse()?;
    let gregorian = starts_on.to_gregorian()?;

    Ok(format!("The event starts on {gregorian}"))
}
```

### The Message

A failed check reads "The starts on field must be a valid Hijri date." Replace it for one field with `.message(...)`, which may use the `:attribute` placeholder:

```rust title="src/http/requests.rs"
use pharaonic_laravel_hijri::HijriDateRule;

#[laravel::input]
#[validate(anyone)]
pub struct StoreEvent {
    #[validate(required, HijriDateRule.message("Enter the :attribute as YYYY-MM-DD, such as 1445-09-01."))]
    pub starts_on: String,
}
```

:::info Arabic Messages
Laravel Rust has no translation files yet, so the built-in message is English. Use `.message(...)` to show it in Arabic.
:::
