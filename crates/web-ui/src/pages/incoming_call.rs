//! Incoming-call screen: opened by a phone system (for example the 3CX client's "Open Contact in
//! Custom CRM") with the caller's number, as `/app/helpdesk/incoming-call?phoneNumber=...`.
//!
//! Opening the page only looks the caller up. The agent decides what the call is about: open one
//! of the caller's tickets, or start a new one. A number shared by several people (a switchboard)
//! is never resolved automatically, and an unknown or withheld number can still start a ticket.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use tradocraft_api_client::helpdesk::{ListTicketsParams, TicketSummary};
use tradocraft_api_client::{CallInput, Contact, CustomerMatch, LookupResult};
use uuid::Uuid;

use crate::components::async_ops::{live_client, set_alive, spawn_api};
use crate::components::shell::app_href;
use crate::return_to::{incoming_call_path, login_path_returning_to};
use crate::state::AppContext;

const CATEGORIES: &[(&str, &str)] = &[
    ("question", "Question"),
    ("service", "Service"),
    ("complaint", "Complaint"),
    ("lead", "Lead"),
    ("quote_change", "Quote change"),
    ("order_confirmation", "Order confirmation"),
    ("production_question", "Production question"),
    ("other", "Other"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
enum Caller {
    Loading,
    /// No number, or one the server cannot read as a phone number (for example withheld).
    Unresolved,
    Failed(String),
    Found(LookupResult),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tickets {
    Idle,
    Loading,
    Failed(String),
    Ready(Vec<TicketSummary>),
}

fn active_contacts(found: &LookupResult) -> Vec<&Contact> {
    found.contacts.iter().filter(|c| c.active).collect()
}

#[component]
pub fn IncomingCallPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let query = use_query_map();

    let phone = Memo::new(move |_| {
        query.with(|q| crate::return_to::caller_number(&q.get("phoneNumber").unwrap_or_default()))
    });
    let signed_in = Memo::new(move |_| ctx.session.with(Option::is_some));

    let caller = RwSignal::new(Caller::Loading);
    // The contact the agent is talking to: the one match, or the one chosen from several.
    let contact = RwSignal::new(Option::<Uuid>::None);
    // A customer chosen when the number belongs to a customer but to no contact.
    let customer = RwSignal::new(Option::<Uuid>::None);
    let tickets = RwSignal::new(Tickets::Idle);

    let summary = RwSignal::new(String::new());
    let category = RwSignal::new("question".to_string());
    let saving = RwSignal::new(false);
    let save_error = RwSignal::new(Option::<String>::None);

    // Not signed in (and no remembered session to wait for): go to sign-in and come back here with
    // the number, so the lookup resumes afterwards.
    {
        let navigate = navigate.clone();
        Effect::new(move |_| {
            if !ctx.session_restoring.get() && !signed_in.get() {
                let back = login_path_returning_to(&incoming_call_path(&phone.get_untracked()));
                navigate(&back, NavigateOptions::default());
            }
        });
    }

    // Look the caller up.
    Effect::new(move |_| {
        if !signed_in.get() {
            return;
        }
        let number = phone.get();
        caller.set(Caller::Loading);
        contact.set(None);
        customer.set(None);
        tickets.set(Tickets::Idle);
        if number.is_empty() {
            caller.set(Caller::Unresolved);
            return;
        }
        let asked = number.clone();
        spawn_api(
            ctx,
            move |client| async move { client.lookup_contacts_by_phone(&number).await },
            move |res| {
                // A late answer for an earlier number must not replace the current one.
                if phone.try_get_untracked().as_deref() != Some(asked.as_str()) {
                    return;
                }
                let next = match res {
                    Ok(found) => {
                        let active = active_contacts(&found);
                        if let [only] = active.as_slice() {
                            let _ = set_alive(contact, Some(only.id));
                        } else if active.is_empty()
                            && let [only] = found.customers.as_slice()
                        {
                            let _ = set_alive(customer, Some(only.id));
                        }
                        Caller::Found(found)
                    }
                    Err(err) if err.status() == Some(422) => Caller::Unresolved,
                    Err(err) => Caller::Failed(err.user_message()),
                };
                let _ = set_alive(caller, next);
            },
        );
    });

    // The chosen contact's open tickets.
    Effect::new(move |_| {
        let Some(id) = contact.get() else {
            tickets.set(Tickets::Idle);
            return;
        };
        tickets.set(Tickets::Loading);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .list_tickets(
                        &ListTicketsParams::new()
                            .contact_id(id)
                            .status("active")
                            .limit(20),
                    )
                    .await
            },
            move |res| {
                if contact.try_get_untracked().flatten() != Some(id) {
                    return;
                }
                let next = match res {
                    Ok(page) => Tickets::Ready(page.items),
                    Err(err) => Tickets::Failed(err.user_message()),
                };
                let _ = set_alive(tickets, next);
            },
        );
    });

    let chosen_contact = move || -> Option<Contact> {
        let id = contact.get()?;
        caller.with(|c| match c {
            Caller::Found(found) => found.contacts.iter().find(|c| c.id == id).cloned(),
            _ => None,
        })
    };

    let start_ticket = {
        let navigate = navigate.clone();
        Callback::new(move |ev: leptos::ev::SubmitEvent| {
            ev.prevent_default();
            if saving.get_untracked() {
                return;
            }
            let text = summary.get_untracked();
            if text.trim().is_empty() {
                save_error.set(Some("Say briefly what the call is about.".to_string()));
                return;
            }
            let Some(session) = ctx.session.get_untracked() else {
                return;
            };
            let client = match live_client(&session.connection) {
                Ok(client) => client,
                Err(err) => {
                    save_error.set(Some(err.user_message()));
                    return;
                }
            };
            let contact_id = contact.get_untracked();
            let customer_id = if contact_id.is_none() {
                customer.get_untracked()
            } else {
                None
            };
            let req = CallInput {
                direction: "in".to_string(),
                summary: text,
                phone_number: phone.get_untracked(),
                category: category.get_untracked(),
                contact_id,
                customer_id,
                ..CallInput::default()
            };
            saving.set(true);
            save_error.set(None);
            let navigate = navigate.clone();
            spawn_local(async move {
                match client.log_helpdesk_call(&req).await {
                    Ok(detail) => {
                        if set_alive(saving, false) {
                            navigate(
                                &format!("/helpdesk/{}", detail.ticket.id),
                                NavigateOptions::default(),
                            );
                        }
                    }
                    Err(err) => {
                        let _ = set_alive(saving, false);
                        let _ = set_alive(save_error, Some(err.user_message()));
                    }
                }
            });
        })
    };

    view! {
        <div class="tc-page" data-target="incoming-call-page">
            <div class="tc-page-header">
                <h1 class="tc-page-title">"Incoming call"</h1>
                <div class="tc-text-sm" data-target="incoming-call-account">
                    {move || ctx.session.with(|s| s.as_ref().map(|s| format!("Signed in as {}", s.me.display_name)))}
                    " "
                    <A
                        href=move || app_href(&login_path_returning_to(&incoming_call_path(&phone.get())))
                        attr:data-target="incoming-call-switch-account"
                    >
                        "Switch account"
                    </A>
                </div>
            </div>

            <Show
                when=move || signed_in.get()
                fallback=|| view! {
                    <div class="tc-card" data-target="incoming-call-signing-in">
                        "Checking your sign-in..."
                    </div>
                }
            >
                <div class="tc-card" data-target="incoming-call-caller">
                    <div class="tc-label">"Caller"</div>
                    <div class="tc-mono" data-target="incoming-call-number">
                        {move || {
                            let n = phone.get();
                            if n.is_empty() { "No number received".to_string() } else { n }
                        }}
                    </div>

                    {move || match caller.get() {
                        Caller::Loading => view! {
                            <p class="tc-text-sm" data-target="incoming-call-loading">"Looking up the caller..."</p>
                        }.into_any(),
                        Caller::Failed(msg) => view! {
                            <div class="tc-alert-error" role="alert" data-target="incoming-call-error">{msg}</div>
                        }.into_any(),
                        Caller::Unresolved => view! {
                            <p data-target="incoming-call-unknown">
                                "This number is not available or not recognised. You can still start a ticket and link the person later."
                            </p>
                        }.into_any(),
                        Caller::Found(found) => {
                            let active: Vec<Contact> = active_contacts(&found).into_iter().cloned().collect();
                            let customers: Vec<CustomerMatch> = found.customers.clone();
                            if active.len() > 1 {
                                view! {
                                    <div data-target="incoming-call-shared">
                                        <p>"Several people share this number. Who is calling?"</p>
                                        <div class="tc-chip-row">
                                            {active.into_iter().map(|c| {
                                                let id = c.id;
                                                let label = format!("{} ({})", c.full_name, c.customer_name);
                                                view! {
                                                    <button
                                                        type="button"
                                                        data-target="incoming-call-pick-contact"
                                                        class=move || if contact.get() == Some(id) { "tc-btn tc-btn-primary tc-btn-sm" } else { "tc-btn tc-btn-sm" }
                                                        on:click=move |_| contact.set(Some(id))
                                                    >
                                                        {label}
                                                    </button>
                                                }
                                            }).collect_view()}
                                            <button
                                                type="button"
                                                data-target="incoming-call-pick-none"
                                                class="tc-btn tc-btn-sm"
                                                on:click=move |_| contact.set(None)
                                            >
                                                "None of these"
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            } else if active.len() == 1 {
                                view! {
                                    <p data-target="incoming-call-match">
                                        {move || chosen_contact().map(|c| format!("{} - {}", c.full_name, c.customer_name))}
                                    </p>
                                }.into_any()
                            } else if !customers.is_empty() {
                                view! {
                                    <div data-target="incoming-call-customer">
                                        <p>"This number belongs to a customer, not to a known person."</p>
                                        <div class="tc-chip-row">
                                            {customers.into_iter().map(|c| {
                                                let id = c.id;
                                                view! {
                                                    <button
                                                        type="button"
                                                        data-target="incoming-call-pick-customer"
                                                        class=move || if customer.get() == Some(id) { "tc-btn tc-btn-primary tc-btn-sm" } else { "tc-btn tc-btn-sm" }
                                                        on:click=move |_| customer.set(Some(id))
                                                    >
                                                        {format!("{} ({})", c.name, c.code)}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <p data-target="incoming-call-unknown">
                                        "No contact has this number. You can still start a ticket and link the person later."
                                    </p>
                                }.into_any()
                            }
                        }
                    }}
                </div>

                <Show when=move || contact.get().is_some()>
                    <div class="tc-card" data-target="incoming-call-tickets">
                        <div class="tc-label">"Open tickets"</div>
                        {move || match tickets.get() {
                            Tickets::Idle | Tickets::Loading => view! {
                                <p class="tc-text-sm">"Loading tickets..."</p>
                            }.into_any(),
                            Tickets::Failed(msg) => view! {
                                <div class="tc-alert-error" role="alert">{msg}</div>
                            }.into_any(),
                            Tickets::Ready(items) if items.is_empty() => view! {
                                <p data-target="incoming-call-no-tickets">"No open tickets for this person."</p>
                            }.into_any(),
                            Tickets::Ready(items) => view! {
                                <ul class="tc-list">
                                    {items.into_iter().map(|t| {
                                        let href = app_href(&format!("/helpdesk/{}", t.id));
                                        let line = format!(
                                            "{} - {} - {} - updated {}",
                                            t.number,
                                            t.subject,
                                            t.status.replace('_', " "),
                                            t.updated_at.date_naive(),
                                        );
                                        view! {
                                            <li>
                                                <a href=href data-target="incoming-call-open-ticket">{line}</a>
                                            </li>
                                        }
                                    }).collect_view()}
                                </ul>
                            }.into_any(),
                        }}
                    </div>
                </Show>

                <Show when=move || !matches!(caller.get(), Caller::Loading)>
                    <form class="tc-card" on:submit=move |ev| start_ticket.run(ev) data-target="incoming-call-new-ticket">
                        <div class="tc-label">"Start a new ticket"</div>
                        <div class="tc-field">
                            <label class="tc-label" for="incoming-call-summary">
                                "What is the call about? (the first line becomes the subject)"
                            </label>
                            <textarea
                                id="incoming-call-summary"
                                data-target="incoming-call-summary"
                                class="tc-input"
                                rows="4"
                                prop:value=move || summary.get()
                                on:input=move |ev| summary.set(event_target_value(&ev))
                            ></textarea>
                        </div>
                        <div class="tc-field">
                            <label class="tc-label" for="incoming-call-category">"Category"</label>
                            <select
                                id="incoming-call-category"
                                data-target="incoming-call-category"
                                class="tc-input"
                                prop:value=move || category.get()
                                on:change=move |ev| category.set(event_target_value(&ev))
                            >
                                {CATEGORIES.iter().map(|(value, label)| view! {
                                    <option value=*value>{*label}</option>
                                }).collect_view()}
                            </select>
                        </div>
                        {move || save_error.get().map(|msg| view! {
                            <div class="tc-alert-error" role="alert" data-target="incoming-call-save-error">{msg}</div>
                        })}
                        <button
                            type="submit"
                            data-target="incoming-call-start"
                            class="tc-btn tc-btn-primary"
                            disabled=move || saving.get()
                        >
                            {move || if saving.get() { "Starting..." } else { "Start ticket" }}
                        </button>
                    </form>
                </Show>
            </Show>
        </div>
    }
}
