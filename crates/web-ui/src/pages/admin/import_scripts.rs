use std::collections::BTreeMap;

use leptos::prelude::*;
use tradocraft_api_client::imports::{
    ImportScript, ImportScriptInputKind, ImportScriptInputs, ImportScriptPreview,
};
use uuid::Uuid;

use super::{begin_file_read, save_file, spawn_api, Feedback, FeedbackView};
use crate::components::async_ops::{bump, is_current};
use crate::pages::set_alive;
use crate::state::AppContext;

#[component]
pub(super) fn ImportScripts(history: ReadSignal<bool>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let scripts = RwSignal::new(Vec::<ImportScript>::new());
    let fb = Feedback::new();
    let generation = StoredValue::new(0);
    let visible = Memo::new(move |_| !history.get());
    Effect::new(move |_| {
        if !visible.get() {
            return;
        }
        let request = bump(generation);
        fb.clear();
        spawn_api(
            ctx,
            |client| async move { client.list_import_scripts().await },
            move |result| {
                if !is_current(generation, request) {
                    return;
                }
                match result {
                    Ok(value) => {
                        set_alive(scripts, value);
                    }
                    Err(error) => {
                        fb.fail(error.user_message());
                    }
                }
            },
        );
    });
    view! {
        <FeedbackView fb prefix="import-scripts" />
        <For each=move || scripts.get() key=|script| script.id.clone()
            children=|script| view! { <ScriptForm script /> } />
    }
}

#[component]
fn ScriptForm(script: ImportScript) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let files = RwSignal::new(BTreeMap::<String, (Uuid, String)>::new());
    let dates = RwSignal::new(BTreeMap::<String, String>::new());
    let preview = RwSignal::new(Option::<ImportScriptPreview>::None);
    let busy = RwSignal::new(false);
    let id = StoredValue::new(script.id);
    let required = script.inputs.len();

    let run = move |_| {
        let inputs = ImportScriptInputs {
            files: files.with_untracked(|files| {
                files
                    .iter()
                    .map(|(key, (id, _))| (key.clone(), *id))
                    .collect()
            }),
            dates: dates.get_untracked(),
        };
        busy.set(true);
        preview.set(None);
        fb.clear();
        let id = id.get_value();
        spawn_api(
            ctx,
            move |client| async move { client.preview_import_script(&id, &inputs).await },
            move |result| {
                if !set_alive(busy, false) {
                    return;
                }
                match result {
                    Ok(value) => preview.set(Some(value)),
                    Err(error) => {
                        fb.fail(error.user_message());
                    }
                }
            },
        );
    };
    let fields = script.inputs.into_iter().map(|field| {
        let key = field.key;
        match field.kind {
            ImportScriptInputKind::Date => view! {
                <label class="tc-field">{field.label}
                    <input type="date" class="tc-input" disabled=move || busy.get()
                        on:input=move |event| {
                            preview.set(None);
                            let value = event_target_value(&event);
                            dates.update(|dates| {
                                if value.is_empty() { dates.remove(&key); }
                                else { dates.insert(key.clone(), value); }
                            });
                        } />
                </label>
            }.into_any(),
            ImportScriptInputKind::File => {
                let display_key = key.clone();
                view! {
                <label class="tc-field">{field.label}
                    <input type="file" accept=".csv,text/csv" class="tc-input" disabled=move || busy.get()
                        on:change=move |event| {
                            preview.set(None);
                            files.update(|files| { files.remove(&key); });
                            busy.set(true);
                            let key = key.clone();
                            begin_file_read(event, 8 * 1024 * 1024, "Choose a CSV up to 8 MiB.", move |result| {
                                let picked = match result {
                                    Ok(picked) => picked,
                                    Err(error) => {
                                        if set_alive(busy, false) && !error.is_empty() { fb.fail(error); }
                                        return;
                                    }
                                };
                                spawn_api(ctx, move |client| async move {
                                    client.upload_import_file(&picked.name, picked.bytes).await
                                }, move |result| {
                                    if !set_alive(busy, false) { return; }
                                    match result {
                                        Ok(file) => files.update(|files| { files.insert(key, (file.id, file.filename)); }),
                                        Err(error) => { fb.fail(error.user_message()); }
                                    }
                                });
                            });
                        } />
                    {move || files.with(|files| files.get(&display_key).map(|(_, name)| name.clone()))}
                </label>
                }.into_any()
            }
        }
    }).collect_view();

    view! {
        <details class="tc-card">
            <summary>{script.label}</summary>
            <FeedbackView fb prefix="import-script" />
            {fields}
            <button type="button" class="tc-btn" on:click=run
                disabled=move || busy.get() || files.with(BTreeMap::len) + dates.with(BTreeMap::len) != required>
                {move || if busy.get() { "Working…" } else { "Preview script" }}
            </button>
            {move || preview.get().map(|result| {
                let issues = result.has_issues;
                view! {
                    <p>{if issues { "Review the script’s issues before importing." } else { "Preview ready." }}</p>
                    {result.files.into_iter().map(|(name, content)| {
                        let label = format!("Download {name}");
                        view! {
                            <button type="button" class="tc-btn" on:click=move |_| {
                                if let Err(error) = save_file(&name, "application/octet-stream", content.as_bytes()) {
                                    fb.fail(error);
                                }
                            }>{label}</button>
                        }
                    }).collect_view()}
                }
            })}
        </details>
    }
}
