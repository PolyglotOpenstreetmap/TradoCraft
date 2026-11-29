//! Helpdesk Kanban board and deep-parity ticket detail panel:
//! checklists, merge/split/links/bundle, delegate/watchers/presence (with polling),
//! events timeline, call log, KB suggestions + render, and prepared-answer suggestions.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use tradocraft_api_client::helpdesk::{TicketDetail, TicketStatusInput, TicketSummary};
use tradocraft_api_client::helpdesk_admin::{
    AddChecklistItemInput, CallInput, ChecklistItem, ChecklistTemplate, DelegateInput, LeadInput,
    LinkInput, MassUpdateInput, PresenceEntry, SplitInput, SuggestedAnswer, TicketLinks,
    TimelineItem, UpdateChecklistItemInput,
};
use tradocraft_api_client::kb::KbEntrySummary;
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::pages::opt_trimmed;
use crate::state::AppContext;

const KANBAN_COLUMNS: &[(&str, &str)] = &[
    ("new", "New"),
    ("open", "Open"),
    ("pending_customer", "Pending customer"),
    ("pending_internal", "Pending internal"),
    ("closed", "Closed"),
];

/// Kanban board view of helpdesk tickets with status move controls.
#[component]
pub fn HelpdeskBoard(
    tickets: Signal<Vec<TicketSummary>>,
    on_open: Callback<TicketSummary>,
    on_moved: Callback<TicketDetail>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(false);
    let reset_nonce = RwSignal::new(0_u64);

    view! {
        <div data-target="helpdesk-kanban-board" style="display: flex; flex-direction: column; gap: var(--space-sm);">
            <FeedbackView fb prefix="helpdesk-kanban" />
            <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: var(--space-sm); align-items: start;">
                {KANBAN_COLUMNS.iter().map(|&(col_key, col_label)| {
                    view! {
                        <div class="tc-card" style="padding: var(--space-sm);" data-target=format!("kanban-col-{col_key}")>
                            <div style="font-weight: 600; margin-bottom: var(--space-xs); display: flex; justify-content: space-between;">
                                <span>{col_label}</span>
                                <span class="tc-badge">
                                    {move || tickets.with(|list| list.iter().filter(|t| t.status == col_key).count())}
                                </span>
                            </div>
                            <div style="display: flex; flex-direction: column; gap: var(--space-xs);">
                                {move || tickets.get().into_iter().filter(|t| t.status == col_key).map(|t| {
                                    let tid = t.id;
                                    let version = t.version;
                                    let t_open = t.clone();
                                    let current_status = t.status.clone();
                                    view! {
                                        <div class="tc-card" style="padding: var(--space-xs); font-size: 12px;" data-target=format!("kanban-card-{}", t.number)>
                                            <div style="display: flex; justify-content: space-between; align-items: center;">
                                                <button type="button" class="tc-link tc-mono"
                                                    on:click=move |_| on_open.run(t_open.clone())>
                                                    {t.number.clone()}
                                                </button>
                                                <span class="tc-badge">{t.priority.clone()}</span>
                                            </div>
                                            <div style="margin: 4px 0; font-weight: 500;">{t.subject.clone()}</div>
                                            <select
                                                class="tc-select"
                                                aria-label="Move ticket status"
                                                prop:value={
                                                    let st = t.status.clone();
                                                    move || {
                                                        let _ = reset_nonce.get();
                                                        st.clone()
                                                    }
                                                }
                                                disabled=move || busy.get()
                                                on:change=move |ev| {
                                                    let next = event_target_value(&ev);
                                                    if next == current_status {
                                                        return;
                                                    }
                                                    busy.set(true);
                                                    spawn_api(
                                                        ctx,
                                                        move |c| async move {
                                                            c.change_ticket_status(tid, &TicketStatusInput { status: next, expected_version: Some(version) }).await
                                                        },
                                                        move |res| {
                                                            set_alive(busy, false);
                                                            match res {
                                                                Ok(detail) => { on_moved.run(detail); }
                                                                Err(e) => {
                                                                    reset_nonce.try_update(|n| *n = n.wrapping_add(1));
                                                                    fb.fail(e.user_message());
                                                                }
                                                            }
                                                        },
                                                    );
                                                }
                                            >
                                                {KANBAN_COLUMNS.iter().map(|&(k, lbl)| {
                                                    let sel = k == t.status;
                                                    view! { <option value=k selected=sel>{lbl}</option> }
                                                }).collect_view()}
                                            </select>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

/// Deep-parity panel for an open ticket detail drawer.
#[component]
pub fn TicketDeepExtras(
    ticket_id: Uuid,
    detail: Signal<Option<TicketDetail>>,
    reload_nonce: RwSignal<u64>,
    on_updated: Callback<TicketDetail>,
    on_replaced: Callback<TicketDetail>,
    on_insert_text: Callback<(String, bool)>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let live_nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let live_guard = RequestGuard::new();
    let pending_checks = RwSignal::new(Vec::<Uuid>::new());
    let alive = RwSignal::new(true);
    on_cleanup(move || {
        let _ = alive.try_set(false);
    });

    let checklist = RwSignal::new(Vec::<ChecklistItem>::new());
    let templates = RwSignal::new(Vec::<ChecklistTemplate>::new());
    let links = RwSignal::new(Option::<TicketLinks>::None);
    let presence = RwSignal::new(Vec::<PresenceEntry>::new());
    let events = RwSignal::new(Vec::<TimelineItem>::new());
    let kb_suggestions = RwSignal::new(Vec::<KbEntrySummary>::new());
    let answer_suggestions = RwSignal::new(Vec::<SuggestedAnswer>::new());

    let new_check_item = RwSignal::new(String::new());
    let selected_template = RwSignal::new(String::new());
    let link_target_id = RwSignal::new(String::new());
    let link_relation = RwSignal::new("related".to_string());
    let merge_target_id = RwSignal::new(String::new());
    let split_subject = RwSignal::new(String::new());
    let delegate_user_id = RwSignal::new(String::new());
    let watcher_user_id = RwSignal::new(String::new());
    let bundle_status = RwSignal::new("closed".to_string());
    let call_summary = RwSignal::new(String::new());
    let call_dir = RwSignal::new("in".to_string());

    // Mark ticket read once when opened.
    Effect::new(move |_| {
        spawn_api(
            ctx,
            move |c| async move { c.mark_ticket_read(ticket_id).await },
            |_| {},
        );
    });

    // Full load (checklist, templates, links, presence, events, suggestions) on mount & mutations.
    Effect::new(move |_| {
        nonce.get();
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move {
                let cl = c.list_ticket_checklist(ticket_id).await.unwrap_or_default();
                let tpls = c.list_checklist_templates().await.unwrap_or_default();
                let lnk = c.list_ticket_links(ticket_id).await.ok();
                let prs = c.get_ticket_presence(ticket_id).await.unwrap_or_default();
                let evs = c.list_ticket_events(ticket_id).await.unwrap_or_default();
                let kbs = c
                    .suggest_ticket_kb(ticket_id, Some(5))
                    .await
                    .unwrap_or_default();
                let ans = c
                    .suggest_ticket_prepared_answers(ticket_id, None)
                    .await
                    .unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((cl, tpls, lnk, prs, evs, kbs, ans))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                if let Ok((cl, tpls, lnk, prs, evs, kbs, ans)) = res {
                    set_alive(checklist, cl);
                    if selected_template.get_untracked().is_empty() {
                        if let Some(first) = tpls.first() {
                            set_alive(selected_template, first.id.to_string());
                        }
                    }
                    set_alive(templates, tpls);
                    set_alive(links, lnk);
                    set_alive(presence, prs);
                    set_alive(events, evs);
                    set_alive(kb_suggestions, kbs);
                    set_alive(answer_suggestions, ans);
                }
            },
        );
    });

    // Lightweight live refresh (presence & events only; does not mark unseen messages read).
    Effect::new(move |_| {
        live_nonce.get();
        let token = live_guard.bump();
        spawn_api(
            ctx,
            move |c| async move {
                let _ = c.set_ticket_presence(ticket_id, "viewing").await;
                let prs = c.get_ticket_presence(ticket_id).await.unwrap_or_default();
                let evs = c.list_ticket_events(ticket_id).await.unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((prs, evs))
            },
            move |res| {
                if !live_guard.is_current(token) {
                    return;
                }
                if let Ok((prs, evs)) = res {
                    set_alive(presence, prs);
                    set_alive(events, evs);
                }
            },
        );
    });

    // Polling live presence & events every 15s while mounted.
    #[cfg(target_arch = "wasm32")]
    {
        leptos::task::spawn_local(async move {
            loop {
                gloo_timers_sleep_ms(15_000).await;
                if alive.try_get_untracked() != Some(true) {
                    break;
                }
                live_nonce.try_update(|n| *n = n.wrapping_add(1));
            }
        });
    }

    let on_add_check = move |ev: SubmitEvent| {
        ev.prevent_default();
        let desc = new_check_item.get_untracked().trim().to_string();
        if desc.is_empty() {
            return;
        }
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move {
                c.add_ticket_checklist_item(ticket_id, &AddChecklistItemInput { description: desc })
                    .await
            },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        set_alive(new_check_item, String::new());
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div class="tc-card" style="padding: var(--space-sm); display: flex; flex-direction: column; gap: var(--space-sm);" data-target="ticket-deep-extras">
            <div style="display: flex; justify-content: space-between; align-items: center;">
                <strong>"Checklist, Links, Presence & Suggestions"</strong>
                <div style="display: flex; gap: 4px; align-items: center;">
                    <span class="tc-muted" style="font-size: 11px;">
                        {move || format!("Viewing: {}", presence.get().into_iter().map(|p| p.user_name).collect::<Vec<_>>().join(", "))}
                    </span>
                    <button type="button" class="tc-btn tc-btn-sm" data-target="ticket-refresh-live"
                        on:click=move |_| { live_nonce.try_update(|n| *n = n.wrapping_add(1)); }>"Refresh live"</button>
                </div>
            </div>
            <FeedbackView fb prefix="ticket-extras" />

            // Checklist
            <div data-target="ticket-checklist">
                <div class="tc-label">"Checklist"</div>
                {move || checklist.get().into_iter().map(|it| {
                    let iid = it.id;
                    let done = it.done;
                    view! {
                        <div style="display: flex; justify-content: space-between; align-items: center; gap: 6px; padding: 2px 0;">
                            <label style="display: flex; gap: 6px; align-items: center;">
                                <input type="checkbox" prop:checked=done
                                    disabled=move || pending_checks.with(|p| p.contains(&iid))
                                    on:change=move |_| {
                                        pending_checks.update(|p| {
                                            if !p.contains(&iid) { p.push(iid); }
                                        });
                                        spawn_api(ctx, move |c| async move {
                                            c.update_ticket_checklist_item(ticket_id, iid, &UpdateChecklistItemInput {
                                                done: Some(!done), description: None, position: None
                                            }).await
                                        }, move |res| {
                                            pending_checks.try_update(|p| p.retain(|x| *x != iid));
                                            match res {
                                                Ok(updated) => {
                                                    guard.bump();
                                                    checklist.try_update(|list| {
                                                        if let Some(row) = list.iter_mut().find(|r| r.id == iid) {
                                                            *row = updated;
                                                        }
                                                    });
                                                }
                                                Err(e) => {
                                                    fb.fail(e.user_message());
                                                    nonce.try_update(|n| *n = n.wrapping_add(1));
                                                }
                                            }
                                        });
                                    } />
                                <span>{it.description}</span>
                            </label>
                            <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                disabled=move || pending_checks.with(|p| p.contains(&iid))
                                on:click=move |_| {
                                    pending_checks.update(|p| {
                                        if !p.contains(&iid) { p.push(iid); }
                                    });
                                    spawn_api(ctx, move |c| async move { c.delete_ticket_checklist_item(ticket_id, iid).await },
                                        move |res| {
                                            pending_checks.try_update(|p| p.retain(|x| *x != iid));
                                            match res {
                                                Ok(()) => {
                                                    guard.bump();
                                                    checklist.try_update(|list| list.retain(|r| r.id != iid));
                                                }
                                                Err(e) => {
                                                    fb.fail(e.user_message());
                                                    nonce.try_update(|n| *n = n.wrapping_add(1));
                                                }
                                            }
                                        });
                                }>"×"</button>
                        </div>
                    }
                }).collect_view()}
                <form class="tc-toolbar" on:submit=on_add_check>
                    <input class="tc-input" data-target="checklist-new-item" placeholder="New checklist item…"
                        prop:value=move || new_check_item.get()
                        on:input=move |ev| new_check_item.set(event_target_value(&ev)) />
                    <button type="submit" class="tc-btn tc-btn-sm" data-target="checklist-add-btn">"Add"</button>
                    <select class="tc-select" on:change=move |ev| selected_template.set(event_target_value(&ev))>
                        {move || templates.get().into_iter().map(|t| {
                            let id = t.id.to_string();
                            view! { <option value=id.clone() selected=move || selected_template.get() == id>{t.name}</option> }
                        }).collect_view()}
                    </select>
                    <button type="button" class="tc-btn tc-btn-sm" data-target="checklist-apply-tpl"
                        on:click=move |_| {
                            if let Ok(tid) = Uuid::parse_str(selected_template.get_untracked().trim()) {
                                spawn_api(ctx, move |c| async move { c.apply_ticket_checklist_template(ticket_id, tid).await },
                                    move |res| match res {
                                        Ok(items) => {
                                            guard.bump();
                                            set_alive(checklist, items);
                                            fb.ok("Template applied.");
                                        }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    });
                            }
                        }>"Apply template"</button>
                </form>
            </div>

            // KB & Prepared-Answer suggestions
            {move || (!kb_suggestions.get().is_empty()).then(|| view! {
                <div data-target="ticket-kb-suggestions">
                    <div class="tc-label">"KB suggestions"</div>
                    <div style="display: flex; flex-wrap: wrap; gap: 4px;">
                        {kb_suggestions.get().into_iter().map(|e| {
                            let eid = e.id;
                            let title = e.title.clone();
                            view! {
                                <button type="button" class="tc-btn tc-btn-sm"
                                    on:click=move |_| {
                                        spawn_api(ctx, move |c| async move { c.render_ticket_kb_entry(ticket_id, eid).await }, move |res| match res {
                                            Ok(r) => {
                                                if alive.try_get_untracked() == Some(true) {
                                                    let txt = match r.link {
                                                        Some(l) => format!("{}\n\n{}\n{}", r.title, r.text, l),
                                                        None => format!("{}\n\n{}", r.title, r.text),
                                                    };
                                                    on_insert_text.run((txt, false));
                                                    fb.ok("Rendered KB entry into reply.");
                                                }
                                            }
                                            Err(err) => { fb.fail(err.user_message()); }
                                        });
                                    }>{format!("Insert KB: {title}")}</button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            })}

            {move || (!answer_suggestions.get().is_empty()).then(|| view! {
                <div data-target="ticket-answer-suggestions">
                    <div class="tc-label">"Suggested answers"</div>
                    <div style="display: flex; flex-wrap: wrap; gap: 4px;">
                        {answer_suggestions.get().into_iter().map(|a| {
                            let body = a.body.clone();
                            let name = a.name.clone();
                            let is_internal = a.kind == "internal_note";
                            view! {
                                <button type="button" class="tc-btn tc-btn-sm"
                                    on:click=move |_| { on_insert_text.run((body.clone(), is_internal)); }>
                                    {format!("Insert: {name}")}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            })}

            // Watch / Delegate / Convert to Lead / Call / Merge / Links / Bundle
            <div class="tc-toolbar" style="flex-wrap: wrap;">
                <button type="button" class="tc-btn tc-btn-sm" data-target="ticket-watch-btn"
                    on:click=move |_| {
                        spawn_api(ctx, move |c| async move { c.watch_ticket(ticket_id).await }, move |res| match res {
                            Ok(_) => { fb.ok("Watching ticket."); }
                            Err(e) => { fb.fail(e.user_message()); }
                        });
                    }>"Watch"</button>
                <button type="button" class="tc-btn tc-btn-sm" data-target="ticket-unwatch-btn"
                    on:click=move |_| {
                        spawn_api(ctx, move |c| async move { c.unwatch_ticket(ticket_id).await }, move |res| match res {
                            Ok(_) => { fb.ok("Unwatched ticket."); }
                            Err(e) => { fb.fail(e.user_message()); }
                        });
                    }>"Unwatch"</button>
                <button type="button" class="tc-btn tc-btn-sm" data-target="ticket-to-lead-btn"
                    on:click=move |_| {
                        spawn_api(ctx, move |c| async move {
                            c.convert_ticket_to_lead(ticket_id, &LeadInput { title: None, notes: None }).await
                        }, move |res| match res {
                            Ok(d) => { if alive.try_get_untracked() == Some(true) { fb.ok("Converted to lead."); on_updated.run(d); } }
                            Err(e) => { fb.fail(e.user_message()); }
                        });
                    }>"Convert to Lead"</button>
                <button type="button" class="tc-btn tc-btn-sm" data-target="ticket-split-btn"
                    on:click=move |_| {
                        let first_article = detail.with_untracked(|d| d.as_ref().and_then(|t| t.articles.last().map(|a| a.id)));
                        let Some(aid) = first_article else {
                            fb.fail("No article to split."); return;
                        };
                        let subj = opt_trimmed(&split_subject.get_untracked());
                        spawn_api(ctx, move |c| async move {
                            c.split_ticket(ticket_id, &SplitInput { article_ids: vec![aid], subject: subj }).await
                        }, move |res| match res {
                            Ok(d) => { if alive.try_get_untracked() == Some(true) { fb.ok("Split ticket."); on_replaced.run(d); } }
                            Err(e) => { fb.fail(e.user_message()); }
                        });
                    }>"Split last message"</button>
            </div>

            <div class="tc-form-row">
                <input class="tc-input tc-mono" placeholder="Target ticket UUID (merge/link)…"
                    prop:value=move || merge_target_id.get()
                    on:input=move |ev| {
                        let v = event_target_value(&ev);
                        merge_target_id.set(v.clone());
                        link_target_id.set(v);
                    } />
                <select class="tc-select" on:change=move |ev| link_relation.set(event_target_value(&ev))>
                    <option value="related">"related"</option>
                    <option value="child">"child"</option>
                    <option value="parent">"parent"</option>
                    <option value="duplicate_of">"duplicate_of"</option>
                </select>
                <button type="button" class="tc-btn tc-btn-sm" data-target="ticket-add-link"
                    on:click=move |_| {
                        let Ok(target_id) = Uuid::parse_str(link_target_id.get_untracked().trim()) else {
                            fb.fail("Valid target ticket UUID required."); return;
                        };
                        let relation = link_relation.get_untracked();
                        spawn_api(ctx, move |c| async move { c.add_ticket_link(ticket_id, &LinkInput { target_id, relation }).await },
                            move |res| match res {
                                Ok(l) => { set_alive(links, Some(l)); fb.ok("Link added."); }
                                Err(e) => { fb.fail(e.user_message()); }
                            });
                    }>"Link"</button>
                <button type="button" class="tc-btn tc-btn-sm tc-btn-danger" data-target="ticket-merge-btn"
                    on:click=move |_| {
                        let Ok(target_id) = Uuid::parse_str(merge_target_id.get_untracked().trim()) else {
                            fb.fail("Valid target ticket UUID required."); return;
                        };
                        spawn_api(ctx, move |c| async move { c.merge_ticket(ticket_id, target_id).await },
                            move |res| match res {
                                Ok(d) => {
                                    reload_nonce.try_update(|n| *n += 1);
                                    if alive.try_get_untracked() == Some(true) {
                                        fb.ok("Tickets merged.");
                                        on_replaced.run(d);
                                    }
                                }
                                Err(e) => { fb.fail(e.user_message()); }
                            });
                    }>"Merge into target"</button>
            </div>

            <div class="tc-form-row">
                <input class="tc-input tc-mono" placeholder="User UUID (delegate/watcher)…"
                    prop:value=move || delegate_user_id.get()
                    on:input=move |ev| {
                        let v = event_target_value(&ev);
                        delegate_user_id.set(v.clone());
                        watcher_user_id.set(v);
                    } />
                <button type="button" class="tc-btn tc-btn-sm"
                    on:click=move |_| {
                        let Ok(to_user_id) = Uuid::parse_str(delegate_user_id.get_untracked().trim()) else {
                            fb.fail("Valid user UUID required."); return;
                        };
                        spawn_api(ctx, move |c| async move {
                            c.delegate_ticket(ticket_id, &DelegateInput { to_user_id, comment: None }).await
                        }, move |res| match res {
                            Ok(d) => { if alive.try_get_untracked() == Some(true) { fb.ok("Delegated."); on_updated.run(d); } }
                            Err(e) => { fb.fail(e.user_message()); }
                        });
                    }>"Delegate"</button>
                <button type="button" class="tc-btn tc-btn-sm"
                    on:click=move |_| {
                        let Ok(uid) = Uuid::parse_str(watcher_user_id.get_untracked().trim()) else {
                            fb.fail("Valid user UUID required."); return;
                        };
                        spawn_api(ctx, move |c| async move { c.add_ticket_watcher(ticket_id, uid).await },
                            move |res| match res {
                                Ok(_) => { fb.ok("Watcher added."); }
                                Err(e) => { fb.fail(e.user_message()); }
                            });
                    }>"Add watcher"</button>
                <select class="tc-select" on:change=move |ev| bundle_status.set(event_target_value(&ev))>
                    <option value="closed">"closed"</option>
                    <option value="open">"open"</option>
                </select>
                <button type="button" class="tc-btn tc-btn-sm"
                    on:click=move |_| {
                        let st = bundle_status.get_untracked();
                        spawn_api(ctx, move |c| async move {
                            c.bundle_update_ticket(ticket_id, &MassUpdateInput {
                                action: "status".into(), status: Some(st), ..MassUpdateInput::default()
                            }).await
                        }, move |res| match res {
                            Ok(r) => { fb.ok(format!("Bundle updated {} child ticket(s).", r.updated)); }
                            Err(e) => { fb.fail(e.user_message()); }
                        });
                    }>"Bundle update"</button>
            </div>

            // Log call
            <div class="tc-form-row">
                <select class="tc-select" on:change=move |ev| call_dir.set(event_target_value(&ev))>
                    <option value="in">"Inbound call"</option>
                    <option value="out">"Outbound call"</option>
                </select>
                <input class="tc-input" placeholder="Call summary…" prop:value=move || call_summary.get()
                    on:input=move |ev| call_summary.set(event_target_value(&ev)) />
                <button type="button" class="tc-btn tc-btn-sm" data-target="ticket-log-call"
                    on:click=move |_| {
                        let summary = call_summary.get_untracked().trim().to_string();
                        if summary.is_empty() { return; }
                        let Some(category) = detail.with_untracked(|d| d.as_ref().map(|t| t.ticket.category.clone())) else {
                            fb.fail("Ticket detail is not loaded yet.");
                            return;
                        };
                        let dir = call_dir.get_untracked();
                        spawn_api(ctx, move |c| async move {
                            c.log_helpdesk_call(&CallInput {
                                direction: dir, category, summary, ticket_id: Some(ticket_id), ..CallInput::default()
                            }).await
                        }, move |res| match res {
                            Ok(d) => {
                                set_alive(call_summary, String::new());
                                if alive.try_get_untracked() == Some(true) {
                                    fb.ok("Call logged.");
                                    on_updated.run(d);
                                }
                            }
                            Err(e) => { fb.fail(e.user_message()); }
                        });
                    }>"Log call"</button>
            </div>

            {move || links.get().map(|l| view! {
                <div style="font-size: 12px;" data-target="ticket-links-list">
                    <div class="tc-label">"Linked tickets"</div>
                    <div>
                        {l.parent.into_iter().chain(l.duplicate_of).chain(l.related).chain(l.children).chain(l.duplicates).map(|x| view! {
                            <span class="tc-badge" style="margin-right: 4px;">{format!("{} ({})", x.number, x.status)}</span>
                        }).collect_view()}
                    </div>
                </div>
            })}

            {move || (!events.get().is_empty()).then(|| view! {
                <div style="font-size: 12px;" data-target="ticket-events-timeline">
                    <div class="tc-label">"Events"</div>
                    <ul style="margin: 0; padding-left: 16px;">
                        {let evs = events.get();
                         let skip = evs.len().saturating_sub(10);
                         evs.into_iter().skip(skip).map(|ev| view! {
                            <li>{format!("{} · {} {}", format_timestamp(ev.at), ev.kind, ev.comment)}</li>
                        }).collect_view()}
                    </ul>
                </div>
            })}
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
async fn gloo_timers_sleep_ms(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}
