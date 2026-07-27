use axum::http::StatusCode;
use axum_test::TestServer;
use hello_router::app;

#[tokio::test]
async fn get_root_return_hello() {
    let server = TestServer::new(app());

    let response = server.get("/").await;

    response.assert_status_ok();
    response.assert_text("Hello, Axum!");
}

#[tokio::test]
async fn get_health_return_ok() {
    let server = TestServer::new(app());

    let response = server.get("/health").await;

    response.assert_status_ok();
}

#[tokio::test]
async fn get_ping_return_pong() {
    let server = TestServer::new(app());

    let response = server.get("/ping").await;

    response.assert_status_ok();
    response.assert_text("pong");
}

#[tokio::test]
async fn post_ping_return_postpong() {
    let server = TestServer::new(app());

    let response = server.post("/ping").await;

    response.assert_status_ok();
    response.assert_text("pong(POST)");
}

#[tokio::test]
async fn post_on_get_only_route_returns_405() {
    let server = TestServer::new(app());

    let response = server.post("/").await;

    response.assert_status(StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn get_unknown_route_returns_404() {
    let server = TestServer::new(app());

    let response = server.get("/unknow").await;

    response.assert_status_not_found();
}
