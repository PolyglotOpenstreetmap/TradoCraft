//! Repair detail screen (`/repairs/:id`): workflow status transitions, routing, findings,
//! warranty verification & override, linked packages, photos, notes, and timeline.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use tradocraft_api_client::repairs::{
    Department, FindingsInput, Package, RepairDetail, RepairInput, RepairNoteInput,
    RepairRouteInput, RepairStatusInput, RepairWarranty, SerialUnitInput, WarrantyOverrideInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::{begin_file_read, download_api_file, format_file_size};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::pages::repairs::{
    repair_priority_badge_class, repair_status_badge_class, repair_status_label,
    warranty_badge_class, warranty_label, REPAIR_PRIORITIES, WARRANTY_OPTIONS,
};
use crate::state::AppContext;

const MAX_PHOTO_BYTES: usize = 10 * 1024 * 1024;

fn can_route_from(status: &str) -> bool {
    matches!(
        status,
        "received" | "routed" | "in_progress" | "waiting_customer" | "waiting_parts"
    )
}

fn next_statuses_for(status: &str) -> &'static [(&'static str, &'static str)] {
    match status {
        "announced" => &[("received", "Mark received"), ("cancelled", "Cancel")],
        "received" => &[("cancelled", "Cancel")],
        "routed" => &[
            ("in_progress", "Start work"),
            ("received", "Return to triage"),
            ("cancelled", "Cancel"),
        ],
        "in_progress" => &[
            ("waiting_customer", "Wait customer"),
            ("waiting_parts", "Wait parts"),
            ("completed", "Complete repair"),
            ("cancelled", "Cancel"),
        ],
        "waiting_customer" | "waiting_parts" => {
            &[("in_progress", "Resume work"), ("cancelled", "Cancel")]
        }
        "completed" => &[("shipped", "Mark shipped"), ("in_progress", "Reopen work")],
        _ => &[],
    }
}

