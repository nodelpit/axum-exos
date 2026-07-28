use axum::http::StatusCode;
use axum_test::TestServer;
use path_query::app;

#[tokio::test]
async fn get_hello_name() {
    let server = TestServer::new(app());

    let response = server.get("/hello/Alice").await;

    response.assert_status(StatusCode::OK);
    response.assert_text("Hello, Alice!");
}

#[tokio::test]
async fn get_add_2_numbers() {
    let server = TestServer::new(app());

    let response = server.get("/add/3/2").await;
    response.assert_status(StatusCode::OK);
    response.assert_text("5");
}

#[tokio::test]
async fn get_search() {
    let server = TestServer::new(app());

    let response = server.get("/search?q=rust&limit=5").await;
    response.assert_status(StatusCode::OK);
    response.assert_text("rust - 5");
}

#[tokio::test]
async fn get_users_id_return_associated_name() {
    let server = TestServer::new(app());

    let response = server.get("/users/1").await;
    response.assert_status(StatusCode::OK);
    response.assert_text("Alice");
}
