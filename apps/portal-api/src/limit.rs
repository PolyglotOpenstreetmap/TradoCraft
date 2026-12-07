//! Re-exported from `tradocraft_core::rate_limit` so `apps/api` and `apps/portal-api` share one
//! token-bucket limiter and trusted-proxy `X-Forwarded-For` parser.

pub use tradocraft_core::rate_limit::*;
