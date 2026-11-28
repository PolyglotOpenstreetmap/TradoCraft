//! Field service jobs hub (`/jobs`), job detail, maintenance contracts, and customer equipment.

pub mod contracts;
pub mod equipment;
pub mod job_detail;

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use tradocraft_api_client::customers::{Customer, ListCustomersParams};
use tradocraft_api_client::field::{Job, JobInput, ListFieldJobsParams};

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

pub const JOB_KINDS: &[(&str, &str)] = &[
    ("installation", "Installation"),
    ("maintenance", "Maintenance"),
    ("repair", "Repair"),
    ("inspection", "Inspection"),
    ("other", "Other"),
];

pub const JOB_PRIORITIES: &[(&str, &str)] = &[
    ("low", "Low"),
    ("normal", "Normal"),
    ("high", "High"),
    ("urgent", "Urgent"),
];

pub const JOB_STATUSES: &[(&str, &str)] = &[
    ("planned", "Planned"),
    ("in_progress", "In progress"),
    ("completed", "Completed"),
    ("cancelled", "Cancelled"),
];

pub fn job_status_label(status: &str) -> &str {
    match status {
        "planned" => "Planned",
        "in_progress" => "In progress",
        "completed" => "Completed",
        "cancelled" => "Cancelled",
        other => other,
    }
}

pub fn job_status_badge_class(status: &str) -> &'static str {
    match status {
        "planned" => "tc-badge",
        "in_progress" => "tc-badge tc-badge-primary",
        "completed" => "tc-badge tc-badge-success",
        "cancelled" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

pub fn parse_datetime_local(raw: &str) -> Result<Option<DateTime<Utc>>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(Some(dt.with_timezone(&Utc)));
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M") {
        return Ok(Some(Utc.from_utc_datetime(&ndt)));
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M") {
        return Ok(Some(Utc.from_utc_datetime(&ndt)));
    }
    if let Ok(nd) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        if let Some(ndt) = nd.and_hms_opt(0, 0, 0) {
            return Ok(Some(Utc.from_utc_datetime(&ndt)));
        }
    }
    Err("Date/time must use YYYY-MM-DDTHH:MM or YYYY-MM-DD format.".to_string())
}

pub fn format_datetime_local(dt: Option<DateTime<Utc>>) -> String {
    dt.map(|d| {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}",
            d.year(),
            d.month(),
            d.day(),
            d.hour(),
            d.minute()
        )
    })
    .unwrap_or_default()
}

