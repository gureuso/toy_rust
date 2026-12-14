use my_first_rust::router;
use my_first_rust::shared::server;

#[tokio::main]
async fn main() {
    server::run("admin", |config| config.admin_port, router::admin::create_app).await;
}
