//! Standalone Portal feature pages (`/portal/repairs`, `/portal/help`, `/portal/profile`),
//! inline panels (order priority request, ticket attachments), and public unauthenticated pages
//! (`/csat/:token`, `/unsubscribe`).

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::{use_params_map, use_query_map};
use tradocraft_api_client::portal::{
    ListPublicKbEntriesParams, ReaderCategory, ReaderEntry, ReaderSummary,
};
use tradocraft_api_client::portal_extras::{
    AnnounceRepair, CsatInfo, CsatInput, NewPriorityRequest, PortalRepair, PortalRepairDetail,
    ProfileInput, UnsubscribeInfo,
};
use uuid::Uuid;

use crate::components::async_ops::set_alive;
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::{begin_file_read, save_file};
use crate::components::portal_shell::{portal_api_client, PortalContext};
use crate::state::AppContext;

/// `/portal/repairs` — Announce repairs, inspect repair details, and upload photos.
#[component]
pub fn PortalRepairsPage() -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let repairs = RwSignal::new(Vec::<PortalRepair>::new());
    let selected = RwSignal::new(Option::<PortalRepairDetail>::None);

    let prod = RwSignal::new(String::new());
    let serial = RwSignal::new(String::new());
    let fault = RwSignal::new(String::new());
    let cust_ref = RwSignal::new(String::new());
    let caption = RwSignal::new(String::new());

    Effect::new(move |_| {
        nonce.get();
        let Some(tok) = portal.token.get() else {
            repairs.set(Vec::new());
            selected.set(None);
            return;
        };
        let client = portal_api_client(&portal.base_url.get_untracked(), Some(&tok));
        spawn_local(async move {
            match client.list_portal_repairs().await {
                Ok(v) => {
                    set_alive(repairs, v);
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    let open_repair = move |id: Uuid| {
        let client = portal.client();
        spawn_local(async move {
            match client.get_portal_repair(id).await {
                Ok(d) => {
                    set_alive(selected, Some(d));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    let on_announce = move |ev: SubmitEvent| {
        ev.prevent_default();
        let fault_description = fault.get_untracked().trim().to_string();
        if fault_description.is_empty() {
            fb.fail("Fault description is required.");
            return;
        }
        let req = AnnounceRepair {
            product_description: prod.get_untracked().trim().to_string(),
            serial_number: serial.get_untracked().trim().to_string(),
            fault_description,
            customer_reference: cust_ref.get_untracked().trim().to_string(),
        };
        let client = portal.client();
        busy.update(|b| *b += 1);
        spawn_local(async move {
            let res = client.announce_portal_repair(&req).await;
            busy.try_update(|b| *b = b.saturating_sub(1));
            match res {
                Ok(d) => {
                    fb.ok(format!("Announced repair {}.", d.repair.number));
                    for s in [prod, serial, fault, cust_ref] {
                        set_alive(s, String::new());
                    }
                    set_alive(selected, Some(d));
                    nonce.try_update(|n| *n = n.wrapping_add(1));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    view! {
        <div data-target="portal-repairs-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <h1 class="tc-page-title">"Repairs"</h1>
            <FeedbackView fb prefix="portal-repairs" />
            <Show
                when=move || portal.token.with(Option::is_some)
                fallback=|| view! { <p class="tc-muted">"Sign in on the Orders & Tickets tab first to view or announce repairs."</p> }
            >
                <div class="tc-card">
                    <table class="tc-table">
                        <thead><tr><th>"Number"</th><th>"Product"</th><th>"Serial"</th><th>"Status"</th><th>"Photos"</th></tr></thead>
                        <tbody>
                            {move || repairs.get().into_iter().map(|r| {
                                let id = r.id;
                                view! {
                                    <tr>
                                        <td><button type="button" class="tc-link tc-mono"
                                            on:click=move |_| open_repair(id)>{r.number}</button></td>
                                        <td>{r.product_description}</td>
                                        <td class="tc-mono">{r.serial_number}</td>
                                        <td><span class="tc-badge">{r.status}</span></td>
                                        <td>{r.photo_count}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>

                {move || selected.get().map(|det| {
                    let rid = det.repair.id;
                    view! {
                        <div class="tc-card" data-target="portal-repair-detail">
                            <h2>{format!("{} · {}", det.repair.number, det.repair.product_description)}</h2>
                            <p>{det.repair.fault_description}</p>
                            <div class="tc-form-row">
                                <label class="tc-field"><span>"Photo caption"</span>
                                    <input class="tc-input" prop:value=move || caption.get()
                                        on:input=move |ev| caption.set(event_target_value(&ev)) /></label>
                                <label class="tc-field"><span>"Upload photo"</span>
                                    <input type="file" accept="image/*" data-target="portal-repair-photo-input"
                                        on:change=move |ev| {
                                            let cap = caption.get_untracked();
                                            let client = portal.client();
                                            begin_file_read(ev, 5 * 1024 * 1024, "Photo must be <= 5 MB.", move |res| match res {
                                                Ok(picked) => {
                                                    let ctype = if picked.name.ends_with(".png") { "image/png" } else { "image/jpeg" };
                                                    busy.update(|b| *b += 1);
                                                    spawn_local(async move {
                                                        let r = client.upload_portal_repair_photo(rid, &picked.name, &cap, ctype, picked.bytes).await;
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match r {
                                                            Ok(updated) => { set_alive(selected, Some(updated)); set_alive(caption, String::new()); fb.ok("Photo uploaded."); }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    });
                                                }
                                                Err(e) => { fb.fail(e); }
                                            });
                                        } /></label>
                            </div>
                            <ul>
                                {det.photos.into_iter().map(|p| view! {
                                    <li>{format!("{} — {} ({})", p.filename, p.caption, format_timestamp(p.created_at))}</li>
                                }).collect_view()}
                            </ul>
                        </div>
                    }
                })}

                <div class="tc-card">
                    <h2>"Announce a repair"</h2>
                    <form class="tc-form" on:submit=on_announce>
                        <div class="tc-form-row">
                            <label class="tc-field"><span>"Product"</span>
                                <input class="tc-input" data-target="portal-repair-product" prop:value=move || prod.get()
                                    on:input=move |ev| prod.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"Serial number"</span>
                                <input class="tc-input" data-target="portal-repair-serial" prop:value=move || serial.get()
                                    on:input=move |ev| serial.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"Your reference"</span>
                                <input class="tc-input" prop:value=move || cust_ref.get()
                                    on:input=move |ev| cust_ref.set(event_target_value(&ev)) /></label>
                        </div>
                        <label class="tc-field"><span>"Fault description *"</span>
                            <textarea class="tc-input" data-target="portal-repair-fault" prop:value=move || fault.get()
                                on:input=move |ev| fault.set(event_target_value(&ev)) /></label>
                        <div class="tc-form-actions">
                            <button type="submit" class="tc-btn tc-btn-primary" data-target="portal-repair-submit"
                                disabled=move || busy.get() > 0>"Announce repair"</button>
                        </div>
                    </form>
                </div>
            </Show>
        </div>
    }
}

/// `/portal/help` — Portal Knowledge Base reader & helpfulness voting.
#[component]
pub fn PortalHelpPage() -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let search = RwSignal::new(String::new());
    let cats = RwSignal::new(Vec::<ReaderCategory>::new());
    let entries = RwSignal::new(Vec::<ReaderSummary>::new());
    let active = RwSignal::new(Option::<ReaderEntry>::None);

    Effect::new(move |_| {
        let q = search.get();
        let Some(tok) = portal.token.get() else {
            return;
        };
        let client = portal_api_client(&portal.base_url.get_untracked(), Some(&tok));
        spawn_local(async move {
            if let Ok(c) = client.list_portal_kb_categories(None).await {
                set_alive(cats, c);
            }
            let params = ListPublicKbEntriesParams {
                q: (!q.trim().is_empty()).then_some(q),
                limit: Some(50),
                ..ListPublicKbEntriesParams::default()
            };
            match client.list_portal_kb_entries(&params).await {
                Ok(v) => {
                    set_alive(entries, v);
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    view! {
        <div data-target="portal-help-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <h1 class="tc-page-title">"Help & Knowledge Base"</h1>
            <FeedbackView fb prefix="portal-help" />
            <Show
                when=move || portal.token.with(Option::is_some)
                fallback=|| view! { <p class="tc-muted">"Sign in on the Orders & Tickets tab first to browse portal help articles."</p> }
            >
                <div class="tc-card">
                    <div class="tc-toolbar">
                        <input class="tc-input" type="search" data-target="portal-kb-search" placeholder="Search help articles…"
                            prop:value=move || search.get()
                            on:input=move |ev| search.set(event_target_value(&ev)) />
                        <span class="tc-muted">{move || format!("{} categories", cats.with(Vec::len))}</span>
                    </div>
                    <table class="tc-table">
                        <thead><tr><th>"Number"</th><th>"Title"</th><th>"Snippet"</th></tr></thead>
                        <tbody>
                            {move || entries.get().into_iter().map(|e| {
                                let id = e.id;
                                view! {
                                    <tr>
                                        <td class="tc-mono">{e.number}</td>
                                        <td><button type="button" class="tc-link"
                                            on:click=move |_| {
                                                let client = portal.client();
                                                spawn_local(async move {
                                                    match client.get_portal_kb_entry(id, None).await {
                                                        Ok(ent) => { set_alive(active, Some(ent)); }
                                                        Err(err) => { fb.fail(err.user_message()); }
                                                    }
                                                });
                                            }>{e.title}</button></td>
                                        <td>{e.snippet}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>

                {move || active.get().map(|ent| {
                    let eid = ent.id;
                    view! {
                        <article class="tc-card" data-target="portal-kb-article">
                            <h2>{ent.title}</h2>
                            <div style="white-space: pre-wrap;">{ent.body}</div>
                            <div class="tc-toolbar" style="margin-top: var(--space-sm);">
                                <span>"Was this helpful?"</span>
                                <button type="button" class="tc-btn tc-btn-sm" data-target="portal-kb-vote-yes"
                                    on:click=move |_| {
                                        let client = portal.client();
                                        spawn_local(async move {
                                            match client.vote_portal_kb_entry(eid, true).await {
                                                Ok(()) => { fb.ok("Thank you for your feedback!"); }
                                                Err(e) => { fb.fail(e.user_message()); }
                                            }
                                        });
                                    }>"Yes"</button>
                                <button type="button" class="tc-btn tc-btn-sm" data-target="portal-kb-vote-no"
                                    on:click=move |_| {
                                        let client = portal.client();
                                        spawn_local(async move {
                                            match client.vote_portal_kb_entry(eid, false).await {
                                                Ok(()) => { fb.ok("Feedback recorded."); }
                                                Err(e) => { fb.fail(e.user_message()); }
                                            }
                                        });
                                    }>"No"</button>
                            </div>
                        </article>
                    }
                })}
            </Show>
        </div>
    }
}

/// `/portal/profile` — Edit portal contact preferences (`PUT /api/v1/portal/me`).
#[component]
pub fn PortalProfilePage() -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(false);
    let addr_form = RwSignal::new("formal".to_string());
    let title = RwSignal::new(String::new());
    let language = RwSignal::new("nl".to_string());

    Effect::new(move |_| {
        if let Some(p) = portal.profile.get() {
            set_alive(addr_form, p.address_form);
            set_alive(title, p.title);
            set_alive(language, p.language.unwrap_or(p.effective_language));
        }
    });

    let on_save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let req = ProfileInput {
            address_form: addr_form.get_untracked(),
            title: title.get_untracked().trim().to_string(),
            language: {
                let l = language.get_untracked().trim().to_string();
                (!l.is_empty()).then_some(l)
            },
        };
        let client = portal.client();
        busy.set(true);
        spawn_local(async move {
            let res = client.update_portal_profile(&req).await;
            set_alive(busy, false);
            match res {
                Ok(p) => {
                    portal.profile.set(Some(p));
                    fb.ok("Profile updated.");
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    view! {
        <div data-target="portal-profile-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <h1 class="tc-page-title">"Portal Profile"</h1>
            <FeedbackView fb prefix="portal-profile" />
            <Show
                when=move || portal.token.with(Option::is_some)
                fallback=|| view! { <p class="tc-muted">"Sign in on the Orders & Tickets tab first to edit your profile."</p> }
            >
                <div class="tc-card">
                    <form class="tc-form" on:submit=on_save>
                        <div class="tc-form-row">
                            <label class="tc-field"><span>"Address form"</span>
                                <select class="tc-select" data-target="portal-prof-form"
                                    on:change=move |ev| addr_form.set(event_target_value(&ev))>
                                    <option value="formal" selected=move || addr_form.get() == "formal">"Formal"</option>
                                    <option value="informal" selected=move || addr_form.get() == "informal">"Informal"</option>
                                </select></label>
                            <label class="tc-field"><span>"Title"</span>
                                <input class="tc-input" data-target="portal-prof-title" prop:value=move || title.get()
                                    on:input=move |ev| title.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"Language"</span>
                                <input class="tc-input" data-target="portal-prof-lang" prop:value=move || language.get()
                                    on:input=move |ev| language.set(event_target_value(&ev)) /></label>
                        </div>
                        <div class="tc-form-actions">
                            <button type="submit" class="tc-btn tc-btn-primary" data-target="portal-prof-save"
                                disabled=move || busy.get()>"Save profile"</button>
                        </div>
                    </form>
                </div>
            </Show>
        </div>
    }
}

/// Inline panel for portal order priority change request (`POST /api/v1/portal/orders/{id}/priority-requests`).
#[component]
pub fn PortalOrderPriorityPanel(order_id: Uuid) -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let priority = RwSignal::new("high".to_string());
    let message = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    view! {
        <div class="tc-card" style="padding: var(--space-sm);" data-target="portal-order-priority-panel">
            <FeedbackView fb prefix="portal-order-prio" />
            <div class="tc-form-row">
                <select class="tc-select" data-target="portal-order-prio-select"
                    on:change=move |ev| priority.set(event_target_value(&ev))>
                    <option value="normal">"Normal"</option>
                    <option value="high" selected=true>"High"</option>
                    <option value="urgent">"Urgent"</option>
                </select>
                <input class="tc-input" data-target="portal-order-prio-msg" placeholder="Reason for priority request…"
                    prop:value=move || message.get()
                    on:input=move |ev| message.set(event_target_value(&ev)) />
                <button type="button" class="tc-btn tc-btn-sm" data-target="portal-order-prio-submit"
                    disabled=move || busy.get()
                    on:click=move |_| {
                        let msg = message.get_untracked().trim().to_string();
                        if msg.is_empty() {
                            fb.fail("Please explain why priority is needed.");
                            return;
                        }
                        let client = portal.client();
                        let req = NewPriorityRequest {
                            priority: priority.get_untracked(),
                            message: msg,
                        };
                        busy.set(true);
                        spawn_local(async move {
                            let res = client.request_portal_order_priority(order_id, &req).await;
                            set_alive(busy, false);
                            match res {
                                Ok(_) => { set_alive(message, String::new()); fb.ok("Priority request submitted."); }
                                Err(e) => { fb.fail(e.user_message()); }
                            }
                        });
                    }>"Request Priority"</button>
            </div>
        </div>
    }
}

/// Inline panel for portal ticket attachments upload/download.
#[component]
pub fn PortalTicketAttachmentsPanel(ticket_id: Uuid, on_uploaded: Callback<()>) -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(false);

    view! {
        <div style="display: flex; flex-direction: column; gap: var(--space-xs);" data-target="portal-ticket-attachments">
            <FeedbackView fb prefix="portal-ticket-att" />
            <label class="tc-field">
                <span>"Attach file"</span>
                <input
                    type="file"
                    data-target="portal-ticket-att-input"
                    disabled=move || busy.get()
                    on:change=move |ev| {
                        let client = portal.client();
                        begin_file_read(ev, 10 * 1024 * 1024, "Attachment must be <= 10 MB.", move |res| match res {
                            Ok(picked) => {
                                let ctype = if picked.name.ends_with(".pdf") {
                                    "application/pdf"
                                } else if picked.name.ends_with(".png") {
                                    "image/png"
                                } else {
                                    "application/octet-stream"
                                };
                                busy.set(true);
                                spawn_local(async move {
                                    let r = client.upload_portal_ticket_attachment(ticket_id, &picked.name, ctype, picked.bytes).await;
                                    set_alive(busy, false);
                                    match r {
                                        Ok(info) => {
                                            fb.ok(format!("Uploaded '{}'.", info.filename));
                                            on_uploaded.run(());
                                        }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                });
                            }
                            Err(e) => { fb.fail(e); }
                        });
                    }
                />
            </label>
        </div>
    }
}

/// Helper to download a portal ticket attachment.
pub fn download_portal_attachment(
    portal: PortalContext,
    fb: Feedback,
    ticket_id: Uuid,
    file_id: Uuid,
    filename: String,
) {
    let client = portal.client();
    spawn_local(async move {
        match client
            .download_portal_ticket_attachment(ticket_id, file_id)
            .await
        {
            Ok(bytes) => {
                if let Err(e) = save_file(&filename, "application/octet-stream", &bytes) {
                    fb.fail(e);
                }
            }
            Err(e) => {
                fb.fail(e.user_message());
            }
        }
    });
}

/// Unauthenticated `/csat/:token` page.
#[component]
pub fn PublicCsatPage() -> impl IntoView {
    let app_ctx = expect_context::<AppContext>();
    let params = use_params_map();
    let fb = Feedback::new();
    let info = RwSignal::new(Option::<CsatInfo>::None);
    let comment = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    let token = Memo::new(move |_| params.with(|p| p.get("token").unwrap_or_default()));

    Effect::new(move |_| {
        let tok = token.get();
        if tok.is_empty() {
            return;
        }
        let base = app_ctx.draft_connection.with_untracked(|c| match c {
            crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
            crate::api::ConnectionMode::MockDemo => String::new(),
        });
        let client = portal_api_client(&base, None);
        spawn_local(async move {
            match client.get_csat(&tok).await {
                Ok(i) => {
                    set_alive(info, Some(i));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    let submit = move |rating: &'static str| {
        let tok = token.get_untracked();
        let base = app_ctx.draft_connection.with_untracked(|c| match c {
            crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
            crate::api::ConnectionMode::MockDemo => String::new(),
        });
        let client = portal_api_client(&base, None);
        let req = CsatInput {
            rating: rating.to_string(),
            comment: comment.get_untracked(),
        };
        busy.set(true);
        spawn_local(async move {
            let res = client.submit_csat(&tok, &req).await;
            set_alive(busy, false);
            match res {
                Ok(i) => {
                    set_alive(info, Some(i));
                    fb.ok("Thank you for rating our support!");
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    view! {
        <div class="tc-card" data-target="public-csat-page">
            <h1 class="tc-page-title">"How did we do?"</h1>
            <FeedbackView fb prefix="public-csat" />
            {move || info.get().map(|i| view! {
                <div style="display: flex; flex-direction: column; gap: var(--space-sm);">
                    <p>{format!("{} — Ticket {} ({})", i.company_name, i.ticket_number, i.subject)}</p>
                    <p class="tc-muted">{format!("Status: {}", i.state)}</p>
                    <label class="tc-field"><span>"Optional comment"</span>
                        <textarea class="tc-input" data-target="csat-comment" prop:value=move || comment.get()
                            on:input=move |ev| comment.set(event_target_value(&ev)) /></label>
                    <div class="tc-toolbar">
                        <button type="button" class="tc-btn tc-btn-primary" data-target="csat-good"
                            disabled=move || busy.get()
                            on:click=move |_| submit("good")>"Good"</button>
                        <button type="button" class="tc-btn tc-btn-danger" data-target="csat-bad"
                            disabled=move || busy.get()
                            on:click=move |_| submit("bad")>"Needs improvement"</button>
                    </div>
                </div>
            })}
        </div>
    }
}

/// Unauthenticated `/unsubscribe` page (`?token=...`).
#[component]
pub fn PublicUnsubscribePage() -> impl IntoView {
    let app_ctx = expect_context::<AppContext>();
    let query = use_query_map();
    let fb = Feedback::new();
    let info = RwSignal::new(Option::<UnsubscribeInfo>::None);
    let busy = RwSignal::new(false);

    let token = Memo::new(move |_| query.with(|q| q.get("token").unwrap_or_default()));

    Effect::new(move |_| {
        let tok = token.get();
        if tok.is_empty() {
            return;
        }
        let base = app_ctx.draft_connection.with_untracked(|c| match c {
            crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
            crate::api::ConnectionMode::MockDemo => String::new(),
        });
        let client = portal_api_client(&base, None);
        spawn_local(async move {
            match client.get_mailing_unsubscribe(&tok).await {
                Ok(i) => {
                    set_alive(info, Some(i));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    view! {
        <div class="tc-card" data-target="public-unsubscribe-page">
            <h1 class="tc-page-title">"Mailing preferences"</h1>
            <FeedbackView fb prefix="public-unsub" />
            {move || info.get().map(|i| view! {
                <div style="display: flex; flex-direction: column; gap: var(--space-sm);">
                    <p>{format!("{} — Address: {}", i.company_name, i.email)}</p>
                    <Show
                        when=move || !i.unsubscribed
                        fallback=|| view! { <p data-target="unsub-done">"You are unsubscribed from future mailings."</p> }
                    >
                        <button type="button" class="tc-btn tc-btn-primary" data-target="unsub-confirm"
                            disabled=move || busy.get()
                            on:click=move |_| {
                                let tok = token.get_untracked();
                                let base = app_ctx.draft_connection.with_untracked(|c| match c {
                                    crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
                                    crate::api::ConnectionMode::MockDemo => String::new(),
                                });
                                let client = portal_api_client(&base, None);
                                busy.set(true);
                                spawn_local(async move {
                                    let res = client.confirm_mailing_unsubscribe(&tok).await;
                                    set_alive(busy, false);
                                    match res {
                                        Ok(()) => {
                                            info.update(|x| if let Some(v) = x { v.unsubscribed = true; });
                                            fb.ok("You have been unsubscribed.");
                                        }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                });
                            }>"Confirm unsubscribe"</button>
                    </Show>
                </div>
            })}
        </div>
    }
}
