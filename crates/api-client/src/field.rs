//! Field service jobs, tasks, work logs, parts, equipment, signatures, reports, and
//! maintenance contracts (`/api/v1/field/...`).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Technician assigned to a field service job or visit template (OpenAPI schema `Technician`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldTechnician {
    pub user_id: Uuid,
    pub display_name: String,
}

/// Site contact phone number (OpenAPI schema `SitePhone`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SitePhone {
    pub label: String,
    pub number: String,
}

/// Checklist item on a field service job (OpenAPI schema `Task`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobTask {
    pub id: Uuid,
    pub position: i32,
    pub description: String,
    pub done: bool,
    #[serde(default)]
    pub done_by_name: Option<String>,
    #[serde(default)]
    pub done_at: Option<DateTime<Utc>>,
}

/// Technician work or travel time log entry (OpenAPI schema `WorkLog`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkLog {
    pub id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    /// `work | travel`
    pub kind: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub minutes: i32,
    pub notes: String,
}

/// Photo metadata attached to a field service job (OpenAPI schema `JobPhoto`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobPhoto {
    pub id: Uuid,
    pub caption: String,
    pub filename: String,
    pub uploader_name: String,
    pub created_at: DateTime<Utc>,
}

/// Installed serial unit serviced on a job or covered by a contract (OpenAPI schema `JobEquipment`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobEquipment {
    pub serial_unit_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub serial_number: String,
    pub status: String,
    #[serde(default)]
    pub warranty_until: Option<NaiveDate>,
    pub warranty_note: String,
    /// `in_warranty | expired | unknown`
    pub warranty_status: String,
}

/// Part recorded against a field service job (OpenAPI schema `JobPart`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobPart {
    pub id: Uuid,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub product_code: Option<String>,
    pub description: String,
    pub quantity: Decimal,
    pub unit: String,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default)]
    pub serial_number: Option<String>,
    pub billable: bool,
    #[serde(default)]
    pub added_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Customer sign-off or refusal record on a field job (OpenAPI schema `JobSignature`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobSignature {
    pub signer_name: String,
    pub declined: bool,
    pub decline_reason: String,
    pub has_image: bool,
    #[serde(default)]
    pub captured_by_name: Option<String>,
    pub signed_at: DateTime<Utc>,
}

/// Field service job summary/header (OpenAPI schema `Job`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub id: Uuid,
    pub number: String,
    /// `installation | maintenance | repair | inspection | other`
    pub kind: String,
    /// `planned | in_progress | completed | cancelled`
    pub status: String,
    /// `low | normal | high | urgent`
    pub priority: String,
    pub title: String,
    pub instructions: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    #[serde(default)]
    pub contact_id: Option<Uuid>,
    #[serde(default)]
    pub contact_name: Option<String>,
    #[serde(default)]
    pub ticket_id: Option<Uuid>,
    #[serde(default)]
    pub repair_id: Option<Uuid>,
    pub site_name: String,
    pub street: String,
    pub postal_code: String,
    pub city: String,
    pub country_code: String,
    pub address: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub maps_url: Option<String>,
    #[serde(default)]
    pub scheduled_start: Option<DateTime<Utc>>,
    #[serde(default)]
    pub scheduled_end: Option<DateTime<Utc>>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub completed_at: Option<DateTime<Utc>>,
    pub completion_notes: String,
    pub technicians: Vec<FieldTechnician>,
    pub tasks_total: i64,
    pub tasks_done: i64,
    #[serde(default)]
    pub contract_id: Option<Uuid>,
    #[serde(default)]
    pub contract_number: Option<String>,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub report_sent_at: Option<DateTime<Utc>>,
    pub report_sent_to: String,
}

/// Full field job details (OpenAPI schema `JobDetail`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JobDetail {
    pub job: Job,
    pub contact_phones: Vec<SitePhone>,
    pub tasks: Vec<JobTask>,
    pub work_logs: Vec<WorkLog>,
    pub photos: Vec<JobPhoto>,
    pub equipment: Vec<JobEquipment>,
    pub parts: Vec<JobPart>,
    #[serde(default)]
    pub signature: Option<JobSignature>,
    pub work_minutes: i64,
    pub travel_minutes: i64,
}

/// Query parameters for `GET /api/v1/field/jobs`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListFieldJobsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub technician: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime<Utc>>,
}

