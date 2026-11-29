//! Local recovery and server synchronization for private editor drafts.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    time::Duration,
};

use leptos::{leptos_dom::helpers::set_timeout, task::spawn_local};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tradocraft_api_client::{editor_drafts::EditorDraft, ApiError, Client};
use uuid::Uuid;

use crate::api::ConnectionMode;
use crate::components::async_ops::live_client;
use crate::state::ActiveSession;

thread_local! {
    static SCHEDULED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static SUBMIT_GEN: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
}

#[derive(Clone)]
pub(crate) struct DraftLocation {
    client: Client,
    key: String,
    kind: &'static str,
    id: Uuid,
    default_minutes: i32,
}

#[derive(Serialize, Deserialize)]
struct Journal {
    draft: EditorDraft,
    /// The server revision this local draft was derived from, if any.
    #[serde(default)]
    base_revision: Option<Uuid>,
    /// A successful business operation happened before cleanup could reach the server.
    submitted: bool,
}

impl DraftLocation {
    pub(crate) fn new(session: &ActiveSession, kind: &'static str, id: Uuid) -> Option<Self> {
        let ConnectionMode::Live(connection) = &session.connection else {
            return None;
        };
        let key = format!(
            "tradocraft.editor-draft:{}:{}:{}:{kind}:{id}",
            connection.base_url, session.me.company.id, session.me.user_id
        );
        Some(Self {
            client: live_client(&session.connection).ok()?,
            key,
            kind,
            id,
            default_minutes: session.me.company.autosave_minutes,
        })
    }

    #[cfg(target_arch = "wasm32")]
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    #[cfg(target_arch = "wasm32")]
    fn journal(&self) -> Option<Journal> {
        serde_json::from_str(&Self::storage()?.get_item(&self.key).ok()??).ok()
    }

