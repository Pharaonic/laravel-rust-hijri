## Basic Usage

With the provider registered and the `minijinja` feature on, print a Hijri date in any view with the `hijri` filter:

```html title="resources/views/posts/show.html"
<time datetime="{{ post.created_at }}">{{ post.created_at|hijri }}</time>
```

A post created on 11 March 2024 shows `1 Ramadan 1445`, or `1 رَمضان 1445` with `HIJRI_LANGUAGE=ar`.

Validate a Hijri date in a form with `HijriDateRule`:

```rust title="src/http/requests.rs"
use pharaonic_laravel_hijri::HijriDateRule;

#[laravel::input]
#[validate(anyone)]
pub struct StoreEvent {
    #[validate(required, HijriDateRule)]
    pub starts_on: String,
}
```

And convert dates in a handler with the configured adjustment:

```rust title="src/http/controllers/events.rs"
use laravel::config::Section;
use laravel::time::civil::date;
use pharaonic_laravel_hijri::HijriConfig;

pub async fn ramadan(hijri: Section<HijriConfig>) -> laravel::Result<String> {
    let date = hijri.converter().to_hijri(date(2024, 3, 11))?;

    assert_eq!(date.to_string(), "1445-09-01");

    Ok(date.strftime(&hijri.format, hijri.language)?)
}
```

The next sections cover each part in detail.
