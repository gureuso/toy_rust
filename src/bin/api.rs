use my_first_rust::router;
use my_first_rust::shared::server;

#[tokio::main]
async fn main() {
    server::run("api", |config| config.api_port, router::api::create_app).await;
}
