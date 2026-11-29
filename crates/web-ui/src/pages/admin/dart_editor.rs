//! Browser-local Dart source drafts for administrators.

use leptos::prelude::*;

use super::{begin_file_read, save_file, Feedback, FeedbackView};
use crate::{api::ConnectionMode, pages::set_alive, state::AppContext};

const MAX_SOURCE_BYTES: usize = 256 * 1024;

#[cfg(target_arch = "wasm32")]
fn browser_storage() -> Result<web_sys::Storage, String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .ok_or_else(|| "Browser storage is unavailable.".into())
}

#[cfg(target_arch = "wasm32")]
fn load_draft(key: &str) -> Result<String, String> {
    browser_storage()?
        .get_item(key)
        .map(Option::unwrap_or_default)
        .map_err(|_| "The browser could not read the draft.".into())
}

#[cfg(not(target_arch = "wasm32"))]
fn load_draft(_: &str) -> Result<String, String> {
    Ok(String::new())
}

#[cfg(target_arch = "wasm32")]
fn save_draft(key: &str, source: &str) -> Result<(), String> {
    browser_storage()?
        .set_item(key, source)
        .map_err(|_| "The browser could not save the draft.".into())
}

#[cfg(not(target_arch = "wasm32"))]
fn save_draft(_: &str, _: &str) -> Result<(), String> {
    Err("Saving drafts needs the browser build.".into())
}

#[component]
pub(super) fn DartEditor() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let source = RwSignal::new(String::new());
    let saved_source = RwSignal::new(String::new());
    let reading = RwSignal::new(false);
    let key = Memo::new(move |_| {
        ctx.session.with(|session| {
            let session = session.as_ref()?;
            let me = &session.me;
            let backend = match &session.connection {
                ConnectionMode::Live(connection) => {
                    crate::api::resolve_base_url(&connection.base_url)
                }
                ConnectionMode::MockDemo => "demo".into(),
            };
            me.has_permission("users.admin").then(|| {
                format!(
                    "tradocraft.dart-draft/{}/{}/{}",
                    me.company.id, me.user_id, backend
                )
            })
        })
    });

    Effect::new(move |_| {
        let current = key.get();
        reading.set(false);
        fb.clear();
        let draft = match current.as_deref().map(load_draft).transpose() {
            Ok(draft) => draft.unwrap_or_default(),
            Err(error) => {
                fb.fail(error);
                String::new()
            }
        };
        saved_source.set(draft.clone());
        source.set(draft);
    });

    let open = move |event| {
        let Some(request_key) = key.get_untracked() else {
            return;
        };
        reading.set(true);
        fb.clear();
        begin_file_read(
            event,
            MAX_SOURCE_BYTES,
            "Choose a Dart file up to 256 KiB.",
            move |result| {
                if key.try_get_untracked().flatten().as_ref() != Some(&request_key)
                    || !set_alive(reading, false)
                {
                    return;
                }
                match result {
                    Ok(file) => match String::from_utf8(file.bytes) {
                        Ok(text) => source.set(text),
                        Err(_) => {
                            fb.fail("Choose a UTF-8 Dart source file.");
                        }
                    },
                    Err(error) if !error.is_empty() => {
                        fb.fail(error);
                    }
                    Err(_) => {}
                }
            },
        );
    };

    let save = move |_| {
        let Some(key) = key.get_untracked() else {
            return;
        };
        let text = source.get_untracked();
        if text.len() > MAX_SOURCE_BYTES {
            fb.fail("Drafts can be up to 256 KiB.");
            return;
        }
        match save_draft(&key, &text) {
            Ok(()) => {
                saved_source.set(text);
                fb.ok("Draft saved in this browser.");
            }
            Err(error) => {
                fb.fail(error);
            }
        }
    };

    let download = move |_| {
        if let Err(error) = source.with_untracked(|text| {
            save_file(
                "import_script.dart",
                "text/plain;charset=utf-8",
                text.as_bytes(),
            )
        }) {
            fb.fail(error);
        }
    };

    view! {
        <details class="tc-card" data-target="dart-editor">
            <summary>"Dart editor"</summary>
            <p>"Edit a draft here, then download the source for review and server installation."</p>
            <FeedbackView fb prefix="dart-editor" />
            <label class="tc-field">
                "Open Dart source"
                <input type="file" class="tc-input" accept=".dart"
                    disabled=move || reading.get() || key.get().is_none()
                    on:change=open />
            </label>
            <label class="tc-field">
                "Dart source"
                <textarea class="tc-input" rows="18" spellcheck="false" autocapitalize="off"
                    style="font-family: monospace; tab-size: 2; resize: vertical;"
                    disabled=move || reading.get() || key.get().is_none()
                    prop:value=move || source.get()
                    on:input=move |event| {
                        fb.clear();
                        source.set(event_target_value(&event));
                    } />
            </label>
            <div class="tc-inline-tabs">
                <button type="button" class="tc-btn" on:click=save
                    disabled=move || reading.get() || key.get().is_none()
                        || source.with(|text| saved_source.with(|saved| text == saved))>
                    "Save browser draft"
                </button>
                <button type="button" class="tc-btn" on:click=download
                    disabled=move || reading.get() || source.with(String::is_empty)>
                    "Download .dart"
                </button>
            </div>
        </details>
    }
}
