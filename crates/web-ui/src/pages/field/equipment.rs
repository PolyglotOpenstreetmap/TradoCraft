//! Customer installed equipment & service job history (`/jobs/equipment/:customerId`).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use tradocraft_api_client::customers::Customer;
use tradocraft_api_client::field::CustomerEquipment;
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::shell::app_href;
use crate::pages::field::{job_status_badge_class, job_status_label};
use crate::state::AppContext;

#[component]
pub fn CustomerEquipmentPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let customer_id = Memo::new(move |_| {
        params.with(|p| {
            p.get("customerId")
                .and_then(|raw| Uuid::parse_str(raw.trim()).ok())
        })
    });

    let customer = RwSignal::new(Option::<Customer>::None);
    let equipment = RwSignal::new(Vec::<CustomerEquipment>::new());
    let loaded_for = RwSignal::new(Option::<Uuid>::None);
    let loading = RwSignal::new(false);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.read"))
        })
    });

    Effect::new(move |_| {
        let cid_opt = customer_id.get();
        customer.set(None);
        equipment.set(Vec::new());
        loaded_for.set(None);
        fb.clear();
        let Some(cid) = cid_opt else {
            return;
        };
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let units = client.list_customer_equipment(cid).await?;
                let cust = client.get_customer(cid).await.ok();
                Ok::<_, tradocraft_api_client::ApiError>((cust, units))
            },
            move |res| {
                if !guard.is_current(token) || customer_id.get_untracked() != Some(cid) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((cust, units)) => {
                        customer.set(cust);
                        equipment.set(units);
                        loaded_for.set(Some(cid));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    view! {
        <div data-target="customer-equipment-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div class="tc-page-header">
                <div>
                    <div style="margin-bottom: var(--space-xs);">
                        <A href=app_href("/jobs") attr:class="tc-btn tc-btn-ghost tc-btn-sm">
                            "← Field jobs"
                        </A>
                    </div>
                    <h1 class="tc-page-title">
                        {move || {
                            if loaded_for.get() == customer_id.get() {
                                customer
                                    .get()
                                    .map(|c| format!("Equipment · {}", c.name))
                                    .unwrap_or_else(|| "Customer Equipment".to_string())
                            } else {
                                "Customer Equipment".to_string()
                            }
                        }}
                    </h1>
                    <p class="tc-page-subtitle">"Installed serialized units, warranty dates, and field service history."</p>
                </div>
            </div>

            <FeedbackView fb prefix="customer-equipment" />

            <Show
                when=move || !loading.get()
                fallback=|| view! { <p class="tc-muted">"Loading equipment…"</p> }
            >
                <Show
                    when=move || loaded_for.get() == customer_id.get() && customer_id.get().is_some()
                    fallback=|| ()
                >
                <Show
                    when=move || equipment.with(|list| !list.is_empty())
                    fallback=|| view! {
                        <div class="tc-card" data-target="customer-equipment-empty">
                            <p class="tc-muted">"No serialized equipment registered for this customer yet."</p>
                        </div>
                    }
                >
                    <div style="display: flex; flex-direction: column; gap: var(--space-md);">
                        <For
                            each=move || equipment.get()
                            key=|u| u.serial_unit_id
                            children=move |u| {
                                let w_cls = match u.warranty_status.as_str() {
                                    "in_warranty" => "tc-badge tc-badge-success",
                                    "expired" => "tc-badge tc-badge-error",
                                    _ => "tc-badge",
                                };
                                view! {
                                    <div class="tc-card" data-target=format!("equipment-unit-{}", u.serial_number)>
                                        <div class="tc-card-header">
                                            <div>
                                                <h2 class="tc-page-title tc-mono" style="font-size: 16px; margin: 0;">
                                                    {format!("{} · {}", u.serial_number, u.product_name)}
                                                </h2>
                                                <p class="tc-muted" style="margin: 2px 0 0;">
                                                    {format!("{} · Status: {}", u.product_code, u.status)}
                                                </p>
                                            </div>
                                            <span class=w_cls>
                                                {format!("{} {}", u.warranty_status, u.warranty_until.map(|d| format!("(until {d})")).unwrap_or_default())}
                                            </span>
                                        </div>
                                        {(!u.warranty_note.is_empty()).then(|| view! {
                                            <p class="tc-muted" style="margin: var(--space-xs) 0 0;">{u.warranty_note}</p>
                                        })}
                                        <div style="margin-top: var(--space-sm);">
                                            <strong>"Service history"</strong>
                                            {if u.jobs.is_empty() {
                                                view! { <p class="tc-muted" style="margin: 4px 0 0;">"No service jobs recorded."</p> }.into_any()
                                            } else {
                                                view! {
                                                    <div style="display: flex; flex-direction: column; gap: 4px; margin-top: 4px;">
                                                        {u.jobs.into_iter().map(|ej| {
                                                            let jid = ej.id;
                                                            let st_cls = job_status_badge_class(&ej.status);
                                                            let st_lbl = job_status_label(&ej.status).to_string();
                                                            view! {
                                                                <div style="display: flex; justify-content: space-between; align-items: center;">
                                                                    <A href=app_href(&format!("/jobs/{jid}")) attr:class="tc-link tc-mono">
                                                                        {format!("{} · {} ({})", ej.number, ej.title, ej.kind)}
                                                                    </A>
                                                                    <div style="display: flex; gap: 8px; align-items: center;">
                                                                        <span class="tc-muted tc-mono" style="font-size: 12px;">
                                                                            {ej.scheduled_start.map(format_timestamp).unwrap_or_default()}
                                                                        </span>
                                                                        <span class=st_cls>{st_lbl}</span>
                                                                    </div>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            }}
                                        </div>
                                    </div>
                                }
                            }
                        />
                    </div>
                </Show>
                </Show>
            </Show>
        </div>
    }
}
