use axum::http::StatusCode;
use axum_test::TestServer;
use middleware::app;

#[tokio::test]
async fn get_health_return_ok() {
    let server = TestServer::new(app());

    let response = server.get("/health").await;

    response.assert_status(StatusCode::OK);
    response.assert_text("ok");

    assert!(response.headers().get("x-api-version").is_none());
}

#[tokio::test]
async fn get_health_with_invalid_key_return_ok() {
    let server = TestServer::new(app());

    let response = server.get("/health").add_header("x-api-key", "wrong").await;

    response.assert_status(StatusCode::OK);
    response.assert_text("ok");

    assert!(response.headers().get("x-api-version").is_none());
}

#[tokio::test]
async fn get_api_data_with_no_key() {
    let server = TestServer::new(app());

    let response = server.get("/api/data").await;

    response.assert_status(StatusCode::UNAUTHORIZED);
    response.assert_json(&serde_json::json!({
        "error": "missing api key"
    }));

    assert!(response.headers().get("x-api-version").is_none());
}

#[tokio::test]
async fn get_api_data_with_wrong_key() {
    let server = TestServer::new(app());

    let response = server
        .get("/api/data")
        .add_header("x-api-key", "wrong")
        .await;

    response.assert_status(StatusCode::UNAUTHORIZED);
    response.assert_json(&serde_json::json!({
        "error": "invalid api key"
    }));

    assert!(response.headers().get("x-api-version").is_none());
}

#[tokio::test]
async fn get_api_data_with_valid_key() {
    let server = TestServer::new(app());

    let response = server
        .get("/api/data")
        .add_header("x-api-key", "secret")
        .await;

    response.assert_status(StatusCode::OK);
    response.assert_text("data");

    assert_eq!(response.headers().get("x-api-version").unwrap(), "v1");
}

#[tokio::test]
async fn get_api_whoami_with_key() {
    let server = TestServer::new(app());

    let response = server
        .get("/api/whoami")
        .add_header("x-api-key", "secret")
        .await;

    response.assert_status(StatusCode::OK);
    response.assert_text("secret");
    assert_eq!(response.headers().get("x-api-version").unwrap(), "v1");
}

#[tokio::test]
async fn get_api_whoami_with_no_key() {
    let server = TestServer::new(app());

    let response = server.get("/api/whoami").await;

    response.assert_status(StatusCode::UNAUTHORIZED);
    response.assert_json(&serde_json::json!({
        "error":"missing api key"
    }));

    assert!(response.headers().get("x-api-version").is_none());
}
