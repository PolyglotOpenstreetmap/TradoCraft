//! Relay committed incoming-mail changes from PostgreSQL to the API's live event hub.

use std::time::Duration;

use chrono::Utc;
use serde::Deserialize;
use sqlx::{postgres::PgListener, PgConnection, PgPool};
use tokio::task::JoinHandle;
use tradocraft_core::live_events::{LiveEvents, RecordEvent};
use uuid::Uuid;

const CHANNEL: &str = "tradocraft_helpdesk_inbound";

#[derive(Deserialize)]
struct InboundChange {
    company_id: Uuid,
    ticket_id: Uuid,
    version: i64,
    sender: String,
}

pub(crate) async fn notify(
    conn: &mut PgConnection,
    company_id: Uuid,
    ticket_id: Uuid,
    sender: &str,
) -> sqlx::Result<()> {
    // Limit untrusted header text so the JSON fits PostgreSQL's notification payload limit.
    let sender: String = sender.trim().chars().take(120).collect();
    sqlx::query(
        "SELECT pg_notify($1, json_build_object(
            'company_id', company_id, 'ticket_id', id, 'version', version, 'sender', $4::text
         )::text)
         FROM helpdesk.tickets WHERE company_id = $2 AND id = $3",
    )
    .bind(CHANNEL)
    .bind(company_id)
    .bind(ticket_id)
    .bind(sender)
    .execute(conn)
    .await?;
    Ok(())
}

/// Subscribe before serving requests so the API can relay events from any mailbox worker.
pub async fn start(db: &PgPool, events: LiveEvents) -> sqlx::Result<JoinHandle<()>> {
    let mut listener = PgListener::connect_with(db).await?;
    listener.listen(CHANNEL).await?;
    Ok(tokio::spawn(async move {
        loop {
            let notification = match listener.recv().await {
                Ok(notification) => notification,
                Err(sqlx::Error::PoolClosed) => break,
                Err(error) => {
                    tracing::warn!(%error, "helpdesk inbound event listener failed; retrying");
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    continue;
                }
            };
            let Ok(change) = serde_json::from_str::<InboundChange>(notification.payload()) else {
                tracing::warn!("invalid helpdesk inbound event");
                continue;
            };
            events.publish(RecordEvent {
                company_id: change.company_id,
                shared: false,
                entity_type: "ticket".into(),
                record_id: change.ticket_id,
                version: change.version,
                changed_by_id: Uuid::nil(),
                changed_by_name: if change.sender.is_empty() {
                    "Email".into()
                } else {
                    change.sender
                },
                kind: "note".into(),
                summary: None,
                at: Utc::now(),
            });
        }
    }))
}
