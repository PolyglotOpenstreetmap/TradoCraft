//! Private snapshots of unsent or unsaved editor content.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{AppError, AppResult, AppState, CurrentUser, Permission};

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct EditorDraft {
    pub revision: Uuid,
    pub record_version: String,
    pub content: Value,
}

#[derive(Deserialize, ToSchema)]
struct SaveEditorDraft {
    expected_revision: Option<Uuid>,
    revision: Uuid,
    record_version: String,
    content: Value,
}

async fn authorize(db: &PgPool, user: &CurrentUser, kind: &str, id: Uuid) -> AppResult<()> {
    let sql = match kind {
        "ticket_reply" => {
            user.require(Permission::HelpdeskReply)?;
            "SELECT EXISTS(SELECT 1 FROM helpdesk.tickets WHERE company_id = $1 AND id = $2)"
        }
        "ticket_note" => {
            user.require(Permission::HelpdeskWrite)?;
            "SELECT EXISTS(SELECT 1 FROM helpdesk.tickets WHERE company_id = $1 AND id = $2)"
        }
        "kb_article" => {
            user.require(Permission::KbWrite)?;
            if id.is_nil() {
                return Ok(());
            }
            "SELECT EXISTS(SELECT 1 FROM kb.entries WHERE company_id = $1 AND id = $2)"
        }
        "quotation_remarks" => {
            user.require(Permission::QuotationsWrite)?;
            "SELECT EXISTS(SELECT 1 FROM sales.quotations WHERE company_id = $1 AND id = $2)"
        }
        _ => return Err(AppError::NotFound("editor kind")),
    };
    let exists: bool = sqlx::query_scalar(sql)
        .bind(user.company_id)
        .bind(id)
        .fetch_one(db)
        .await?;
    if !exists {
        return Err(AppError::NotFound("record"));
    }
    Ok(())
}

#[utoipa::path(get, path = "/me/editor-drafts/{kind}/{id}", tag = "core",
    params(("kind" = String, Path), ("id" = Uuid, Path)),
    responses((status = 200, body = Option<EditorDraft>), (status = 404, body = crate::error::ErrorBody)))]
async fn get_draft(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((kind, id)): Path<(String, Uuid)>,
) -> AppResult<Json<Option<EditorDraft>>> {
    authorize(&state.db, &user, &kind, id).await?;
    let draft = sqlx::query_as(
        "SELECT revision, record_version, COALESCE(content, 'null'::jsonb) AS content FROM core.editor_drafts
         WHERE company_id = $1 AND user_id = $2 AND kind = $3 AND record_id = $4",
    )
    .bind(user.company_id)
    .bind(user.user_id)
    .bind(kind)
    .bind(id)
    .fetch_optional(&state.db)
    .await?;
    Ok(Json(draft))
}

#[utoipa::path(put, path = "/me/editor-drafts/{kind}/{id}", tag = "core",
    params(("kind" = String, Path), ("id" = Uuid, Path)),
    request_body = SaveEditorDraft,
    responses((status = 204, description = "Draft saved"), (status = 409, body = crate::error::ErrorBody)))]
async fn put_draft(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((kind, id)): Path<(String, Uuid)>,
    Json(input): Json<SaveEditorDraft>,
) -> AppResult<StatusCode> {
    authorize(&state.db, &user, &kind, id).await?;
    if input.content.is_null() {
        return Err(AppError::Validation(
            "editor draft content is required".into(),
        ));
    }
    if input.record_version.len() > 128 || input.content.to_string().len() > 512 * 1024 {
        return Err(AppError::Validation("editor draft is too large".into()));
    }
    let statement = if input.expected_revision.is_some() {
        "UPDATE core.editor_drafts SET revision = $5, record_version = $6, content = $7
         WHERE company_id = $1 AND user_id = $2 AND kind = $3 AND record_id = $4
           AND ((revision = $8 AND revision < $5) OR (revision = $5 AND content IS NOT NULL))"
    } else {
        "INSERT INTO core.editor_drafts (company_id, user_id, kind, record_id, revision, record_version, content)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (company_id, user_id, kind, record_id) DO UPDATE
         SET revision = EXCLUDED.revision, record_version = EXCLUDED.record_version, content = EXCLUDED.content
         WHERE (core.editor_drafts.content IS NULL AND core.editor_drafts.revision < EXCLUDED.revision)
            OR (core.editor_drafts.content IS NOT NULL AND core.editor_drafts.revision = EXCLUDED.revision)"
    };
    let mut query = sqlx::query(statement)
        .bind(user.company_id)
        .bind(user.user_id)
        .bind(kind)
        .bind(id)
        .bind(input.revision)
        .bind(input.record_version)
        .bind(input.content);
    if let Some(expected) = input.expected_revision {
        query = query.bind(expected);
    }
    if query.execute(&state.db).await?.rows_affected() == 0 {
        return Err(AppError::ConflictCode(
            "draft_changed",
            "The draft changed in another editor.".into(),
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/me/editor-drafts/{kind}/{id}/{revision}", tag = "core",
    params(("kind" = String, Path), ("id" = Uuid, Path), ("revision" = Uuid, Path)),
    responses((status = 204, description = "Matching draft removed")))]
async fn delete_draft(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((kind, id, revision)): Path<(String, Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    authorize(&state.db, &user, &kind, id).await?;
    sqlx::query(
        "INSERT INTO core.editor_drafts (company_id, user_id, kind, record_id, revision, record_version)
         VALUES ($1, $2, $3, $4, $5, '')
         ON CONFLICT (company_id, user_id, kind, record_id) DO UPDATE
         SET revision = EXCLUDED.revision, record_version = '', content = NULL
         WHERE core.editor_drafts.revision <= EXCLUDED.revision",
    )
    .bind(user.company_id)
    .bind(user.user_id)
    .bind(kind)
    .bind(id)
    .bind(revision)
    .execute(&state.db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_draft, put_draft))
        .routes(routes!(delete_draft))
}
