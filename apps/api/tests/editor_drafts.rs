//! Draft isolation and conditional cleanup through the staff API.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, setup};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn older_draft_operations_preserve_newer_text(db: PgPool) {
    let app = setup(db).await;
    let admin = "admin@example.com";
    let url = format!("/api/v1/me/editor-drafts/kb_article/{}", Uuid::nil());
    let (status, missing) = call(&app, admin, Method::GET, &url, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(missing.is_null());

    let first = Uuid::now_v7();
    let second = Uuid::now_v7();
    let original = json!({
        "revision": first, "record_version": "", "content": {"title": "Old text"}
    });
    let updated = json!({
        "expected_revision": first, "revision": second, "record_version": "",
        "content": {"title": "New text"}
    });

    assert_eq!(
        call(&app, admin, Method::PUT, &url, Some(original.clone()))
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, admin, Method::PUT, &url, Some(updated)).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, admin, Method::DELETE, &format!("{url}/{first}"), None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    let (status, draft) = call(&app, admin, Method::GET, &url, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(draft["content"]["title"], "New text");
    assert_eq!(
        call(&app, "viewer@example.com", Method::GET, &url, None)
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(
            &app,
            admin,
            Method::DELETE,
            &format!("{url}/{second}"),
            None
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, admin, Method::PUT, &url, Some(original)).await.0,
        StatusCode::CONFLICT
    );
    let (status, cleared) = call(&app, admin, Method::GET, &url, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(cleared["content"].is_null());
    assert_eq!(cleared["revision"], second.to_string());
}
