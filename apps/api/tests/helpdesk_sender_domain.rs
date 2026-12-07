//! Incoming mail is matched to a customer by the sender's exact domain.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, call_raw, setup};
use serde_json::Value;
use sqlx::PgPool;

const ALPHA: &str = "00000000-0000-7000-8000-000000000401"; // info@alpha.example
const SUPPORT: &str = "support@example.com";

async fn ticket_from(app: &axum::Router, from: &str) -> Value {
    let raw = format!(
        "From: {from}\r\nTo: sales@example.com\r\nSubject: Question from {from}\r\n\
         Content-Type: text/plain; charset=utf-8\r\n\r\nHello\r\n"
    )
    .into_bytes();
    let (status, imported) = call_raw(
        app,
        SUPPORT,
        "/api/v1/helpdesk/inbound",
        "message/rfc822",
        raw,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{imported}");
    let id = imported["ticket_id"].as_str().expect("a ticket");
    let (status, ticket) = call(
        app,
        SUPPORT,
        Method::GET,
        &format!("/api/v1/tickets/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ticket}");
    ticket["ticket"].clone()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn wildcards_in_the_sender_domain_match_nothing(db: PgPool) {
    let app = setup(db).await;

    let known = ticket_from(&app, "someone@alpha.example").await;
    assert_eq!(known["customer_id"], ALPHA, "{known}");

    for from in ["someone@alph_.example", "someone@%.example"] {
        let unknown = ticket_from(&app, from).await;
        assert!(unknown["customer_id"].is_null(), "{unknown}");
    }
}