#[component]
pub fn FieldJobsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let jobs = RwSignal::new(Vec::<Job>::new());
    let my_jobs_only = RwSignal::new(false);
    let q = RwSignal::new(String::new());
    let status_filter = RwSignal::new("active".to_string());
    let customer_filter = RwSignal::new(Option::<Customer>::None);
    let from_date = RwSignal::new(String::new());
    let to_date = RwSignal::new(String::new());

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // New job modal
    let new_open = RwSignal::new(false);
    let new_customer = RwSignal::new(Option::<Customer>::None);
    let new_title = RwSignal::new(String::new());
    let new_kind = RwSignal::new("maintenance".to_string());
    let new_priority = RwSignal::new("normal".to_string());
    let new_instructions = RwSignal::new(String::new());
    let new_site_name = RwSignal::new(String::new());
    let new_street = RwSignal::new(String::new());
    let new_postal = RwSignal::new(String::new());
    let new_city = RwSignal::new(String::new());
    let new_country = RwSignal::new(String::new());
    let new_start = RwSignal::new(String::new());
    let new_end = RwSignal::new(String::new());
    let new_tasks = RwSignal::new(String::new());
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
    let can_work = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.work"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let mine = my_jobs_only.get();
        let search = opt_trimmed(&q.get());
        let st = opt_trimmed(&status_filter.get());
        let cid = customer_filter.get().map(|c| c.id);
        let from_dt = parse_datetime_local(&from_date.get()).ok().flatten();
        let to_dt = parse_datetime_local(&to_date.get()).ok().flatten();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        let params = ListFieldJobsParams {
            q: search,
            status: st,
            technician: None,
            customer_id: cid,
            contract_id: None,
            from: from_dt,
            to: to_dt,
        };
        spawn_api(
            ctx,
            move |client| async move {
                if mine {
                    client.list_my_field_jobs().await
                } else {
                    client.list_field_jobs(&params).await
                }
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(list) => jobs.set(list),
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
        new_kind.set("maintenance".to_string());
        new_priority.set("normal".to_string());
        new_instructions.set(String::new());
        new_site_name.set(String::new());
        new_street.set(String::new());
        new_postal.set(String::new());
        new_city.set(String::new());
        new_country.set(String::new());
        new_start.set(String::new());
        new_end.set(String::new());
        new_tasks.set(String::new());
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
                modal_fb.fail("Job title is required.");
                return;
            }
            let scheduled_start = match parse_datetime_local(&new_start.get_untracked()) {
                Ok(v) => v,
                Err(msg) => {
                    modal_fb.fail(msg);
                    return;
                }
            };
            let scheduled_end = match parse_datetime_local(&new_end.get_untracked()) {
                Ok(v) => v,
                Err(msg) => {
                    modal_fb.fail(msg);
                    return;
                }
            };
            let tasks: Vec<String> = new_tasks
                .get_untracked()
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            let body = JobInput {
                kind: Some(new_kind.get_untracked()),
                priority: Some(new_priority.get_untracked()),
                title,
                instructions: opt_trimmed(&new_instructions.get_untracked()),
                customer_id: cust.id,
                contact_id: None,
                ticket_id: None,
                repair_id: None,
                site_name: opt_trimmed(&new_site_name.get_untracked()),
                street: opt_trimmed(&new_street.get_untracked()),
                postal_code: opt_trimmed(&new_postal.get_untracked()),
                city: opt_trimmed(&new_city.get_untracked()),
                country_code: opt_trimmed(&new_country.get_untracked()),
                latitude: None,
                longitude: None,
                scheduled_start,
                scheduled_end,
                technician_ids: None,
                tasks: (!tasks.is_empty()).then_some(tasks),
            };
            busy.set(true);
            spawn_api(
                ctx,
                move |client| async move { client.create_field_job(&body).await },
                move |res| {
                    set_alive(busy, false);
                    match res {
                        Ok(created) => {
                            new_open.set(false);
                            nav_sv.with_value(|nav| {
                                nav(
                                    &format!("/jobs/{}", created.job.id),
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
        <div data-target="field-jobs-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Field Service Jobs"</h1>
                    <p class="tc-page-subtitle">
                        "Manage on-site installations, preventive maintenance visits, repairs, and inspections."
                    </p>
                </div>
                <div class="tc-header-actions" style="flex-wrap: wrap;">
                    <A href=app_href("/jobs/contracts") attr:class="tc-btn tc-btn-sm" attr:data-target="field-contracts-link">
                        "Maintenance contracts"
                    </A>
                    <Show when=move || can_work.get()>
                        <button
                            type="button"
                            class=move || if my_jobs_only.get() { "tc-btn tc-btn-primary tc-btn-sm" } else { "tc-btn tc-btn-sm" }
                            data-target="field-my-jobs-toggle"
                            on:click=move |_| my_jobs_only.update(|v| *v = !*v)
                        >
                            "My jobs"
                        </button>
                    </Show>
                    <Show when=move || can_plan.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="field-new-job-btn"
                            on:click=move |_| open_new_modal.run(())
                        >
                            "+ New job"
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

            <Show
                when=move || is_signed_in.get()
                fallback=|| view! {
                    <div class="tc-card">
                        <p style="margin: 0 0 var(--space-md);">"Sign in to access Field Service."</p>
                        <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                    </div>
                }
            >
                <Show
                    when=move || can_read.get()
                    fallback=|| view! {
                        <div class="tc-card" data-target="field-no-permission">
                            <p class="tc-muted">"You do not have permission to view Field Service."</p>
                        </div>
                    }
                >
                    <div class="tc-card">
                        <Show when=move || !my_jobs_only.get()>
                            <div class="tc-toolbar" style="flex-wrap: wrap;">
                                <input
                                    type="search"
                                    class="tc-input"
                                    style="min-width: 220px;"
                                    placeholder="Search job #, title, customer, city…"
                                    data-target="field-jobs-search"
                                    prop:value=move || q.get()
                                    on:input=move |ev| q.set(event_target_value(&ev))
                                />
                                <select
                                    class="tc-select"
                                    style="width: auto;"
                                    data-target="field-jobs-status-filter"
                                    prop:value=move || status_filter.get()
                                    on:change=move |ev| status_filter.set(event_target_value(&ev))
                                >
                                    <option value="active">"Active (planned & in progress)"</option>
                                    <option value="">"All statuses"</option>
                                    {JOB_STATUSES.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                                </select>
                                <div style="min-width: 220px;">
                                    <SearchPicker
                                        search=search_customers
                                        selected=customer_filter
                                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                                        placeholder="Filter by customer…"
                                        target="field-jobs-customer-filter"
                                    />
                                </div>
                                <input
                                    type="date"
                                    class="tc-input"
                                    style="width: auto;"
                                    aria-label="Scheduled from"
                                    prop:value=move || from_date.get()
                                    on:input=move |ev| from_date.set(event_target_value(&ev))
                                />
                                <input
                                    type="date"
                                    class="tc-input"
                                    style="width: auto;"
                                    aria-label="Scheduled to"
                                    prop:value=move || to_date.get()
                                    on:input=move |ev| to_date.set(event_target_value(&ev))
                                />
                            </div>
                        </Show>

                        <FeedbackView fb prefix="field-jobs" />

                        <Show
                            when=move || !loading.get()
                            fallback=|| view! { <p class="tc-muted">"Loading field jobs…"</p> }
                        >
                            <Show
                                when=move || jobs.with(|list| !list.is_empty())
                                fallback=|| view! { <p class="tc-muted" data-target="field-jobs-empty">"No field service jobs found."</p> }
                            >
                                <div class="tc-table-wrap">
                                    <table class="tc-table" data-target="field-jobs-table">
                                        <thead>
                                            <tr>
                                                <th>"Job #"</th>
                                                <th>"Title"</th>
                                                <th>"Customer & Equipment"</th>
                                                <th>"Kind"</th>
                                                <th>"Technicians"</th>
                                                <th>"Scheduled"</th>
                                                <th class="tc-num">"Tasks"</th>
                                                <th>"Status"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            <For
                                                each=move || jobs.get()
                                                key=|j| j.id
                                                children=move |j| {
                                                    let jid = j.id;
                                                    let cid = j.customer_id;
                                                    let jnum = j.number.clone();
                                                    let st_cls = job_status_badge_class(&j.status);
                                                    let st_lbl = job_status_label(&j.status).to_string();
                                                    let techs = if j.technicians.is_empty() {
                                                        "Unassigned".to_string()
                                                    } else {
                                                        j.technicians
                                                            .iter()
                                                            .map(|t| t.display_name.as_str())
                                                            .collect::<Vec<_>>()
                                                            .join(", ")
                                                    };
                                                    let sched = j
                                                        .scheduled_start
                                                        .map(format_timestamp)
                                                        .unwrap_or_else(|| "Unscheduled".to_string());
                                                    view! {
                                                        <tr data-target=format!("field-job-row-{jnum}")>
                                                            <td>
                                                                <A href=app_href(&format!("/jobs/{jid}")) attr:class="tc-link tc-mono">
                                                                    <strong>{j.number}</strong>
                                                                </A>
                                                            </td>
                                                            <td>
                                                                <div>{j.title}</div>
                                                                {(!j.city.is_empty()).then(|| view! {
                                                                    <div class="tc-muted" style="font-size: 12px;">{j.city}</div>
                                                                })}
                                                            </td>
                                                            <td>
                                                                <div>{j.customer_name}</div>
                                                                <A href=app_href(&format!("/jobs/equipment/{cid}")) attr:class="tc-link" attr:style="font-size: 12px;">
                                                                    "Equipment"
                                                                </A>
                                                            </td>
                                                            <td><span class="tc-badge">{j.kind}</span></td>
                                                            <td>{techs}</td>
                                                            <td class="tc-mono">{sched}</td>
                                                            <td class="tc-num">{format!("{}/{}", j.tasks_done, j.tasks_total)}</td>
                                                            <td><span class=st_cls>{st_lbl}</span></td>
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
            </Show>

            <Modal
                open=Signal::derive(move || new_open.get())
                title=Signal::derive(|| "New field service job".to_string())
                on_close=Callback::new(move |()| new_open.set(false))
                target="new-field-job-modal"
            >
                <FeedbackView fb=modal_fb prefix="new-field-job" />
                <form class="tc-form" on:submit=move |ev| submit_new.run(ev)>
                    <SearchPicker
                        search=search_customers
                        selected=new_customer
                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                        label="Customer *"
                        placeholder="Search customer…"
                        target="new-job-customer"
                    />
                    <label class="tc-field">
                        <span>"Job title *"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            data-target="new-job-title"
                            prop:value=move || new_title.get()
                            on:input=move |ev| new_title.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Kind"</span>
                            <select
                                class="tc-select"
                                data-target="new-job-kind"
                                prop:value=move || new_kind.get()
                                on:change=move |ev| new_kind.set(event_target_value(&ev))
                            >
                                {JOB_KINDS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                        <label class="tc-field">
                            <span>"Priority"</span>
                            <select
                                class="tc-select"
                                data-target="new-job-priority"
                                prop:value=move || new_priority.get()
                                on:change=move |ev| new_priority.set(event_target_value(&ev))
                            >
                                {JOB_PRIORITIES.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                    </div>
                    <label class="tc-field">
                        <span>"Instructions"</span>
                        <textarea
                            class="tc-input"
                            rows="2"
                            data-target="new-job-instructions"
                            prop:value=move || new_instructions.get()
                            on:input=move |ev| new_instructions.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Site name (optional)"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || new_site_name.get()
                                on:input=move |ev| new_site_name.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Street"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || new_street.get()
                                on:input=move |ev| new_street.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Postal code"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || new_postal.get()
                                on:input=move |ev| new_postal.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"City"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || new_city.get()
                                on:input=move |ev| new_city.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Country code"</span>
                            <input
                                class="tc-input"
                                type="text"
                                maxlength="2"
                                prop:value=move || new_country.get()
                                on:input=move |ev| new_country.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Scheduled start (UTC, optional)"</span>
                            <input
                                class="tc-input"
                                type="datetime-local"
                                data-target="new-job-start"
                                prop:value=move || new_start.get()
                                on:input=move |ev| new_start.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Scheduled end (UTC, optional)"</span>
                            <input
                                class="tc-input"
                                type="datetime-local"
                                data-target="new-job-end"
                                prop:value=move || new_end.get()
                                on:input=move |ev| new_end.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-field">
                        <span>"Checklist tasks (one per line)"</span>
                        <textarea
                            class="tc-input"
                            rows="3"
                            data-target="new-job-tasks"
                            prop:value=move || new_tasks.get()
                            on:input=move |ev| new_tasks.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| new_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="new-job-submit"
                        >
                            {move || if busy.get() { "Creating…" } else { "Create job" }}
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
