//! Workshop repair departments (`/repairs/departments`).

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use std::collections::BTreeSet;
use tradocraft_api_client::admin::AdminUser;
use tradocraft_api_client::repairs::{Department, DepartmentInput};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::parse_i32;
use crate::state::AppContext;

#[component]
pub fn RepairDepartmentsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let departments = RwSignal::new(Vec::<Department>::new());
    let users = RwSignal::new(Vec::<AdminUser>::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // Create/Edit modal
    let modal_open = RwSignal::new(false);
    let edit_id = RwSignal::new(Option::<Uuid>::None);
    let code = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let sort_order = RwSignal::new("0".to_string());
    let active = RwSignal::new(true);
    let selected_members = RwSignal::new(BTreeSet::<Uuid>::new());
    let modal_fb = Feedback::new();

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("departments.write"))
        })
    });
    let can_list_users = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("admin.users"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        let load_users = can_list_users.get();
        spawn_api(
            ctx,
            move |client| async move {
                let depts = client.list_departments().await?;
                let ulist = if load_users {
                    client.list_admin_users().await.unwrap_or_default()
                } else {
                    Vec::new()
                };
                Ok::<_, tradocraft_api_client::ApiError>((depts, ulist))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((depts, ulist)) => {
                        departments.set(depts);
                        if !ulist.is_empty() {
                            users.set(ulist);
                        }
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_modal = Callback::new(move |existing: Option<Department>| {
        modal_fb.clear();
        match existing {
            Some(d) => {
                edit_id.set(Some(d.id));
                code.set(d.code);
                name.set(d.name);
                sort_order.set(d.sort_order.to_string());
                active.set(d.active);
                selected_members.set(d.members.into_iter().map(|m| m.user_id).collect());
            }
            None => {
                edit_id.set(None);
                code.set(String::new());
                name.set(String::new());
                sort_order.set("0".to_string());
                active.set(true);
                selected_members.set(BTreeSet::new());
            }
        }
        modal_open.set(true);
    });

    let submit_dept = move |ev: SubmitEvent| {
        ev.prevent_default();
        modal_fb.clear();
        let c = code.get_untracked().trim().to_string();
        let n = name.get_untracked().trim().to_string();
        if c.is_empty() || n.is_empty() {
            modal_fb.fail("Department code and name are required.");
            return;
        }
        let order = match parse_i32("Sort order", &sort_order.get_untracked(), 0) {
            Ok(v) => v,
            Err(msg) => {
                modal_fb.fail(msg);
                return;
            }
        };
        let member_ids: Vec<Uuid> = selected_members.get_untracked().into_iter().collect();
        let body = DepartmentInput {
            code: c,
            name: n,
            sort_order: Some(order),
            active: Some(active.get_untracked()),
            member_user_ids: Some(member_ids),
        };
        let target_id = edit_id.get_untracked();
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                match target_id {
                    Some(id) => client.update_department(id, &body).await,
                    None => client.create_department(&body).await,
                }
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        modal_open.set(false);
                        fb.ok(format!("Saved department {} · {}.", saved.code, saved.name));
                        reload.update(|k| *k = k.wrapping_add(1));
                    }
                    Err(err) => {
                        modal_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="repair-departments-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div class="tc-page-header">
                <div>
                    <div style="margin-bottom: var(--space-xs);">
                        <A href=app_href("/repairs") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="departments-back">
                            "← Repairs"
                        </A>
                    </div>
                    <h1 class="tc-page-title">"Repair Departments"</h1>
                    <p class="tc-page-subtitle">
                        "Manage workshop teams and assign members who handle routed repairs."
                    </p>
                </div>
                <div class="tc-header-actions">
                    <Show when=move || can_write.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="dept-new-btn"
                            on:click=move |_| open_modal.run(None)
                        >
                            "+ New department"
                        </button>
                    </Show>
                    <button
                        type="button"
                        class="tc-btn tc-btn-sm"
                        disabled=move || loading.get()
                        on:click=move |_| reload.update(|k| *k = k.wrapping_add(1))
                    >
                        "Refresh"
                    </button>
                </div>
            </div>

            <FeedbackView fb prefix="departments" />

            <Show when=move || is_signed_in.get() && can_read.get()>
                <div class="tc-card">
                    <Show
                        when=move || !loading.get()
                        fallback=|| view! { <p class="tc-muted">"Loading departments…"</p> }
                    >
                        <Show
                            when=move || departments.with(|list| !list.is_empty())
                            fallback=|| view! { <p class="tc-muted" data-target="departments-empty">"No repair departments configured yet."</p> }
                        >
                            <div class="tc-table-wrap">
                                <table class="tc-table" data-target="departments-table">
                                    <thead>
                                        <tr>
                                            <th>"Code"</th>
                                            <th>"Name"</th>
                                            <th class="tc-num">"Order"</th>
                                            <th>"Members"</th>
                                            <th class="tc-num">"Open repairs"</th>
                                            <th>"Status"</th>
                                            <Show when=move || can_write.get()><th>"Actions"</th></Show>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <For
                                            each=move || departments.get()
                                            key=|d| d.id
                                            children=move |d| {
                                                let d_code = d.code.clone();
                                                let d_edit = StoredValue::new(d.clone());
                                                let members_text = if d.members.is_empty() {
                                                    "—".to_string()
                                                } else {
                                                    d.members
                                                        .iter()
                                                        .map(|m| m.display_name.as_str())
                                                        .collect::<Vec<_>>()
                                                        .join(", ")
                                                };
                                                view! {
                                                    <tr data-target=format!("dept-row-{d_code}")>
                                                        <td class="tc-mono"><strong>{d.code}</strong></td>
                                                        <td>{d.name}</td>
                                                        <td class="tc-num">{d.sort_order}</td>
                                                        <td>{members_text}</td>
                                                        <td class="tc-num">{d.open_repairs}</td>
                                                        <td>
                                                            <span class=if d.active { "tc-badge tc-badge-success" } else { "tc-badge" }>
                                                                {if d.active { "Active" } else { "Inactive" }}
                                                            </span>
                                                        </td>
                                                        <Show when=move || can_write.get()>
                                                            <td>
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-sm"
                                                                    data-target=format!("dept-edit-{}", d_edit.get_value().code)
                                                                    on:click=move |_| open_modal.run(Some(d_edit.get_value()))
                                                                >
                                                                    "Edit"
                                                                </button>
                                                            </td>
                                                        </Show>
                                                    </tr>
                                                }
                                            }
                                        />
                                    </tbody>
                                </table>
                            </div>
                        </Show>
                    </Show>
                </div>
            </Show>

            <Modal
                open=Signal::derive(move || modal_open.get())
                title=Signal::derive(move || {
                    if edit_id.get().is_some() {
                        "Edit department".to_string()
                    } else {
                        "New department".to_string()
                    }
                })
                on_close=Callback::new(move |()| modal_open.set(false))
                target="dept-modal"
            >
                <FeedbackView fb=modal_fb prefix="dept-modal" />
                <form class="tc-form" on:submit=submit_dept>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Code *"</span>
                            <input
                                class="tc-input"
                                type="text"
                                required=true
                                data-target="dept-code"
                                prop:value=move || code.get()
                                on:input=move |ev| code.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Name *"</span>
                            <input
                                class="tc-input"
                                type="text"
                                required=true
                                data-target="dept-name"
                                prop:value=move || name.get()
                                on:input=move |ev| name.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Sort order"</span>
                            <input
                                class="tc-input"
                                type="number"
                                data-target="dept-sort-order"
                                prop:value=move || sort_order.get()
                                on:input=move |ev| sort_order.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-checkbox-row">
                        <input
                            type="checkbox"
                            data-target="dept-active"
                            prop:checked=move || active.get()
                            on:change=move |ev| active.set(event_target_checked(&ev))
                        />
                        <span>"Active"</span>
                    </label>
                    <Show when=move || !users.with(|u| u.is_empty())>
                        <div class="tc-field">
                            <span>"Department members"</span>
                            <div style="display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 6px; padding: 8px; border: 1px solid var(--outline-variant); border-radius: var(--radius-sm);">
                                {move || users.get().into_iter().filter(|u| u.active).map(|u| {
                                    let uid = u.user_id;
                                    let label = format!("{} ({})", u.display_name, u.email);
                                    view! {
                                        <label class="tc-checkbox-row" style="margin: 0; font-size: 13px;">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || selected_members.with(|m| m.contains(&uid))
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    selected_members.update(|m| {
                                                        if checked { m.insert(uid); } else { m.remove(&uid); }
                                                    });
                                                }
                                            />
                                            <span>{label}</span>
                                        </label>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    </Show>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| modal_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="dept-submit"
                        >
                            {move || if busy.get() { "Saving…" } else { "Save department" }}
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
