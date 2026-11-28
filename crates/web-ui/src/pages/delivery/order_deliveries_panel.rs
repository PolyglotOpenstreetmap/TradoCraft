//! Reusable Delivery Notes panel embedded on Sales Order screens.

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use tradocraft_api_client::delivery::{CreateDeliveryInput, DeliverySummary};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

pub fn delivery_status_badge_class(status: &str) -> &'static str {
    match status {
        "planned" => "tc-badge tc-badge-primary",
        "shipped" => "tc-badge tc-badge-success",
        "cancelled" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

pub fn is_deliverable_status(status: &str) -> bool {
    matches!(
        status,
        "confirmed" | "ready_for_shipping" | "partially_shipped"
    )
}

#[component]
pub fn OrderDeliveriesPanel(
    #[prop(into)] order_id: Signal<Uuid>,
    #[prop(into)] order_status: Signal<String>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let notes = RwSignal::new(Vec::<DeliverySummary>::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Plan delivery modal
    let plan_open = RwSignal::new(false);
    let plan_date = RwSignal::new(String::new());
    let plan_carrier = RwSignal::new(String::new());
    let plan_notes = RwSignal::new(String::new());
    let plan_override_reason = RwSignal::new(String::new());

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.write"))
        })
    });

    Effect::new(move |_| {
        let oid = order_id.get();
        let _st = order_status.get();
        let _tick = reload.get();
        if !can_read.get() {
            notes.set(Vec::new());
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.list_order_deliveries(oid).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(list) => notes.set(list),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let nav_create = StoredValue::new(navigate);
    let submit_create = Callback::new(move |()| {
        let oid = order_id.get_untracked();
        let planned_date = match opt_trimmed(&plan_date.get_untracked()) {
            Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => {
                    fb.fail("Planned date must use YYYY-MM-DD format.");
                    return;
                }
            },
            None => None,
        };
        let carrier = plan_carrier.get_untracked().trim().to_string();
        let note_text = plan_notes.get_untracked().trim().to_string();
        let closure_override_reason = opt_trimmed(&plan_override_reason.get_untracked());
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .create_order_delivery(
                        oid,
                        &CreateDeliveryInput {
                            planned_date,
                            carrier,
                            notes: note_text,
                            closure_override_reason,
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(dn) => {
                        plan_open.set(false);
                        nav_create.with_value(|n| {
                            n(&format!("/delivery/{}", dn.id), NavigateOptions::default());
                        });
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let plan_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| plan_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="order-delivery-create-submit"
                disabled=move || busy.get()
                on:click=move |_| submit_create.run(())
            >
                {move || if busy.get() { "Planning..." } else { "Plan delivery" }}
            </button>
        }
    });

    view! {
        <Show when=move || can_read.get()>
            <div class="tc-card" style="padding: var(--space-md); display: flex; flex-direction: column; gap: var(--space-sm);" data-target="order-deliveries-panel">
                <div style="display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm);">
                    <h3 style="margin: 0; font-size: 14px;">"Deliveries"</h3>
                    <div style="display: flex; align-items: center; gap: var(--space-xs);">
                        <Show when=move || can_write.get() && is_deliverable_status(&order_status.get())>
                            <button
                                type="button"
                                class="tc-btn tc-btn-primary tc-btn-sm"
                                data-target="order-delivery-new"
                                disabled=move || busy.get()
                                on:click=move |_| {
                                    plan_date.set(String::new());
                                    plan_carrier.set(String::new());
                                    plan_notes.set(String::new());
                                    plan_override_reason.set(String::new());
                                    plan_open.set(true);
                                }
                            >
                                "+ Plan delivery"
                            </button>
                        </Show>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="order-deliveries-refresh"
                            disabled=move || loading.get()
                            on:click=move |_| reload.update(|n| *n += 1)
                        >
                            "Refresh"
                        </button>
                    </div>
                </div>

                <FeedbackView fb=fb prefix="order-deliveries" dismissible=true />

                {move || {
                    let list = notes.get();
                    if list.is_empty() {
                        return view! {
                            <p style="margin: 0; font-size: 13px; color: var(--on-surface-variant);">
                                {if loading.get() { "Loading deliveries..." } else { "No delivery notes yet." }}
                            </p>
                        }
                        .into_any();
                    }
                    view! {
                        <div class="tc-table-wrap">
                            <table class="tc-table">
                                <thead>
                                    <tr>
                                        <th>"Number"</th>
                                        <th>"Status"</th>
                                        <th>"Planned"</th>
                                        <th>"Carrier / Tracking"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {list.into_iter().map(|d| {
                                        let did = d.id;
                                        let badge = delivery_status_badge_class(&d.status);
                                        let carrier_tracking = match (d.carrier.is_empty(), d.tracking_number.is_empty()) {
                                            (true, true) => "—".to_string(),
                                            (false, true) => d.carrier,
                                            (true, false) => d.tracking_number,
                                            (false, false) => format!("{} · {}", d.carrier, d.tracking_number),
                                        };
                                        view! {
                                            <tr data-target=format!("order-delivery-row-{did}")>
                                                <td>
                                                    <A href=app_href(&format!("/delivery/{did}")) attr:class="tc-mono" attr:data-target=format!("order-delivery-open-{did}")>
                                                        {d.number}
                                                    </A>
                                                </td>
                                                <td>
                                                    <span class=badge>{d.status}</span>
                                                    {d.planned_on_closure.then(|| view! {
                                                        <span class="tc-badge tc-badge-warning" style="margin-left: 4px;">"Closure"</span>
                                                    })}
                                                </td>
                                                <td class="tc-mono">{d.planned_date.map(|p| p.to_string()).unwrap_or_else(|| "Unscheduled".to_string())}</td>
                                                <td>{carrier_tracking}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
            </div>
        </Show>

        <Modal
            open=plan_open
            title="Plan delivery note"
            target="order-delivery-create-modal"
            on_close=Callback::new(move |()| plan_open.set(false))
            footer=plan_footer
        >
            <div class="tc-form-grid">
                <div class="tc-field">
                    <label class="tc-label" for="plan-delivery-date">"Planned date (YYYY-MM-DD)"</label>
                    <input
                        id="plan-delivery-date"
                        data-target="plan-delivery-date"
                        class="tc-input"
                        type="text"
                        placeholder="YYYY-MM-DD (optional)"
                        prop:value=move || plan_date.get()
                        on:input=move |ev| plan_date.set(event_target_value(&ev))
                    />
                </div>
                <div class="tc-field">
                    <label class="tc-label" for="plan-delivery-carrier">"Carrier"</label>
                    <input
                        id="plan-delivery-carrier"
                        data-target="plan-delivery-carrier"
                        class="tc-input"
                        type="text"
                        prop:value=move || plan_carrier.get()
                        on:input=move |ev| plan_carrier.set(event_target_value(&ev))
                    />
                </div>
                <div class="tc-field tc-form-span-2">
                    <label class="tc-label" for="plan-delivery-notes">"Notes"</label>
                    <input
                        id="plan-delivery-notes"
                        data-target="plan-delivery-notes"
                        class="tc-input"
                        type="text"
                        prop:value=move || plan_notes.get()
                        on:input=move |ev| plan_notes.set(event_target_value(&ev))
                    />
                </div>
                <div class="tc-field tc-form-span-2">
                    <label class="tc-label" for="plan-delivery-override">"Closure override reason (if applicable)"</label>
                    <input
                        id="plan-delivery-override"
                        data-target="plan-delivery-override"
                        class="tc-input"
                        type="text"
                        prop:value=move || plan_override_reason.get()
                        on:input=move |ev| plan_override_reason.set(event_target_value(&ev))
                    />
                </div>
            </div>
        </Modal>
    }
}
