use newsletter_service::run;

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    run().await
}
