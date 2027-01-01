use newsletter_service::configuration::get_configuration;
use newsletter_service::telemetry::init_tracing;
use secrecy::ExposeSecret;
use sqlx::PgPool;
use std::net::TcpListener;

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    init_tracing();

    let configuration = get_configuration().expect("Failed to read configuration.");
    let db_pool = PgPool::connect(configuration.database.connection_string().expose_secret())
        .await
        .expect("Failed to connect to PostgreSQL.");

    let address = format!(
        "{}:{}",
        configuration.application_host, configuration.application_port
    );
    let listener = TcpListener::bind(address)?;
    newsletter_service::startup::run(listener, db_pool)?.await
}
