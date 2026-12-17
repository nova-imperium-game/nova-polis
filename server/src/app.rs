use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::polis::Polis;
use crate::config::smtp::Smtp;
use crate::game::account_watch;
use crate::http::middleware::HandleInertiaRequests;
use crate::http::surface::surface;
use crate::http::watch::watch;
use crate::mail::{self, smtp::SmtpTransport};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

/// The application with its migrations, auth, routes and middleware.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .booted(|_| async { account_watch::init() })
        .with_services(|application| {
            application.mail().extend(mail::SMTP, async |running, _mailer| {
                SmtpTransport::new(running.config().section::<Smtp>())
            });
        })
        .with_middleware(|middleware, config| {
            if config.section::<Polis>().trust_proxy {
                middleware.trust_proxies(["*"]);
            }
            middleware.web(|group| {
                group.append(surface);
                group.append(watch);
                group.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

/// The application, ready to run.
#[must_use]
pub fn create() -> Application {
    configure().create()
}
