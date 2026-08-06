use axum_test::TestServer;
use extractor_order::app;

#[tokio::test]
async fn echo_returns_id_and_value() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "value":"x"
    });

    let response = server.post("/echo/1").json(&payload).await;
    response.assert_status_ok();
    response.assert_json(&serde_json::json!({
        "id":1,"value":"x"
    }));
}

#[tokio::test]
async fn echo_returns_400_when_id_is_not_numeric() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "value":"x"
    });

    let response = server.post("/echo/sqz").json(&payload).await;
    response.assert_status_bad_request();
}

#[tokio::test]
async fn echo_source_returns_header_value_when_present() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "value":"x"
    });

    let response = server
        .post("/echo-source/1")
        .add_header("x-source", "cli")
        .json(&payload)
        .await;

    response.assert_status_ok();
    response.assert_json(&serde_json::json!({
        "id": 1,
        "source": "cli",
        "value":"x",
    }));
}

#[tokio::test]
async fn echo_source_returns_unknown_when_header_is_missing() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "value":"x"
    });

    let response = server.post("/echo-source/1").json(&payload).await;

    response.assert_status_ok();
    response.assert_json(&serde_json::json!({
        "id": 1,
        "source": "unknown",
        "value":"x",
    }));
}

#[tokio::test]
async fn whoami_returns_user_agent_when_present() {
    let server = TestServer::new(app());

    let response = server
        .get("/whoami")
        .add_header("User-Agent", "rust-test")
        .await;
    response.assert_status_ok();
    response.assert_text("rust-test");
}

#[tokio::test]
async fn whoami_returns_unknown_when_user_agent_is_missing() {
    let server = TestServer::new(app());

    let response = server.get("/whoami").await;
    response.assert_status_ok();
    response.assert_text("unknown");
}