/// Create/update payload for `POST/PUT /api/v1/field/jobs` (OpenAPI schema `JobInput`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct JobInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    pub customer_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_start: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_end: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technician_ids: Option<Vec<Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tasks: Option<Vec<String>>,
}

/// Request body for `POST /api/v1/field/jobs/{id}/tasks` (OpenAPI schema `TaskInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskInput {
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<Uuid>,
}

/// Request body for `POST /api/v1/field/jobs/{id}/tasks/{task_id}/done` (OpenAPI schema `DoneInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoneInput {
    pub done: bool,
}

/// Request body for `POST /api/v1/field/jobs/{id}/complete` (OpenAPI schema `CompleteInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompleteInput {
    pub notes: String,
}

/// Request body for `POST /api/v1/field/jobs/{id}/cancel` (OpenAPI schema `ReasonInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReasonInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Request body for `POST /api/v1/field/jobs/{id}/work-logs` (OpenAPI schema `WorkLogInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkLogInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Request body for `POST /api/v1/field/jobs/{id}/equipment` (OpenAPI schema `EquipmentInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentInput {
    pub serial_unit_id: Uuid,
}

/// Request body for `POST /api/v1/field/jobs/{id}/parts` (OpenAPI schema `PartInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billable: Option<bool>,
}

/// Query parameters for `POST /api/v1/field/jobs/{id}/photos`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct JobPhotoUploadParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<Uuid>,
}

/// Query parameters for `POST /api/v1/field/jobs/{id}/signature`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SignatureUploadParams {
    pub signer_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<Uuid>,
}

/// Request body for `POST /api/v1/field/jobs/{id}/signature/declined`
/// (OpenAPI schema `DeclinedInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclinedInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signer_name: Option<String>,
    pub reason: String,
}

/// Query parameters for `GET /api/v1/field/jobs/{id}/report`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct JobReportParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// Job summary nested under [`CustomerEquipment`] (OpenAPI schema `EquipmentJob`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentJob {
    pub id: Uuid,
    pub number: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    #[serde(default)]
    pub scheduled_start: Option<DateTime<Utc>>,
    #[serde(default)]
    pub completed_at: Option<DateTime<Utc>>,
}

/// Installed customer equipment unit with service history (OpenAPI schema `CustomerEquipment`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerEquipment {
    pub serial_unit_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub serial_number: String,
    pub status: String,
    #[serde(default)]
    pub warranty_until: Option<NaiveDate>,
    pub warranty_note: String,
    pub warranty_status: String,
    pub jobs: Vec<EquipmentJob>,
}

/// Maintenance contract summary (OpenAPI schema `ContractSummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractSummary {
    pub id: Uuid,
    pub number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub title: String,
    /// `draft | active | suspended | ended`
    pub status: String,
    pub start_date: NaiveDate,
    #[serde(default)]
    pub end_date: Option<NaiveDate>,
    pub auto_renew: bool,
    #[serde(default)]
    pub response_hours: Option<i32>,
    #[serde(default)]
    pub resolution_hours: Option<i32>,
    pub open_jobs: i64,
}

/// Scheduled visit template inside a maintenance contract (OpenAPI schema `VisitTemplate`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitTemplate {
    pub id: Uuid,
    pub position: i32,
    pub kind: String,
    pub title: String,
    pub instructions: String,
    pub tasks: Vec<String>,
    /// `weeks | months | months_list`
    pub recurrence: String,
    pub interval_n: i32,
    pub months: Vec<i32>,
    pub anchor_date: NaiveDate,
    pub lead_days: i32,
    pub technicians: Vec<FieldTechnician>,
    #[serde(default)]
    pub estimated_minutes: Option<i32>,
    pub active: bool,
    #[serde(default)]
    pub next_due: Option<NaiveDate>,
}

/// Full maintenance contract detail (OpenAPI schema `ContractDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractDetail {
    pub id: Uuid,
    pub number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub title: String,
    pub status: String,
    pub start_date: NaiveDate,
    #[serde(default)]
    pub end_date: Option<NaiveDate>,
    pub auto_renew: bool,
    #[serde(default)]
    pub response_hours: Option<i32>,
    #[serde(default)]
    pub resolution_hours: Option<i32>,
    pub open_jobs: i64,
    #[serde(default)]
    pub contact_id: Option<Uuid>,
    #[serde(default)]
    pub contact_name: Option<String>,
    pub site_name: String,
    pub street: String,
    pub postal_code: String,
    pub city: String,
    pub country_code: String,
    pub notes: String,
    pub equipment: Vec<JobEquipment>,
    pub visit_templates: Vec<VisitTemplate>,
    pub created_at: DateTime<Utc>,
}

