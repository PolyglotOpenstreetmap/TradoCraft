//! Goods Receipt read-only detail screen (`/goods-receipts/:id`).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use tradocraft_api_client::suppliers::GoodsReceiptDetail;
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::shell::app_href;
use crate::state::AppContext;

#[component]
pub fn GoodsReceiptDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let gr_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let loading = RwSignal::new(false);
    let gr = RwSignal::new(Option::<GoodsReceiptDetail>::None);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));

    Effect::new(move |_| {
        let _ = reload.get();
        let Some(id) = gr_id.get() else {
            return;
        };
        if !is_signed_in.get() {
            let _ = guard.bump();
            loading.set(false);
            gr.set(None);
            return;
        }
        let gen = guard.bump();
        loading.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.get_goods_receipt(id).await },
            move |res| {
                if !guard.is_current(gen) {
                    return;
                }
                let _ = set_alive(loading, false);
                match res {
                    Ok(detail) => {
                        let _ = set_alive(gr, Some(detail));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    view! {
        <div data-target="gr-detail-page">
            <Show
                when=move || gr_id.get().is_some()
                fallback=|| view! {
                    <div class="tc-card" data-target="gr-invalid-id">
                        <h2 class="tc-page-title" style="font-size: 16px;">"Invalid goods receipt ID"</h2>
                        <A href=app_href("/purchasing?tab=orders") attr:class="tc-btn tc-btn-primary tc-btn-sm">
                            "Back to Purchase Orders"
                        </A>
                    </div>
                }
            >
                <Show
                    when=move || is_signed_in.get()
                    fallback=|| view! {
                        <div class="tc-card">
                            <p style="margin: 0 0 var(--space-md);">"Sign in to view this goods receipt."</p>
                            <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                        </div>
                    }
                >
                    <div class="tc-page-header">
                        <div>
                            <span class="tc-badge">"Goods Receipt"</span>
                            <h1 class="tc-page-title" data-target="gr-detail-number">
                                {move || gr.get().map(|d| d.number).unwrap_or_else(|| "Goods Receipt".to_string())}
                            </h1>
                        </div>
                        <div class="tc-header-actions">
                            {move || gr.get().map(|d| view! {
                                <A
                                    href=app_href(&format!("/purchase-orders/{}", d.purchase_order_id))
                                    attr:class="tc-btn tc-btn-sm"
                                    attr:data-target="gr-open-po"
                                >
                                    {format!("Open {}", d.purchase_order_number)}
                                </A>
                            })}
                            <button
                                type="button"
                                class="tc-btn tc-btn-sm"
                                data-target="gr-refresh"
                                disabled=move || loading.get()
                                on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                            >
                                "Refresh"
                            </button>
                        </div>
                    </div>

                    <FeedbackView fb prefix="gr-detail" />

                    {move || {
                        if loading.get() && gr.with(Option::is_none) {
                            return view! { <div class="tc-card">"Loading goods receipt…"</div> }.into_any();
                        }
                        let Some(d) = gr.get() else {
                            return view! { <div></div> }.into_any();
                        };
                        let text_or_dash = |s: String| if s.trim().is_empty() { "—".to_string() } else { s };
                        view! {
                            <div style="display: flex; flex-direction: column; gap: var(--space-lg);">
                                <div class="tc-card">
                                    <div class="tc-detail-grid">
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Supplier"</span>
                                            <span>{d.supplier_name}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Purchase Order"</span>
                                            <span class="tc-mono">{d.purchase_order_number}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Received at"</span>
                                            <span class="tc-mono">{format_timestamp(d.received_date)}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Carrier"</span>
                                            <span>{text_or_dash(d.carrier)}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Tracking number"</span>
                                            <span class="tc-mono">{text_or_dash(d.tracking_number)}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Supplier delivery note"</span>
                                            <span class="tc-mono">{text_or_dash(d.supplier_delivery_note)}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Notes"</span>
                                            <span>{text_or_dash(d.notes)}</span>
                                        </div>
                                    </div>
                                </div>

                                <div class="tc-card">
                                    <h2 class="tc-page-title" style="font-size: 16px; margin-bottom: var(--space-md);">"Received lines"</h2>
                                    <div class="tc-table-wrap">
                                        <table class="tc-table" data-target="gr-lines-table">
                                            <thead>
                                                <tr>
                                                    <th>"Product"</th>
                                                    <th class="tc-num">"Quantity received"</th>
                                                    <th>"Lot number"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {d.lines.into_iter().map(|line| view! {
                                                    <tr data-target=format!("gr-line-{}", line.id)>
                                                        <td>
                                                            <div class="tc-mono">{line.product_code}</div>
                                                            <div style="font-size: 11px; color: var(--on-surface-variant);">{line.product_name}</div>
                                                        </td>
                                                        <td class="tc-num tc-mono">{line.quantity_received.normalize().to_string()}</td>
                                                        <td class="tc-mono">{line.lot_number.unwrap_or_else(|| "—".to_string())}</td>
                                                    </tr>
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            </div>
                        }.into_any()
                    }}
                </Show>
            </Show>
        </div>
    }
}
