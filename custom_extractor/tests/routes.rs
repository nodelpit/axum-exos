use axum::http::StatusCode;
use axum_test::TestServer;
use custom_extractor::app;

#[tokio::test]
async fn get_public() {
    let server = TestServer::new(app());

    let response = server.get("/public").await;

    response.assert_status(StatusCode::OK);
    response.assert_text("public");
}

#[tokio::test]
async fn get_private_with_true_secret() {
    let server = TestServer::new(app());

    let response = server
        .get("/private")
        .add_header("x-api-key", "secret")
        .await;

    response.assert_status(StatusCode::OK);
    response.assert_text("private ok");
}

#[tokio::test]
async fn get_private_with_no_secret() {
    let server = TestServer::new(app());

    let response = server.get("/private").await;

    response.assert_status(StatusCode::UNAUTHORIZED);
    response.assert_json(&serde_json::json!({
        "error":"missing api key"
    }));
}

#[tokio::test]
async fn get_private_with_false_secret() {
    let server = TestServer::new(app());

    let response = server
        .get("/private")
        .add_header("x-api-key", "s3cREt")
        .await;

    response.assert_status(StatusCode::UNAUTHORIZED);
    response.assert_json(&serde_json::json!({
        "error":"invalid api key"
    }));
}

#[tokio::test]
async fn get_public_with_secret() {
    let server = TestServer::new(app());

    let response = server
        .get("/public")
        .add_header("x-api-key", "secret")
        .await;

    response.assert_status(StatusCode::OK);
    response.assert_text("public");
}
