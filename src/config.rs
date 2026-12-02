use laravel::config::Section;
use laravel::time::tz::TimeZone;
use pharaonic_hijri::{Converter, HijriDate, Language};

/// The package's settings, read from the environment.
///
/// | Variable | Field | Default |
/// |---|---|---|
/// | `HIJRI_ADJUSTMENT` | [`adjustment`](Self::adjustment) | `-1` |
/// | `HIJRI_FORMAT` | [`format`](Self::format) | `%-d %B %Y` |
/// | `HIJRI_LANGUAGE` | [`language`](Self::language) | `en` |
/// | `HIJRI_TIMEZONE` | [`timezone`](Self::timezone) | `UTC` |
///
/// The application may change a field in `src/app.rs`:
///
/// ```
/// use laravel::Application;
/// use pharaonic_laravel_hijri::{HijriConfig, Language};
///
/// # let _ =
/// Application::configure()
///     .with_config(|config, _| {
///         config.section_mut::<HijriConfig>().language = Language::Arabic;
///     })
/// # ;
/// ```
///
/// An invalid format or time zone stops the application at startup.
#[derive(Debug, Clone, Section)]
#[non_exhaustive]
pub struct HijriConfig {
    /// Days added to every conversion from a Gregorian date, so the result can
    /// follow local moon sighting. The tabular calendar of `-1` is the
    /// Pharaonic default.
    #[env("HIJRI_ADJUSTMENT", default = Converter::DEFAULT_ADJUSTMENT)]
    pub adjustment: i32,

    /// The default [`HijriDate::strftime`] format of the `hijri` filter.
    #[env("HIJRI_FORMAT", default = "%-d %B %Y")]
    pub format: String,

    /// The default language of month names: `ar` or `en`.
    #[env("HIJRI_LANGUAGE", default = Language::English)]
    pub language: Language,

    /// The time zone a timestamp is read in before it becomes a date, such as
    /// `Asia/Riyadh`.
    #[env("HIJRI_TIMEZONE", default = "UTC")]
    pub timezone: String,
}

impl HijriConfig {
    /// Returns a converter that applies the configured adjustment.
    ///
    /// # Example
    ///
    /// ```
    /// use laravel::time::civil::date;
    /// use pharaonic_laravel_hijri::HijriConfig;
    ///
    /// let config = HijriConfig::default();
    ///
    /// assert_eq!(config.converter().to_hijri(date(2024, 3, 11))?.to_string(), "1445-09-01");
    /// # Ok::<(), pharaonic_laravel_hijri::Error>(())
    /// ```
    #[must_use]
    pub const fn converter(&self) -> Converter {
        Converter::new(self.adjustment)
    }

    /// Checks the format and the time zone, returning the time zone.
    pub(crate) fn validate(&self) -> Result<TimeZone, String> {
        let sample = HijriDate::new(1445, 9, 1).expect("1445-09-01 is a valid Hijri date");

        sample
            .strftime(&self.format, self.language)
            .map_err(|error| format!("HIJRI_FORMAT `{}` is invalid: {error}", self.format))?;

        TimeZone::get(&self.timezone)
            .map_err(|error| format!("HIJRI_TIMEZONE `{}` is invalid: {error}", self.timezone))
    }
}
