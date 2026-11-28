//! Annual customer rebates management (`/finance?tab=customer-rebates`, gated on
//! `rebates.admin`): schedules/tiers, customer assignment, historical turnover, rate review/approval,
//! and invoice rebate wording templates.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::customer_billing::{
    RebateAssignmentInput, RebateHistoricalInput, RebateHistoricalTotal, RebateRateApprovalInput,
    RebateRateReview, RebateSchedule, RebateScheduleInput, RebateSettings, RebateTier,
    RebateWording,
};
use tradocraft_api_client::customers::{Customer, ListCustomersParams};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{
    api_picker_search, format_decimal_clean, DecimalInput, SearchPicker,
};
use crate::components::modal::Modal;
use crate::pages::finance::current_year;
use crate::pages::{parse_decimal, parse_i32};
use crate::state::AppContext;

const DEFAULT_LANGS: &[(&str, &str)] = &[
    ("en", "English"),
    ("nl", "Nederlands"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("es", "Español"),
];

#[derive(Clone, Copy)]
struct TierDraft {
    key: u64,
    threshold: RwSignal<String>,
    rate: RwSignal<String>,
}

#[derive(Clone, Copy)]
struct WordingDraft {
    lang: &'static str,
    label: &'static str,
    active: RwSignal<String>,
    highest: RwSignal<String>,
}

#[component]
pub fn RebatesSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let schedules = RwSignal::new(Vec::<RebateSchedule>::new());
    let settings = RwSignal::new(Option::<RebateSettings>::None);
    let show_on_invoices = RwSignal::new(false);
    let wordings = DEFAULT_LANGS
        .iter()
        .map(|(code, lbl)| WordingDraft {
            lang: code,
            label: lbl,
            active: RwSignal::new(String::new()),
            highest: RwSignal::new(String::new()),
        })
        .collect::<Vec<_>>();
    let wordings_sv = StoredValue::new(wordings.clone());

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // Schedule modal
    let sched_open = RwSignal::new(false);
    let sched_edit_id = RwSignal::new(Option::<Uuid>::None);
    let sched_name = RwSignal::new(String::new());
    let sched_year = RwSignal::new(current_year().to_string());
    let next_tier_key = RwSignal::new(1_u64);
    let sched_tiers = RwSignal::new(Vec::<TierDraft>::new());
    let sched_fb = Feedback::new();

    // Selected customer section
    let picked_customer = RwSignal::new(Option::<Customer>::None);
    let assigned_schedule = RwSignal::new(String::new());
    let history = RwSignal::new(Vec::<RebateHistoricalTotal>::new());
    let rate_year = RwSignal::new(current_year().to_string());
    let rate_review = RwSignal::new(Option::<RebateRateReview>::None);

    // Historical turnover modal
    let hist_open = RwSignal::new(false);
    let hist_year = RwSignal::new((current_year() - 1).to_string());
    let hist_sales = RwSignal::new("0".to_string());
    let hist_cutoff = RwSignal::new(format!("{}-12-31", current_year() - 1));
    let hist_fb = Feedback::new();

    // Wording modal
    let wording_open = RwSignal::new(false);
    let wording_fb = Feedback::new();

    let can_admin = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("rebates.admin"))
        })
    });

    let apply_settings = Callback::new(move |s: RebateSettings| {
        show_on_invoices.set(s.show_on_invoices);
        let map: BTreeMap<String, RebateWording> = s
            .wording
            .iter()
            .cloned()
            .map(|w| (w.language.clone(), w))
            .collect();
        wordings_sv.with_value(|list| {
            for row in list {
                if let Some(entry) = map.get(row.lang) {
                    row.active.set(entry.active.clone());
                    row.highest.set(entry.highest.clone());
                } else {
                    row.active.set(String::new());
                    row.highest.set(String::new());
                }
            }
        });
        settings.set(Some(s));
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        if !can_admin.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            |client| async move {
                let s = client.get_rebate_settings().await?;
                let list = client.list_rebate_schedules().await?;
                Ok((s, list))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((s, list)) => {
                        apply_settings.run(s);
                        schedules.set(list);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let load_customer_rebates = Callback::new(move |customer: Customer| {
        let cid = customer.id;
        rate_review.set(None);
        assigned_schedule.set(String::new());
        history.set(Vec::new());
        fb.clear();
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let assign = client.get_customer_rebate_assignment(cid).await?;
                let hist = client.list_customer_rebate_history(cid).await?;
                Ok((assign, hist))
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok((assign, hist)) => {
                        assigned_schedule.set(assign.schedule_name.unwrap_or_default());
                        history.set(hist);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_schedule_modal = Callback::new(move |existing: Option<RebateSchedule>| {
        sched_fb.clear();
        match existing {
            Some(sc) => {
                sched_edit_id.set(Some(sc.id));
                sched_name.set(sc.name);
                sched_year.set(sc.effective_year.to_string());
                let mut rows = Vec::new();
                let mut k = next_tier_key.get_untracked();
                for t in sc.tiers {
                    rows.push(TierDraft {
                        key: k,
                        threshold: RwSignal::new(format_decimal_clean(t.threshold)),
                        rate: RwSignal::new(format_decimal_clean(t.rate)),
                    });
                    k += 1;
                }
                if rows.is_empty() {
                    rows.push(TierDraft {
                        key: k,
                        threshold: RwSignal::new("0".to_string()),
                        rate: RwSignal::new("0".to_string()),
                    });
                    k += 1;
                }
                next_tier_key.set(k);
                sched_tiers.set(rows);
            }
            None => {
                let k = next_tier_key.get_untracked();
                next_tier_key.set(k + 1);
                sched_edit_id.set(None);
                sched_name.set(String::new());
                sched_year.set(current_year().to_string());
                sched_tiers.set(vec![TierDraft {
                    key: k,
                    threshold: RwSignal::new("10000".to_string()),
                    rate: RwSignal::new("2".to_string()),
                }]);
            }
        }
        sched_open.set(true);
    });

    let submit_schedule = move |ev: SubmitEvent| {
        ev.prevent_default();
        sched_fb.clear();
        let name = sched_name.get_untracked().trim().to_string();
        if name.is_empty() {
            sched_fb.fail("Schedule name is required.");
            return;
        }
        let year = match parse_i32(
            "Effective year",
            &sched_year.get_untracked(),
            current_year(),
        ) {
            Ok(y) if y >= 1900 => y,
            Ok(_) => {
                sched_fb.fail("Effective year must be 1900 or later.");
                return;
            }
            Err(msg) => {
                sched_fb.fail(msg);
                return;
            }
        };
        let mut tiers = Vec::new();
        for t in sched_tiers.get_untracked() {
            let threshold = match parse_decimal(
                "Tier threshold",
                &t.threshold.get_untracked(),
                Decimal::ZERO,
            ) {
                Ok(v) if v >= Decimal::ZERO => v,
                Ok(_) => {
                    sched_fb.fail("Tier threshold cannot be negative.");
                    return;
                }
                Err(msg) => {
                    sched_fb.fail(msg);
                    return;
                }
            };
            let rate = match parse_decimal("Tier rate", &t.rate.get_untracked(), Decimal::ZERO) {
                Ok(v) if v >= Decimal::ZERO => v,
                Ok(_) => {
                    sched_fb.fail("Tier rate cannot be negative.");
                    return;
                }
                Err(msg) => {
                    sched_fb.fail(msg);
                    return;
                }
            };
            tiers.push(RebateTier { threshold, rate });
        }
        if tiers.is_empty() {
            sched_fb.fail("Add at least one rebate tier.");
            return;
        }
        let edit_id = sched_edit_id.get_untracked();
        let body = RebateScheduleInput {
            name,
            effective_year: year,
            tiers,
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                match edit_id {
                    Some(id) => client.update_rebate_schedule(id, &body).await,
                    None => client.create_rebate_schedule(&body).await,
                }
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        sched_open.set(false);
                        fb.ok(format!("Saved rebate schedule {}.", saved.name));
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        sched_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let on_assign_schedule = move |schedule_name: String| {
        let Some(cust) = picked_customer.get_untracked() else {
            return;
        };
        assigned_schedule.set(schedule_name.clone());
        let body = RebateAssignmentInput {
            schedule_name: (!schedule_name.trim().is_empty()).then_some(schedule_name),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.set_customer_rebate_assignment(cust.id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        assigned_schedule.set(saved.schedule_name.unwrap_or_default());
                        fb.ok("Updated customer rebate schedule assignment.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let on_review_rate = Callback::new(move |()| {
        let Some(cust) = picked_customer.get_untracked() else {
            return;
        };
        let year = match parse_i32("Rate year", &rate_year.get_untracked(), current_year()) {
            Ok(y) if y >= 1900 => y,
            Ok(_) => {
                fb.fail("Rate year must be 1900 or later.");
                return;
            }
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.get_customer_rebate_rates(cust.id, year).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(r) => rate_review.set(Some(r)),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let on_approve_rate = Callback::new(move |()| {
        let Some(cust) = picked_customer.get_untracked() else {
            return;
        };
        let Some(rev) = rate_review.get_untracked() else {
            return;
        };
        let body = RebateRateApprovalInput {
            rate_year: rev.rate_year,
            eligible_sales: rev.eligible_sales,
            proposed_rate: rev.proposed_rate,
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.approve_customer_rebate_rate(cust.id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        rate_review.set(Some(updated));
                        fb.ok("Approved customer annual rebate rate.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_history = move |ev: SubmitEvent| {
        ev.prevent_default();
        hist_fb.clear();
        let Some(cust) = picked_customer.get_untracked() else {
            hist_fb.fail("Select a customer first.");
            return;
        };
        let year = match parse_i32("Year", &hist_year.get_untracked(), current_year() - 1) {
            Ok(y) if y >= 1900 => y,
            Ok(_) => {
                hist_fb.fail("Year must be 1900 or later.");
                return;
            }
            Err(msg) => {
                hist_fb.fail(msg);
                return;
            }
        };
        let sales =
            match parse_decimal("Eligible sales", &hist_sales.get_untracked(), Decimal::ZERO) {
                Ok(v) if v >= Decimal::ZERO => v,
                Ok(_) => {
                    hist_fb.fail("Eligible sales cannot be negative.");
                    return;
                }
                Err(msg) => {
                    hist_fb.fail(msg);
                    return;
                }
            };
        let cutoff = match NaiveDate::parse_from_str(hist_cutoff.get_untracked().trim(), "%Y-%m-%d")
        {
            Ok(d) => d,
            Err(_) => {
                hist_fb.fail("Cutoff date must use YYYY-MM-DD format.");
                return;
            }
        };
        let body = RebateHistoricalInput {
            year,
            eligible_sales: sales,
            cutoff,
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.upsert_customer_rebate_history(cust.id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        hist_open.set(false);
                        fb.ok("Saved historical turnover balance.");
                        load_customer_rebates.run(cust);
                    }
                    Err(err) => {
                        hist_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_wording = move |ev: SubmitEvent| {
        ev.prevent_default();
        wording_fb.clear();
        let wording_vec = wordings_sv.with_value(|rows| {
            rows.iter()
                .map(|r| RebateWording {
                    language: r.lang.to_string(),
                    active: r.active.get_untracked(),
                    highest: r.highest.get_untracked(),
                })
                .collect::<Vec<_>>()
        });
        let body = RebateSettings {
            show_on_invoices: show_on_invoices.get_untracked(),
            wording: wording_vec,
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.update_rebate_settings(&body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        apply_settings.run(saved);
                        wording_open.set(false);
                        fb.ok("Saved rebate invoice wording settings.");
                    }
                    Err(err) => {
                        wording_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let search_customers = api_picker_search(ctx, |client, q| async move {
        let params = if q.trim().is_empty() {
            ListCustomersParams::default().limit(20)
        } else {
            ListCustomersParams::default().q(q).limit(20)
        };
        client.list_customers(&params).await.map(|p| p.items)
    });

    view! {
        <div data-target="customer-rebates-section">
            <FeedbackView fb prefix="customer-rebates" />

            <div class="tc-card" style="margin-bottom: var(--space-md);">
                <div class="tc-card-header">
                    <div>
                        <h2 class="tc-page-title" style="font-size: 17px; margin: 0;">"Annual Rebate Schedules"</h2>
                        <p class="tc-muted" style="margin: 4px 0 0;">
                            "Tiered turnover schedules, invoice footer wording, and per-customer rate approval."
                        </p>
                    </div>
                    <div class="tc-header-actions">
                        <button
                            type="button"
                            class="tc-btn"
                            disabled=move || settings.get().is_none() || busy.get()
                            data-target="rebate-wording-btn"
                            on:click=move |_| {
                                wording_fb.clear();
                                wording_open.set(true);
                            }
                        >
                            "Invoice wording"
                        </button>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="rebate-new-schedule-btn"
                            on:click=move |_| open_schedule_modal.run(None)
                        >
                            "+ New schedule"
                        </button>
                    </div>
                </div>

                <Show
                    when=move || !loading.get()
                    fallback=|| view! { <p class="tc-muted">"Loading rebate schedules…"</p> }
                >
                    <Show
                        when=move || schedules.with(|s| !s.is_empty())
                        fallback=|| view! { <p class="tc-muted" data-target="rebate-schedules-empty">"No rebate schedules configured yet."</p> }
                    >
                        <div class="tc-table-wrap">
                            <table class="tc-table" data-target="rebate-schedules-table">
                                <thead>
                                    <tr>
                                        <th>"Schedule"</th>
                                        <th>"Year"</th>
                                        <th>"Tiers"</th>
                                        <th></th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || schedules.get()
                                        key=|s| s.id
                                        children=move |s| {
                                            let s_edit = s.clone();
                                            let sid = s.id;
                                            let tiers_summary = s
                                                .tiers
                                                .iter()
                                                .map(|t| format!("≥ {} → {}%", t.threshold, t.rate))
                                                .collect::<Vec<_>>()
                                                .join(", ");
                                            view! {
                                                <tr data-target=format!("rebate-schedule-row-{sid}")>
                                                    <td><strong>{s.name}</strong></td>
                                                    <td>{s.effective_year}</td>
                                                    <td>{tiers_summary}</td>
                                                    <td style="text-align: right;">
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm"
                                                            data-target=format!("rebate-schedule-edit-{sid}")
                                                            on:click=move |_| open_schedule_modal.run(Some(s_edit.clone()))
                                                        >
                                                            "Edit"
                                                        </button>
                                                    </td>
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

            <div class="tc-card" data-target="rebate-customer-card">
                <h3 style="margin: 0 0 var(--space-sm); font-size: 16px;">"Customer Rebate Assignment & Rate Review"</h3>
                <div style="max-width: 460px; margin-bottom: var(--space-md);">
                    <SearchPicker
                        search=search_customers
                        selected=picked_customer
                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                        on_select=Callback::new(move |c: Option<Customer>| {
                            if let Some(cust) = c {
                                load_customer_rebates.run(cust);
                            } else {
                                assigned_schedule.set(String::new());
                                history.set(Vec::new());
                                rate_review.set(None);
                            }
                        })
                        label="Customer"
                        placeholder="Select customer…"
                        target="rebate-customer-picker"
                    />
                </div>

                {move || picked_customer.get().map(|cust| {
                    let sch_names = schedules
                        .get()
                        .into_iter()
                        .map(|s| s.name)
                        .collect::<Vec<_>>();
                    view! {
                        <div>
                            <p style="margin: 0 0 var(--space-sm);">
                                <strong>{format!("{} · {}", cust.code, cust.name)}</strong>
                            </p>
                            <div class="tc-form-row" style="margin-bottom: var(--space-md);">
                                <label class="tc-field">
                                    <span>"Assigned schedule"</span>
                                    <select
                                        class="tc-input"
                                        disabled=move || busy.get()
                                        data-target="rebate-customer-assignment"
                                        prop:value=move || assigned_schedule.get()
                                        on:change=move |ev| on_assign_schedule(event_target_value(&ev))
                                    >
                                        <option value="">"No schedule"</option>
                                        {sch_names.into_iter().map(|n| {
                                            let opt_val = n.clone();
                                            view! { <option value=opt_val>{n}</option> }
                                        }).collect_view()}
                                    </select>
                                </label>
                            </div>

                            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: var(--space-xs);">
                                <strong>"Historical Opening Turnover"</strong>
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-sm"
                                    disabled=move || busy.get()
                                    data-target="rebate-import-history-btn"
                                    on:click=move |_| {
                                        hist_fb.clear();
                                        hist_open.set(true);
                                    }
                                >
                                    "Import balance"
                                </button>
                            </div>

                            <Show
                                when=move || history.with(|h| !h.is_empty())
                                fallback=|| view! { <p class="tc-muted">"No historical balances recorded."</p> }
                            >
                                <div class="tc-table-wrap" style="margin-bottom: var(--space-md);">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Year"</th>
                                                <th>"Cutoff"</th>
                                                <th style="text-align: right;">"Eligible sales"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            <For
                                                each=move || history.get()
                                                key=|h| h.year
                                                children=|h| view! {
                                                    <tr>
                                                        <td>{h.year}</td>
                                                        <td>{h.cutoff.to_string()}</td>
                                                        <td style="text-align: right;">{h.eligible_sales.to_string()}</td>
                                                    </tr>
                                                }
                                            />
                                        </tbody>
                                    </table>
                                </div>
                            </Show>

                            <div class="tc-toolbar" style="margin-top: var(--space-md); align-items: flex-end;">
                                <label class="tc-field" style="width: 140px; margin: 0;">
                                    <span>"Rate review year"</span>
                                    <input
                                        class="tc-input"
                                        type="number"
                                        data-target="rebate-rate-year"
                                        prop:value=move || rate_year.get()
                                        on:input=move |ev| {
                                            rate_review.set(None);
                                            rate_year.set(event_target_value(&ev));
                                        }
                                    />
                                </label>
                                <button
                                    type="button"
                                    class="tc-btn"
                                    disabled=move || busy.get()
                                    data-target="rebate-review-rate-btn"
                                    on:click=move |_| on_review_rate.run(())
                                >
                                    "Review rate"
                                </button>
                            </div>

                            {move || rate_review.get().map(|rev| {
                                let can_approve_rate = rev.proposed_rate.is_some() && rev.approved_rate.is_none();
                                view! {
                                    <div class="tc-notice" style="margin-top: var(--space-sm); display: flex; justify-content: space-between; align-items: center; gap: 12px;" data-target="rebate-rate-review-box">
                                        <div>
                                            <strong>{format!("Year {}: ", rev.rate_year)}</strong>
                                            {rev.proposed_rate.map_or_else(
                                                || "No applicable rate calculated".to_string(),
                                                |pr| format!("Proposed {pr}%"),
                                            )}
                                            {rev.eligible_sales.map(|s| format!(" · Eligible sales: {s}")).unwrap_or_default()}
                                            {rev.approved_rate.map(|ar| format!(" · Approved: {ar}%")).unwrap_or_default()}
                                        </div>
                                        <Show when=move || can_approve_rate>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="rebate-approve-rate-btn"
                                                on:click=move |_| on_approve_rate.run(())
                                            >
                                                "Approve rate"
                                            </button>
                                        </Show>
                                    </div>
                                }
                            })}
                        </div>
                    }
                })}
            </div>

            // Create/Edit Rebate Schedule Modal
            <Modal
                open=Signal::derive(move || sched_open.get())
                title=Signal::derive(move || {
                    if sched_edit_id.get().is_some() {
                        "Edit rebate schedule".to_string()
                    } else {
                        "New rebate schedule".to_string()
                    }
                })
                on_close=Callback::new(move |()| sched_open.set(false))
                target="rebate-schedule-modal"
            >
                <FeedbackView fb=sched_fb prefix="rebate-schedule" />
                <form class="tc-form" on:submit=submit_schedule>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Name"</span>
                            <input
                                class="tc-input"
                                type="text"
                                required=true
                                data-target="rebate-schedule-name"
                                prop:value=move || sched_name.get()
                                on:input=move |ev| sched_name.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Effective year"</span>
                            <input
                                class="tc-input"
                                type="number"
                                required=true
                                data-target="rebate-schedule-year"
                                prop:value=move || sched_year.get()
                                on:input=move |ev| sched_year.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div style="display: flex; justify-content: space-between; align-items: center; margin: var(--space-sm) 0;">
                        <strong>"Tiers"</strong>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            on:click=move |_| {
                                let k = next_tier_key.get_untracked();
                                next_tier_key.set(k + 1);
                                sched_tiers.update(|rows| rows.push(TierDraft {
                                    key: k,
                                    threshold: RwSignal::new("0".to_string()),
                                    rate: RwSignal::new("0".to_string()),
                                }));
                            }
                        >
                            "+ Add tier"
                        </button>
                    </div>
                    <For
                        each=move || sched_tiers.get()
                        key=|row| row.key
                        children=move |row| {
                            let row_key = row.key;
                            view! {
                                <div class="tc-form-row" style="align-items: flex-end; margin-bottom: 8px;">
                                    <DecimalInput
                                        value=row.threshold
                                        scale=2
                                        label="Threshold"
                                        target=format!("rebate-tier-threshold-{row_key}")
                                    />
                                    <DecimalInput
                                        value=row.rate
                                        scale=2
                                        percentage_points=true
                                        label="Rate (%)"
                                        target=format!("rebate-tier-rate-{row_key}")
                                    />
                                    <button
                                        type="button"
                                        class="tc-btn tc-btn-sm tc-btn-danger"
                                        disabled=move || sched_tiers.with(|r| r.len() <= 1)
                                        on:click=move |_| sched_tiers.update(|rows| rows.retain(|r| r.key != row_key))
                                    >
                                        "Remove"
                                    </button>
                                </div>
                            }
                        }
                    />
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| sched_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="rebate-schedule-submit"
                        >
                            {move || if busy.get() { "Saving…" } else { "Save schedule" }}
                        </button>
                    </div>
                </form>
            </Modal>

            // Import Historical Balance Modal
            <Modal
                open=Signal::derive(move || hist_open.get())
                title=Signal::derive(|| "Import historical turnover".to_string())
                on_close=Callback::new(move |()| hist_open.set(false))
                target="rebate-history-modal"
            >
                <FeedbackView fb=hist_fb prefix="rebate-history" />
                <form class="tc-form" on:submit=submit_history>
                    <label class="tc-field">
                        <span>"Year"</span>
                        <input
                            class="tc-input"
                            type="number"
                            prop:value=move || hist_year.get()
                            on:input=move |ev| hist_year.set(event_target_value(&ev))
                        />
                    </label>
                    <DecimalInput value=hist_sales scale=2 label="Eligible sales" target="rebate-history-sales" />
                    <label class="tc-field">
                        <span>"Cutoff date (YYYY-MM-DD)"</span>
                        <input
                            class="tc-input"
                            type="date"
                            prop:value=move || hist_cutoff.get()
                            on:input=move |ev| hist_cutoff.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| hist_open.set(false)>"Cancel"</button>
                        <button type="submit" class="tc-btn tc-btn-primary" disabled=move || busy.get()>"Save"</button>
                    </div>
                </form>
            </Modal>

            // Wording & Visibility Modal
            <Modal
                open=Signal::derive(move || wording_open.get())
                title=Signal::derive(|| "Invoice rebate wording".to_string())
                on_close=Callback::new(move |()| wording_open.set(false))
                target="rebate-wording-modal"
            >
                <FeedbackView fb=wording_fb prefix="rebate-wording" />
                <form class="tc-form" on:submit=submit_wording>
                    <label style="display: flex; gap: 8px; align-items: center; margin-bottom: var(--space-sm);">
                        <input
                            type="checkbox"
                            data-target="rebate-show-on-invoices"
                            prop:checked=move || show_on_invoices.get()
                            on:change=move |ev| show_on_invoices.set(event_target_checked(&ev))
                        />
                        <span>"Show annual rebate progress on customer invoices"</span>
                    </label>
                    {wordings_sv.get_value().into_iter().map(|row| view! {
                        <div class="tc-card" style="margin-bottom: 8px; padding: var(--space-sm);">
                            <strong>{row.label}</strong>
                            <label class="tc-field">
                                <span>"Active tier template"</span>
                                <input
                                    class="tc-input"
                                    type="text"
                                    prop:value=move || row.active.get()
                                    on:input=move |ev| row.active.set(event_target_value(&ev))
                                />
                            </label>
                            <label class="tc-field">
                                <span>"Highest tier template"</span>
                                <input
                                    class="tc-input"
                                    type="text"
                                    prop:value=move || row.highest.get()
                                    on:input=move |ev| row.highest.set(event_target_value(&ev))
                                />
                            </label>
                        </div>
                    }).collect_view()}
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| wording_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="rebate-wording-submit"
                        >
                            "Save wording"
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
