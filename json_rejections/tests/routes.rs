use axum::http::StatusCode;
use axum_test::TestServer;
use json_rejections::app;

#[tokio::test]
async fn echo_roundtrip() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "content": "hi"
    });

    let response = server.post("/echo").json(&payload).await;
    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!({
        "content": "hi"
    }));
}

#[tokio::test]
async fn sum_of_numbers() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "values": [1,2,3]
    });

    let response = server.post("/sum").json(&payload).await;
    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!({
        "sum": 6, "count": 3
    }));
}

#[tokio::test]
async fn sum_empty_values() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "values": []
    });

    let response = server.post("/sum").json(&payload).await;
    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!({
        "sum": 0, "count": 0
    }));
}

#[tokio::test]
async fn create_user() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "Alice", "email": "a@b.com"
    });

    let response = server.post("/users").json(&payload).await;
    response.assert_status(StatusCode::CREATED);
    response.assert_json(&serde_json::json!({
        "name": "Alice", "email": "a@b.com", "id": 1
    }));
}

#[tokio::test]
async fn echo_broken_json() {
    let server = TestServer::new(app());

    let response = server
        .post("/echo")
        .text(r#" {"content": "#)
        .content_type("application/json")
        .await;

    response.assert_status(StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn echo_invalid_content_type() {
    let server = TestServer::new(app());

    let response = server
        .post("/echo")
        .text(r#" {"content":123} "#)
        .content_type("application/json")
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn echo_wrong_field() {
    let server = TestServer::new(app());

    let response = server
        .post("/echo")
        .text(r#" {"wrong":"x"} "#)
        .content_type("application/json")
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn echo_missing_content_type() {
    let server = TestServer::new(app());

    let response = server.post("/echo").text(r#" {"content": "hi"} "#).await;

    response.assert_status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
}
