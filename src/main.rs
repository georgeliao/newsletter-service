#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    newsletter_service::run()?.await
}
