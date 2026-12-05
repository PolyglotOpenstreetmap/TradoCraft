//! Helpdesk ticket links and bundles (A9): bundle, related and duplicate links, visible from both
//! tickets, the rules that keep a bundle one level deep, and the bundle mass update with its
//! preview.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, call_raw, setup};
use serde_json::{json, Value};
use sqlx::PgPool;

const SUPPORT: &str = "support@example.com";
const VIEWER: &str = "viewer@example.com";

/// A new ticket from a customer's e-mail; returns its id.
async fn ticket_from(app: &axum::Router, from: &str, subject: &str, n: u32) -> String {
    let raw = format!(
        "From: {from}\r\nTo: sales@example.com\r\nSubject: {subject}\r\nMessage-ID: <link-{n}@test.example>\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nPlease help.\r\n"
    )
    .into_bytes();
    let (status, r) = call_raw(
        app,
        SUPPORT,
        "/api/v1/helpdesk/inbound",
        "message/rfc822",
        raw,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    r["ticket_id"].as_str().unwrap().to_string()
}

async fn api(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, SUPPORT, method, &format!("/api/v1{uri}"), body).await
}

async fn link(app: &axum::Router, id: &str, other: &str, relation: &str) -> (StatusCode, Value) {
    api(
        app,
        Method::POST,
        &format!("/tickets/{id}/links"),
        Some(json!({ "target_id": other, "relation": relation })),
    )
    .await
}

async fn links(app: &axum::Router, id: &str) -> Value {
    let (status, l) = api(app, Method::GET, &format!("/tickets/{id}/links"), None).await;
    assert_eq!(status, StatusCode::OK, "{l}");
    l
}

