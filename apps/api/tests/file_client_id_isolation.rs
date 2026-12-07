//! Security regression tests for S-01: cross-module and cross-company `client_id` file adoption.
//!
//! A caller-chosen `client_id` makes an upload idempotent on retries to the *same* record in the
//! *same* module. It must never adopt an existing `core.files` row that belongs to another module,
//! another record, or another company.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const COMPANY_B: &str = "00000000-0000-7000-8000-000000000002";
const TOM: &str = "00000000-0000-7000-8000-000000000107";
const ADMIN: &str = "admin@example.com";
const SUPPORT: &str = "support@example.com";
const DISPATCHER: &str = "dispatcher@example.com";

/// Minimal valid 1x1 PNG (70 bytes).
const PNG: [u8; 70] = [
    0x89, 0x50, 0x4e, 0x47, 0xd, 0xa, 0x1a, 0xa, 0x0, 0x0, 0x0, 0xd, 0x49, 0x48, 0x44, 0x52, 0x0,
    0x0, 0x0, 0x1, 0x0, 0x0, 0x0, 0x1, 0x8, 0x6, 0x0, 0x0, 0x0, 0x1f, 0x15, 0xc4, 0x89, 0x0, 0x0,
    0x0, 0xd, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x64, 0x60, 0xf8, 0x5f, 0xf, 0x0, 0x2,
    0x87, 0x1, 0x80, 0xeb, 0x47, 0xba, 0x92, 0x0, 0x0, 0x0, 0x0, 0x49, 0x45, 0x4e, 0x44, 0xae,
    0x42, 0x60, 0x82,
];

fn png_with_tag(tag: u8) -> Vec<u8> {
    let mut v = PNG.to_vec();
    v.extend([tag; 4]);
    v
}

async fn post_company(
    app: &axum::Router,
    user: &str,
    company: &str,
    uri: &str,
    body: Value,
) -> (StatusCode, Value) {
    use http_body_util::BodyExt;
    let req = axum::http::Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("x-dev-user", user)
        .header("x-company-id", company)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let res = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    call(app, user, Method::POST, uri, Some(body)).await
}

