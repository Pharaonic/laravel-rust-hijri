use laravel::validation::{Field, RuleError, ValidationRule};
use pharaonic_hijri::HijriDate;

/// Accepts a Hijri date in the `YYYY-MM-DD` format that exists in the
/// calendar, such as `1445-09-01`.
///
/// Use it on a `String` field and parse the field with [`str::parse`] in the
/// handler. Like most rules, it skips a missing or blank field; add `required`
/// to reject those. The message is "The :attribute field must be a valid Hijri
/// date.", which `.message(...)` replaces:
///
/// ```
/// use pharaonic_laravel_hijri::HijriDateRule;
///
/// #[laravel::input]
/// #[validate(anyone)]
/// pub struct StoreEvent {
///     #[validate(required, HijriDateRule)]
///     starts_on: String,
///     #[validate(HijriDateRule.message("Enter the end as YYYY-MM-DD."))]
///     ends_on: Option<String>,
/// }
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct HijriDateRule;

impl ValidationRule for HijriDateRule {
    fn validate(&self, field: &Field<'_>) -> impl Future<Output = Result<(), RuleError>> + Send {
        let valid = field
            .value
            .and_then(|value| value.as_str())
            .is_some_and(|text| text.parse::<HijriDate>().is_ok());

        std::future::ready(if valid {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must be a valid Hijri date."))
        })
    }
}
