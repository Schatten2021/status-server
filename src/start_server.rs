use std::path::PathBuf;
use axum::routing::any;
use tokio::signal::unix::{signal, SignalKind};
use tracing::info;

pub fn start(config_file: PathBuf, host: &str, port: u16) {
    tokio::runtime::Runtime::new().unwrap()
        .block_on(async {
            let server = base::Server::new(config_file);
            // wait for USR1 signal to reload config
            let mut signal = signal(SignalKind::user_defined1()).expect("unable to register SIGUSR1 signal handler");
            let server_ = server.clone();
            tokio::spawn(async move {
                while signal.recv().await.is_some() {
                    server.reload_config();
                }
            });
            let server = server_;

            macro_rules! component {
                (if $feature:literal: $crate_:ident::$component:ident) => {
                    #[cfg(feature = $feature)]
                    let _ = server.add_component::<::$crate_::$component>();
                };
            }
            // do this at the start, so that notifications already have access to the names.
            component!(if "history": history::History);
            component!(if "names": names::Names);
            component!(if "api": api::Api);
            component!(if "websockets": websockets::Websockets);
            component!(if "frontend": frontend::Frontend);

            component!(if "ntfy-notifications": ntfy::NtfyNotifications);
            component!(if "email-notifications": email::EmailNotifications);

            component!(if "dataminer-status": dataminer::DataminerStatus);
            component!(if "minecraft-status": minecraft::MinecraftStatus);
            component!(if "website-status": website::WebsiteStatus);
            component!(if "auth": auth::Auth);

            let compression_layer = tower_http::compression::CompressionLayer::new()
                .gzip(true)
                .br(true)
                .deflate(true)
                .zstd(true);
            let router = axum::Router::new()
                .route("/", any::<_, (), _>(server.clone()))
                .route("/{*any}", any::<_, (), _>(server.clone()))
                .layer(compression_layer);
            let listener = tokio::net::TcpListener::bind((host, port)).await.unwrap();
            info!("listening on http://{}:{}", host, port);
            axum::serve(listener, router).await.unwrap();
        });
}