//! Maintenance contracts list (`/jobs/contracts`) and detail/visit templates
//! (`/jobs/contracts/:id`).

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use tradocraft_api_client::customers::{Customer, ListCustomersParams};
use tradocraft_api_client::field::{
    ContractDetail, ContractInput, ContractSummary, Job, ListContractsParams, TemplateInput,
    UpcomingVisit, UpcomingVisitsParams,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::field::{job_status_badge_class, job_status_label, JOB_KINDS};
use crate::pages::finance::today_iso;
use crate::pages::{opt_trimmed, parse_i32, parse_opt_i32};
use crate::state::AppContext;

pub const CONTRACT_STATUSES: &[(&str, &str)] = &[
    ("draft", "Draft"),
    ("active", "Active"),
    ("suspended", "Suspended"),
    ("ended", "Ended"),
];

pub fn contract_status_badge_class(status: &str) -> &'static str {
    match status {
        "draft" => "tc-badge",
        "active" => "tc-badge tc-badge-success",
        "suspended" => "tc-badge tc-badge-warning",
        "ended" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

#[derive(Clone)]
struct TemplateDraft {
    key: u64,
    id: Option<Uuid>,
    kind: RwSignal<String>,
    title: RwSignal<String>,
    instructions: String,
    tasks: Vec<String>,
    recurrence: RwSignal<String>,
    interval_n: RwSignal<String>,
    months: RwSignal<String>,
    anchor_date: RwSignal<String>,
    lead_days: RwSignal<String>,
    technician_ids: Vec<Uuid>,
    estimated_minutes: Option<i32>,
    active: RwSignal<bool>,
}

impl TemplateDraft {
    fn new_empty(key: u64, default_anchor: String) -> Self {
        Self {
            key,
            id: None,
            kind: RwSignal::new("maintenance".to_string()),
            title: RwSignal::new(String::new()),
            instructions: String::new(),
            tasks: Vec::new(),
            recurrence: RwSignal::new("months".to_string()),
            interval_n: RwSignal::new("12".to_string()),
            months: RwSignal::new(String::new()),
            anchor_date: RwSignal::new(default_anchor),
            lead_days: RwSignal::new("14".to_string()),
            technician_ids: Vec::new(),
            estimated_minutes: None,
            active: RwSignal::new(true),
        }
    }
}

#[component]
pub fn FieldContractsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let items = RwSignal::new(Vec::<ContractSummary>::new());
    let q = RwSignal::new(String::new());
    let status_filter = RwSignal::new(String::new());
    let customer_filter = RwSignal::new(Option::<Customer>::None);
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // New contract modal
    let new_open = RwSignal::new(false);
    let new_customer = RwSignal::new(Option::<Customer>::None);
    let new_title = RwSignal::new(String::new());
    let new_start = RwSignal::new(today_iso());
    let new_end = RwSignal::new(String::new());
    let new_auto_renew = RwSignal::new(false);
    let new_response_h = RwSignal::new(String::new());
    let new_resolution_h = RwSignal::new(String::new());
    let new_notes = RwSignal::new(String::new());
    let new_visit_title = RwSignal::new("Annual preventive maintenance".to_string());
    let new_visit_interval = RwSignal::new("12".to_string());
    let modal_fb = Feedback::new();

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.read"))
        })
    });
    let can_plan = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.plan"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let search = opt_trimmed(&q.get());
        let st = opt_trimmed(&status_filter.get());
        let cid = customer_filter.get().map(|c| c.id);
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        let params = ListContractsParams {
            q: search,
            status: st,
            customer_id: cid,
        };
        spawn_api(
            ctx,
            move |client| async move { client.list_field_contracts(&params).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(list) => items.set(list),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_new_modal = Callback::new(move |()| {
        modal_fb.clear();
        new_customer.set(None);
        new_title.set(String::new());
        new_start.set(today_iso());
        new_end.set(String::new());
        new_auto_renew.set(false);
        new_response_h.set(String::new());
        new_resolution_h.set(String::new());
        new_notes.set(String::new());
        new_visit_title.set("Annual preventive maintenance".to_string());
        new_visit_interval.set("12".to_string());
        new_open.set(true);
    });

    let submit_new = {
        let nav_sv = StoredValue::new(navigate.clone());
        Callback::new(move |ev: SubmitEvent| {
            ev.prevent_default();
            modal_fb.clear();
            let Some(cust) = new_customer.get_untracked() else {
                modal_fb.fail("Customer is required.");
                return;
            };
            let title = new_title.get_untracked().trim().to_string();
            if title.is_empty() {
                modal_fb.fail("Contract title is required.");
                return;
            }
            let start_date =
                match NaiveDate::parse_from_str(new_start.get_untracked().trim(), "%Y-%m-%d") {
                    Ok(d) => d,
                    Err(_) => {
                        modal_fb.fail("Start date must use YYYY-MM-DD format.");
                        return;
                    }
                };
            let end_date = match opt_trimmed(&new_end.get_untracked()) {
                Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                    Ok(d) => Some(d),
                    Err(_) => {
                        modal_fb.fail("End date must use YYYY-MM-DD format.");
                        return;
                    }
                },
                None => None,
            };
            let response_hours =
                match parse_opt_i32("Response hours", &new_response_h.get_untracked()) {
                    Ok(v) => v,
                    Err(msg) => {
                        modal_fb.fail(msg);
                        return;
                    }
                };
            let resolution_hours =
                match parse_opt_i32("Resolution hours", &new_resolution_h.get_untracked()) {
                    Ok(v) => v,
                    Err(msg) => {
                        modal_fb.fail(msg);
                        return;
                    }
                };
            let visit_templates = opt_trimmed(&new_visit_title.get_untracked()).map(|vt| {
                let interval = parse_i32("Visit interval", &new_visit_interval.get_untracked(), 12)
                    .unwrap_or(12)
                    .max(1);
                vec![TemplateInput {
                    title: vt,
                    recurrence: "months".to_string(),
                    interval_n: Some(interval),
                    anchor_date: Some(start_date),
                    ..Default::default()
                }]
            });
            let body = ContractInput {
                customer_id: cust.id,
                contact_id: None,
                title,
                start_date,
                end_date,
                auto_renew: Some(new_auto_renew.get_untracked()),
                response_hours,
                resolution_hours,
                site_name: None,
                street: None,
                postal_code: None,
                city: None,
                country_code: None,
                notes: opt_trimmed(&new_notes.get_untracked()),
                equipment_ids: None,
                visit_templates,
            };
            busy.set(true);
            spawn_api(
                ctx,
                move |client| async move { client.create_field_contract(&body).await },
                move |res| {
                    set_alive(busy, false);
                    match res {
                        Ok(created) => {
                            new_open.set(false);
                            nav_sv.with_value(|nav| {
                                nav(
                                    &format!("/jobs/contracts/{}", created.id),
                                    NavigateOptions::default(),
                                );
                            });
                        }
                        Err(err) => {
                            modal_fb.fail(err.user_message());
                        }
                    }
                },
            );
        })
    };

    let search_customers = api_picker_search(ctx, |client, query| async move {
        let params = if query.trim().is_empty() {
            ListCustomersParams::default().limit(20)
        } else {
            ListCustomersParams::default().q(query).limit(20)
        };
        client.list_customers(&params).await.map(|p| p.items)
    });

    view! {
        <div data-target="field-contracts-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div class="tc-page-header">
                <div>
                    <div style="margin-bottom: var(--space-xs);">
                        <A href=app_href("/jobs") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="contracts-back">
                            "← Field jobs"
                        </A>
                    </div>
                    <h1 class="tc-page-title">"Maintenance Contracts"</h1>
                    <p class="tc-page-subtitle">
                        "Manage customer SLAs, covered equipment, and recurring preventive visit templates."
                    </p>
                </div>
                <div class="tc-header-actions">
                    <Show when=move || can_plan.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="contract-new-btn"
                            on:click=move |_| open_new_modal.run(())
                        >
                            "+ New contract"
                        </button>
                    </Show>
                    <button
                        type="button"
                        class="tc-btn tc-btn-sm"
                        disabled=move || loading.get()
                        on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                    >
                        "Refresh"
                    </button>
                </div>
            </div>

            <Show when=move || is_signed_in.get() && can_read.get()>
                <div class="tc-card">
                    <div class="tc-toolbar" style="flex-wrap: wrap;">
                        <input
                            type="search"
                            class="tc-input"
                            style="min-width: 220px;"
                            placeholder="Search contract #, title, customer…"
                            data-target="contracts-search"
                            prop:value=move || q.get()
                            on:input=move |ev| q.set(event_target_value(&ev))
                        />
                        <select
                            class="tc-select"
                            style="width: auto;"
                            data-target="contracts-status-filter"
                            prop:value=move || status_filter.get()
                            on:change=move |ev| status_filter.set(event_target_value(&ev))
                        >
                            <option value="">"All statuses"</option>
                            {CONTRACT_STATUSES.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                        </select>
                        <div style="min-width: 220px; flex: 1;">
                            <SearchPicker
                                search=search_customers
                                selected=customer_filter
                                display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                                placeholder="Filter by customer…"
                                target="contracts-customer-filter"
                            />
                        </div>
                    </div>

                    <FeedbackView fb prefix="contracts" />

                    <Show
                        when=move || !loading.get()
                        fallback=|| view! { <p class="tc-muted">"Loading contracts…"</p> }
                    >
                        <Show
                            when=move || items.with(|list| !list.is_empty())
                            fallback=|| view! { <p class="tc-muted" data-target="contracts-empty">"No maintenance contracts found."</p> }
                        >
                            <div class="tc-table-wrap">
                                <table class="tc-table" data-target="contracts-table">
                                    <thead>
                                        <tr>
                                            <th>"Contract #"</th>
                                            <th>"Title"</th>
                                            <th>"Customer"</th>
                                            <th>"Term"</th>
                                            <th class="tc-num">"Open jobs"</th>
                                            <th>"Status"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <For
                                            each=move || items.get()
                                            key=|c| c.id
                                            children=move |c| {
                                                let cid = c.id;
                                                let cnum = c.number.clone();
                                                let st_cls = contract_status_badge_class(&c.status);
                                                let term = match c.end_date {
                                                    Some(ed) => format!("{} → {}", c.start_date, ed),
                                                    None => format!("From {}", c.start_date),
                                                };
                                                view! {
                                                    <tr data-target=format!("contract-row-{cnum}")>
                                                        <td>
                                                            <A href=app_href(&format!("/jobs/contracts/{cid}")) attr:class="tc-link tc-mono">
                                                                <strong>{c.number}</strong>
                                                            </A>
                                                        </td>
                                                        <td>{c.title}</td>
                                                        <td>{c.customer_name}</td>
                                                        <td class="tc-mono">{term}</td>
                                                        <td class="tc-num">{c.open_jobs}</td>
                                                        <td><span class=st_cls>{c.status}</span></td>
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
                open=Signal::derive(move || new_open.get())
                title=Signal::derive(|| "New maintenance contract".to_string())
                on_close=Callback::new(move |()| new_open.set(false))
                target="contract-new-modal"
            >
                <FeedbackView fb=modal_fb prefix="contract-new" />
                <form class="tc-form" on:submit=move |ev| submit_new.run(ev)>
                    <SearchPicker
                        search=search_customers
                        selected=new_customer
                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                        label="Customer *"
                        placeholder="Search customer…"
                        target="contract-new-customer"
                    />
                    <label class="tc-field">
                        <span>"Contract title *"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            data-target="contract-new-title"
                            prop:value=move || new_title.get()
                            on:input=move |ev| new_title.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Start date *"</span>
                            <input
                                class="tc-input"
                                type="date"
                                required=true
                                data-target="contract-new-start"
                                prop:value=move || new_start.get()
                                on:input=move |ev| new_start.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"End date (optional)"</span>
                            <input
                                class="tc-input"
                                type="date"
                                data-target="contract-new-end"
                                prop:value=move || new_end.get()
                                on:input=move |ev| new_end.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Response SLA (hours)"</span>
                            <input
                                class="tc-input"
                                type="number"
                                prop:value=move || new_response_h.get()
                                on:input=move |ev| new_response_h.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Resolution SLA (hours)"</span>
                            <input
                                class="tc-input"
                                type="number"
                                prop:value=move || new_resolution_h.get()
                                on:input=move |ev| new_resolution_h.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Initial visit template title (optional)"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="contract-new-visit-title"
                                prop:value=move || new_visit_title.get()
                                on:input=move |ev| new_visit_title.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Interval (months)"</span>
                            <input
                                class="tc-input"
                                type="number"
                                min="1"
                                prop:value=move || new_visit_interval.get()
                                on:input=move |ev| new_visit_interval.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-checkbox-row">
                        <input
                            type="checkbox"
                            prop:checked=move || new_auto_renew.get()
                            on:change=move |ev| new_auto_renew.set(event_target_checked(&ev))
                        />
                        <span>"Auto-renew yearly"</span>
                    </label>
                    <label class="tc-field">
                        <span>"Notes"</span>
                        <textarea
                            class="tc-input"
                            rows="2"
                            prop:value=move || new_notes.get()
                            on:input=move |ev| new_notes.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| new_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="contract-new-submit"
                        >
                            {move || if busy.get() { "Creating…" } else { "Create contract" }}
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}

#[component]
pub fn FieldContractDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let contract_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let detail = RwSignal::new(Option::<ContractDetail>::None);
    let upcoming = RwSignal::new(Vec::<UpcomingVisit>::new());
    let jobs = RwSignal::new(Vec::<Job>::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // Edit modal
    let edit_open = RwSignal::new(false);
    let edit_title = RwSignal::new(String::new());
    let edit_start = RwSignal::new(String::new());
    let edit_end = RwSignal::new(String::new());
    let edit_auto_renew = RwSignal::new(false);
    let edit_notes = RwSignal::new(String::new());
    let next_tpl_key = RwSignal::new(1_u64);
    let edit_templates = RwSignal::new(Vec::<TemplateDraft>::new());

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.read"))
        })
    });
    let can_plan = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.plan"))
        })
    });

    let upcoming_error = RwSignal::new(Option::<String>::None);
    let jobs_error = RwSignal::new(Option::<String>::None);
    let edit_fb = Feedback::new();

    let load_upcoming = Callback::new(move |id: Uuid| {
        upcoming_error.set(None);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .list_field_contract_upcoming(id, &UpcomingVisitsParams::default())
                    .await
            },
            move |res| {
                if contract_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(list) => {
                        upcoming_error.set(None);
                        upcoming.set(list);
                    }
                    Err(err) => {
                        upcoming_error.set(Some(err.user_message()));
                    }
                }
            },
        );
    });

    let load_jobs = Callback::new(move |id: Uuid| {
        jobs_error.set(None);
        spawn_api(
            ctx,
            move |client| async move { client.list_field_contract_jobs(id).await },
            move |res| {
                if contract_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(list) => {
                        jobs_error.set(None);
                        jobs.set(list);
                    }
                    Err(err) => {
                        jobs_error.set(Some(err.user_message()));
                    }
                }
            },
        );
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let id_opt = contract_id.get();
        detail.set(None);
        upcoming.set(Vec::new());
        jobs.set(Vec::new());
        upcoming_error.set(None);
        jobs_error.set(None);
        edit_open.set(false);
        edit_fb.clear();
        let Some(id) = id_opt else {
            return;
        };
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.get_field_contract(id).await },
            move |res| {
                if !guard.is_current(token) || contract_id.get_untracked() != Some(id) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(d) => {
                        detail.set(Some(d));
                        load_upcoming.run(id);
                        load_jobs.run(id);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let run_lifecycle = Callback::new(move |action: &'static str| {
        let Some(id) = contract_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                match action {
                    "activate" => client.activate_field_contract(id).await,
                    "suspend" => client.suspend_field_contract(id).await,
                    _ => client.end_field_contract(id).await,
                }
            },
            move |res| {
                set_alive(busy, false);
                if contract_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        detail.set(Some(updated));
                        fb.ok("Updated contract status.");
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_edit = Callback::new(move |()| {
        let Some(d) = detail.get_untracked() else {
            return;
        };
        edit_title.set(d.title);
        edit_start.set(d.start_date.to_string());
        edit_end.set(d.end_date.map(|e| e.to_string()).unwrap_or_default());
        edit_auto_renew.set(d.auto_renew);
        edit_notes.set(d.notes);
        let mut k = next_tpl_key.get_untracked();
        let rows = d
            .visit_templates
            .into_iter()
            .map(|vt| {
                let row = TemplateDraft {
                    key: k,
                    id: Some(vt.id),
                    kind: RwSignal::new(vt.kind),
                    title: RwSignal::new(vt.title),
                    instructions: vt.instructions,
                    tasks: vt.tasks,
                    recurrence: RwSignal::new(vt.recurrence),
                    interval_n: RwSignal::new(vt.interval_n.to_string()),
                    months: RwSignal::new(
                        vt.months
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(","),
                    ),
                    anchor_date: RwSignal::new(vt.anchor_date.to_string()),
                    lead_days: RwSignal::new(vt.lead_days.to_string()),
                    technician_ids: vt.technicians.into_iter().map(|t| t.user_id).collect(),
                    estimated_minutes: vt.estimated_minutes,
                    active: RwSignal::new(vt.active),
                };
                k += 1;
                row
            })
            .collect();
        next_tpl_key.set(k);
        edit_templates.set(rows);
        edit_fb.clear();
        edit_open.set(true);
    });

    let submit_edit = move |ev: SubmitEvent| {
        ev.prevent_default();
        edit_fb.clear();
        let Some(d) = detail.get_untracked() else {
            return;
        };
        let title = edit_title.get_untracked().trim().to_string();
        if title.is_empty() {
            edit_fb.fail("Contract title is required.");
            return;
        }
        let start_date =
            match NaiveDate::parse_from_str(edit_start.get_untracked().trim(), "%Y-%m-%d") {
                Ok(dt) => dt,
                Err(_) => {
                    edit_fb.fail("Start date must use YYYY-MM-DD.");
                    return;
                }
            };
        let end_date = match opt_trimmed(&edit_end.get_untracked()) {
            Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                Ok(dt) => Some(dt),
                Err(_) => {
                    edit_fb.fail("End date must use YYYY-MM-DD.");
                    return;
                }
            },
            None => None,
        };
        let mut templates = Vec::new();
        for row in edit_templates.get_untracked() {
            let t_title = row.title.get_untracked().trim().to_string();
            if t_title.is_empty() {
                edit_fb.fail("Every visit template requires a title.");
                return;
            }
            let interval = parse_i32("Interval", &row.interval_n.get_untracked(), 1)
                .unwrap_or(1)
                .max(1);
            let lead_days =
                parse_i32("Lead days", &row.lead_days.get_untracked(), 14).unwrap_or(14);
            let anchor =
                NaiveDate::parse_from_str(row.anchor_date.get_untracked().trim(), "%Y-%m-%d").ok();
            let months_raw = row.months.get_untracked();
            let mut months = Vec::new();
            if !months_raw.trim().is_empty() {
                for part in months_raw.split(',') {
                    let trimmed = part.trim();
                    let Ok(m) = trimmed.parse::<i32>() else {
                        edit_fb.fail(format!(
                            "Invalid month '{trimmed}' in \"{t_title}\". Use comma-separated numbers 1-12."
                        ));
                        return;
                    };
                    if !(1..=12).contains(&m) {
                        edit_fb.fail(format!(
                            "Month '{m}' in \"{t_title}\" must be between 1 and 12."
                        ));
                        return;
                    }
                    months.push(m);
                }
            }
            let recurrence = row.recurrence.get_untracked();
            if recurrence == "months_list" && months.is_empty() {
                edit_fb.fail(format!(
                    "Provide at least one month (1-12) for \"{t_title}\" when recurrence is Months list."
                ));
                return;
            }
            templates.push(TemplateInput {
                id: row.id,
                kind: Some(row.kind.get_untracked()),
                title: t_title,
                instructions: (!row.instructions.is_empty()).then_some(row.instructions.clone()),
                tasks: (!row.tasks.is_empty()).then_some(row.tasks.clone()),
                recurrence,
                interval_n: Some(interval),
                months: (!months.is_empty()).then_some(months),
                anchor_date: anchor,
                lead_days: Some(lead_days),
                technician_ids: (!row.technician_ids.is_empty())
                    .then_some(row.technician_ids.clone()),
                estimated_minutes: row.estimated_minutes,
                active: Some(row.active.get_untracked()),
            });
        }
        let body = ContractInput {
            customer_id: d.customer_id,
            contact_id: d.contact_id,
            title,
            start_date,
            end_date,
            auto_renew: Some(edit_auto_renew.get_untracked()),
            response_hours: d.response_hours,
            resolution_hours: d.resolution_hours,
            site_name: Some(d.site_name),
            street: Some(d.street),
            postal_code: Some(d.postal_code),
            city: Some(d.city),
            country_code: (!d.country_code.is_empty()).then_some(d.country_code),
            notes: opt_trimmed(&edit_notes.get_untracked()),
            equipment_ids: Some(d.equipment.into_iter().map(|e| e.serial_unit_id).collect()),
            visit_templates: Some(templates),
        };
        let id = d.id;
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.update_field_contract(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if contract_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        edit_open.set(false);
                        detail.set(Some(updated));
                        fb.ok("Saved contract changes.");
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        edit_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="field-contract-detail-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div style="display: flex; align-items: center; gap: var(--space-sm);">
                <A href=app_href("/jobs/contracts") attr:class="tc-btn tc-btn-ghost tc-btn-sm">
                    "← Maintenance contracts"
                </A>
            </div>

            <FeedbackView fb prefix="field-contract-detail" dismissible=true />

            <Show
                when=move || !loading.get()
                fallback=|| view! { <p class="tc-muted">"Loading contract…"</p> }
            >
                {move || detail.get().filter(|d| Some(d.id) == contract_id.get()).map(|d| {
                    let can_act = matches!(d.status.as_str(), "draft" | "suspended");
                    let can_susp = d.status == "active";
                    let can_end = d.status != "ended";
                    let st_cls = contract_status_badge_class(&d.status);
                    let cid = d.customer_id;
                    let did = d.id;

                    view! {
                        <>
                            <div class="tc-card">
                                <div class="tc-card-header" style="flex-wrap: wrap;">
                                    <div>
                                        <div style="display: flex; align-items: center; gap: 8px; flex-wrap: wrap;">
                                            <h1 class="tc-page-title tc-mono" style="margin: 0;">{d.number.clone()}</h1>
                                            <span class=st_cls data-target="field-contract-status">{d.status.clone()}</span>
                                        </div>
                                        <p class="tc-page-subtitle" style="margin: 4px 0 0;">
                                            {format!("{} · {}", d.title, d.customer_name)}
                                        </p>
                                    </div>
                                    <div class="tc-header-actions" style="flex-wrap: wrap;">
                                        <Show when=move || can_plan.get()>
                                            <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| open_edit.run(())>"Edit & templates"</button>
                                        </Show>
                                        <Show when=move || can_act && can_plan.get()>
                                            <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" disabled=move || busy.get() data-target="contract-activate" on:click=move |_| run_lifecycle.run("activate")>"Activate"</button>
                                        </Show>
                                        <Show when=move || can_susp && can_plan.get()>
                                            <button type="button" class="tc-btn tc-btn-sm" disabled=move || busy.get() data-target="contract-suspend" on:click=move |_| run_lifecycle.run("suspend")>"Suspend"</button>
                                        </Show>
                                        <Show when=move || can_end && can_plan.get()>
                                            <button type="button" class="tc-btn tc-btn-danger tc-btn-sm" disabled=move || busy.get() data-target="contract-end" on:click=move |_| run_lifecycle.run("end")>"End contract"</button>
                                        </Show>
                                    </div>
                                </div>

                                <div class="tc-detail-grid" style="margin-top: var(--space-md);">
                                    <div><strong>"Term: "</strong>{format!("{} → {}", d.start_date, d.end_date.map(|e| e.to_string()).unwrap_or_else(|| "Open".to_string()))}</div>
                                    <div><strong>"Auto-renew: "</strong>{if d.auto_renew { "Yes" } else { "No" }}</div>
                                    <div><strong>"Site: "</strong>{format!("{} {} {}", d.site_name, d.street, d.city)}</div>
                                    <div>
                                        <strong>"Equipment: "</strong>
                                        <A href=app_href(&format!("/jobs/equipment/{cid}")) attr:class="tc-link">
                                            {format!("{} units covered", d.equipment.len())}
                                        </A>
                                    </div>
                                </div>
                            </div>

                            <div class="tc-card" data-target="contract-templates-card">
                                <h2 class="tc-page-title" style="font-size: 16px; margin: 0 0 var(--space-sm);">"Visit Templates"</h2>
                                {if d.visit_templates.is_empty() {
                                    view! { <p class="tc-muted">"No visit templates defined."</p> }.into_any()
                                } else {
                                    view! {
                                        <div class="tc-table-wrap">
                                            <table class="tc-table">
                                                <thead><tr><th>"Title"</th><th>"Kind"</th><th>"Recurrence"</th><th>"Next due"</th><th>"Active"</th></tr></thead>
                                                <tbody>
                                                    {d.visit_templates.into_iter().map(|vt| view! {
                                                        <tr>
                                                            <td>{vt.title}</td>
                                                            <td><span class="tc-badge">{vt.kind}</span></td>
                                                            <td class="tc-mono">{format!("{} (every {})", vt.recurrence, vt.interval_n)}</td>
                                                            <td class="tc-mono">{vt.next_due.map(|nd| nd.to_string()).unwrap_or_else(|| "—".to_string())}</td>
                                                            <td>{if vt.active { "Yes" } else { "No" }}</td>
                                                        </tr>
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card" data-target="contract-upcoming-card">
                                <h2 class="tc-page-title" style="font-size: 16px; margin: 0 0 var(--space-sm);">"Upcoming Visits"</h2>
                                {move || {
                                    if let Some(err) = upcoming_error.get() {
                                        return view! {
                                            <div class="tc-toolbar" data-target="contract-upcoming-error">
                                                <span class="tc-muted">{err}</span>
                                                <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| load_upcoming.run(did)>"Retry"</button>
                                            </div>
                                        }.into_any();
                                    }
                                    let up = upcoming.get();
                                    if up.is_empty() {
                                        view! { <p class="tc-muted">"No upcoming visits in the next 12 months."</p> }.into_any()
                                    } else {
                                        view! {
                                            <div class="tc-table-wrap">
                                                <table class="tc-table">
                                                    <thead><tr><th>"Visit"</th><th>"Due date"</th><th>"Generate on"</th><th>"Job"</th></tr></thead>
                                                    <tbody>
                                                        {up.into_iter().map(|u| view! {
                                                            <tr>
                                                                <td>{u.title}</td>
                                                                <td class="tc-mono">{u.due_date.to_string()}</td>
                                                                <td class="tc-mono">{u.generate_on.to_string()}</td>
                                                                <td>{match (u.job_id, u.job_number) {
                                                                    (Some(jid), Some(jn)) => view! { <A href=app_href(&format!("/jobs/{jid}")) attr:class="tc-link tc-mono">{jn}</A> }.into_any(),
                                                                    _ => view! { <span class="tc-muted">"Pending"</span> }.into_any(),
                                                                }}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </div>

                            <div class="tc-card" data-target="contract-jobs-card">
                                <h2 class="tc-page-title" style="font-size: 16px; margin: 0 0 var(--space-sm);">"Generated Jobs"</h2>
                                {move || {
                                    if let Some(err) = jobs_error.get() {
                                        return view! {
                                            <div class="tc-toolbar" data-target="contract-jobs-error">
                                                <span class="tc-muted">{err}</span>
                                                <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| load_jobs.run(did)>"Retry"</button>
                                            </div>
                                        }.into_any();
                                    }
                                    let jlist = jobs.get();
                                    if jlist.is_empty() {
                                        view! { <p class="tc-muted">"No jobs generated yet."</p> }.into_any()
                                    } else {
                                        view! {
                                            <div class="tc-table-wrap">
                                                <table class="tc-table">
                                                    <thead><tr><th>"Job #"</th><th>"Title"</th><th>"Due"</th><th>"Status"</th></tr></thead>
                                                    <tbody>
                                                        {jlist.into_iter().map(|j| {
                                                            let jid = j.id;
                                                            let cls = job_status_badge_class(&j.status);
                                                            let lbl = job_status_label(&j.status).to_string();
                                                            view! {
                                                                <tr>
                                                                    <td><A href=app_href(&format!("/jobs/{jid}")) attr:class="tc-link tc-mono">{j.number}</A></td>
                                                                    <td>{j.title}</td>
                                                                    <td class="tc-mono">{j.due_date.map(|d| d.to_string()).unwrap_or_else(|| "—".to_string())}</td>
                                                                    <td><span class=cls>{lbl}</span></td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </div>
                        </>
                    }
                })}
            </Show>

            <Modal
                open=Signal::derive(move || edit_open.get())
                title=Signal::derive(|| "Edit contract & visit templates".to_string())
                on_close=Callback::new(move |()| edit_open.set(false))
                target="contract-edit-modal"
            >
                <FeedbackView fb=edit_fb prefix="contract-edit" />
                <form class="tc-form" on:submit=submit_edit>
                    <label class="tc-field">
                        <span>"Title *"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            prop:value=move || edit_title.get()
                            on:input=move |ev| edit_title.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Start date *"</span>
                            <input
                                class="tc-input"
                                type="date"
                                required=true
                                prop:value=move || edit_start.get()
                                on:input=move |ev| edit_start.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"End date"</span>
                            <input
                                class="tc-input"
                                type="date"
                                prop:value=move || edit_end.get()
                                on:input=move |ev| edit_end.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-checkbox-row">
                        <input
                            type="checkbox"
                            prop:checked=move || edit_auto_renew.get()
                            on:change=move |ev| edit_auto_renew.set(event_target_checked(&ev))
                        />
                        <span>"Auto-renew"</span>
                    </label>
                    <label class="tc-field">
                        <span>"Notes"</span>
                        <textarea
                            class="tc-input"
                            rows="2"
                            prop:value=move || edit_notes.get()
                            on:input=move |ev| edit_notes.set(event_target_value(&ev))
                        />
                    </label>
                    <div>
                        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px;">
                            <strong>"Visit templates"</strong>
                            <button
                                type="button"
                                class="tc-btn tc-btn-sm"
                                on:click=move |_| {
                                    let k = next_tpl_key.get_untracked();
                                    next_tpl_key.set(k + 1);
                                    let anchor = edit_start.get_untracked();
                                    edit_templates.update(|v| v.push(TemplateDraft::new_empty(k, anchor)));
                                }
                            >
                                "+ Add template"
                            </button>
                        </div>
                        <div style="display: flex; flex-direction: column; gap: 8px;">
                            <For
                                each=move || edit_templates.get()
                                key=|r| r.key
                                children=move |r| {
                                    let rkey = r.key;
                                    view! {
                                        <div class="tc-card" style="padding: var(--space-sm);">
                                            <div class="tc-form-row">
                                                <input
                                                    class="tc-input"
                                                    type="text"
                                                    placeholder="Visit title *"
                                                    prop:value=move || r.title.get()
                                                    on:input=move |ev| r.title.set(event_target_value(&ev))
                                                />
                                                <select
                                                    class="tc-select"
                                                    prop:value=move || r.kind.get()
                                                    on:change=move |ev| r.kind.set(event_target_value(&ev))
                                                >
                                                    {JOB_KINDS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                                                </select>
                                                <select
                                                    class="tc-select"
                                                    prop:value=move || r.recurrence.get()
                                                    on:change=move |ev| r.recurrence.set(event_target_value(&ev))
                                                >
                                                    <option value="weeks">"Weeks"</option>
                                                    <option value="months">"Months"</option>
                                                    <option value="months_list">"Months list"</option>
                                                </select>
                                                <input
                                                    class="tc-input"
                                                    type="number"
                                                    min="1"
                                                    placeholder="Interval"
                                                    prop:value=move || r.interval_n.get()
                                                    on:input=move |ev| r.interval_n.set(event_target_value(&ev))
                                                />
                                            </div>
                                            <div class="tc-form-row" style="margin-top: 6px;">
                                                <input
                                                    class="tc-input"
                                                    type="date"
                                                    prop:value=move || r.anchor_date.get()
                                                    on:input=move |ev| r.anchor_date.set(event_target_value(&ev))
                                                />
                                                <input
                                                    class="tc-input"
                                                    type="text"
                                                    placeholder="Months (e.g. 3,9)"
                                                    prop:value=move || r.months.get()
                                                    on:input=move |ev| r.months.set(event_target_value(&ev))
                                                />
                                                <button
                                                    type="button"
                                                    class="tc-btn tc-btn-sm"
                                                    on:click=move |_| edit_templates.update(|list| list.retain(|x| x.key != rkey))
                                                >
                                                    "Remove"
                                                </button>
                                            </div>
                                        </div>
                                    }
                                }
                            />
                        </div>
                    </div>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| edit_open.set(false)>"Cancel"</button>
                        <button type="submit" class="tc-btn tc-btn-primary" disabled=move || busy.get()>"Save contract"</button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