#[component]
pub fn RepairDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let repair_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let detail = RwSignal::new(Option::<RepairDetail>::None);
    let warranty = RwSignal::new(Option::<RepairWarranty>::None);
    let linked_packages = RwSignal::new(Vec::<Package>::new());
    let suggested_packages = RwSignal::new(Vec::<Package>::new());
    let departments = RwSignal::new(Vec::<Department>::new());

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // Findings form
    let findings_text = RwSignal::new(String::new());
    let diagnosis_text = RwSignal::new(String::new());
    let findings_saved = RwSignal::new(String::new());
    let diagnosis_saved = RwSignal::new(String::new());
    let findings_loaded_id = RwSignal::new(Option::<Uuid>::None);

    // Note form
    let note_text = RwSignal::new(String::new());
    let photo_caption = RwSignal::new(String::new());

    // Route modal
    let route_open = RwSignal::new(false);
    let route_dept_id = RwSignal::new(String::new());
    let route_user_id = RwSignal::new(String::new());
    let route_note = RwSignal::new(String::new());

    // Edit modal
    let edit_open = RwSignal::new(false);
    let edit_prod_desc = RwSignal::new(String::new());
    let edit_serial = RwSignal::new(String::new());
    let edit_fault = RwSignal::new(String::new());
    let edit_ref = RwSignal::new(String::new());
    let edit_priority = RwSignal::new("normal".to_string());
    let edit_warranty = RwSignal::new("unknown".to_string());

    // Warranty override modal
    let override_open = RwSignal::new(false);
    let override_clear_mode = RwSignal::new(false);
    let override_reason = RwSignal::new(String::new());

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.write"))
        })
    });
    let can_route = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.route"))
        })
    });
    let can_warranty_void = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.warranty_void"))
        })
    });

    let apply_detail = move |d: RepairDetail| {
        let same_repair = findings_loaded_id.get_untracked() == Some(d.repair.id);
        if !same_repair {
            findings_loaded_id.set(Some(d.repair.id));
            findings_text.set(d.repair.findings.clone());
            diagnosis_text.set(d.repair.diagnosis.clone());
        } else {
            if findings_text.get_untracked() == findings_saved.get_untracked() {
                findings_text.set(d.repair.findings.clone());
            }
            if diagnosis_text.get_untracked() == diagnosis_saved.get_untracked() {
                diagnosis_text.set(d.repair.diagnosis.clone());
            }
        }
        findings_saved.set(d.repair.findings.clone());
        diagnosis_saved.set(d.repair.diagnosis.clone());
        detail.set(Some(d));
    };

    Effect::new(move |_| {
        let _tick = reload.get();
        let Some(id) = repair_id.get() else {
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
                let d = client.get_repair(id).await?;
                let w = client.get_repair_warranty(id).await.ok();
                let pkgs = client.list_repair_packages(id).await.unwrap_or_default();
                let sug = client
                    .get_repair_package_suggestions(id)
                    .await
                    .unwrap_or_default();
                let depts = client.list_departments().await.unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((d, w, pkgs, sug, depts))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((d, w, pkgs, sug, depts)) => {
                        apply_detail(d);
                        warranty.set(w);
                        linked_packages.set(pkgs);
                        suggested_packages.set(sug);
                        departments.set(depts);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let run_status_change = Callback::new(move |new_status: String| {
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        let req = RepairStatusInput {
            status: new_status.clone(),
            note: None,
        };
        spawn_api(
            ctx,
            move |client| async move { client.change_repair_status(id, &req).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        apply_detail(updated);
                        fb.ok(format!(
                            "Updated repair status to {}.",
                            repair_status_label(&new_status)
                        ));
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_route_modal = Callback::new(move |()| {
        let depts = departments.get_untracked();
        let current_dept = detail
            .get_untracked()
            .and_then(|d| d.repair.department_id)
            .or_else(|| depts.iter().find(|d| d.active).map(|d| d.id));
        route_dept_id.set(current_dept.map(|id| id.to_string()).unwrap_or_default());
        route_user_id.set(
            detail
                .get_untracked()
                .and_then(|d| d.repair.assigned_user_id)
                .map(|id| id.to_string())
                .unwrap_or_default(),
        );
        route_note.set(String::new());
        route_open.set(true);
    });

    let submit_route = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        let Ok(dept_id) = Uuid::parse_str(route_dept_id.get_untracked().trim()) else {
            fb.fail("Select a department.");
            return;
        };
        let assigned_user_id = Uuid::parse_str(route_user_id.get_untracked().trim()).ok();
        let req = RepairRouteInput {
            department_id: dept_id,
            assigned_user_id,
            note: opt_trimmed(&route_note.get_untracked()),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.route_repair(id, &req).await },
            move |res| {
                set_alive(busy, false);
                route_open.set(false);
                match res {
                    Ok(updated) => {
                        apply_detail(updated);
                        fb.ok("Repair routed.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let open_edit_modal = Callback::new(move |()| {
        let Some(d) = detail.get_untracked() else {
            return;
        };
        edit_prod_desc.set(d.repair.product_description);
        edit_serial.set(d.repair.serial_number);
        edit_fault.set(d.repair.fault_description);
        edit_ref.set(d.repair.customer_reference);
        edit_priority.set(d.repair.priority);
        edit_warranty.set(if d.repair.warranty == "void" {
            d.repair.warranty_auto
        } else {
            d.repair.warranty
        });
        edit_open.set(true);
    });

    let submit_edit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(d) = detail.get_untracked() else {
            return;
        };
        let fault = edit_fault.get_untracked().trim().to_string();
        if fault.is_empty() {
            fb.fail("Fault description is required.");
            return;
        }
        let body = RepairInput {
            contact_id: d.repair.contact_id,
            product_id: d.repair.product_id,
            product_description: opt_trimmed(&edit_prod_desc.get_untracked()),
            serial_number: opt_trimmed(&edit_serial.get_untracked()),
            fault_description: fault,
            customer_reference: opt_trimmed(&edit_ref.get_untracked()),
            warranty: edit_warranty.get_untracked(),
            priority: edit_priority.get_untracked(),
        };
        let id = d.repair.id;
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.update_repair(id, &body).await },
            move |res| {
                set_alive(busy, false);
                edit_open.set(false);
                match res {
                    Ok(updated) => {
                        apply_detail(updated);
                        fb.ok("Saved repair changes.");
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let save_findings = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        let body = FindingsInput {
            findings: findings_text.get_untracked(),
            diagnosis: Some(diagnosis_text.get_untracked()),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.update_repair_findings(id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        findings_saved.set(updated.repair.findings.clone());
                        diagnosis_saved.set(updated.repair.diagnosis.clone());
                        findings_text.set(updated.repair.findings.clone());
                        diagnosis_text.set(updated.repair.diagnosis.clone());
                        apply_detail(updated);
                        fb.ok("Saved findings & diagnosis.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let recheck_warranty = Callback::new(move |()| {
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.recheck_repair_warranty(id).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(w) => {
                        warranty.set(Some(w));
                        fb.ok("Warranty rechecked.");
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let link_serial_unit = Callback::new(move |unit_id: Option<Uuid>| {
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        let body = SerialUnitInput {
            serial_unit_id: unit_id,
            clear: unit_id.is_none().then_some(true),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.set_repair_serial_unit(id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        apply_detail(updated);
                        fb.ok(if unit_id.is_some() {
                            "Linked serial unit."
                        } else {
                            "Cleared serial unit."
                        });
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_warranty_override = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        let reason = override_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            fb.fail("Reason is required.");
            return;
        }
        let body = WarrantyOverrideInput { reason };
        let clear = override_clear_mode.get_untracked();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                if clear {
                    client.clear_repair_warranty_override(id, &body).await
                } else {
                    client.override_repair_warranty(id, &body).await
                }
            },
            move |res| {
                set_alive(busy, false);
                override_open.set(false);
                match res {
                    Ok(updated) => {
                        apply_detail(updated);
                        fb.ok(if clear {
                            "Cleared warranty override."
                        } else {
                            "Warranty marked void."
                        });
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_note = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        let note = note_text.get_untracked().trim().to_string();
        if note.is_empty() {
            fb.fail("Note text is required.");
            return;
        }
        busy.set(true);
        fb.clear();
        let body = RepairNoteInput { note };
        spawn_api(
            ctx,
            move |client| async move { client.add_repair_note(id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        note_text.set(String::new());
                        apply_detail(updated);
                        fb.ok("Added note.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let on_upload_photo = move |ev: leptos::ev::Event| {
        let Some(id) = repair_id.get_untracked() else {
            return;
        };
        let caption = opt_trimmed(&photo_caption.get_untracked());
        begin_file_read(
            ev,
            MAX_PHOTO_BYTES,
            "Photo must be 10 MB or smaller.",
            move |res| {
                let picked = match res {
                    Ok(f) => f,
                    Err(msg) => {
                        if !msg.is_empty() {
                            fb.fail(msg);
                        }
                        return;
                    }
                };
                busy.set(true);
                let params = tradocraft_api_client::repairs::PhotoUploadParams {
                    caption,
                    filename: Some(picked.name),
                    client_id: Some(Uuid::new_v4()),
                };
                spawn_api(
                    ctx,
                    move |client| async move {
                        client.upload_repair_photo(id, &params, picked.bytes).await
                    },
                    move |res| {
                        set_alive(busy, false);
                        match res {
                            Ok(updated) => {
                                photo_caption.set(String::new());
                                apply_detail(updated);
                                fb.ok("Uploaded photo.");
                            }
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            },
        );
    };

    view! {
        <div data-target="repair-detail-page" style="display: flex; flex-direction: column; gap: var(--space-md);">
            <div style="display: flex; align-items: center; gap: var(--space-sm);">
                <A href=app_href("/repairs") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="repair-detail-back">
                    "← Repairs"
                </A>
            </div>

            <FeedbackView fb prefix="repair-detail" dismissible=true />

            <Show
                when=move || !loading.get()
                fallback=|| view! { <p class="tc-muted">"Loading repair…"</p> }
            >
                {move || detail.get().map(|d| {
                    let r = d.repair.clone();
                    let status = r.status.clone();
                    let status_lbl = repair_status_label(&status).to_string();
                    let status_cls = repair_status_badge_class(&status);
                    let w_lbl = warranty_label(&r.warranty).to_string();
                    let w_cls = warranty_badge_class(&r.warranty);
                    let prio_cls = repair_priority_badge_class(&r.priority);
                    let transitions = next_statuses_for(&status);
                    let routable = can_route_from(&status);
                    let rid = r.id;

                    view! {
                        <>
                            <div class="tc-card">
                                <div class="tc-card-header" style="flex-wrap: wrap;">
                                    <div>
                                        <div style="display: flex; align-items: center; gap: var(--space-sm); flex-wrap: wrap;">
                                            <h1 class="tc-page-title tc-mono" style="margin: 0;">{r.number.clone()}</h1>
                                            <span class=status_cls data-target="repair-detail-status">{status_lbl}</span>
                                            <span class=w_cls data-target="repair-detail-warranty">{w_lbl}</span>
                                            <span class=prio_cls>{r.priority.clone()}</span>
                                        </div>
                                        <p class="tc-page-subtitle" style="margin-top: 4px;">
                                            {format!("Customer: {} · Source: {}", r.customer_name, r.source)}
                                        </p>
                                    </div>
                                    <div class="tc-header-actions" style="flex-wrap: wrap;">
                                        <Show when=move || can_route.get() && routable>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="repair-route-btn"
                                                on:click=move |_| open_route_modal.run(())
                                            >
                                                "Route"
                                            </button>
                                        </Show>
                                        <Show when=move || can_write.get()>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="repair-edit-btn"
                                                on:click=move |_| open_edit_modal.run(())
                                            >
                                                "Edit"
                                            </button>
                                            {transitions.iter().map(|(to, label)| {
                                                let to_val = (*to).to_string();
                                                let is_cancel = *to == "cancelled";
                                                let cls = if is_cancel { "tc-btn tc-btn-danger tc-btn-sm" } else { "tc-btn tc-btn-sm" };
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=cls
                                                        disabled=move || busy.get()
                                                        data-target=format!("repair-status-btn-{to}")
                                                        on:click=move |_| run_status_change.run(to_val.clone())
                                                    >
                                                        {*label}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </Show>
                                    </div>
                                </div>

                                <div class="tc-detail-grid" style="margin-top: var(--space-md);">
                                    <div><strong>"Product: "</strong>{if r.product_description.is_empty() { r.product_code.clone().unwrap_or_else(|| "—".to_string()) } else { r.product_description.clone() }}</div>
                                    <div><strong>"Serial #: "</strong><span class="tc-mono">{if r.serial_number.is_empty() { "—".to_string() } else { r.serial_number.clone() }}</span></div>
                                    <div><strong>"Customer ref: "</strong>{if r.customer_reference.is_empty() { "—".to_string() } else { r.customer_reference.clone() }}</div>
                                    <div><strong>"Department: "</strong>{r.department_name.clone().unwrap_or_else(|| "Unrouted".to_string())}</div>
                                    <div><strong>"Assignee: "</strong>{r.assigned_name.clone().unwrap_or_else(|| "Unassigned".to_string())}</div>
                                    <div><strong>"Ticket: "</strong>{match (r.ticket_id, r.ticket_number) {
                                        (Some(tid), Some(tnum)) => view! { <A href=app_href(&format!("/helpdesk/{tid}")) attr:class="tc-link tc-mono">{tnum}</A> }.into_any(),
                                        _ => view! { <span>"—"</span> }.into_any(),
                                    }}</div>
                                    <div><strong>"Fault: "</strong>{if r.fault_description.is_empty() { "—".to_string() } else { r.fault_description.clone() }}</div>
                                </div>
                            </div>

                            <div class="tc-card" data-target="repair-findings-card">
                                <h2 class="tc-page-title" style="font-size: 16px; margin: 0 0 var(--space-sm);">"Findings & Diagnosis"</h2>
                                <form class="tc-form" on:submit=save_findings>
                                    <label class="tc-field">
                                        <span>"Workshop findings"</span>
                                        <textarea
                                            class="tc-input"
                                            rows="3"
                                            data-target="repair-findings-input"
                                            prop:value=move || findings_text.get()
                                            on:input=move |ev| findings_text.set(event_target_value(&ev))
                                        />
                                    </label>
                                    <label class="tc-field">
                                        <span>"Diagnosis"</span>
                                        <textarea
                                            class="tc-input"
                                            rows="2"
                                            data-target="repair-diagnosis-input"
                                            prop:value=move || diagnosis_text.get()
                                            on:input=move |ev| diagnosis_text.set(event_target_value(&ev))
                                        />
                                    </label>
                                    <Show when=move || can_write.get()>
                                        <div class="tc-form-actions">
                                            <button
                                                type="submit"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="repair-findings-save"
                                            >
                                                "Save findings"
                                            </button>
                                        </div>
                                    </Show>
                                </form>
                            </div>

                            <div class="tc-card" data-target="repair-warranty-card">
                                <div class="tc-card-header">
                                    <h2 class="tc-page-title" style="font-size: 16px; margin: 0;">"Warranty"</h2>
                                    <div class="tc-header-actions">
                                        <Show when=move || can_write.get()>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="repair-warranty-recheck"
                                                on:click=move |_| recheck_warranty.run(())
                                            >
                                                "Recheck"
                                            </button>
                                        </Show>
                                        <Show when=move || can_warranty_void.get()>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="repair-warranty-override-btn"
                                                on:click=move |_| {
                                                    override_clear_mode.set(false);
                                                    override_reason.set(String::new());
                                                    override_open.set(true);
                                                }
                                            >
                                                "Override void"
                                            </button>
                                            <Show when=move || warranty.with(|w| w.as_ref().is_some_and(|x| x.overridden))>
                                                <button
                                                    type="button"
                                                    class="tc-btn tc-btn-sm"
                                                    disabled=move || busy.get()
                                                    data-target="repair-warranty-clear-override-btn"
                                                    on:click=move |_| {
                                                        override_clear_mode.set(true);
                                                        override_reason.set(String::new());
                                                        override_open.set(true);
                                                    }
                                                >
                                                    "Clear override"
                                                </button>
                                            </Show>
                                        </Show>
                                    </div>
                                </div>
                                {move || warranty.get().map(|w| view! {
                                    <div style="display: flex; flex-direction: column; gap: var(--space-sm); margin-top: var(--space-sm);">
                                        <div class="tc-detail-grid">
                                            <div><strong>"Effective: "</strong>{warranty_label(&w.warranty).to_string()}</div>
                                            <div><strong>"Automatic: "</strong>{warranty_label(&w.auto).to_string()}</div>
                                            <div><strong>"Auto until: "</strong>{w.auto_until.map(|d| d.to_string()).unwrap_or_else(|| "—".to_string())}</div>
                                            <div><strong>"Compared with: "</strong>{w.compared_with.to_string()}</div>
                                            <div><strong>"Arrived: "</strong>{if w.arrived { "Yes" } else { "Provisional (not arrived)" }}</div>
                                            <div><strong>"Override reason: "</strong>{if w.override_reason.is_empty() { "—".to_string() } else { w.override_reason.clone() }}</div>
                                        </div>
                                        {w.serial_unit.map(|su| view! {
                                            <div class="tc-notice" style="display: flex; justify-content: space-between; align-items: center;">
                                                <span>
                                                    {format!("Linked unit: {} · {} ({})", su.serial_number, su.product_name, su.product_code)}
                                                </span>
                                                <Show when=move || can_write.get()>
                                                    <button
                                                        type="button"
                                                        class="tc-btn tc-btn-sm"
                                                        on:click=move |_| link_serial_unit.run(None)
                                                    >
                                                        "Unlink"
                                                    </button>
                                                </Show>
                                            </div>
                                        })}
                                        {(!w.candidates.is_empty()).then(|| view! {
                                            <div>
                                                <div class="tc-label">"Matching serial unit candidates"</div>
                                                <div style="display: flex; flex-direction: column; gap: 6px; margin-top: 4px;">
                                                    {w.candidates.into_iter().map(|cand| {
                                                        let uid = cand.id;
                                                        view! {
                                                            <div style="display: flex; justify-content: space-between; align-items: center;">
                                                                <span class="tc-mono">{format!("{} · {} ({})", cand.serial_number, cand.product_name, cand.product_code)}</span>
                                                                <Show when=move || can_write.get()>
                                                                    <button
                                                                        type="button"
                                                                        class="tc-btn tc-btn-sm"
                                                                        on:click=move |_| link_serial_unit.run(Some(uid))
                                                                    >
                                                                        "Select unit"
                                                                    </button>
                                                                </Show>
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        })}
                                    </div>
                                })}
                            </div>

                            <div class="tc-card" data-target="repair-packages-card">
                                <div class="tc-card-header">
                                    <h2 class="tc-page-title" style="font-size: 16px; margin: 0;">"Packages"</h2>
                                    <A href=app_href("/packages") attr:class="tc-btn tc-btn-sm">"Open packages"</A>
                                </div>
                                {move || {
                                    let linked = linked_packages.get();
                                    let sugg = suggested_packages.get();
                                    view! {
                                        <div style="display: flex; flex-direction: column; gap: var(--space-sm); margin-top: var(--space-sm);">
                                            <div>
                                                <strong>"Linked parcels: "</strong>
                                                {if linked.is_empty() {
                                                    "None".to_string()
                                                } else {
                                                    linked.iter().map(|p| format!("{} ({})", p.number, p.status)).collect::<Vec<_>>().join(", ")
                                                }}
                                            </div>
                                            {(!sugg.is_empty()).then(|| view! {
                                                <div>
                                                    <strong>"Suggested parcels: "</strong>
                                                    {sugg.iter().map(|p| format!("{} ({})", p.number, p.sender_name)).collect::<Vec<_>>().join(", ")}
                                                </div>
                                            })}
                                        </div>
                                    }
                                }}
                            </div>

                            <div class="tc-card" data-target="repair-photos-card">
                                <div class="tc-card-header" style="flex-wrap: wrap;">
                                    <h2 class="tc-page-title" style="font-size: 16px; margin: 0;">"Photos"</h2>
                                    <Show when=move || can_write.get()>
                                        <div class="tc-header-actions">
                                            <input
                                                class="tc-input"
                                                type="text"
                                                placeholder="Caption (optional)"
                                                style="max-width: 200px;"
                                                prop:value=move || photo_caption.get()
                                                on:input=move |ev| photo_caption.set(event_target_value(&ev))
                                            />
                                            <label class="tc-btn tc-btn-sm" style="cursor: pointer;">
                                                "Upload photo"
                                                <input
                                                    type="file"
                                                    accept="image/*"
                                                    style="display: none;"
                                                    on:change=on_upload_photo
                                                />
                                            </label>
                                        </div>
                                    </Show>
                                </div>
                                {if d.photos.is_empty() {
                                    view! { <p class="tc-muted" style="margin-top: var(--space-sm);">"No photos attached."</p> }.into_any()
                                } else {
                                    view! {
                                        <div style="display: flex; flex-direction: column; gap: 6px; margin-top: var(--space-sm);">
                                            {d.photos.into_iter().map(|ph| {
                                                let pid = ph.id;
                                                let fname = ph.filename.clone();
                                                let fname_dl = ph.filename.clone();
                                                let ctype: &'static str = if ph.content_type.contains("png") {
                                                    "image/png"
                                                } else if ph.content_type.contains("webp") {
                                                    "image/webp"
                                                } else {
                                                    "image/jpeg"
                                                };
                                                view! {
                                                    <div style="display: flex; justify-content: space-between; align-items: center;">
                                                        <span>
                                                            <strong>{fname}</strong>
                                                            {(!ph.caption.is_empty()).then(|| format!(" — {}", ph.caption))}
                                                            <span class="tc-muted">{format!(" ({}, {})", format_file_size(i64::from(ph.size_bytes)), ph.uploader_name)}</span>
                                                        </span>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm"
                                                            on:click=move |_| {
                                                                download_api_file(
                                                                    ctx,
                                                                    fb,
                                                                    fname_dl.clone(),
                                                                    ctype,
                                                                    move |client| async move { client.get_repair_photo(rid, pid).await },
                                                                );
                                                            }
                                                        >
                                                            "Download"
                                                        </button>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card" data-target="repair-events-card">
                                <h2 class="tc-page-title" style="font-size: 16px; margin: 0 0 var(--space-sm);">"Notes & Timeline"</h2>
                                <Show when=move || can_write.get()>
                                    <form class="tc-toolbar" on:submit=submit_note style="margin-bottom: var(--space-md);">
                                        <input
                                            class="tc-input"
                                            type="text"
                                            placeholder="Add an internal repair note…"
                                            style="flex: 1;"
                                            data-target="repair-note-input"
                                            prop:value=move || note_text.get()
                                            on:input=move |ev| note_text.set(event_target_value(&ev))
                                        />
                                        <button
                                            type="submit"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            disabled=move || busy.get()
                                            data-target="repair-note-submit"
                                        >
                                            "Add note"
                                        </button>
                                    </form>
                                </Show>
                                <div style="display: flex; flex-direction: column; gap: 8px;" data-target="repair-events-list">
                                    {d.events.into_iter().map(|ev| {
                                        let transition = match (ev.from_status, ev.to_status) {
                                            (Some(f), Some(t)) => format!(" ({f} → {t})"),
                                            _ => match (ev.from_department, ev.to_department) {
                                                (_, Some(td)) => format!(" (→ {td})"),
                                                _ => String::new(),
                                            },
                                        };
                                        view! {
                                            <div style="border-left: 2px solid var(--outline-variant); padding-left: 10px;">
                                                <div style="font-size: 13px;">
                                                    <strong>{ev.kind}</strong>{transition}
                                                    " · "
                                                    <span class="tc-muted">{format!("{} · {}", ev.actor_name, format_timestamp(ev.created_at))}</span>
                                                </div>
                                                {(!ev.note.is_empty()).then(|| view! {
                                                    <div style="font-size: 13px; margin-top: 2px;">{ev.note}</div>
                                                })}
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        </>
                    }
                })}
            </Show>

            <Modal
                open=Signal::derive(move || route_open.get())
                title=Signal::derive(|| "Route repair".to_string())
                on_close=Callback::new(move |()| route_open.set(false))
                target="repair-route-modal"
            >
                <form class="tc-form" on:submit=submit_route>
                    <label class="tc-field">
                        <span>"Department *"</span>
                        <select
                            class="tc-select"
                            data-target="repair-route-dept"
                            prop:value=move || route_dept_id.get()
                            on:change=move |ev| {
                                route_dept_id.set(event_target_value(&ev));
                                route_user_id.set(String::new());
                            }
                        >
                            <option value="">"Choose department…"</option>
                            {move || departments.get().into_iter().filter(|d| d.active).map(|d| {
                                let id = d.id.to_string();
                                view! { <option value=id>{format!("{} · {}", d.code, d.name)}</option> }
                            }).collect_view()}
                        </select>
                    </label>
                    <label class="tc-field">
                        <span>"Assignee (optional)"</span>
                        <select
                            class="tc-select"
                            data-target="repair-route-user"
                            prop:value=move || route_user_id.get()
                            on:change=move |ev| route_user_id.set(event_target_value(&ev))
                        >
                            <option value="">"Unassigned (department queue)"</option>
                            {move || {
                                let did = Uuid::parse_str(route_dept_id.get().trim()).ok();
                                departments
                                    .get()
                                    .into_iter()
                                    .find(|d| Some(d.id) == did)
                                    .into_iter()
                                    .flat_map(|d| d.members)
                                    .map(|m| {
                                        let uid = m.user_id.to_string();
                                        view! { <option value=uid>{m.display_name}</option> }
                                    })
                                    .collect_view()
                            }}
                        </select>
                    </label>
                    <label class="tc-field">
                        <span>"Routing note"</span>
                        <input
                            class="tc-input"
                            type="text"
                            data-target="repair-route-note"
                            prop:value=move || route_note.get()
                            on:input=move |ev| route_note.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| route_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="repair-route-submit"
                        >
                            "Route repair"
                        </button>
                    </div>
                </form>
            </Modal>

            <Modal
                open=Signal::derive(move || edit_open.get())
                title=Signal::derive(|| "Edit repair".to_string())
                on_close=Callback::new(move |()| edit_open.set(false))
                target="repair-edit-modal"
            >
                <form class="tc-form" on:submit=submit_edit>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Product description"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || edit_prod_desc.get()
                                on:input=move |ev| edit_prod_desc.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Serial number"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || edit_serial.get()
                                on:input=move |ev| edit_serial.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-field">
                        <span>"Fault description *"</span>
                        <textarea
                            class="tc-input"
                            rows="3"
                            required=true
                            prop:value=move || edit_fault.get()
                            on:input=move |ev| edit_fault.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Customer reference"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || edit_ref.get()
                                on:input=move |ev| edit_ref.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Priority"</span>
                            <select
                                class="tc-select"
                                prop:value=move || edit_priority.get()
                                on:change=move |ev| edit_priority.set(event_target_value(&ev))
                            >
                                {REPAIR_PRIORITIES.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                        <label class="tc-field">
                            <span>"Warranty"</span>
                            <select
                                class="tc-select"
                                prop:value=move || edit_warranty.get()
                                on:change=move |ev| edit_warranty.set(event_target_value(&ev))
                            >
                                {WARRANTY_OPTIONS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| edit_open.set(false)>"Cancel"</button>
                        <button type="submit" class="tc-btn tc-btn-primary" disabled=move || busy.get()>"Save"</button>
                    </div>
                </form>
            </Modal>

            <Modal
                open=Signal::derive(move || override_open.get())
                title=Signal::derive(move || {
                    if override_clear_mode.get() {
                        "Clear warranty void override".to_string()
                    } else {
                        "Override warranty as void".to_string()
                    }
                })
                on_close=Callback::new(move |()| override_open.set(false))
                target="repair-warranty-override-modal"
            >
                <form class="tc-form" on:submit=submit_warranty_override>
                    <label class="tc-field">
                        <span>"Reason *"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            data-target="repair-warranty-override-reason"
                            prop:value=move || override_reason.get()
                            on:input=move |ev| override_reason.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| override_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="repair-warranty-override-submit"
                        >
                            "Confirm"
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
