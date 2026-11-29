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

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn revision_ordering_is_independent_of_uuid_sort_order(db: PgPool) {
    let app = setup(db).await;
    let admin = "admin@example.com";
    let url = format!("/api/v1/me/editor-drafts/kb_article/{}", Uuid::nil());

    let higher_uuid = Uuid::from_u128(20);
    let lower_uuid = Uuid::from_u128(10);

    assert_eq!(
        call(
            &app,
            admin,
            Method::PUT,
            &url,
            Some(json!({
                "revision": higher_uuid,
                "record_version": "",
                "content": {"title": "First"}
            }))
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(
            &app,
            admin,
            Method::PUT,
            &url,
            Some(json!({
                "expected_revision": higher_uuid,
                "revision": lower_uuid,
                "record_version": "",
                "content": {"title": "Second"}
            }))
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    // Deleting the earlier (numerically higher) revision must preserve the later draft.
    assert_eq!(
        call(
            &app,
            admin,
            Method::DELETE,
            &format!("{url}/{higher_uuid}"),
            None
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    let (status, draft) = call(&app, admin, Method::GET, &url, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(draft["content"]["title"], "Second");
    assert_eq!(draft["revision"], lower_uuid.to_string());

    // Deleting the current (numerically lower) revision must clear it.
    assert_eq!(
        call(
            &app,
            admin,
            Method::DELETE,
            &format!("{url}/{lower_uuid}"),
            None
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    let (status, cleared) = call(&app, admin, Method::GET, &url, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(cleared["content"].is_null());
    assert_eq!(cleared["revision"], lower_uuid.to_string());
}
