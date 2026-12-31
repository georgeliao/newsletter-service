use actix_web::dev::ServerHandle;
use newsletter_service::telemetry::init_tracing;
use sqlx::PgPool;
use std::net::TcpListener;

struct TestApp {
    address: String,
    db_pool: PgPool,
    server_handle: ServerHandle,
}

impl TestApp {
    async fn cleanup(self) {
        self.server_handle.stop(true).await;
    }
}

async fn spawn_app(db_pool: PgPool) -> TestApp {
    init_tracing();

    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();
    let server = newsletter_service::startup::run(listener, db_pool.clone())
        .expect("Failed to spawn our app.");

    let server_handle = server.handle();
    tokio::spawn(server);

    TestApp {
        address: format!("http://127.0.0.1:{port}"),
        db_pool,
        server_handle,
    }
}

#[sqlx::test]
async fn health_check_works(db_pool: PgPool) {
    let app = spawn_app(db_pool).await;

    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/health_check", app.address))
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());

    app.cleanup().await;
}

#[sqlx::test]
async fn subscribe_returns_a_200_for_valid_form_data(db_pool: PgPool) {
    // Arrange
    let app = spawn_app(db_pool).await;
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
    app.cleanup().await;
}

#[sqlx::test]
async fn subscribe_returns_a_400_when_data_is_missing(db_pool: PgPool) {
    // Arrange
    let app = spawn_app(db_pool).await;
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
    app.cleanup().await;
}
