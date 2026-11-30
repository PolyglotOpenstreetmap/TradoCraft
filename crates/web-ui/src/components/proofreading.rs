use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use tradocraft_api_client::helpdesk::{ProofreadingMatch, WritingSettings};

use crate::components::async_ops::{set_alive, spawn_api};
use crate::state::AppContext;

fn byte_index(text: &str, utf16_offset: usize) -> Option<usize> {
    let mut offset = 0;
    for (index, character) in text.char_indices() {
        if offset == utf16_offset {
            return Some(index);
        }
        offset += character.len_utf16();
    }
    (offset == utf16_offset).then_some(text.len())
}

#[cfg(target_arch = "wasm32")]
fn selection(input: NodeRef<leptos::html::Textarea>) -> Option<String> {
    let input = input.get_untracked()?;
    let text = input.value();
    let start = byte_index(&text, input.selection_start().ok()?? as usize)?;
    let end = byte_index(&text, input.selection_end().ok()?? as usize)?;
    (start < end).then(|| text[start..end].to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn selection(_: NodeRef<leptos::html::Textarea>) -> Option<String> {
    None
}

#[component]
pub fn ProofreadingEditor(
    id: &'static str,
    placeholder: &'static str,
    value: Signal<String>,
    language: Signal<String>,
    settings: RwSignal<Option<WritingSettings>>,
    on_input: Callback<String>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let input = NodeRef::<leptos::html::Textarea>::new();
    let selected = RwSignal::new(None::<String>);
    let status = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let result = RwSignal::new(None::<(String, Vec<ProofreadingMatch>)>);
    let override_language = RwSignal::new(String::new());

    let open_tools = move || {
        if !settings
            .with_untracked(|settings| settings.as_ref().is_some_and(|s| !s.tools.is_empty()))
        {
            return false;
        }
        if let Some(text) = selection(input) {
            selected.set(Some(text));
            status.set(String::new());
            true
        } else {
            false
        }
    };

    let check = move |_| {
        if busy.get_untracked() {
            return;
        }
        let text = value.get_untracked();
        if text.trim().is_empty() {
            return;
        }
        let mut lang = override_language.get_untracked();
        if lang.is_empty() {
            lang = language.get_untracked();
        }
        let submitted = text.clone();
        let submitted_language = lang.clone();
        busy.set(true);
        result.set(None);
        status.set(String::new());
        spawn_api(
            ctx,
            move |client| async move { client.proofread(&text, &lang).await },
            move |response| {
                if !set_alive(busy, false) {
                    return;
                }
                match response {
                    Ok(response)
                        if value.get_untracked() == submitted
                            && override_language.with_untracked(|selected| {
                                if selected.is_empty() {
                                    language.get_untracked() == submitted_language
                                } else {
                                    *selected == submitted_language
                                }
                            }) =>
                    {
                        if response.matches.is_empty() {
                            status.set("No spelling or grammar suggestions.".into());
                        }
                        result.set(Some((submitted, response.matches)));
                    }
                    Ok(_) => status.set("Text or language changed. Run the check again.".into()),
                    Err(err) => status.set(err.user_message()),
                }
            },
        );
    };
    let effective_language = move || {
        let selected = override_language.get();
        if selected.is_empty() {
            language.get()
        } else {
            selected
        }
    };

    view! {
        <textarea id=id data-target=id node_ref=input class="tc-input"
            spellcheck=move || settings.with(|s| s.as_ref().is_some_and(|s| s.proofreading).then_some("false"))
            lang=effective_language
            style="min-height: 76px; resize: vertical; font-family: inherit; font-size: 13px;"
            placeholder=placeholder prop:value=move || value.get()
            on:input=move |ev| {
                result.set(None);
                selected.set(None);
                on_input.run(event_target_value(&ev));
            }
            on:contextmenu=move |ev: MouseEvent| {
                if open_tools() { ev.prevent_default(); }
            }
            on:keydown=move |ev: KeyboardEvent| {
                if (ev.ctrl_key() || ev.meta_key()) && ev.shift_key()
                    && ev.key().eq_ignore_ascii_case("y") && open_tools()
                {
                    ev.prevent_default();
                }
            }
        />
        <div class="tc-header-actions" style="flex-wrap: wrap;">
            <Show when=move || settings.with(|s| s.as_ref().is_some_and(|s| s.proofreading))>
                <select class="tc-select" aria-label="Proofreading language" disabled=move || busy.get()
                    on:change=move |ev| {
                        override_language.set(event_target_value(&ev));
                        result.set(None);
                    }>
                    <option value="">"Editor language"</option>
                    {crate::i18n::language_options(&ctx, None).into_iter().map(|(code, label)| view! {
                        <option value=code>{label}</option>
                    }).collect_view()}
                </select>
                <button type="button" class="tc-btn tc-btn-sm"
                    disabled=move || busy.get() || value.with(|text| text.trim().is_empty())
                    on:click=check>"Check spelling and grammar"</button>
            </Show>
            <Show when=move || settings.with(|s| s.as_ref().is_some_and(|s| !s.tools.is_empty()))>
                <button type="button" class="tc-btn tc-btn-sm"
                    title="Ctrl/Cmd+Shift+Y"
                    on:mousedown=|ev| ev.prevent_default()
                    on:click=move |_| {
                        if !open_tools() {
                            status.set("Select text to open it in a writing tool.".into());
                        }
                    }>"Writing tools"</button>
            </Show>
        </div>
        <Show when=move || selected.with(Option::is_some)>
            <div class="tc-card">
                <p>"Copies the selected text. Paste it yourself if you want to share it with the external site."</p>
                <div class="tc-header-actions" style="flex-wrap: wrap;">
                    {move || settings.get().into_iter().flat_map(|s| s.tools).map(|tool| view! {
                        <a class="tc-btn tc-btn-sm" href=tool.url target="_blank" rel="noopener noreferrer"
                            on:click=move |ev| {
                                #[cfg(target_arch = "wasm32")]
                                if let (Some(window), Some(text)) = (web_sys::window(), selected.get_untracked()) {
                                    let _ = ev;
                                    let promise = window.navigator().clipboard().write_text(&text);
                                    leptos::task::spawn_local(async move {
                                        if wasm_bindgen_futures::JsFuture::from(promise).await.is_err() {
                                            set_alive(status, "Could not copy. Copy the selection manually.".into());
                                        }
                                    });
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                let _ = ev;
                            }>{tool.label}</a>
                    }).collect_view()}
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| selected.set(None)>"Close"</button>
                </div>
            </div>
        </Show>
        <p role="status">{move || status.get()}</p>
        {move || result.get().map(|(original, matches)| {
            let original = StoredValue::new(original);
            view! {
                <ul>
                    {matches.into_iter().map(|issue| {
                        let offset = issue.offset;
                        let end_offset = offset.saturating_add(issue.length);
                        view! {
                            <li>
                                <span>{issue.message}</span>
                                {issue.replacements.into_iter().map(|replacement| {
                                    let replacement = replacement.value;
                                    let label = if replacement.is_empty() { "Remove".into() } else { replacement.clone() };
                                    view! {
                                        <button type="button" class="tc-btn tc-btn-sm"
                                            on:click=move |_| {
                                                let mut text = original.get_value();
                                                if text != value.get_untracked() {
                                                    status.set("Text changed. Run the check again.".into());
                                                    result.set(None);
                                                    return;
                                                }
                                                if let (Some(start), Some(end)) = (byte_index(&text, offset), byte_index(&text, end_offset)) {
                                                    text.replace_range(start..end, &replacement);
                                                    on_input.run(text);
                                                    result.set(None);
                                                }
                                            }>{label}</button>
                                    }
                                }).collect_view()}
                            </li>
                        }
                    }).collect_view()}
                </ul>
            }
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::byte_index;

    #[test]
    fn maps_utf16_offsets_without_splitting_characters() {
        let text = "é🛠a";
        assert_eq!(byte_index(text, 0), Some(0));
        assert_eq!(byte_index(text, 1), Some(2));
        assert_eq!(byte_index(text, 2), None);
        assert_eq!(byte_index(text, 3), Some(6));
        assert_eq!(byte_index(text, 4), Some(text.len()));
        assert_eq!(byte_index(text, 5), None);
    }
}
