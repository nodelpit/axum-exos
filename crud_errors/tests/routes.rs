use axum::http::StatusCode;
use axum_test::TestServer;
use crud_errors::app;

#[tokio::test]
async fn create_item() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "first"
    });

    let response = server.post("/items").json(&payload).await;
    response.assert_status(StatusCode::CREATED);
    response.assert_json(&serde_json::json!({
        "name": "first", "id": 1
    }));
}

#[tokio::test]
async fn create_item_empty_name_returns_validation_error() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": ""
    });

    let response = server.post("/items").json(&payload).await;
    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    response.assert_json(&serde_json::json!({
        "error": "Le nom ne doit pas etre vide !"
    }));
}

#[tokio::test]
async fn create_item_whitespace_name_returns_validation_error() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "    "
    });

    let response = server.post("/items").json(&payload).await;
    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    response.assert_json(&serde_json::json!({
        "error": "Le nom ne doit pas etre vide !"
    }));
}

#[tokio::test]
async fn list_items_success() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "first"
    });

    let payload2 = serde_json::json!({
        "name": "second"
    });

    server.post("/items").json(&payload1).await;
    server.post("/items").json(&payload2).await;

    let response = server.get("/items").await;

    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!(
        [{"name":"first","id":1},{"name":"second","id":2}]
    ));
}

#[tokio::test]
async fn get_existing_item() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "first"
    });

    let payload2 = serde_json::json!({
        "name": "second"
    });

    server.post("/items").json(&payload1).await;
    server.post("/items").json(&payload2).await;

    let response = server.get("/items/1").await;

    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!({
        "name": "first", "id": 1
    }));
}

#[tokio::test]
async fn get_missing_item_returns_not_found() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "first"
    });

    let payload2 = serde_json::json!({
        "name": "second"
    });

    server.post("/items").json(&payload1).await;
    server.post("/items").json(&payload2).await;

    let response = server.get("/items/199").await;

    response.assert_status(StatusCode::NOT_FOUND);
    response.assert_json(&serde_json::json!({
        "error":"ressource non trouvée"
    }));
}

#[tokio::test]
async fn update_existing_item() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "first"
    });

    let payload2 = serde_json::json!({
        "name": "first has been updated"
    });

    server.post("/items").json(&payload1).await;
    let response = server.put("/items/1").json(&payload2).await;

    response.assert_status(StatusCode::OK);
    response.assert_json(&serde_json::json!({
        "name": "first has been updated", "id": 1
    }));
}

#[tokio::test]
async fn update_missing_item_returns_not_found() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "first"
    });

    let payload2 = serde_json::json!({
        "name": "update"
    });

    server.post("/items").json(&payload1).await;
    let response = server.put("/items/761").json(&payload2).await;

    response.assert_status(StatusCode::NOT_FOUND);
    response.assert_json(&serde_json::json!({
        "error": "ressource non trouvée"
    }));
}

#[tokio::test]
async fn update_empty_name_returns_validation_error() {
    let server = TestServer::new(app());

    let payload1 = serde_json::json!({
        "name": "first"
    });

    let payload2 = serde_json::json!({
        "name": ""
    });

    server.post("/items").json(&payload1).await;
    let response = server.put("/items/1").json(&payload2).await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    response.assert_json(&serde_json::json!({
        "error": "Le nom ne doit pas etre vide !"
    }));
}

#[tokio::test]
async fn delete_existing_item() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "first"
    });

    server.post("/items").json(&payload).await;
    let response = server.delete("/items/1").await;

    response.assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn delete_missing_item_returns_not_found() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "first"
    });

    server.post("/items").json(&payload).await;
    let response = server.delete("/items/323").await;

    response.assert_status(StatusCode::NOT_FOUND);
    response.assert_json(&serde_json::json!({
        "error":"ressource non trouvée"
    }));
}

#[tokio::test]
async fn deleted_item_cannot_be_found() {
    let server = TestServer::new(app());

    let payload = serde_json::json!({
        "name": "first"
    });

    server.post("/items").json(&payload).await;
    server.delete("/items/1").await;
    let response = server.get("/items/1").await;

    response.assert_status(StatusCode::NOT_FOUND);
    response.assert_json(&serde_json::json!({
        "error":"ressource non trouvée"
    }));
}
