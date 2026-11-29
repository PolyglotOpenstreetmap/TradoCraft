//! Standalone Customer Portal shell and context, separate from the staff `AppShell`.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use tradocraft_api_client::portal::PortalProfile;
use tradocraft_api_client::{Client, Session};

use crate::api::resolve_base_url;
use crate::components::shell::app_href;
use crate::state::AppContext;

/// Reads a key from `window.location.hash` (`#token=...&rating=...`).
pub(crate) fn fragment_param(name: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(hash) = web_sys::window().and_then(|w| w.location().hash().ok()) {
            let trimmed = hash.trim_start_matches('#');
            for part in trimmed.split('&') {
                if let Some((k, v)) = part.split_once('=') {
                    if k == name && !v.trim().is_empty() {
                        return Some(v.trim().to_string());
                    }
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = name;
    None
}

/// Builds a portal [`Client`] using the given base URL and optional portal bearer token.
pub fn portal_api_client(base_url: &str, token: Option<&str>) -> Client {
    let resolved = resolve_base_url(base_url);
    match token {
        Some(t) if !t.trim().is_empty() => Client::from_session(Session::bearer(resolved, t)),
        _ => Client::from_session(Session::anonymous(resolved)),
    }
}

/// Shared portal session state across `/portal/*` routes.
#[derive(Clone, Copy)]
pub struct PortalContext {
    pub base_url: RwSignal<String>,
    pub token: RwSignal<Option<String>>,
    pub profile: RwSignal<Option<PortalProfile>>,
    pub session_gen: RwSignal<u64>,
}

impl PortalContext {
    pub fn new(initial_base_url: String) -> Self {
        Self {
            base_url: RwSignal::new(initial_base_url),
            token: RwSignal::new(None),
            profile: RwSignal::new(None),
            session_gen: RwSignal::new(0),
        }
    }

    pub fn client(&self) -> Client {
        portal_api_client(
            &self.base_url.get_untracked(),
            self.token.get_untracked().as_deref(),
        )
    }

    pub fn sign_out(&self) {
        let tok = self.token.get_untracked();
        let base = self.base_url.get_untracked();
        self.session_gen.update(|g| *g = g.wrapping_add(1));
        self.token.set(None);
        self.profile.set(None);
        if let Some(t) = tok {
            let client = portal_api_client(&base, Some(&t));
            spawn_local(async move {
                let _ = client.delete_portal_session().await;
            });
        }
    }
}

/// Standalone Customer Portal shell (no staff sidebar, inbox/todo/worker probes, or staff nav).
#[component]
pub fn PortalShell(children: Children) -> impl IntoView {
    let app_ctx = expect_context::<AppContext>();
    let initial_base = app_ctx.draft_connection.with_untracked(|c| match c {
        crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
        crate::api::ConnectionMode::MockDemo => String::new(),
    });
    let portal = use_context::<PortalContext>().unwrap_or_else(|| {
        let p = PortalContext::new(initial_base);
        provide_context(p);
        p
    });

    view! {
        <div class="tc-portal-shell" data-target="portal-shell" style="min-height: 100vh; display: flex; flex-direction: column;">
            <header style="display: flex; align-items: center; justify-content: space-between; padding: var(--space-sm) var(--space-md); border-bottom: 1px solid var(--outline-variant); background: var(--surface-container);">
                <div style="display: flex; align-items: center; gap: var(--space-md);">
                    <strong data-target="portal-brand">"TradoCraft Customer Portal"</strong>
                    <nav style="display: flex; gap: var(--space-xs); flex-wrap: wrap;" aria-label="Portal navigation" data-target="portal-nav">
                        <A href=app_href("/portal") attr:class="tc-btn tc-btn-sm tc-btn-ghost">"Orders & Tickets"</A>
                        <A href=app_href("/portal/repairs") attr:class="tc-btn tc-btn-sm tc-btn-ghost" attr:data-target="portal-nav-repairs">"Repairs"</A>
                        <A href=app_href("/portal/help") attr:class="tc-btn tc-btn-sm tc-btn-ghost" attr:data-target="portal-nav-help">"Help & KB"</A>
                        <A href=app_href("/portal/profile") attr:class="tc-btn tc-btn-sm tc-btn-ghost" attr:data-target="portal-nav-profile">"Profile"</A>
                    </nav>
                </div>
                <div style="display: flex; align-items: center; gap: var(--space-xs);">
                    {move || portal.profile.get().map(|p| view! {
                        <span class="tc-muted" style="font-size: 12px;" data-target="portal-user-label">
                            {format!("{} ({})", p.full_name, p.customer_name)}
                        </span>
                    })}
                    <Show when=move || portal.token.with(Option::is_some)>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="portal-shell-signout"
                            on:click=move |_| portal.sign_out()
                        >
                            "Sign out"
                        </button>
                    </Show>
                </div>
            </header>
            <main style="flex: 1; padding: var(--space-md); max-width: 1120px; width: 100%; margin: 0 auto;">
                {children()}
            </main>
        </div>
    }
}

/// Minimal unauthenticated public shell for `/csat/:token` and `/unsubscribe`.
#[component]
pub fn PublicShell(children: Children) -> impl IntoView {
    view! {
        <div class="tc-public-shell" data-target="public-shell" style="min-height: 100vh; display: flex; flex-direction: column;">
            <header style="padding: var(--space-sm) var(--space-md); border-bottom: 1px solid var(--outline-variant); background: var(--surface-container);">
                <strong>"TradoCraft"</strong>
            </header>
            <main style="flex: 1; padding: var(--space-lg); max-width: 640px; width: 100%; margin: 0 auto;">
                {children()}
            </main>
        </div>
    }
}
