//! `AsHijri`, a model column that holds a Hijri date.

use std::fmt;

use laravel::context::Context;
use laravel::db::{AnyRow, Decode, Nullable, Value};
use laravel::time::civil;
use pharaonic_hijri::{Converter, Error, HijriDate};
use serde_core::{Serialize, Serializer};

use crate::HijriConfig;

/// A model column that holds a Hijri date, the counterpart of the `AsHijri`
/// cast of `laravel-hijri`.
///
/// The column stores the Gregorian date in a `date` column, so the database
/// stays readable by any other application. Reading a row converts it to Hijri
/// with the configured `HIJRI_ADJUSTMENT`. In JSON and Inertia responses it
/// is the Hijri `YYYY-MM-DD` string.
///
/// ```
/// use laravel::time::civil::date;
/// use pharaonic_laravel_hijri::{AsHijri, Converter, HijriDate};
///
/// let converter = Converter::default();
/// let starts_on = AsHijri::new(HijriDate::new(1445, 9, 1)?, converter)?;
///
/// assert_eq!(starts_on.gregorian(), date(2024, 3, 11));
/// assert_eq!(starts_on.hijri().to_string(), "1445-09-01");
/// assert_eq!(
///     AsHijri::from_gregorian(date(2024, 3, 11), converter)?,
///     starts_on
/// );
/// # Ok::<(), pharaonic_laravel_hijri::Error>(())
/// ```
///
/// Use it as a model field, or `Option<AsHijri>` for a nullable column:
///
/// ```
/// use pharaonic_laravel_hijri::AsHijri;
///
/// #[laravel::model::model]
/// pub struct Event {
///     pub id: i64,
///     pub starts_on: AsHijri,
///     pub ends_on: Option<AsHijri>,
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AsHijri {
    gregorian: civil::Date,
    hijri: HijriDate,
}

impl AsHijri {
    /// Builds the column value of a Hijri date, finding its Gregorian date
    /// with `converter`, such as [`HijriConfig::converter`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the Gregorian date is outside the
    /// dates that `jiff` supports.
    pub fn new(hijri: HijriDate, converter: Converter) -> Result<Self, Error> {
        Ok(Self {
            gregorian: converter.to_gregorian(hijri)?,
            hijri,
        })
    }

    /// Builds the column value of a Gregorian date, finding its Hijri date
    /// with `converter`, such as [`HijriConfig::converter`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the date is before the Hijri
    /// calendar or after its supported range.
    pub fn from_gregorian(
        date: impl Into<civil::Date>,
        converter: Converter,
    ) -> Result<Self, Error> {
        let gregorian = date.into();

        Ok(Self {
            gregorian,
            hijri: converter.to_hijri(gregorian)?,
        })
    }

    /// Returns the Hijri date.
    #[must_use]
    pub const fn hijri(self) -> HijriDate {
        self.hijri
    }

    /// Returns the Gregorian date, the value stored in the database.
    #[must_use]
    pub const fn gregorian(self) -> civil::Date {
        self.gregorian
    }
}

impl fmt::Display for AsHijri {
    /// Writes the Hijri date as `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.hijri, f)
    }
}

impl From<AsHijri> for HijriDate {
    fn from(value: AsHijri) -> Self {
        value.hijri
    }
}

impl From<AsHijri> for civil::Date {
    fn from(value: AsHijri) -> Self {
        value.gregorian
    }
}

impl Serialize for AsHijri {
    /// Serializes the Hijri date as its `YYYY-MM-DD` string.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.hijri.serialize(serializer)
    }
}

impl Decode for AsHijri {
    fn decode(row: &AnyRow, index: usize) -> laravel::Result<Self> {
        let date = civil::Date::decode(row, index)?;

        Ok(Self::from_gregorian(date, configured_converter()?)?)
    }
}

impl Nullable for AsHijri {
    fn null() -> Value<'static> {
        civil::Date::null()
    }
}

impl From<AsHijri> for Value<'_> {
    fn from(value: AsHijri) -> Self {
        value.gregorian.into()
    }
}

impl From<&AsHijri> for Value<'_> {
    fn from(value: &AsHijri) -> Self {
        value.gregorian.into()
    }
}

impl From<&&AsHijri> for Value<'_> {
    fn from(value: &&AsHijri) -> Self {
        value.gregorian.into()
    }
}

/// The converter of the running application's `HIJRI_ADJUSTMENT`.
fn configured_converter() -> laravel::Result<Converter> {
    if Context::current().is_none() {
        return Err(laravel::Error::msg(
            "AsHijri can only be read inside the application, which holds HIJRI_ADJUSTMENT",
        ));
    }

    laravel::config()
        .get::<HijriConfig>()
        .map(HijriConfig::converter)
        .ok_or_else(|| {
            laravel::Error::msg(
                "AsHijri needs pharaonic_laravel_hijri::HijriServiceProvider to be registered",
            )
        })
}