/// Visit template input inside [`ContractInput`] (OpenAPI schema `TemplateInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tasks: Option<Vec<String>>,
    pub recurrence: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_n: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub months: Option<Vec<i32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_days: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technician_ids: Option<Vec<Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_minutes: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

/// Create/update payload for `POST/PUT /api/v1/field/contracts` (OpenAPI schema `ContractInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractInput {
    pub customer_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    pub title: String,
    pub start_date: NaiveDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_renew: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_hours: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_hours: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipment_ids: Option<Vec<Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visit_templates: Option<Vec<TemplateInput>>,
}

/// Query parameters for `GET /api/v1/field/contracts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListContractsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
}

/// Query parameters for `GET /api/v1/field/contracts/{id}/upcoming`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct UpcomingVisitsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}

/// Upcoming preventive visit computed from a contract's templates (OpenAPI schema `UpcomingVisit`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpcomingVisit {
    pub template_id: Uuid,
    pub title: String,
    pub kind: String,
    pub due_date: NaiveDate,
    pub generate_on: NaiveDate,
    #[serde(default)]
    pub job_id: Option<Uuid>,
    #[serde(default)]
    pub job_number: Option<String>,
}

impl Client {
    /// Lists field jobs (`GET /api/v1/field/jobs`).
    pub async fn list_field_jobs(
        &self,
        params: &ListFieldJobsParams,
    ) -> Result<Vec<Job>, ApiError> {
        self.get_json("/api/v1/field/jobs", params).await
    }

    /// Lists jobs assigned to the signed-in technician (`GET /api/v1/field/my-jobs`).
    pub async fn list_my_field_jobs(&self) -> Result<Vec<Job>, ApiError> {
        self.get_json("/api/v1/field/my-jobs", &()).await
    }

    /// Creates a field job (`POST /api/v1/field/jobs`).
    pub async fn create_field_job(&self, req: &JobInput) -> Result<JobDetail, ApiError> {
        self.post_json("/api/v1/field/jobs", req).await
    }

    /// Fetches field job detail (`GET /api/v1/field/jobs/{id}`).
    pub async fn get_field_job(&self, id: Uuid) -> Result<JobDetail, ApiError> {
        self.get_json(&format!("/api/v1/field/jobs/{id}"), &())
            .await
    }

    /// Updates a field job (`PUT /api/v1/field/jobs/{id}`).
    pub async fn update_field_job(&self, id: Uuid, req: &JobInput) -> Result<JobDetail, ApiError> {
        self.put_json(&format!("/api/v1/field/jobs/{id}"), req)
            .await
    }