fn numbers(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|t| t["number"].as_str().unwrap().to_string())
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_link_shows_on_both_tickets_and_can_be_removed(db: PgPool) {
    let app = setup(db).await;
    let a = ticket_from(&app, "anna@alpha.example", "Outage", 1).await;
    let b = ticket_from(&app, "bob@beta.example", "No water", 2).await;
    let c = ticket_from(&app, "cy@gamma.example", "Pump noise", 3).await;

    let (status, from_a) = link(&app, &a, &b, "child").await;
    assert_eq!(status, StatusCode::CREATED, "{from_a}");
    assert_eq!(from_a["children"].as_array().unwrap().len(), 1);
    assert_eq!(from_a["children"][0]["ticket_id"], b.as_str());
    assert_eq!(from_a["children"][0]["status"], "new");

    let from_b = links(&app, &b).await;
    assert_eq!(from_b["parent"]["ticket_id"], a.as_str());
    assert!(from_b["children"].as_array().unwrap().is_empty());

    // Related is symmetric whichever ticket made it.
    assert_eq!(link(&app, &c, &a, "related").await.0, StatusCode::CREATED);
    assert_eq!(numbers(&links(&app, &a).await["related"]).len(), 1);
    assert_eq!(numbers(&links(&app, &c).await["related"]).len(), 1);

    // Both tickets got a note about the link.
    let (_, detail) = api(&app, Method::GET, &format!("/tickets/{b}"), None).await;
    let notes: Vec<&str> = detail["articles"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["kind"] == "note")
        .map(|x| x["body"].as_str().unwrap())
        .collect();
    assert!(
        notes.iter().any(|n| n.contains("joined the bundle")),
        "{notes:?}"
    );

    // Removing it from the child's side clears both.
    let link_id = from_b["parent"]["link_id"].as_str().unwrap();
    let (status, after) = api(
        &app,
        Method::DELETE,
        &format!("/tickets/{b}/links/{link_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{after}");
    assert!(after["parent"].is_null());
    assert!(links(&app, &a).await["children"]
        .as_array()
        .unwrap()
        .is_empty());
    // The link is gone for the other ticket too: a second delete is a 404.
    let (status, _) = api(
        &app,
        Method::DELETE,
        &format!("/tickets/{a}/links/{link_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_bundle_stays_one_level_deep_and_duplicates_have_one_original(db: PgPool) {
    let app = setup(db).await;
    let p = ticket_from(&app, "anna@alpha.example", "Parent", 1).await;
    let c1 = ticket_from(&app, "bob@beta.example", "Child one", 2).await;
    let c2 = ticket_from(&app, "cy@gamma.example", "Child two", 3).await;
    let x = ticket_from(&app, "dee@delta.example", "Other", 4).await;

    assert_eq!(link(&app, &p, &c1, "child").await.0, StatusCode::CREATED);
    // Itself, an already linked pair (any kind), a second parent, a child as parent and a parent as child.
    assert_eq!(
        link(&app, &p, &p, "related").await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(link(&app, &p, &c1, "related").await.0, StatusCode::CONFLICT);
    assert_eq!(
        link(&app, &x, &c1, "child").await.0,
        StatusCode::CONFLICT,
        "one parent only"
    );
    assert_eq!(
        link(&app, &c2, &c1, "child").await.0,
        StatusCode::CONFLICT,
        "a child is not a parent"
    );
    assert_eq!(
        link(&app, &x, &p, "child").await.0,
        StatusCode::CONFLICT,
        "a parent is not a child"
    );
    assert_eq!(link(&app, &c1, &x, "child").await.0, StatusCode::CONFLICT);
    // Parent seen from the other side works the same.
    assert_eq!(link(&app, &c2, &p, "parent").await.0, StatusCode::CREATED);
    assert_eq!(numbers(&links(&app, &p).await["children"]).len(), 2);

    // Duplicates: one original; an original is never a duplicate.
    assert_eq!(
        link(&app, &x, &p, "duplicate_of").await.0,
        StatusCode::CREATED
    );
    let from_p = links(&app, &p).await;
    assert_eq!(from_p["duplicates"][0]["ticket_id"], x.as_str());
    assert_eq!(
        links(&app, &x).await["duplicate_of"]["ticket_id"],
        p.as_str()
    );
    let y = ticket_from(&app, "eve@eps.example", "Third", 5).await;
    assert_eq!(
        link(&app, &x, &y, "duplicate_of").await.0,
        StatusCode::CONFLICT,
        "already a duplicate"
    );
    assert_eq!(
        link(&app, &y, &x, "duplicate_of").await.0,
        StatusCode::CONFLICT,
        "x is a duplicate itself"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn links_need_the_helpdesk_write_permission(db: PgPool) {
    let app = setup(db).await;
    let a = ticket_from(&app, "anna@alpha.example", "A", 1).await;
    let b = ticket_from(&app, "bob@beta.example", "B", 2).await;
    let (status, _) = call(
        &app,
        VIEWER,
        Method::POST,
        &format!("/api/v1/tickets/{a}/links"),
        Some(json!({ "target_id": b, "relation": "related" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn merging_a_ticket_drops_its_links(db: PgPool) {
    let app = setup(db).await;
    // Same customer (same company domain), as a merge requires.
    let a = ticket_from(&app, "anna@alpha.example", "First", 1).await;
    let b = ticket_from(&app, "anna@alpha.example", "Second", 2).await;
    let c = ticket_from(&app, "bob@beta.example", "Elsewhere", 3).await;
    assert_eq!(link(&app, &c, &a, "child").await.0, StatusCode::CREATED);
    let (status, merged) = api(
        &app,
        Method::POST,
        &format!("/tickets/{a}/merge"),
        Some(json!({ "target_id": b })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{merged}");
    assert!(links(&app, &c).await["children"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(links(&app, &a).await["parent"].is_null());
}

fn update(action: &str, extra: Value) -> Value {
    let mut b = json!({ "action": action });
    for (k, v) in extra.as_object().unwrap() {
        b[k] = v.clone();
    }
    b
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_bundle_status_update_is_previewed_then_applied(db: PgPool) {
    let app = setup(db).await;
    let p = ticket_from(&app, "anna@alpha.example", "Outage", 1).await;
    let c1 = ticket_from(&app, "bob@beta.example", "No water", 2).await;
    let c2 = ticket_from(&app, "cy@gamma.example", "No power", 3).await;
    for c in [&c1, &c2] {
        assert_eq!(link(&app, &p, c, "child").await.0, StatusCode::CREATED);
    }
    // c2 is already in the target status: it is left out, not an error.
    let (_, d) = api(&app, Method::GET, &format!("/tickets/{c2}"), None).await;
    let body = json!({
        "subject": d["ticket"]["subject"], "status": "pending_internal", "priority": d["ticket"]["priority"],
        "category": d["ticket"]["category"], "language": d["ticket"]["language"],
        "contact_name": d["ticket"]["contact_name"], "contact_email": d["ticket"]["contact_email"],
        "customer_id": d["ticket"]["customer_id"],
    });
    let (status, saved) = api(&app, Method::PUT, &format!("/tickets/{c2}"), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let (status, preview) = api(
        &app,
        Method::POST,
        &format!("/tickets/{p}/bundle/update"),
        Some(update(
            "status",
            json!({ "status": "pending_internal", "dry_run": true }),
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["dry_run"], true);
    assert_eq!(preview["updated"], 1);
    let outcomes: Vec<&str> = preview["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["outcome"].as_str().unwrap())
        .collect();
    assert_eq!(outcomes, ["would_apply", "skipped"]);
    // The preview changed nothing.
    let (_, still) = api(&app, Method::GET, &format!("/tickets/{c1}"), None).await;
    assert_eq!(still["ticket"]["status"], "new");

    let (status, done) = api(
        &app,
        Method::POST,
        &format!("/tickets/{p}/bundle/update"),
        Some(update("status", json!({ "status": "pending_internal" }))),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!(done["items"][0]["outcome"], "applied");
    let (_, now) = api(&app, Method::GET, &format!("/tickets/{c1}"), None).await;
    assert_eq!(now["ticket"]["status"], "pending_internal");
    // The parent records what was done.
    let (_, parent) = api(&app, Method::GET, &format!("/tickets/{p}"), None).await;
    let last = parent["articles"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert!(
        last["body"].as_str().unwrap().contains("Bundle update"),
        "{last}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_bundle_reply_goes_to_each_customer_and_a_refusal_stops_only_that_child(db: PgPool) {
    let app = setup(db.clone()).await;
    let p = ticket_from(&app, "anna@alpha.example", "Outage", 1).await;
    let c1 = ticket_from(&app, "bob@beta.example", "No water", 2).await;
    let c2 = ticket_from(&app, "cy@gamma.example", "No power", 3).await;
    for c in [&c1, &c2] {
        assert_eq!(link(&app, &p, c, "child").await.0, StatusCode::CREATED);
    }
    // Take away c2's recipient (no contact address, no customer to fall back on).
    sqlx::query(
        "UPDATE helpdesk.tickets SET contact_email = '', customer_id = NULL WHERE id = $1::uuid",
    )
    .bind(&c2)
    .execute(&db)
    .await
    .unwrap();

    let (_, c1_now) = api(&app, Method::GET, &format!("/tickets/{c1}"), None).await;
    let articles_before = c1_now["articles"].as_array().unwrap().len();
    let (status, preview) = api(
        &app,
        Method::POST,
        &format!("/tickets/{p}/bundle/update"),
        Some(update(
            "reply",
            json!({ "body": "We are on it.", "dry_run": true }),
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    let first = &preview["items"][0];
    assert_eq!(first["outcome"], "would_apply");
    assert_eq!(preview["items"][1]["outcome"], "failed");
    assert!(
        preview["items"][1]["reason"]
            .as_str()
            .unwrap()
            .contains("recipient"),
        "{preview}"
    );
    assert_eq!(preview["updated"], 1);
    assert!(
        first["recipient"].as_str().unwrap().contains('@'),
        "{first}"
    );
    let (_, after_preview) = api(&app, Method::GET, &format!("/tickets/{c1}"), None).await;
    assert_eq!(
        after_preview["articles"].as_array().unwrap().len(),
        articles_before,
        "a preview sends nothing"
    );
    assert_eq!(after_preview["ticket"]["status"], "new");

    let (status, done) = api(
        &app,
        Method::POST,
        &format!("/tickets/{p}/bundle/update"),
        Some(update("reply", json!({ "body": "We are on it." }))),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!(done["items"][0]["outcome"], "applied");
    assert_eq!(done["items"][1]["outcome"], "failed", "{done}");
    let (_, after) = api(&app, Method::GET, &format!("/tickets/{c1}"), None).await;
    let out = after["articles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["kind"] == "email_out")
        .expect("queued reply")
        .clone();
    assert_eq!(out["delivery"], "queued");
    assert_eq!(after["ticket"]["status"], "pending_customer");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_bundle_update_is_validated(db: PgPool) {
    let app = setup(db).await;
    let p = ticket_from(&app, "anna@alpha.example", "Lonely", 1).await;
    let c = ticket_from(&app, "bob@beta.example", "Child", 2).await;
    let stranger = ticket_from(&app, "cy@gamma.example", "Stranger", 3).await;
    let url = format!("/tickets/{p}/bundle/update");
    // No bundle yet.
    let (status, _) = api(
        &app,
        Method::POST,
        &url,
        Some(update("note", json!({ "body": "x" }))),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(link(&app, &p, &c, "child").await.0, StatusCode::CREATED);
    for bad in [
        update("note", json!({ "body": "  " })),
        update("reply", json!({})),
        update("status", json!({})),
        update("status", json!({ "status": "bogus" })),
        update("note", json!({ "body": "x", "child_ids": [stranger] })),
    ] {
        let (status, r) = api(&app, Method::POST, &url, Some(bad.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {r}");
    }
    // Without the helpdesk write permission nothing goes out.
    let (status, _) = call(
        &app,
        VIEWER,
        Method::POST,
        &format!("/api/v1{url}"),
        Some(update("reply", json!({ "body": "x" }))),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn bundled_ticket_list_filters_before_pagination(db: PgPool) {
    let app = setup(db).await;
    let parent = ticket_from(&app, "anna@alpha.example", "Storm outage", 1).await;
    let child = ticket_from(&app, "bob@beta.example", "Storm report", 2).await;
    let related = ticket_from(&app, "cy@gamma.example", "Storm check", 3).await;
    let (status, bundle) = link(&app, &parent, &child, "child").await;
    assert_eq!(status, StatusCode::CREATED, "{bundle}");
    assert_eq!(
        link(&app, &parent, &related, "related").await.0,
        StatusCode::CREATED
    );

    let (status, all) = api(&app, Method::GET, "/tickets?q=Storm&bundled=false", None).await;
    assert_eq!(status, StatusCode::OK, "{all}");
    assert_eq!(all["total"], 3);
    for ticket in all["items"].as_array().unwrap() {
        assert_eq!(ticket["bundled"], ticket["id"] != related.as_str());
    }

    let mut ids = Vec::new();
    for offset in [0, 1] {
        let (status, page) = api(
            &app,
            Method::GET,
            &format!("/tickets?q=Storm&status=active&bundled=true&limit=1&offset={offset}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{page}");
        assert_eq!(page["total"], 2);
        let items = page["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["bundled"], true);
        ids.push(items[0]["id"].as_str().unwrap().to_string());
    }
    assert!(ids.contains(&parent) && ids.contains(&child));

    let link_id = bundle["children"][0]["link_id"].as_str().unwrap();
    assert_eq!(
        api(
            &app,
            Method::DELETE,
            &format!("/tickets/{parent}/links/{link_id}"),
            None
        )
        .await
        .0,
        StatusCode::OK,
    );
    let (status, filtered) = api(&app, Method::GET, "/tickets?bundled=true", None).await;
    assert_eq!(status, StatusCode::OK, "{filtered}");
    assert_eq!(filtered["total"], 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn prepared_bundle_replies_queue_only_the_reviewed_localized_messages(db: PgPool) {
    let app = setup(db.clone()).await;
    let parent = ticket_from(&app, "anna@alpha.example", "Outage", 1).await;
    let dutch = ticket_from(&app, "jan.peeters@alpha.example", "Dutch child", 2).await;
    let french = ticket_from(&app, "marie.dupont@beta.example", "French child", 3).await;
    let unknown = ticket_from(&app, "unknown@example.test", "Unknown contact", 4).await;
    for child in [&dutch, &french, &unknown] {
        assert_eq!(
            link(&app, &parent, child, "child").await.0,
            StatusCode::CREATED
        );
    }
    let (status, answer) = api(&app, Method::POST, "/prepared-answers", Some(json!({
        "code": "outage", "name": "Outage restored",
        "texts": [
            {"language":"nl","subject":"Hersteld","body":"{{contact.salutation}} De storing is opgelost."},
            {"language":"en","subject":"Restored","body":"{{contact.salutation}} The outage is resolved."}
        ]
    }))).await;
    assert_eq!(status, StatusCode::CREATED, "{answer}");
    let uri = format!("/tickets/{parent}/bundle/update");
    let (status, preview) = api(
        &app,
        Method::POST,
        &uri,
        Some(json!({
            "action": "reply", "answer_id": answer["id"], "dry_run": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["updated"], 2);
    let items = preview["items"].as_array().unwrap();
    let nl = items.iter().find(|i| i["ticket_id"] == dutch).unwrap();
    let fr = items.iter().find(|i| i["ticket_id"] == french).unwrap();
    let refused = items.iter().find(|i| i["ticket_id"] == unknown).unwrap();
    assert_eq!(refused["outcome"], "failed");
    assert_eq!(
        nl["reply_preview"]["body"],
        "Geachte heer Peeters, De storing is opgelost."
    );
    assert_eq!(nl["reply_preview"]["language"], "nl");
    assert_eq!(nl["reply_preview"]["fallback"], false);
    assert_eq!(
        fr["reply_preview"]["body"],
        "Dear Ms. Dupont, The outage is resolved."
    );
    assert_eq!(fr["reply_preview"]["language"], "en");
    assert_eq!(fr["reply_preview"]["fallback"], true);

    let apply = json!({
        "action": "reply", "answer_id": answer["id"], "child_ids": [&dutch, &french],
        "preview_tokens": {
            (&dutch): nl["reply_preview"]["token"],
            (&french): fr["reply_preview"]["token"]
        }
    });
    let count = || {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM helpdesk.articles WHERE kind = 'email_out'",
        )
        .fetch_one(&db)
    };
    assert_eq!(count().await.unwrap(), 0, "previews never queue mail");
    assert_eq!(
        api(
            &app,
            Method::POST,
            &uri,
            Some(json!({
                "action": "reply", "answer_id": answer["id"], "child_ids": [&dutch]
            }))
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    sqlx::query(
        "UPDATE helpdesk.tickets SET contact_email = 'changed@beta.example' WHERE id = $1::uuid",
    )
    .bind(&french)
    .execute(&db)
    .await
    .unwrap();
    let (status, result) = api(&app, Method::POST, &uri, Some(apply.clone())).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["updated"], 1);
    let queued: (String, String, String, String) = sqlx::query_as(
        "SELECT subject, body, language::text, to_addresses[1] FROM helpdesk.articles WHERE kind = 'email_out'",
    ).fetch_one(&db).await.unwrap();
    assert_eq!(queued.0, nl["reply_preview"]["subject"].as_str().unwrap());
    assert_eq!(queued.1, nl["reply_preview"]["body"].as_str().unwrap());
    assert_eq!(queued.2, "nl");
    assert_eq!(queued.3, "jan.peeters@alpha.example");
    let (_, replay) = api(&app, Method::POST, &uri, Some(apply)).await;
    assert_eq!(replay["updated"], 0);
    assert_eq!(count().await.unwrap(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn closing_bundle_children_rechecks_checklists_at_apply(db: PgPool) {
    let app = setup(db.clone()).await;
    let parent = ticket_from(&app, "anna@alpha.example", "Outage", 1).await;
    let changed = ticket_from(&app, "bob@beta.example", "Needs follow-up", 2).await;
    let ready = ticket_from(&app, "cy@gamma.example", "Resolved", 3).await;
    for child in [&changed, &ready] {
        assert_eq!(
            link(&app, &parent, child, "child").await.0,
            StatusCode::CREATED
        );
    }
    let team = uuid::Uuid::now_v7();
    sqlx::query(
        "INSERT INTO helpdesk.teams (id, company_id, name, require_checklist_done)
         SELECT $1, company_id, 'Close checks', true FROM helpdesk.tickets WHERE id = $2::uuid",
    )
    .bind(team)
    .bind(&changed)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query("UPDATE helpdesk.tickets SET team_id = $2 WHERE id = $1::uuid")
        .bind(&changed)
        .bind(team)
        .execute(&db)
        .await
        .unwrap();
    let uri = format!("/tickets/{parent}/bundle/update");
    let (status, preview) = api(
        &app,
        Method::POST,
        &uri,
        Some(json!({
            "action": "status", "status": "closed", "dry_run": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["updated"], 2);

    sqlx::query(
        "INSERT INTO helpdesk.ticket_checklist_items (id, ticket_id, position, description)
         VALUES ($1, $2::uuid, 1, 'Confirm the fix')",
    )
    .bind(uuid::Uuid::now_v7())
    .bind(&changed)
    .execute(&db)
    .await
    .unwrap();
    let (status, result) = api(
        &app,
        Method::POST,
        &uri,
        Some(json!({
            "action": "status", "status": "closed", "child_ids": [&changed, &ready]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["updated"], 1);
    let refused = result["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["ticket_id"] == changed)
        .unwrap();
    assert_eq!(refused["outcome"], "failed");
    assert!(refused["reason"].as_str().unwrap().contains("checklist"));
    for (id, expected) in [(changed, "new"), (ready, "closed")] {
        let (status, detail) = api(&app, Method::GET, &format!("/tickets/{id}"), None).await;
        assert_eq!(status, StatusCode::OK, "{detail}");
        assert_eq!(detail["ticket"]["status"], expected);
    }
}
