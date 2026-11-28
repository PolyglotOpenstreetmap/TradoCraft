//! Price lists directory and settings modal (`/price-lists`).

pub mod editor;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use tradocraft_api_client::price_lists::{
    ImportShortPosition, ImportTitleConflict, PriceList, PriceListInput, PriceListSettings,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::modal::{ConfirmDialog, Modal};
use crate::components::shell::app_href;
use crate::state::AppContext;

#[component]
pub fn PriceListsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let lists = RwSignal::new(Vec::<PriceList>::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Create / edit settings modal
    let modal_open = RwSignal::new(false);
    let editing_id = RwSignal::new(Option::<Uuid>::None);
    let code = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let valid_from = RwSignal::new("2026-01-01".to_string());
    let accent_color = RwSignal::new("#1f4e79".to_string());
    let currency_symbol = RwSignal::new(String::new());
    let footer_text = RwSignal::new(String::new());
    let group_levels = RwSignal::new("2".to_string());
    let short_pos = RwSignal::new("shallower_group".to_string());
    let title_conflict = RwSignal::new("lowest_position".to_string());
    let show_logo = RwSignal::new(true);
    let show_unit = RwSignal::new(true);

    let delete_target = RwSignal::new(Option::<PriceList>::None);

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("price_lists.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("price_lists.write"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            |client| async move { client.list_price_lists().await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(items) => lists.set(items),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_modal = Callback::new(move |existing: Option<PriceList>| {
        match existing {
            Some(pl) => {
                editing_id.set(Some(pl.id));
                code.set(pl.code);
                name.set(pl.name);
                valid_from.set(pl.valid_from.to_string());
                accent_color.set(pl.settings.accent_color);
                currency_symbol.set(pl.settings.currency_symbol);
                footer_text.set(pl.settings.footer_text);
                group_levels.set(pl.settings.import_group_levels.to_string());
                short_pos.set(pl.settings.import_short_position.as_str().to_string());
                title_conflict.set(pl.settings.import_title_conflict.as_str().to_string());
                show_logo.set(pl.settings.show_logo);
                show_unit.set(pl.settings.show_unit);
            }
            None => {
                editing_id.set(None);
                code.set(String::new());
                name.set(String::new());
                valid_from.set("2026-01-01".to_string());
                accent_color.set("#1f4e79".to_string());
                currency_symbol.set(String::new());
                footer_text.set(String::new());
                group_levels.set("2".to_string());
                short_pos.set("shallower_group".to_string());
                title_conflict.set("lowest_position".to_string());
                show_logo.set(true);
                show_unit.set(true);
            }
        }
        modal_open.set(true);
    });

