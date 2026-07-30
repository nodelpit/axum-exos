use axum::http::StatusCode;
use axum_test::TestServer;
use shared_state::app;

#[tokio::test]
async fn create_item() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "first"
    });

    let response = server.post("/items").json(&payload).await;

    response.assert_status(StatusCode::CREATED);
    response.assert_json(&serde_json::json!({
        "id": 1, "name": "first"
    }));
}

#[tokio::test]
async fn list_items() {
    let server = TestServer::new(app());

    server
        .post("/items")
        .json(&serde_json::json!({
            "name": "first"
        }))
        .await;

    server
        .post("/items")
        .json(&serde_json::json!({
            "name": "second"
        }))
        .await;

    let response = server.get("/items").await;

    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!([
        {"id": 1, "name": "first"}, { "id": 2, "name": "second"}
    ]));
}
#[tokio::test]
async fn get_by_id() {
    let server = TestServer::new(app());

    server
        .post("/items")
        .json(&serde_json::json!({
            "name": "first"
        }))
        .await;

    let response = server.get("/items/1").await;

    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!({
        "id": 1,
        "name": "first"
    }));
}

#[tokio::test]
async fn get_missing() {
    let server = TestServer::new(app());

    server
        .post("/items")
        .json(&serde_json::json!({
            "name": "first"
        }))
        .await;

    let response = server.get("/items/111").await;
    response.assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn count_empty() {
    let server = TestServer::new(app());

    let response = server.get("/count").await;

    response.assert_status(StatusCode::OK);
    response.assert_text("0");
}

#[tokio::test]
async fn count_after_insert() {
    let server = TestServer::new(app());

    server
        .post("/items")
        .json(&serde_json::json!({
            "name": "first"
        }))
        .await;

    let response = server.get("/count").await;

    response.assert_status(StatusCode::OK);
    response.assert_text("1");
}