    #[cfg(target_arch = "wasm32")]
    fn write(&self, journal: &Journal) {
        if let (Some(storage), Ok(json)) = (Self::storage(), serde_json::to_string(journal)) {
            let _ = storage.set_item(&self.key, &json);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn forget(&self, revision: Uuid) {
        if self.journal().is_some_and(|j| j.draft.revision == revision) {
            if let Some(storage) = Self::storage() {
                let _ = storage.remove_item(&self.key);
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn journal(&self) -> Option<Journal> {
        None
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn write(&self, _journal: &Journal) {}

    #[cfg(not(target_arch = "wasm32"))]
    fn forget(&self, _revision: Uuid) {}

    pub(crate) fn local_draft(&self) -> Option<EditorDraft> {
        self.journal().filter(|j| !j.submitted).map(|j| j.draft)
    }

    pub(crate) async fn recover(&self) -> Option<EditorDraft> {
        let submit_gen = SUBMIT_GEN.with_borrow(|gens| gens.get(&self.key).copied().unwrap_or(0));
        let remote = self.client.editor_draft(self.kind, self.id).await;
        if SUBMIT_GEN.with_borrow(|gens| gens.get(&self.key).copied().unwrap_or(0)) != submit_gen {
            return None;
        }
        let local = self.journal();
        let remote = match remote {
            Ok(remote) => remote,
            Err(_) => {
                if local.is_some() {
                    self.queue_sync();
                }
                return local.filter(|j| !j.submitted).map(|j| j.draft);
            }
        };
        if let Some(journal) = local {
            if journal.submitted {
                self.delete_submitted(&journal).await;
                return remote.filter(|d| {
                    d.revision != journal.draft.revision
                        && Some(d.revision) != journal.base_revision
                        && !d.content.is_null()
                });
            }
            if remote.as_ref().is_none_or(|d| {
                (d.revision == journal.draft.revision && !d.content.is_null())
                    || Some(d.revision) == journal.base_revision
            }) {
                self.queue_sync();
                return Some(journal.draft);
            }
        }
        let remote = match remote {
            Some(draft) if draft.content.is_null() => {
                if let Some(local) = self
                    .local_draft()
                    .filter(|local| local.revision == draft.revision)
                {
                    self.forget(local.revision);
                }
                return None;
            }
            remote => remote,
        };
        if let Some(draft) = &remote {
            self.write(&Journal {
                draft: draft.clone(),
                base_revision: Some(draft.revision),
                submitted: false,
            });
        }
        remote
    }

    pub(crate) fn edit(&self, record_version: String, content: Value) {
        let existing = self.journal().filter(|j| !j.submitted);
        if existing
            .as_ref()
            .is_some_and(|j| j.draft.content == content)
        {
            return;
        }
        let draft = EditorDraft {
            revision: Uuid::new_v4(),
            record_version,
            content,
        };
        self.write(&Journal {
            draft,
            base_revision: existing.and_then(|j| j.base_revision),
            submitted: false,
        });
        self.queue_sync();
    }

    fn queue_sync(&self) {
        let location = self.clone();
        if SCHEDULED.with_borrow_mut(|scheduled| scheduled.insert(location.key.clone())) {
            spawn_local(async move {
                let minutes = location.autosave_minutes().await;
                if minutes == 0 {
                    SCHEDULED.with_borrow_mut(|scheduled| scheduled.remove(&location.key));
                } else {
                    location.schedule(Duration::from_secs(minutes as u64 * 60));
                }
            });
        }
    }

    async fn autosave_minutes(&self) -> i32 {
        self.client
            .get_preferences()
            .await
            .ok()
            .and_then(|prefs| prefs.autosave_minutes)
            .unwrap_or(self.default_minutes)
    }

    fn schedule(self, delay: Duration) {
        set_timeout(
            move || {
                spawn_local(async move {
                    let done = self.sync().await;
                    if done {
                        SCHEDULED.with_borrow_mut(|scheduled| scheduled.remove(&self.key));
                    } else {
                        self.schedule(Duration::from_secs(10));
                    }
                })
            },
            delay,
        );
    }

    pub(crate) fn flush(&self) {
        let location = self.clone();
        spawn_local(async move {
            if location.autosave_minutes().await > 0 {
                location.sync().await;
            }
        });
    }

    /// Returns whether the local snapshot was synchronized, superseded or cleared.
    async fn sync(&self) -> bool {
        let Some(journal) = self.journal() else {
            return true;
        };
        if journal.submitted {
            return self.delete_submitted(&journal).await;
        }
        let draft = journal.draft;
        let Ok(remote) = self.client.editor_draft(self.kind, self.id).await else {
            return false;
        };
        if let Some(remote_draft) = &remote {
            if remote_draft.revision == draft.revision {
                if remote_draft.content.is_null() {
                    self.forget(draft.revision);
                } else if self
                    .journal()
                    .is_some_and(|j| !j.submitted && j.draft.revision == draft.revision)
                {
                    self.write(&Journal {
                        draft: draft.clone(),
                        base_revision: Some(draft.revision),
                        submitted: false,
                    });
                }
                return self.finish_sync_check(draft.revision).await;
            }
            if Some(remote_draft.revision) != journal.base_revision {
                return self.finish_sync_check(draft.revision).await;
            }
        }
        if self
            .local_draft()
            .is_none_or(|d| d.revision != draft.revision)
        {
            return self.finish_sync_check(draft.revision).await;
        }
        match self
            .client
            .save_editor_draft(self.kind, self.id, remote.map(|d| d.revision), &draft)
            .await
        {
            Ok(()) => {
                if self
                    .journal()
                    .is_some_and(|j| !j.submitted && j.draft.revision == draft.revision)
                {
                    self.write(&Journal {
                        draft: draft.clone(),
                        base_revision: Some(draft.revision),
                        submitted: false,
                    });
                }
                self.finish_sync_check(draft.revision).await
            }
            Err(ApiError::Http { status: 409, .. }) => self.finish_sync_check(draft.revision).await,
            Err(_) => false,
        }
    }

    async fn finish_sync_check(&self, synced_revision: Uuid) -> bool {
        match self.journal() {
            None => true,
            Some(j) if j.submitted => self.delete_submitted(&j).await,
            Some(j) => j.draft.revision == synced_revision,
        }
    }

    pub(crate) fn submitted(&self, draft: &EditorDraft) {
        SUBMIT_GEN.with_borrow_mut(|gens| {
            let entry = gens.entry(self.key.clone()).or_insert(0);
            *entry += 1;
        });
        let base_revision = self
            .journal()
            .filter(|j| j.draft.revision == draft.revision)
            .and_then(|j| j.base_revision);
        let journal = Journal {
            draft: draft.clone(),
            base_revision,
            submitted: true,
        };
        if self
            .local_draft()
            .is_some_and(|d| d.revision == draft.revision)
        {
            self.write(&journal);
        }
        let location = self.clone();
        spawn_local(async move {
            if !location.delete_submitted(&journal).await {
                location.queue_sync();
            }
        });
    }

    async fn delete_submitted(&self, journal: &Journal) -> bool {
        if let Some(base) = journal.base_revision {
            if base != journal.draft.revision
                && self
                    .client
                    .delete_editor_draft(self.kind, self.id, base)
                    .await
                    .is_err()
            {
                return false;
            }
        }
        if self
            .client
            .delete_editor_draft(self.kind, self.id, journal.draft.revision)
            .await
            .is_ok()
        {
            self.forget(journal.draft.revision);
            return true;
        }
        false
    }
}