    let nav_sv = StoredValue::new(navigate);
    let save_modal = Callback::new(move |()| {
        let c = code.get_untracked().trim().to_string();
        let n = name.get_untracked().trim().to_string();
        if c.is_empty() || n.is_empty() {
            fb.fail("Code and name are required.");
            return;
        }
        let Ok(vf) = NaiveDate::parse_from_str(valid_from.get_untracked().trim(), "%Y-%m-%d")
        else {
            fb.fail("Valid from date must use YYYY-MM-DD format.");
            return;
        };
        let levels = group_levels
            .get_untracked()
            .trim()
            .parse::<i32>()
            .unwrap_or(2)
            .clamp(1, 4);
        let short_p = if short_pos.get_untracked() == "error" {
            ImportShortPosition::Error
        } else {
            ImportShortPosition::ShallowerGroup
        };
        let conflict = match title_conflict.get_untracked().as_str() {
            "first_row" => ImportTitleConflict::FirstRow,
            "error" => ImportTitleConflict::Error,
            _ => ImportTitleConflict::LowestPosition,
        };
        let req = PriceListInput {
            code: c,
            name: n,
            valid_from: vf,
            settings: PriceListSettings {
                accent_color: accent_color.get_untracked().trim().to_string(),
                currency_symbol: currency_symbol.get_untracked().trim().to_string(),
                footer_text: footer_text.get_untracked().trim().to_string(),
                import_group_levels: levels,
                import_short_position: short_p,
                import_title_conflict: conflict,
                show_logo: show_logo.get_untracked(),
                show_unit: show_unit.get_untracked(),
            },
        };
        let edit_id = editing_id.get_untracked();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                match edit_id {
                    Some(id) => client.update_price_list(id, &req).await,
                    None => client.create_price_list(&req).await,
                }
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        modal_open.set(false);
                        if edit_id.is_none() {
                            nav_sv.with_value(|nav| {
                                nav(
                                    &format!("/price-lists/{}", saved.id),
                                    NavigateOptions::default(),
                                );
                            });
                        } else {
                            fb.ok(format!("Saved price list {}.", saved.code));
                            reload.update(|x| *x += 1);
                        }
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let confirm_delete = Callback::new(move |()| {
        let Some(pl) = delete_target.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.delete_price_list(pl.id).await },
            move |res| {
                set_alive(busy, false);
                delete_target.set(None);
                match res {
                    Ok(()) => {
                        fb.ok("Deleted price list.");
                        reload.update(|x| *x += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let modal_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| modal_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="pl-modal-submit"
                disabled=move || busy.get()
                on:click=move |_| save_modal.run(())
            >
                {move || if busy.get() { "Saving..." } else { "Save price list" }}
            </button>
        }
    });

    view! {
        <div data-target="price-lists-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Price Lists"</h1>
                    <p class="tc-page-subtitle">"Published product catalogs, chapters, zones, and PDF/XLSX exports"</p>
                </div>
                <Show when=move || can_write.get()>
                    <button
                        type="button"
                        class="tc-btn tc-btn-primary"
                        data-target="pl-create"
                        on:click=move |_| open_modal.run(None)
                    >
                        "+ New price list"
                    </button>
                </Show>
            </div>

            <FeedbackView fb=fb prefix="price-lists" dismissible=true />

            <Show
                when=move || is_signed_in.get() && can_read.get()
                fallback=move || view! {
                    <div class="tc-card">
                        <p style="margin: 0; color: var(--on-surface-variant);">
                            "Sign in with price_lists.read permission to view price lists."
                        </p>
                    </div>
                }
            >
                <div class="tc-card">
                    <div class="tc-table-wrap">
                        <table class="tc-table">
                            <thead>
                                <tr>
                                    <th>"Code"</th>
                                    <th>"Name"</th>
                                    <th>"Valid from"</th>
                                    <th>"Zones"</th>
                                    <th class="tc-num">"Items"</th>
                                    <th>"Actions"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let items = lists.get();
                                    if items.is_empty() {
                                        return view! {
                                            <tr><td colspan="6" style="color: var(--on-surface-variant);">
                                                {if loading.get() { "Loading price lists..." } else { "No price lists created yet." }}
                                            </td></tr>
                                        }.into_any();
                                    }
                                    items.into_iter().map(|pl| {
                                        let id = pl.id;
                                        let zone_summary = if pl.zones.is_empty() {
                                            "—".to_string()
                                        } else {
                                            pl.zones.iter().map(|z| z.price_zone_code.clone()).collect::<Vec<_>>().join(", ")
                                        };
                                        let pl_edit = StoredValue::new(pl.clone());
                                        let pl_del = StoredValue::new(pl.clone());
                                        view! {
                                            <tr data-target=format!("pl-row-{id}")>
                                                <td>
                                                    <A href=app_href(&format!("/price-lists/{id}")) attr:class="tc-mono" attr:data-target=format!("pl-open-{id}")>
                                                        {pl.code}
                                                    </A>
                                                </td>
                                                <td>{pl.name}</td>
                                                <td class="tc-mono">{pl.valid_from.to_string()}</td>
                                                <td class="tc-mono">{zone_summary}</td>
                                                <td class="tc-num">{pl.item_count}</td>
                                                <td>
                                                    <div style="display: flex; gap: 4px; flex-wrap: wrap;">
                                                        <A href=app_href(&format!("/price-lists/{id}")) attr:class="tc-btn tc-btn-sm tc-btn-primary">
                                                            "Open"
                                                        </A>
                                                        <Show when=move || can_write.get()>
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm"
                                                                data-target=format!("pl-settings-{id}")
                                                                on:click=move |_| open_modal.run(Some(pl_edit.get_value()))
                                                            >
                                                                "Settings"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm tc-btn-danger"
                                                                data-target=format!("pl-delete-{id}")
                                                                on:click=move |_| delete_target.set(Some(pl_del.get_value()))
                                                            >
                                                                "Delete"
                                                            </button>
                                                        </Show>
                                                    </div>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view().into_any()
                                }}
                            </tbody>
                        </table>
                    </div>
                </div>
            </Show>

            <Modal
                open=modal_open
                title=Signal::derive(move || {
                    if editing_id.get().is_some() { "Edit price list settings".to_string() } else { "New price list".to_string() }
                })
                target="price-list-modal"
                on_close=Callback::new(move |()| modal_open.set(false))
                footer=modal_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="pl-code">"Code *"</label>
                        <input id="pl-code" data-target="pl-code" class="tc-input" type="text" prop:value=move || code.get() on:input=move |ev| code.set(event_target_value(&ev)) />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-valid">"Valid from (YYYY-MM-DD) *"</label>
                        <input id="pl-valid" data-target="pl-valid-from" class="tc-input" type="text" prop:value=move || valid_from.get() on:input=move |ev| valid_from.set(event_target_value(&ev)) />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="pl-name">"Name *"</label>
                        <input id="pl-name" data-target="pl-name" class="tc-input" type="text" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-accent">"Accent color"</label>
                        <input id="pl-accent" data-target="pl-accent" class="tc-input tc-mono" type="text" prop:value=move || accent_color.get() on:input=move |ev| accent_color.set(event_target_value(&ev)) />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-curr">"Currency symbol"</label>
                        <input id="pl-curr" data-target="pl-currency" class="tc-input" type="text" prop:value=move || currency_symbol.get() on:input=move |ev| currency_symbol.set(event_target_value(&ev)) />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="pl-footer">"Footer text"</label>
                        <input id="pl-footer" data-target="pl-footer" class="tc-input" type="text" prop:value=move || footer_text.get() on:input=move |ev| footer_text.set(event_target_value(&ev)) />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-levels">"Import group levels (1-4)"</label>
                        <input id="pl-levels" data-target="pl-group-levels" class="tc-input tc-num" type="text" prop:value=move || group_levels.get() on:input=move |ev| group_levels.set(event_target_value(&ev)) />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-short">"Short position handling"</label>
                        <select id="pl-short" data-target="pl-short-pos" class="tc-select" prop:value=move || short_pos.get() on:change=move |ev| short_pos.set(event_target_value(&ev))>
                            <option value="shallower_group">"Shallower group"</option>
                            <option value="error">"Error"</option>
                        </select>
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="pl-conflict">"Title conflict handling"</label>
                        <select id="pl-conflict" data-target="pl-title-conflict" class="tc-select" prop:value=move || title_conflict.get() on:change=move |ev| title_conflict.set(event_target_value(&ev))>
                            <option value="lowest_position">"Lowest position"</option>
                            <option value="first_row">"First row"</option>
                            <option value="error">"Error"</option>
                        </select>
                    </div>
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input type="checkbox" data-target="pl-show-logo" prop:checked=move || show_logo.get() on:change=move |ev| show_logo.set(event_target_checked(&ev)) />
                            <span>"Show logo"</span>
                        </label>
                    </div>
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input type="checkbox" data-target="pl-show-unit" prop:checked=move || show_unit.get() on:change=move |ev| show_unit.set(event_target_checked(&ev)) />
                            <span>"Show unit column"</span>
                        </label>
                    </div>
                </div>
            </Modal>

            <ConfirmDialog
                open=Signal::derive(move || delete_target.get().is_some())
                title="Delete price list"
                message=Signal::derive(move || {
                    delete_target
                        .get()
                        .map(|p| format!("Delete price list {} ({})?", p.code, p.name))
                        .unwrap_or_default()
                })
                confirm_label="Delete"
                destructive=true
                busy=busy
                target="pl-delete-confirm"
                on_confirm=confirm_delete
                on_cancel=Callback::new(move |()| delete_target.set(None))
            />
        </div>
    }
}
