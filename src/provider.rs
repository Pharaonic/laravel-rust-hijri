use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::HijriConfig;

/// Registers the package: its [`HijriConfig`] and, with the `minijinja`
/// feature, the `hijri` template filter.
///
/// Add it to the application's providers in `src/app.rs`:
///
/// ```
/// use laravel::Application;
///
/// # let _ =
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(pharaonic_laravel_hijri::HijriServiceProvider);
///     })
/// # ;
/// ```
///
/// The application fails to start when `HIJRI_FORMAT` or `HIJRI_TIMEZONE` is
/// invalid.
#[derive(Debug, Clone, Copy, Default)]
pub struct HijriServiceProvider;

impl ServiceProvider for HijriServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    #[cfg_attr(
        not(feature = "minijinja"),
        expect(unused_variables, reason = "only the filter needs the registrar")
    )]
    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "minijinja")]
        crate::view::register(app);
    }

    fn boot(&self, app: &Container) -> impl Future<Output = laravel::Result<()>> + Send {
        let checked = app
            .config()
            .section::<HijriConfig>()
            .validate()
            .map(|_| ())
            .map_err(laravel::Error::msg);

        std::future::ready(checked)
    }
}
