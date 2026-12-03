#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("LinkBox failed to start: {error}");
        std::process::exit(1);
    }
}

#[cfg(feature = "ssr")]
async fn run() -> Result<(), Box<dyn std::error::Error>> {
    use axum::routing::get;
    use axum::Router;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use linkbox::app::{shell, App};
    use linkbox::server::db;
    use linkbox::server::state::AppState;

    let configuration = get_configuration(None)?;
    let address = configuration.leptos_options.site_addr;
    let leptos_options = configuration.leptos_options;

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://linkbox.db".to_string());
    let pool = db::connect(&database_url).await?;
    db::run_migrations(&pool).await?;
    let app_state = AppState { pool };

    let routes = generate_route_list(App);

    let app = Router::new()
        .route("/health", get(health))
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            {
                let app_state = app_state.clone();
                move || provide_context(app_state.clone())
            },
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("LinkBox listening on http://{address}");

    axum::serve(listener, app.into_make_service()).await?;

    Ok(())
}

#[cfg(feature = "ssr")]
async fn health() -> &'static str {
    "ok"
}

#[cfg(not(feature = "ssr"))]
fn main() {}