/// Uploading a file on a helpdesk ticket with `client_id` must not allow any other module
/// (KB images, repair photos, package photos, field job photos, field job signatures) to adopt
/// that `core.files` row by sending the same `client_id` — even with matching byte length.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn cross_module_client_id_cannot_adopt_existing_files(db: PgPool) {
    let app = setup(db).await;

    // 1. Seed a confidential ticket attachment (valid PNG so image endpoints accept the payload).
    let (s, t) = post(
        &app,
        SUPPORT,
        "/api/v1/tickets",
        json!({
            "subject": "Confidential",
            "customer_id": ALPHA,
            "contact_email": "x@alpha.example",
            "body": "secret"
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{t}");
    let ticket_id = t["ticket"]["id"].as_str().unwrap().to_string();

    let secret_file_id = Uuid::now_v7();
    let secret_png = png_with_tag(0xAA);
    let (s, _, b) = raw(
        &app,
        Who::Staff(SUPPORT),
        Method::POST,
        &format!("/api/v1/tickets/{ticket_id}/attachments?filename=secret.png&client_id={secret_file_id}"),
        Some(("image/png", secret_png.clone())),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{}", String::from_utf8_lossy(&b));

    // Same-record retry on helpdesk ticket attachment remains idempotent.
    let (s, _, b) = raw(
        &app,
        Who::Staff(SUPPORT),
        Method::POST,
        &format!("/api/v1/tickets/{ticket_id}/attachments?filename=secret.png&client_id={secret_file_id}"),
        Some(("image/png", secret_png.clone())),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{}", String::from_utf8_lossy(&b));

    // 2. KB entry image upload cannot adopt the ticket attachment.
    let (s, cat) = post(
        &app,
        ADMIN,
        "/api/v1/kb/categories",
        json!({ "names": [{ "language": "en", "name": "Sec" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{cat}");
    let cat_id = cat["id"].as_str().unwrap();

    let (s, entry) = post(
        &app,
        ADMIN,
        "/api/v1/kb/entries",
        json!({
            "category_id": cat_id,
            "visibility": "public",
            "texts": [{ "language": "en", "title": "Public article", "body": "hello" }]
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{entry}");
    let entry_id = entry["id"].as_str().unwrap();

    let decoy_png = png_with_tag(0xBB);
    let (s, _, b) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!(
            "/api/v1/kb/entries/{entry_id}/images?filename=decoy.png&client_id={secret_file_id}"
        ),
        Some(("image/png", decoy_png.clone())),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::CONFLICT,
        "KB image upload must reject cross-module client_id: {}",
        String::from_utf8_lossy(&b)
    );

    // 3. Repair photo upload cannot adopt the ticket attachment.
    let (s, repair) = post(
        &app,
        SUPPORT,
        "/api/v1/repairs",
        json!({
            "customer_id": ALPHA,
            "product_description": "Pump",
            "serial_number": "SN-S01",
            "fault_description": "Broken"
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{repair}");
    let repair_id = repair["repair"]["id"].as_str().unwrap();

    let (s, _, b) = raw(
        &app,
        Who::Staff(SUPPORT),
        Method::POST,
        &format!(
            "/api/v1/repairs/{repair_id}/photos?filename=decoy.png&client_id={secret_file_id}"
        ),
        Some(("image/png", decoy_png.clone())),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::CONFLICT,
        "Repair photo upload must reject cross-module client_id: {}",
        String::from_utf8_lossy(&b)
    );

    // 4. Package photo upload cannot adopt the ticket attachment.
    let (s, pkg) = post(
        &app,
        ADMIN,
        "/api/v1/packages",
        json!({
            "customer_id": ALPHA,
            "sender_name": "Alpha NV",
            "carrier": "bpost"
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{pkg}");
    let package_id = pkg["package"]["id"].as_str().unwrap();

    let (s, _, b) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!(
            "/api/v1/packages/{package_id}/photos?filename=decoy.png&client_id={secret_file_id}"
        ),
        Some(("image/png", decoy_png.clone())),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::CONFLICT,
        "Package photo upload must reject cross-module client_id: {}",
        String::from_utf8_lossy(&b)
    );

    // 5. Field job photo upload cannot adopt the ticket attachment (even with identical length).
    let (s, job) = post(
        &app,
        DISPATCHER,
        "/api/v1/field/jobs",
        json!({
            "customer_id": ALPHA,
            "kind": "repair",
            "title": "Check pump",
            "assigned_user_id": TOM
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{job}");
    let job_id = job["job"]["id"].as_str().unwrap();

    let (s, _, b) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!(
            "/api/v1/field/jobs/{job_id}/photos?filename=decoy.png&client_id={secret_file_id}"
        ),
        Some(("image/png", decoy_png.clone())),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::CONFLICT,
        "Field job photo upload must reject cross-module client_id: {}",
        String::from_utf8_lossy(&b)
    );

    // 6. Field job signature upload cannot adopt the ticket attachment (even with identical length).
    // Start the job first so signature requests pass `ensure_signable` and reach the `client_id`
    // ownership check.
    let (s, started) = post(
        &app,
        ADMIN,
        &format!("/api/v1/field/jobs/{job_id}/start"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{started}");

    let own_sig_id = Uuid::now_v7();
    let (s, _, b) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!("/api/v1/field/jobs/{job_id}/signature?signer_name=Alice&client_id={own_sig_id}"),
        Some(("image/png", decoy_png.clone())),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::CREATED,
        "Fresh signature upload should succeed: {}",
        String::from_utf8_lossy(&b)
    );

    let (s, _, b) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!(
            "/api/v1/field/jobs/{job_id}/signature?signer_name=Eve&client_id={secret_file_id}"
        ),
        Some(("image/png", decoy_png.clone())),
    )
    .await;
    let sig_err = String::from_utf8_lossy(&b);
    assert_eq!(
        s,
        StatusCode::CONFLICT,
        "Field job signature upload must reject cross-module client_id: {sig_err}"
    );
    assert!(
        sig_err.contains("belongs to another record"),
        "Expected client_id ownership conflict, got: {sig_err}"
    );

    // 7. Reverse direction: a KB entry image cannot be adopted by a helpdesk ticket attachment.
    let kb_file_id = Uuid::now_v7();
    let (s, _, b) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!("/api/v1/kb/entries/{entry_id}/images?filename=kb.png&client_id={kb_file_id}"),
        Some(("image/png", decoy_png.clone())),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{}", String::from_utf8_lossy(&b));

    let (s, _, b) = raw(
        &app,
        Who::Staff(SUPPORT),
        Method::POST,
        &format!(
            "/api/v1/tickets/{ticket_id}/attachments?filename=steal.png&client_id={kb_file_id}"
        ),
        Some(("image/png", decoy_png)),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::CONFLICT,
        "Helpdesk attachment upload must reject cross-module client_id: {}",
        String::from_utf8_lossy(&b)
    );
}

/// A `client_id` already stored in Company A must return 409 Conflict (not 500) if Company B
/// tries to upload with the same `client_id`.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn cross_company_client_id_returns_conflict(db: PgPool) {
    let app = setup(db.clone()).await;
    sqlx::query(
        "INSERT INTO core.companies (id, name, legal_name, country_code, currency, default_language)
         VALUES ($1::uuid, 'Company B', 'Company B NV', 'BE', 'EUR', 'en')",
    )
    .bind(COMPANY_B)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles)
         SELECT id, $1::uuid, ARRAY['admin'] FROM core.users WHERE email = $2
         ON CONFLICT DO NOTHING",
    )
    .bind(COMPANY_B)
    .bind(ADMIN)
    .execute(&db)
    .await
    .unwrap();

    let (s, t1) = post(
        &app,
        ADMIN,
        "/api/v1/tickets",
        json!({
            "subject": "Company A",
            "customer_id": ALPHA,
            "contact_email": "a@alpha.example",
            "body": "a"
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{t1}");
    let ticket_a = t1["ticket"]["id"].as_str().unwrap();

    let (s, t2) = post_company(
        &app,
        ADMIN,
        COMPANY_B,
        "/api/v1/tickets",
        json!({
            "subject": "Company B",
            "contact_email": "b@alpha.example",
            "body": "b"
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{t2}");
    let ticket_b = t2["ticket"]["id"].as_str().unwrap();

    let shared_client_id = Uuid::now_v7();
    let img = png_with_tag(0xCC);
    let (s, _, b) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!(
            "/api/v1/tickets/{ticket_a}/attachments?filename=a.png&client_id={shared_client_id}"
        ),
        Some(("image/png", img.clone())),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{}", String::from_utf8_lossy(&b));

    let req = axum::http::Request::builder()
        .method(Method::POST)
        .uri(format!(
            "/api/v1/tickets/{ticket_b}/attachments?filename=b.png&client_id={shared_client_id}"
        ))
        .header("x-dev-user", ADMIN)
        .header("x-company-id", COMPANY_B)
        .header("content-type", "image/png")
        .body(axum::body::Body::from(img))
        .unwrap();
    let res = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    assert_eq!(
        res.status(),
        StatusCode::CONFLICT,
        "Cross-company client_id collision must return 409 Conflict"
    );
}
