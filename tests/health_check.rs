use actix_web::dev::ServerHandle;
use newsletter_service::configuration::{DatabaseSettings, get_configuration};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};
use std::net::TcpListener;
use uuid::Uuid;

struct TestApp {
    address: String,
    db_pool: PgPool,
    #[allow(dead_code)]
    database_config: DatabaseSettings,
    #[allow(dead_code)]
    server_handle: ServerHandle,
}

async fn drop_database(config: &DatabaseSettings) {
    assert!(
        config.database_name.starts_with("test_")
            && config
                .database_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
    );

    let mut connection = PgConnection::connect(&config.connection_string_without_db())
        .await
        .expect("Failed to connect to PostgreSQL.");

    let statement = format!(
        r#"DROP DATABASE IF EXISTS "{}" WITH (FORCE);"#,
        config.database_name
    );

    sqlx::query(AssertSqlSafe(statement))
        .execute(&mut connection)
        .await
        .expect("Failed to drop database.");
}

impl TestApp {
    #[allow(dead_code)]
    async fn cleanup(self) {
        self.server_handle.stop(true).await;
        self.db_pool.close().await;

        drop_database(&self.database_config).await;
    }
}

async fn configure_database(config: &DatabaseSettings) -> PgPool {
    // Connect to the maintenance database.
    let mut connection = PgConnection::connect(&config.connection_string_without_db())
        .await
        .expect("Failed to connect to PostgreSQL.");

    let statement = format!(r#"CREATE DATABASE "{}";"#, config.database_name);

    sqlx::query(AssertSqlSafe(statement))
        .execute(&mut connection)
        .await
        .expect("Failed to create database.");

    // Connect to the new test database.
    let db_pool = PgPool::connect(&config.connection_string())
        .await
        .expect("Failed to connect to the new database.");

    // Apply all migrations.
    sqlx::migrate!("./migrations")
        .run(&db_pool)
        .await
        .expect("Failed to migrate the database.");

    db_pool
}

async fn spawn_app() -> TestApp {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();
    let mut configuration = get_configuration().expect("Failed to read configuration.");

    configuration.database.database_name = format!("test_{}", Uuid::new_v4().simple());
    let db_pool = configure_database(&configuration.database).await;

    // let db_pool = PgPool::connect(&configuration.database.connection_string())
    //     .await
    //     .expect("Failed to connect to PostgreSQL.");

    let server = newsletter_service::startup::run(listener, db_pool.clone())
        .expect("Failed to spawn our app.");
    let server_handle = server.handle();
    tokio::spawn(server);

    TestApp {
        address: format!("http://127.0.0.1:{port}"),
        db_pool,
        database_config: configuration.database,
        server_handle,
    }
}

#[tokio::test]
async fn health_check_works() {
    let client = reqwest::Client::new();
    let app = spawn_app().await;
    let response = client
        .get(format!("{}/health_check", app.address))
        .send()
        .await
        .expect("Failed to execute request.");

    // Assert
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
}

#[tokio::test]
async fn subscribe_returns_a_200_for_valid_form_data() {
    // Arrange
    let app = spawn_app().await;
    let client = reqwest::Client::new();
    let body = "name=Xenia%20otmakhova&email=xeniaotmakhova%40gmail.com";
    let response = client
        .post(format!("{}/subscriptions", app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");
    assert_eq!(200, response.status().as_u16());

    let saved = sqlx::query!("SELECT email, name FROM subscriptions",)
        .fetch_one(&app.db_pool)
        .await
        .expect("Failed to fetch saved subscription.");
    assert_eq!(saved.email, "xeniaotmakhova@gmail.com");
    assert_eq!(saved.name, "Xenia otmakhova");
}

#[tokio::test]
async fn subscribe_returns_a_400_when_data_is_missing() {
    // Arrange
    let app = spawn_app().await;
    let client = reqwest::Client::new();
    let test_cases = vec![
        ("name=le%20guin", "missing the email"),
        ("email=ursula_le_guin%40gmail.com", "missing the name"),
        ("", "missing both name and email"),
    ];
    for (invalid_body, description) in test_cases {
        let response = client
            .post(format!("{}/subscriptions", app.address))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(invalid_body)
            .send()
            .await
            .expect("Failed to execute request.");
        // Assert
        assert_eq!(
            400,
            response.status().as_u16(),
            // Additional customised error message on test failure
            "Expected HTTP 400 Bad Request for a payload {description}."
        );
    }
}
