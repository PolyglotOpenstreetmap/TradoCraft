//! In-app previews of operator-provisioned import scripts.
use std::collections::BTreeMap;
use std::path::{Path as FsPath, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::{fs, process::Command, sync::Semaphore, time::timeout};
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa_axum::router::OpenApiRouter;
use uuid::Uuid;

use crate::routes::{file_bytes, file_meta};

const MAX_BYTES: usize = 8 * 1024 * 1024;
static SLOTS: Semaphore = Semaphore::const_new(2);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreviewInput {
    #[serde(default)]
    files: BTreeMap<String, Uuid>,
    #[serde(default)]
    dates: BTreeMap<String, chrono::NaiveDate>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum InputKind {
    File,
    Date,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Input {
    key: String,
    label: String,
    kind: InputKind,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Script {
    id: String,
    label: String,
    #[serde(skip_serializing)]
    executable: PathBuf,
    inputs: Vec<Input>,
    outputs: Vec<String>,
}

fn safe_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

async fn scripts() -> AppResult<BTreeMap<String, Script>> {
    let mut result = BTreeMap::new();
    let Some(dir) = std::env::var_os("TRADOCRAFT_SCRIPT_DIR") else {
        return Ok(result);
    };
    let mut entries = fs::read_dir(dir).await.map_err(runner_error)?;
    while let Some(entry) = entries.next_entry().await.map_err(runner_error)? {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        if entry.metadata().await.map_err(runner_error)?.len() > 16_384 {
            return Err(runner_error("script manifest exceeds its size limit"));
        }
        let script: Script = serde_json::from_slice(&fs::read(path).await.map_err(runner_error)?)
            .map_err(runner_error)?;
        let mut keys = std::collections::BTreeSet::new();
        if !safe_name(&script.id)
            || !script.executable.is_absolute()
            || script.inputs.len() > 16
            || script.outputs.len() > 16
            || !script
                .inputs
                .iter()
                .all(|input| safe_name(&input.key) && keys.insert(&input.key))
            || !script.outputs.iter().all(|output| safe_name(output))
            || result.insert(script.id.clone(), script).is_some()
        {
            return Err(runner_error("invalid or duplicate script manifest"));
        }
    }
    Ok(result)
}

async fn catalog(user: CurrentUser) -> AppResult<Json<Value>> {
    user.require(Permission::ImportsAdmin)?;
    Ok(Json(json!(scripts()
        .await?
        .into_values()
        .collect::<Vec<_>>())))
}

fn runner_error(error: impl std::fmt::Display) -> AppError {
    tracing::warn!(%error, "import script runner failed");
    AppError::ConflictCode(
        "script_failed",
        "The import script could not generate a preview.".into(),
    )
}

async fn preview(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<String>,
    Json(input): Json<PreviewInput>,
) -> AppResult<Json<Value>> {
    user.require(Permission::ImportsAdmin)?;
    let script = scripts()
        .await?
        .remove(&id)
        .ok_or(AppError::NotFound("import script"))?;
    if input.files.len() + input.dates.len() != script.inputs.len() {
        return Err(AppError::Validation("Fill in all script inputs.".into()));
    }
    let _slot = SLOTS.try_acquire().map_err(|_| {
        AppError::ConflictCode("script_busy", "The import script runner is busy.".into())
    })?;
    let scratch = tempfile::tempdir().map_err(runner_error)?;
    let mut total = 0;
    let mut args = Vec::new();
    for field in &script.inputs {
        let missing = || AppError::Validation(format!("Missing input {}", field.label));
        let file = match field.kind {
            InputKind::Date => {
                args.push(input.dates.get(&field.key).ok_or_else(missing)?.to_string());
                continue;
            }
            InputKind::File => *input.files.get(&field.key).ok_or_else(missing)?,
        };
        let meta = file_meta(&state.db, user.company_id, file).await?;
        if meta.format != "csv" || meta.size_bytes < 0 || meta.size_bytes as u64 > MAX_BYTES as u64
        {
            return Err(AppError::Validation(
                "Script inputs must be CSV files within the size limit.".into(),
            ));
        }
        total += meta.size_bytes as usize;
        if total > MAX_BYTES {
            return Err(AppError::Validation(
                "The CSV inputs may total at most 8 MiB.".into(),
            ));
        }
        let bytes = file_bytes(&state.db, &state.blobs, user.company_id, file).await?;
        if bytes.len() as i64 != meta.size_bytes {
            return Err(runner_error("stored import file size changed"));
        }
        let filename = format!("input-{}.csv", field.key);
        fs::write(scratch.path().join(&filename), bytes)
            .await
            .map_err(runner_error)?;
        args.push(filename);
    }

    let status = timeout(
        Duration::from_secs(20),
        Command::new(script.executable)
            .current_dir(scratch.path())
            .env_clear()
            .args(args)
            .arg("preview")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .status(),
    )
    .await
    .map_err(runner_error)?
    .map_err(runner_error)?;
    if !matches!(status.code(), Some(0 | 2)) {
        return Err(runner_error(status));
    }
    let files = outputs(&scratch.path().join("preview"), &script.outputs).await?;
    tracing::info!(company_id = %user.company_id, user_id = %user.user_id, script = %id, "import script preview");
    Ok(Json(
        json!({"has_issues": status.code() == Some(2), "files": files}),
    ))
}

async fn outputs<'a>(dir: &FsPath, names: &'a [String]) -> AppResult<BTreeMap<&'a str, String>> {
    let mut result = BTreeMap::new();
    let mut total = 0;
    for filename in names {
        let path = dir.join(filename);
        let metadata = fs::symlink_metadata(&path).await.map_err(runner_error)?;
        total += metadata.len();
        if !metadata.is_file() || total > MAX_BYTES as u64 {
            return Err(runner_error("invalid or oversized output"));
        }
        result.insert(
            filename.as_str(),
            fs::read_to_string(path).await.map_err(runner_error)?,
        );
    }
    Ok(result)
}

pub(crate) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/imports/scripts", get(catalog))
        .route("/imports/scripts/{id}/preview", post(preview))
}
