//! The colleague list names people for assignment pickers and nothing more.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, setup};
use sqlx::PgPool;

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn colleague_list_has_no_emails_or_roles(db: PgPool) {
    let app = setup(db).await;

    for user in ["viewer@example.com", "admin@example.com"] {
        let (status, body) = call(&app, user, Method::GET, "/api/v1/users", None).await;
        assert_eq!(status, StatusCode::OK, "{user}: {body}");
        let users = body.as_array().expect("a list");
        assert!(!users.is_empty());
        for entry in users {
            let mut keys: Vec<&str> = entry
                .as_object()
                .expect("an object")
                .keys()
                .map(String::as_str)
                .collect();
            keys.sort_unstable();
            assert_eq!(keys, ["display_name", "id", "technician"], "{user}");
        }
        // Field service forms still need to know who can be sent to a job.
        assert!(users.iter().any(|u| u["technician"] == true), "{body}");
        assert!(users.iter().any(|u| u["technician"] == false), "{body}");
    }
}
