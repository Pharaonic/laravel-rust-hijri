//! The `hijri` `MiniJinja` filter.

use laravel::container::Registrar;
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ZonedDateTime, civil};
use laravel::view::minijinja::value::{Kwargs, Value};
use laravel::view::minijinja::{Error, ErrorKind};
use pharaonic_hijri::{Converter, Language};

use crate::HijriConfig;

/// Registers the filter with the configuration as it is after every provider
/// and the application have configured it.
pub(crate) fn register(app: &mut Registrar) {
    let config = app.config().section::<HijriConfig>().clone();
    // An invalid time zone stops the application in `boot`.
    let time_zone = config.validate().unwrap_or(TimeZone::UTC);

    app.views().minijinja(move |environment| {
        let config = config.clone();
        let time_zone = time_zone.clone();

        environment.add_filter(
            "hijri",
            move |value: Value, format: Option<String>, options: Kwargs| {
                hijri(&config, &time_zone, &value, format.as_deref(), &options)
            },
        );
    });
}

/// `{{ value|hijri }}`, `{{ value|hijri("%Y/%m/%d", language="ar", adjustment=0) }}`.
fn hijri(
    config: &HijriConfig,
    time_zone: &TimeZone,
    value: &Value,
    format: Option<&str>,
    options: &Kwargs,
) -> Result<String, Error> {
    let language = match options.get::<Option<String>>("language")? {
        Some(language) => language
            .parse::<Language>()
            .map_err(|error| invalid(&error))?,
        None => config.language,
    };
    let adjustment = options
        .get::<Option<i32>>("adjustment")?
        .unwrap_or(config.adjustment);
    options.assert_all_used()?;

    if value.is_undefined() || value.is_none() {
        return Ok(String::new());
    }

    let date = value
        .as_str()
        .and_then(|text| gregorian(text, time_zone))
        .ok_or_else(|| {
            invalid(&format!(
                "hijri expects a date, a date-time or a timestamp, got `{value}`"
            ))
        })?;

    Converter::new(adjustment)
        .to_hijri(date)
        .and_then(|hijri| hijri.strftime(format.unwrap_or(&config.format), language))
        .map_err(|error| invalid(&error))
}

/// Reads the Gregorian date of a date, a date-time, a timestamp (in
/// `time_zone`) or a zoned date-time (in its own time zone).
fn gregorian(text: &str, time_zone: &TimeZone) -> Option<civil::Date> {
    let text = text.trim();

    if let Ok(zoned) = text.parse::<ZonedDateTime>() {
        return Some(zoned.date());
    }

    if let Ok(timestamp) = text.parse::<Timestamp>() {
        return Some(timestamp.to_zoned_datetime(time_zone.clone()).date());
    }

    if let Ok(date_time) = text.parse::<civil::DateTime>() {
        return Some(date_time.date());
    }

    text.parse::<civil::Date>().ok()
}

fn invalid(error: &dyn std::fmt::Display) -> Error {
    Error::new(ErrorKind::InvalidOperation, error.to_string())
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::date;
    use laravel::view::minijinja::{Environment, context};

    use super::*;

    fn render(config: HijriConfig, template: &str, value: &str) -> Result<String, Error> {
        let time_zone = config.validate().expect("the test configuration is valid");
        let mut environment = Environment::new();
        environment.add_filter(
            "hijri",
            move |value: Value, format: Option<String>, options: Kwargs| {
                hijri(&config, &time_zone, &value, format.as_deref(), &options)
            },
        );

        environment.render_str(template, context! { value => value })
    }

    #[test]
    fn reads_every_gregorian_shape() {
        let utc = TimeZone::UTC;
        let riyadh = TimeZone::get("Asia/Riyadh").unwrap();

        assert_eq!(gregorian("2024-03-11", &utc), Some(date(2024, 3, 11)));
        assert_eq!(
            gregorian(" 2024-03-11T09:30:00 ", &utc),
            Some(date(2024, 3, 11))
        );
        assert_eq!(
            gregorian("2024-03-10T23:30:00Z", &utc),
            Some(date(2024, 3, 10))
        );
        assert_eq!(
            gregorian("2024-03-10T23:30:00Z", &riyadh),
            Some(date(2024, 3, 11))
        );
        assert_eq!(
            gregorian("2024-03-10T20:00:00-05:00[America/Chicago]", &riyadh),
            Some(date(2024, 3, 10))
        );
        assert_eq!(gregorian("11/03/2024", &utc), None);
        assert_eq!(gregorian("", &utc), None);
    }

    #[test]
    fn formats_with_the_configuration() {
        let config = HijriConfig::default();

        assert_eq!(
            render(config.clone(), "{{ value|hijri }}", "2024-03-11").unwrap(),
            "1 Ramadan 1445"
        );
        assert_eq!(
            render(
                config.clone(),
                "{{ value|hijri('%Y/%m/%d') }}",
                "2024-03-11"
            )
            .unwrap(),
            "1445/09/01"
        );
        assert_eq!(
            render(config, "{{ value|hijri(language='ar') }}", "2024-03-11").unwrap(),
            "1 رَمضان 1445"
        );
    }

    #[test]
    fn options_override_the_configuration() {
        let config = HijriConfig {
            adjustment: 0,
            format: "%Y-%m-%d".to_owned(),
            language: Language::Arabic,
            timezone: "Asia/Riyadh".to_owned(),
        };

        assert_eq!(
            render(config.clone(), "{{ value|hijri }}", "2024-03-10T23:30:00Z").unwrap(),
            "1445-09-02"
        );
        assert_eq!(
            render(
                config,
                "{{ value|hijri('%-d %B', language='en', adjustment=-1) }}",
                "2024-03-11"
            )
            .unwrap(),
            "1 Ramadan"
        );
    }

    #[test]
    fn missing_values_render_nothing() {
        let config = HijriConfig::default();

        assert_eq!(
            render(config.clone(), "[{{ none|hijri }}]", "").unwrap(),
            "[]"
        );
        assert_eq!(render(config, "[{{ missing|hijri }}]", "").unwrap(), "[]");
    }

    #[test]
    fn invalid_input_is_a_template_error() {
        let config = HijriConfig::default();

        for (template, value) in [
            ("{{ value|hijri }}", "11/03/2024"),
            ("{{ value|hijri }}", ""),
            ("{{ 5|hijri }}", ""),
            ("{{ value|hijri('%A') }}", "2024-03-11"),
            ("{{ value|hijri(language='fr') }}", "2024-03-11"),
            ("{{ value|hijri(colour='red') }}", "2024-03-11"),
        ] {
            assert!(
                render(config.clone(), template, value).is_err(),
                "{template} {value:?}"
            );
        }
    }
}