    /// Starts a planned field job (`POST /api/v1/field/jobs/{id}/start`).
    pub async fn start_field_job(&self, id: Uuid) -> Result<JobDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/field/jobs/{id}/start"))
            .await
    }

    /// Completes a field job (`POST /api/v1/field/jobs/{id}/complete`).
    pub async fn complete_field_job(
        &self,
        id: Uuid,
        req: &CompleteInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(&format!("/api/v1/field/jobs/{id}/complete"), req)
            .await
    }

    /// Cancels a field job (`POST /api/v1/field/jobs/{id}/cancel`).
    pub async fn cancel_field_job(
        &self,
        id: Uuid,
        req: &ReasonInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(&format!("/api/v1/field/jobs/{id}/cancel"), req)
            .await
    }

    /// Reopens a completed/cancelled field job (`POST /api/v1/field/jobs/{id}/reopen`).
    pub async fn reopen_field_job(&self, id: Uuid) -> Result<JobDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/field/jobs/{id}/reopen"))
            .await
    }

    /// Adds a checklist task to a job (`POST /api/v1/field/jobs/{id}/tasks`).
    pub async fn add_field_job_task(
        &self,
        id: Uuid,
        req: &TaskInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(&format!("/api/v1/field/jobs/{id}/tasks"), req)
            .await
    }

    /// Toggles a checklist task's completion (`POST /api/v1/field/jobs/{id}/tasks/{task_id}/done`).
    pub async fn set_field_job_task_done(
        &self,
        id: Uuid,
        task_id: Uuid,
        req: &DoneInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(
            &format!("/api/v1/field/jobs/{id}/tasks/{task_id}/done"),
            req,
        )
        .await
    }

    /// Logs work or travel time (`POST /api/v1/field/jobs/{id}/work-logs`).
    pub async fn add_field_job_work_log(
        &self,
        id: Uuid,
        req: &WorkLogInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(&format!("/api/v1/field/jobs/{id}/work-logs"), req)
            .await
    }

    /// Adds a part to a field job (`POST /api/v1/field/jobs/{id}/parts`).
    pub async fn add_field_job_part(
        &self,
        id: Uuid,
        req: &PartInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(&format!("/api/v1/field/jobs/{id}/parts"), req)
            .await
    }

    /// Removes a part from a field job (`DELETE /api/v1/field/jobs/{id}/parts/{part_id}`).
    pub async fn delete_field_job_part(
        &self,
        id: Uuid,
        part_id: Uuid,
    ) -> Result<JobDetail, ApiError> {
        self.delete_json(&format!("/api/v1/field/jobs/{id}/parts/{part_id}"))
            .await
    }

    /// Links an installed serial unit to a field job (`POST /api/v1/field/jobs/{id}/equipment`).
    pub async fn add_field_job_equipment(
        &self,
        id: Uuid,
        req: &EquipmentInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(&format!("/api/v1/field/jobs/{id}/equipment"), req)
            .await
    }

    /// Unlinks an installed serial unit from a field job
    /// (`DELETE /api/v1/field/jobs/{id}/equipment/{serial_unit_id}`).
    pub async fn delete_field_job_equipment(
        &self,
        id: Uuid,
        serial_unit_id: Uuid,
    ) -> Result<JobDetail, ApiError> {
        self.delete_json(&format!(
            "/api/v1/field/jobs/{id}/equipment/{serial_unit_id}"
        ))
        .await
    }

    /// Uploads a photo to a field job (`POST /api/v1/field/jobs/{id}/photos`).
    pub async fn upload_field_job_photo(
        &self,
        id: Uuid,
        params: &JobPhotoUploadParams,
        bytes: Vec<u8>,
    ) -> Result<JobDetail, ApiError> {
        self.post_bytes(&format!("/api/v1/field/jobs/{id}/photos"), params, bytes)
            .await
    }

    /// Downloads a field job photo (`GET /api/v1/field/jobs/{id}/photos/{photo_id}`).
    pub async fn get_field_job_photo(&self, id: Uuid, photo_id: Uuid) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!("/api/v1/field/jobs/{id}/photos/{photo_id}"))
            .await
    }

    /// Uploads a PNG customer signature (`POST /api/v1/field/jobs/{id}/signature`).
    pub async fn upload_field_job_signature(
        &self,
        id: Uuid,
        params: &SignatureUploadParams,
        png_bytes: Vec<u8>,
    ) -> Result<JobDetail, ApiError> {
        self.post_bytes_with_content_type(
            &format!("/api/v1/field/jobs/{id}/signature"),
            params,
            "image/png",
            png_bytes,
        )
        .await
    }

    /// Downloads the customer signature PNG (`GET /api/v1/field/jobs/{id}/signature`).
    pub async fn get_field_job_signature(&self, id: Uuid) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!("/api/v1/field/jobs/{id}/signature"))
            .await
    }

    /// Records that the customer declined to sign (`POST /api/v1/field/jobs/{id}/signature/declined`).
    pub async fn decline_field_job_signature(
        &self,
        id: Uuid,
        req: &DeclinedInput,
    ) -> Result<JobDetail, ApiError> {
        self.post_json(&format!("/api/v1/field/jobs/{id}/signature/declined"), req)
            .await
    }

    /// Downloads the field service PDF report (`GET /api/v1/field/jobs/{id}/report`).
    pub async fn get_field_job_report(
        &self,
        id: Uuid,
        params: &JobReportParams,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_query(&format!("/api/v1/field/jobs/{id}/report"), params)
            .await
    }

    /// Emails the field service PDF report to the customer (`POST /api/v1/field/jobs/{id}/report/send`).
    pub async fn send_field_job_report(&self, id: Uuid) -> Result<JobDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/field/jobs/{id}/report/send"))
            .await
    }

    /// Lists installed equipment and job history for a customer
    /// (`GET /api/v1/field/customers/{id}/equipment`).
    pub async fn list_customer_equipment(
        &self,
        customer_id: Uuid,
    ) -> Result<Vec<CustomerEquipment>, ApiError> {
        self.get_json(
            &format!("/api/v1/field/customers/{customer_id}/equipment"),
            &(),
        )
        .await
    }

    /// Lists maintenance contracts (`GET /api/v1/field/contracts`).
    pub async fn list_field_contracts(
        &self,
        params: &ListContractsParams,
    ) -> Result<Vec<ContractSummary>, ApiError> {
        self.get_json("/api/v1/field/contracts", params).await
    }

    /// Creates a maintenance contract (`POST /api/v1/field/contracts`).
    pub async fn create_field_contract(
        &self,
        req: &ContractInput,
    ) -> Result<ContractDetail, ApiError> {
        self.post_json("/api/v1/field/contracts", req).await
    }

    /// Fetches maintenance contract detail (`GET /api/v1/field/contracts/{id}`).
    pub async fn get_field_contract(&self, id: Uuid) -> Result<ContractDetail, ApiError> {
        self.get_json(&format!("/api/v1/field/contracts/{id}"), &())
            .await
    }

    /// Updates a maintenance contract (`PUT /api/v1/field/contracts/{id}`).
    pub async fn update_field_contract(
        &self,
        id: Uuid,
        req: &ContractInput,
    ) -> Result<ContractDetail, ApiError> {
        self.put_json(&format!("/api/v1/field/contracts/{id}"), req)
            .await
    }

    /// Activates a draft/suspended contract (`POST /api/v1/field/contracts/{id}/activate`).
    pub async fn activate_field_contract(&self, id: Uuid) -> Result<ContractDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/field/contracts/{id}/activate"))
            .await
    }

    /// Suspends an active contract (`POST /api/v1/field/contracts/{id}/suspend`).
    pub async fn suspend_field_contract(&self, id: Uuid) -> Result<ContractDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/field/contracts/{id}/suspend"))
            .await
    }

    /// Ends a contract (`POST /api/v1/field/contracts/{id}/end`).
    pub async fn end_field_contract(&self, id: Uuid) -> Result<ContractDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/field/contracts/{id}/end"))
            .await
    }

    /// Lists generated jobs for a contract (`GET /api/v1/field/contracts/{id}/jobs`).
    pub async fn list_field_contract_jobs(&self, id: Uuid) -> Result<Vec<Job>, ApiError> {
        self.get_json(&format!("/api/v1/field/contracts/{id}/jobs"), &())
            .await
    }

    /// Lists upcoming scheduled visits for a contract (`GET /api/v1/field/contracts/{id}/upcoming`).
    pub async fn list_field_contract_upcoming(
        &self,
        id: Uuid,
        params: &UpcomingVisitsParams,
    ) -> Result<Vec<UpcomingVisit>, ApiError> {
        self.get_json(&format!("/api/v1/field/contracts/{id}/upcoming"), params)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_job_and_contract_inputs_cleanly() {
        let job = JobInput {
            customer_id: Uuid::nil(),
            title: "Annual check".to_string(),
            kind: Some("maintenance".to_string()),
            ..Default::default()
        };
        let v = serde_json::to_value(&job).unwrap();
        assert_eq!(v["title"], "Annual check");
        assert!(v.get("ticket_id").is_none());

        let part = PartInput {
            description: "Filter".to_string().into(),
            quantity: Decimal::new(25, 1),
            billable: Some(true),
            ..Default::default()
        };
        let pv = serde_json::to_value(&part).unwrap();
        assert_eq!(pv["quantity"], "2.5");
    }

    #[test]
    fn decodes_contract_detail_and_customer_equipment() {
        let json = serde_json::json!({
            "id": Uuid::nil(),
            "number": "MC-2026-0001",
            "customer_id": Uuid::nil(),
            "customer_name": "Acme",
            "title": "Service SLA",
            "status": "active",
            "start_date": "2026-01-01",
            "end_date": null,
            "auto_renew": true,
            "response_hours": 24,
            "resolution_hours": 72,
            "open_jobs": 1,
            "contact_id": null,
            "contact_name": null,
            "site_name": "Plant 1",
            "street": "Main 1",
            "postal_code": "1000",
            "city": "Brussels",
            "country_code": "BE",
            "notes": "",
            "equipment": [],
            "visit_templates": [],
            "created_at": "2026-01-01T00:00:00Z"
        });
        let detail: ContractDetail = serde_json::from_value(json).unwrap();
        assert_eq!(detail.number, "MC-2026-0001");
        assert!(detail.auto_renew);
    }
}
