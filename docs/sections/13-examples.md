## Examples

### 1. Hijri Dates on Blog Posts

Show when each post was published, in the reader's calendar:

- ===Handler

  ```rust title="src/http/controllers/posts.rs"
  use laravel::prelude::*;
  use laravel::time::Timestamp;
  use serde::Serialize;

  #[derive(Serialize)]
  pub struct Post {
      pub title: String,
      pub created_at: Timestamp,
  }

  pub async fn index() -> laravel::Result<Response> {
      let posts = vec![Post {
          title: "Ramadan Kareem".to_owned(),
          created_at: "2024-03-10T23:30:00Z".parse()?,
      }];

      Ok(view("posts.index", data! { posts }).into_response())
  }
  ```

- ===View

  ```html title="resources/views/posts/index.html"
  {% for post in posts %}
      <article>
          <h2>{{ post.title }}</h2>
          <time datetime="{{ post.created_at }}">{{ post.created_at|hijri }}</time>
      </article>
  {% endfor %}
  ```

- ===.env

  ```dotenv title=".env"
  HIJRI_LANGUAGE=ar
  HIJRI_TIMEZONE=Asia/Riyadh
  ```

With these settings, the post shows `1 رَمضان 1445`: 23:30 UTC on 10 March is already 11 March in Riyadh.

### 2. Booking a Date in the Hijri Calendar

Let users book by Hijri date and store the Gregorian date:

```rust title="src/http/controllers/bookings.rs"
use laravel::prelude::*;
use pharaonic_laravel_hijri::{HijriDate, HijriDateRule};

#[laravel::input]
#[validate(anyone)]
pub struct StoreBooking {
    #[validate(required, HijriDateRule)]
    pub day: String,
}

pub async fn store(Valid(booking): Valid<StoreBooking>) -> laravel::Result<String> {
    let day: HijriDate = booking.day.parse()?;
    let gregorian = day.to_gregorian()?;

    Ok(format!("Booked for {gregorian}"))
}
```

### 3. Both Calendars Side by Side

Show the Hijri date in Arabic next to the Gregorian date:

```html title="resources/views/events/show.html"
<p>
    {{ event.starts_on }}
    ({{ event.starts_on|hijri("%-d %B %Y هـ", language="ar") }})
</p>
```

For `2024-04-10`, this prints `2024-04-10 (1 شوّال 1445 هـ)`.

### 4. A Ramadan Countdown

Count the days to the next Ramadan in a handler, with the configured adjustment:

```rust title="src/http/controllers/ramadan.rs"
use laravel::config::Section;
use pharaonic_laravel_hijri::{HijriConfig, HijriDate};

pub async fn countdown(hijri: Section<HijriConfig>) -> laravel::Result<String> {
    let converter = hijri.converter();
    let today = converter.to_hijri(laravel::time::today())?;

    let year = if today.month() < 9 { today.year() } else { today.year() + 1 };
    let ramadan = HijriDate::new(year, 9, 1)?;

    Ok(format!("{} days until Ramadan {year}", today.days_until(ramadan)))
}
```
