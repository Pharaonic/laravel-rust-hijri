## Template Filter

The `minijinja` feature registers a `hijri` filter for your MiniJinja views. It takes a Gregorian date and prints its Hijri date with your configuration.

```html title="resources/views/posts/show.html"
{{ post.created_at|hijri }}
```

### What It Accepts

The filter reads the text that Laravel Rust's date and time types serialize to:

| Value | Example | Date used |
| --- | --- | --- |
| A date (`civil::Date`) | `2024-03-11` | that date |
| A date and time (`civil::DateTime`) | `2024-03-11T09:30:00` | its date |
| A timestamp (`Timestamp`) | `2024-03-10T23:30:00Z` | its date in `HIJRI_TIMEZONE` |
| A zoned date-time (`ZonedDateTime`) | `2024-03-10T20:00:00-05:00[America/Chicago]` | its date in its own time zone |
| `none` or an undefined variable | | prints nothing |

Anything else, such as `11/03/2024` or a number, is a template error, so a mistake shows up in development instead of printing a wrong date. A Hijri date string such as `1445-09-01` is read as a Gregorian date, so pass Gregorian values to the filter.

### Options

Pass a format as the first argument, and `language` or `adjustment` by name. Each one overrides the configuration for that date only:

```html title="resources/views/events/show.html"
{{ event.starts_at|hijri("%Y/%m/%d") }}             {# 1445/09/01 #}
{{ event.starts_at|hijri(language="ar") }}          {# 1 رَمضان 1445 #}
{{ event.starts_at|hijri("%-d %B", adjustment=0) }} {# 2 Ramadan #}
```

`language` takes the same values as `HIJRI_LANGUAGE`. An unknown option name is a template error.

### Machine-Readable Dates

Wrap the Hijri date in a `<time>` element so browsers, search engines and screen readers get the Gregorian date too:

```html title="resources/views/posts/show.html"
<time datetime="{{ post.published_on }}">{{ post.published_on|hijri }}</time>
```

:::info Without the Feature
Without `minijinja`, the provider registers no filter, and a view that uses `|hijri` fails to render. Enable the feature in `Cargo.toml` if your application renders MiniJinja views.
:::
