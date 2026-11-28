//! Logistics shipping quote queue (`/shipping`, gated on `shipping.manage`).

use std::str::FromStr;

use leptos::prelude::*;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::sales::{
    ListShippingRequestsParams, MarkShippingRequestedInput, ShippingQuoteInput, ShippingRequest,
};

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::DecimalInput;
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

pub fn shipping_status_badge_class(status: &str) -> &'static str {
    match status {
        "open" => "tc-badge tc-badge-warning",
        "requested" => "tc-badge tc-badge-primary",
        "quoted" => "tc-badge tc-badge-success",
        "cancelled" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

#[component]
pub fn ShippingPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let requests = RwSignal::new(Vec::<ShippingRequest>::new());
    let status = RwSignal::new(String::new());
    let q = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Mark requested modal
    let req_target = RwSignal::new(Option::<ShippingRequest>::None);
    let req_carrier = RwSignal::new(String::new());
    let req_notes = RwSignal::new(String::new());

    // Enter quote modal
    let quote_target = RwSignal::new(Option::<ShippingRequest>::None);
    let quote_amount = RwSignal::new(String::new());
    let quote_currency = RwSignal::new("EUR".to_string());
    let quote_carrier = RwSignal::new(String::new());
    let quote_notes = RwSignal::new(String::new());

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_manage = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("shipping.manage"))
        })
    });

    Effect::new(move |_| {
        let st = opt_trimmed(&status.get());
        let _tick = reload.get();
        if !can_manage.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .list_shipping_requests(&ListShippingRequestsParams { status: st })
                    .await
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(list) => requests.set(list),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_mark_requested = Callback::new(move |()| {
        let Some(sr) = req_target.get_untracked() else {
            return;
        };
        let carrier = req_carrier.get_untracked().trim().to_string();
        if carrier.is_empty() {
            fb.fail("Carrier is required.");
            return;
        }
        let notes = req_notes.get_untracked().trim().to_string();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .mark_shipping_requested(sr.id, &MarkShippingRequestedInput { carrier, notes })
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        req_target.set(None);
                        fb.ok("Marked shipping request as requested.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_quote = Callback::new(move |()| {
        let Some(sr) = quote_target.get_untracked() else {
            return;
        };
        let Ok(amount) = Decimal::from_str(quote_amount.get_untracked().trim()) else {
            fb.fail("Quoted amount must be a valid decimal.");
            return;
        };
        if amount < Decimal::ZERO {
            fb.fail("Quoted amount cannot be negative.");
            return;
        }
        let currency = opt_trimmed(&quote_currency.get_untracked()).map(|s| s.to_ascii_uppercase());
        let carrier = opt_trimmed(&quote_carrier.get_untracked());
        let notes = opt_trimmed(&quote_notes.get_untracked());
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .quote_shipping_request(
                        sr.id,
                        &ShippingQuoteInput {
                            amount,
                            currency,
                            carrier,
                            notes,
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        quote_target.set(None);
                        fb.ok("Submitted shipping quote.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let req_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| req_target.set(None)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="shipping-mark-requested-submit"
                disabled=move || busy.get()
                on:click=move |_| submit_mark_requested.run(())
            >
                "Save"
            </button>
        }
    });

    let quote_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| quote_target.set(None)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="shipping-quote-submit"
                disabled=move || busy.get()
                on:click=move |_| submit_quote.run(())
            >
                "Submit quote"
            </button>
        }
    });

    view! {
        <div data-target="shipping-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Shipping Requests"</h1>
                    <p class="tc-page-subtitle">"Logistics queue for quotation freight requests and quotes"</p>
                </div>
            </div>

            <FeedbackView fb=fb prefix="shipping" dismissible=true />

            <Show
                when=move || is_signed_in.get() && can_manage.get()
                fallback=move || view! {
                    <div class="tc-card">
                        <p style="margin: 0; color: var(--on-surface-variant);">
                            "Sign in with shipping.manage permission to manage shipping requests."
                        </p>
                    </div>
                }
            >
                <div class="tc-toolbar">
                    <input
                        type="search"
                        class="tc-input"
                        style="max-width: 240px;"
                        placeholder="Search quotation or customer..."
                        data-target="shipping-search"
                        prop:value=move || q.get()
                        on:input=move |ev| q.set(event_target_value(&ev))
                    />
                    <select
                        class="tc-select"
                        style="max-width: 180px;"
                        data-target="shipping-status-filter"
                        prop:value=move || status.get()
                        on:change=move |ev| status.set(event_target_value(&ev))
                    >
                        <option value="">"Active queue"</option>
                        <option value="open">"Open"</option>
                        <option value="requested">"Requested"</option>
                        <option value="quoted">"Quoted"</option>
                        <option value="cancelled">"Cancelled"</option>
                    </select>
                </div>

                <div class="tc-card">
                    <div class="tc-table-wrap">
                        <table class="tc-table">
                            <thead>
                                <tr>
                                    <th>"Quotation"</th>
                                    <th>"Customer"</th>
                                    <th>"Country"</th>
                                    <th>"Status"</th>
                                    <th>"Carrier"</th>
                                    <th class="tc-num">"Quoted"</th>
                                    <th>"Requested"</th>
                                    <th>"Actions"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let needle = q.get().trim().to_ascii_lowercase();
                                    let list: Vec<ShippingRequest> = requests
                                        .get()
                                        .into_iter()
                                        .filter(|r| {
                                            needle.is_empty()
                                                || r.quotation_number.to_ascii_lowercase().contains(&needle)
                                                || r.customer_name.to_ascii_lowercase().contains(&needle)
                                        })
                                        .collect();
                                    if list.is_empty() {
                                        return view! {
                                            <tr><td colspan="8" style="color: var(--on-surface-variant);">
                                                {if loading.get() { "Loading shipping requests..." } else { "No shipping requests match." }}
                                            </td></tr>
                                        }.into_any();
                                    }
                                    list.into_iter().map(|r| {
                                        let rid = r.id;
                                        let qid = r.quotation_id;
                                        let badge = shipping_status_badge_class(&r.status);
                                        let is_open = r.status == "open";
                                        let can_quote = r.status == "open" || r.status == "requested";
                                        let r_req = r.clone();
                                        let r_quote = r.clone();
                                        let quoted = r.quoted_amount.map(|a| format!("{} {}", r.currency.as_deref().unwrap_or("EUR"), a)).unwrap_or_else(|| "—".to_string());
                                        view! {
                                            <tr data-target=format!("shipping-row-{rid}")>
                                                <td>
                                                    <A href=app_href(&format!("/quotations/{qid}")) attr:class="tc-mono">
                                                        {format!("{} rev {}", r.quotation_number, r.quotation_revision)}
                                                    </A>
                                                </td>
                                                <td>{r.customer_name}</td>
                                                <td class="tc-mono">{r.delivery_country_code.unwrap_or_else(|| "—".to_string())}</td>
                                                <td><span class=badge>{r.status}</span></td>
                                                <td>{r.carrier.unwrap_or_else(|| "—".to_string())}</td>
                                                <td class="tc-num">{quoted}</td>
                                                <td class="tc-mono">{r.requested_at.map(format_timestamp).unwrap_or_else(|| "—".to_string())}</td>
                                                <td>
                                                    <div style="display: flex; gap: 4px; flex-wrap: wrap;">
                                                        {is_open.then(|| view! {
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm"
                                                                data-target=format!("shipping-mark-requested-{rid}")
                                                                on:click=move |_| {
                                                                    req_carrier.set(r_req.carrier.clone().unwrap_or_default());
                                                                    req_notes.set(r_req.notes.clone());
                                                                    req_target.set(Some(r_req.clone()));
                                                                }
                                                            >
                                                                "Mark requested"
                                                            </button>
                                                        })}
                                                        {can_quote.then(|| view! {
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm tc-btn-primary"
                                                                data-target=format!("shipping-enter-quote-{rid}")
                                                                on:click=move |_| {
                                                                    quote_amount.set(r_quote.quoted_amount.map(|d| d.normalize().to_string()).unwrap_or_default());
                                                                    quote_currency.set(r_quote.currency.clone().unwrap_or_else(|| "EUR".to_string()));
                                                                    quote_carrier.set(r_quote.carrier.clone().unwrap_or_default());
                                                                    quote_notes.set(r_quote.notes.clone());
                                                                    quote_target.set(Some(r_quote.clone()));
                                                                }
                                                            >
                                                                "Enter quote"
                                                            </button>
                                                        })}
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
                open=Signal::derive(move || req_target.get().is_some())
                title="Mark shipping requested"
                target="shipping-mark-requested-modal"
                on_close=Callback::new(move |()| req_target.set(None))
                footer=req_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="sr-carrier">"Carrier *"</label>
                        <input
                            id="sr-carrier"
                            data-target="shipping-req-carrier"
                            class="tc-input"
                            type="text"
                            prop:value=move || req_carrier.get()
                            on:input=move |ev| req_carrier.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="sr-notes">"Notes"</label>
                        <textarea
                            id="sr-notes"
                            data-target="shipping-req-notes"
                            class="tc-input"
                            rows="3"
                            prop:value=move || req_notes.get()
                            on:input=move |ev| req_notes.set(event_target_value(&ev))
                        />
                    </div>
                </div>
            </Modal>

            <Modal
                open=Signal::derive(move || quote_target.get().is_some())
                title="Submit shipping quote"
                target="shipping-quote-modal"
                on_close=Callback::new(move |()| quote_target.set(None))
                footer=quote_footer
            >
                <div class="tc-form-grid">
                    <DecimalInput value=quote_amount scale=2 label="Quoted amount *" target="shipping-quote-amount" required=true />
                    <div class="tc-field">
                        <label class="tc-label" for="sq-currency">"Currency"</label>
                        <input
                            id="sq-currency"
                            data-target="shipping-quote-currency"
                            class="tc-input"
                            type="text"
                            prop:value=move || quote_currency.get()
                            on:input=move |ev| quote_currency.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="sq-carrier">"Carrier (optional)"</label>
                        <input
                            id="sq-carrier"
                            data-target="shipping-quote-carrier"
                            class="tc-input"
                            type="text"
                            prop:value=move || quote_carrier.get()
                            on:input=move |ev| quote_carrier.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="sq-notes">"Notes"</label>
                        <textarea
                            id="sq-notes"
                            data-target="shipping-quote-notes"
                            class="tc-input"
                            rows="3"
                            prop:value=move || quote_notes.get()
                            on:input=move |ev| quote_notes.set(event_target_value(&ev))
                        />
                    </div>
                </div>
            </Modal>
        </div>
    }
}
