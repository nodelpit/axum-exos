use axum::http::StatusCode;
use axum_test::TestServer;
use substates_nesting::app;

#[tokio::test]
async fn get_met_info() {
    let server = TestServer::new(app());

    let response = server.get("/meta/info").await;

    response.assert_json(&serde_json::json!({
        "name":"axum-exos","version":"v1"
    }));
}

#[tokio::test]
async fn create_item() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "Vald"
    });

    let response = server.post("/items").json(&payload).await;

    response.assert_status(StatusCode::CREATED);
    response.assert_json(&serde_json::json!({
        "name": "Vald","id": 1
    }));
}

#[tokio::test]
async fn list_item_success() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "Vald"
    });

    let payload2 = serde_json::json!({
        "name": "TLS"
    });

    server.post("/items").json(&payload1).await;
    server.post("/items").json(&payload2).await;

    let response = server.get("/items");

    response.await.assert_json(&serde_json::json!(
        [{"name": "Vald", "id" :1},{"name": "TLS", "id": 2}]
    ));
}

#[tokio::test]
async fn get_existing_item() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "Vald"
    });

    let payload2 = serde_json::json!({
        "name": "TLS"
    });

    server.post("/items").json(&payload1).await;
    server.post("/items").json(&payload2).await;

    let response = server.get("/items/2").await;
    response.assert_json(&serde_json::json!({
        "name": "TLS", "id": 2
    }));
}

#[tokio::test]
async fn get_missing_item_returns_not_found() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "Vald"
    });

    let payload2 = serde_json::json!({
        "name": "TLS"
    });

    server.post("/items").json(&payload1).await;
    server.post("/items").json(&payload2).await;

    let response = server.get("/items/1331").await;

    response.assert_status(StatusCode::NOT_FOUND);
    response.assert_json(&serde_json::json!({
        "error": "ressource non trouvée"
    }));
}

#[tokio::test]
async fn unknow_url_returns_not_found() {
    let server = TestServer::new(app());

    let response = server.get("/unknow/url").await;

    response.assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn just_meta_returns_not_found() {
    let server = TestServer::new(app());

    let response = server.get("/meta").await;

    response.assert_status(StatusCode::NOT_FOUND);
}
