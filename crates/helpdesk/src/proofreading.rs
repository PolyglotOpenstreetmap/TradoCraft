//! Optional, deployment-wide proofreading and writing-tool settings for staff composers.

use std::sync::LazyLock;
use std::time::Duration;

use axum::Json;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(8))
        .build()
        .expect("proofreading HTTP client")
});

#[derive(Serialize, Deserialize, ToSchema)]
struct WritingTool {
    label: String,
    url: String,
}

#[derive(Serialize, ToSchema)]
struct WritingSettings {
    proofreading: bool,
    tools: Vec<WritingTool>,
}

#[derive(Deserialize, ToSchema)]
struct ProofreadingInput {
    text: String,
    language: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct ProofreadingResult {
    matches: Vec<ProofreadingMatch>,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct ProofreadingMatch {
    message: String,
    offset: usize,
    length: usize,
    replacements: Vec<Replacement>,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct Replacement {
    value: String,
}

fn endpoint() -> Option<Url> {
    let url = Url::parse(&std::env::var("LANGUAGETOOL_CHECK_URL").ok()?).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none())
    .then_some(url)
}

fn external_tools() -> Vec<WritingTool> {
    let configured = std::env::var("WRITING_TOOLS_JSON")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            r#"[{"label":"DeepL Write","url":"https://www.deepl.com/en/products/write"}]"#.into()
        });
    serde_json::from_str::<Vec<WritingTool>>(&configured)
        .unwrap_or_default()
        .into_iter()
        .filter(|tool| {
            !tool.label.trim().is_empty()
                && Url::parse(&tool.url).is_ok_and(|url| {
                    url.scheme() == "https"
                        && url.host().is_some()
                        && url.username().is_empty()
                        && url.password().is_none()
                })
        })
        .collect()
}

#[utoipa::path(get, path = "/helpdesk/writing-settings", tag = "helpdesk",
    responses((status = 200, body = WritingSettings)))]
async fn settings(user: CurrentUser) -> AppResult<Json<WritingSettings>> {
    user.require(Permission::HelpdeskWrite)?;
    Ok(Json(WritingSettings {
        proofreading: endpoint().is_some(),
        tools: external_tools(),
    }))
}

#[utoipa::path(post, path = "/helpdesk/proofreading", tag = "helpdesk",
    request_body = ProofreadingInput, responses((status = 200, body = ProofreadingResult)))]
async fn check(
    user: CurrentUser,
    Json(input): Json<ProofreadingInput>,
) -> AppResult<Json<ProofreadingResult>> {
    user.require(Permission::HelpdeskWrite)?;
    if input.text.trim().is_empty() || input.text.len() > 32_000 {
        return Err(AppError::Validation(
            "Enter between 1 and 32,000 bytes of text.".into(),
        ));
    }
    let language = match input.language.as_str() {
        "en" => "en-GB",
        "nl" => "nl",
        "fr" => "fr",
        "de" => "de-DE",
        "es" => "es",
        other
            if other.len() <= 16
                && !other.is_empty()
                && other.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-') =>
        {
            other
        }
        _ => {
            return Err(AppError::Validation(
                "Choose a valid writing language.".into(),
            ))
        }
    };
    let unavailable = || {
        AppError::ConflictCode(
            "proofreading_unavailable",
            "The proofreading service is unavailable. Contact your TradoCraft administrator."
                .into(),
        )
    };
    let Some(url) = endpoint() else {
        return Err(unavailable());
    };
    let mut response = HTTP
        .post(url)
        .form(&[("text", input.text.as_str()), ("language", language)])
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| unavailable())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| unavailable())? {
        if bytes.len() + chunk.len() > 2_000_000 {
            return Err(unavailable());
        }
        bytes.extend_from_slice(&chunk);
    }
    let mut result: ProofreadingResult =
        serde_json::from_slice(&bytes).map_err(|_| unavailable())?;
    result.matches.truncate(100);
    for suggestion in &mut result.matches {
        suggestion.replacements.truncate(5);
    }
    Ok(Json(result))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(settings))
        .routes(routes!(check))
}
