//! Private editor snapshots and conditional draft updates.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::customer_details::encode_segment;
use crate::{ApiError, Client};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorDraft {
    pub revision: Uuid,
    pub record_version: String,
    pub content: Value,
}

#[derive(Serialize)]
struct DraftUpdate<'a> {
    expected_revision: Option<Uuid>,
    #[serde(flatten)]
    draft: &'a EditorDraft,
}

impl Client {
    pub async fn editor_draft(
        &self,
        kind: &str,
        id: Uuid,
    ) -> Result<Option<EditorDraft>, ApiError> {
        self.get_json(
            &format!(
                "/api/v1/me/editor-drafts/{kind}/{id}",
                kind = encode_segment(kind)
            ),
            &(),
        )
        .await
    }

    pub async fn save_editor_draft(
        &self,
        kind: &str,
        id: Uuid,
        expected_revision: Option<Uuid>,
        draft: &EditorDraft,
    ) -> Result<(), ApiError> {
        self.put_json_empty(
            &format!(
                "/api/v1/me/editor-drafts/{kind}/{id}",
                kind = encode_segment(kind)
            ),
            &DraftUpdate {
                expected_revision,
                draft,
            },
        )
        .await
    }

    pub async fn delete_editor_draft(
        &self,
        kind: &str,
        id: Uuid,
        revision: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/me/editor-drafts/{kind}/{id}/{revision}",
            kind = encode_segment(kind)
        ))
        .await
    }
}
