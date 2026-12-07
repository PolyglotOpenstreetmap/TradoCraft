//! Shared HTTP security headers applied across `apps/api`, `apps/portal-api`, and `apps/mcp`.

use axum::http::header::{HeaderMap, HeaderName, HeaderValue};

/// Content-Security-Policy for the built Leptos WebAssembly UI served under `/app/`.
pub const WEB_UI_CSP: &str = "default-src 'self'; \
    script-src 'self' 'wasm-unsafe-eval' https://cdn.jsdelivr.net; \
    style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: blob:; \
    media-src 'self' blob:; \
    font-src 'self' data:; \
    connect-src 'self' https: http://localhost:* http://127.0.0.1:*; \
    frame-ancestors 'none'; \
    base-uri 'self'; \
    form-action 'self'";

/// Inserts baseline security headers without overwriting stricter handler-specific values
/// (such as the SVG sandbox `Content-Security-Policy` on image endpoints).
pub fn apply_security_headers(headers: &mut HeaderMap, path: &str) {
    headers
        .entry(HeaderName::from_static("x-content-type-options"))
        .or_insert(HeaderValue::from_static("nosniff"));
    headers
        .entry(HeaderName::from_static("referrer-policy"))
        .or_insert(HeaderValue::from_static("no-referrer"));
    headers
        .entry(HeaderName::from_static("x-frame-options"))
        .or_insert(HeaderValue::from_static("DENY"));
    if path == "/app" || path.starts_with("/app/") {
        headers
            .entry(HeaderName::from_static("content-security-policy"))
            .or_insert(HeaderValue::from_static(WEB_UI_CSP));
    }
}
