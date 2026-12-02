## Coming from Laravel Hijri

The package follows the Laravel (PHP) package where the framework allows it. The differences:

| Laravel Hijri (PHP) | Laravel Rust Hijri |
| --- | --- |
| `HIJRI_ADJUSTMENT`, default `-1` | The same variable and default |
| `config('pharaonic.hijri.format')` with ISO tokens, `D MMMM YYYY` | `HIJRI_FORMAT` with `strftime` directives, `%-d %B %Y` |
| The application locale picks the language | `HIJRI_LANGUAGE`, because Laravel Rust has no application locale |
| `@hijri($post->created_at)` Blade directive | `{{ post.created_at\|hijri }}` MiniJinja filter |
| `<x-hijri-date :date="$date" />` component | `<time datetime="{{ date }}">{{ date\|hijri }}</time>` |
| `new HijriDateRule` | `#[validate(HijriDateRule)]` |
| English and Arabic validation messages | An English message, replaceable with `.message(...)` |
| A global adjustment set at boot | No global state: `HijriConfig::converter()` carries the adjustment |
| `'starts_on' => AsHijri::class` cast | `starts_on: AsHijri` model field, with the `database` feature |
| Carbon mixin | The methods of `HijriDate` |

A `YYYY-MM-DD` date gives the same Hijri date in both packages with the same adjustment.
