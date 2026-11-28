//! Repairs, workshop departments, warranty checks, incoming packages, and repair intake
//! (`/api/v1/repairs/...`, `/api/v1/departments/...`, `/api/v1/packages/...`).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Workshop department member (OpenAPI schema `Member`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepartmentMember {
    pub user_id: Uuid,
    pub display_name: String,
}

/// Workshop department (OpenAPI schema `Department`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Department {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
    pub active: bool,
    pub members: Vec<DepartmentMember>,
    pub open_repairs: i64,
}

/// Create/update payload for `POST/PUT /api/v1/departments` (OpenAPI schema `DepartmentInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepartmentInput {
    pub code: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_user_ids: Option<Vec<Uuid>>,
}

/// Customer repair record (OpenAPI schema `Repair`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repair {
    pub id: Uuid,
    pub number: String,
    /// `announced | received | routed | in_progress | waiting_customer | waiting_parts | completed | shipped | cancelled`
    pub status: String,
    /// `low | normal | high | urgent`
    pub priority: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    #[serde(default)]
    pub contact_id: Option<Uuid>,
    #[serde(default)]
    pub contact_name: Option<String>,
    #[serde(default)]
    pub ticket_id: Option<Uuid>,
    #[serde(default)]
    pub ticket_number: Option<String>,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub product_code: Option<String>,
    pub product_description: String,
    pub serial_number: String,
    pub fault_description: String,
    pub customer_reference: String,
    /// `unknown | in_warranty | out_of_warranty | void`
    pub warranty: String,
    /// `unknown | in_warranty | out_of_warranty`
    pub warranty_auto: String,
    pub warranty_overridden: bool,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    pub findings: String,
    pub diagnosis: String,
    #[serde(default)]
    pub department_id: Option<Uuid>,
    #[serde(default)]
    pub department_name: Option<String>,
    #[serde(default)]
    pub assigned_user_id: Option<Uuid>,
    #[serde(default)]
    pub assigned_name: Option<String>,
    /// `staff | portal | package`
    pub source: String,
    pub photo_count: i64,
    #[serde(default)]
    pub received_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Repair audit event (OpenAPI schema `RepairEvent`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairEvent {
    pub id: Uuid,
    pub kind: String,
    #[serde(default)]
    pub from_status: Option<String>,
    #[serde(default)]
    pub to_status: Option<String>,
    #[serde(default)]
    pub from_department: Option<String>,
    #[serde(default)]
    pub to_department: Option<String>,
    pub note: String,
    pub actor_name: String,
    pub created_at: DateTime<Utc>,
}

/// Photo metadata attached to a repair or incoming package (OpenAPI schema `Photo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairPhoto {
    pub id: Uuid,
    pub caption: String,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: i32,
    pub uploader_name: String,
    pub created_at: DateTime<Utc>,
}

/// Full repair view with event timeline and photos (OpenAPI schema `RepairDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairDetail {
    pub repair: Repair,
    pub events: Vec<RepairEvent>,
    pub photos: Vec<RepairPhoto>,
}

/// Paginated response for `GET /api/v1/repairs` (OpenAPI schema `RepairPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairPage {
    pub items: Vec<Repair>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/repairs`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListRepairsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Request body for `POST /api/v1/repairs` (OpenAPI schema `NewRepairInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewRepairInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warranty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub announced: Option<bool>,
}

/// Request body for `PUT /api/v1/repairs/{id}` (OpenAPI schema `RepairInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_number: Option<String>,
    pub fault_description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    pub warranty: String,
    pub priority: String,
}

/// Request body for `POST /api/v1/repairs/{id}/status` (OpenAPI schema `StatusInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairStatusInput {
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Request body for `POST /api/v1/repairs/{id}/route` (OpenAPI schema `RouteInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairRouteInput {
    pub department_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assigned_user_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Request body for `POST /api/v1/repairs/{id}/notes` (OpenAPI schema `RepairNoteInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairNoteInput {
    pub note: String,
}

/// Request body for `PUT /api/v1/repairs/{id}/findings` (OpenAPI schema `FindingsInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingsInput {
    pub findings: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnosis: Option<String>,
}

/// Request body for `PUT /api/v1/repairs/{id}/serial-unit` (OpenAPI schema `SerialUnitInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialUnitInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear: Option<bool>,
}

/// Serial unit reference returned by warranty checks (OpenAPI schema `SerialUnitRef`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialUnitRef {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub serial_number: String,
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    #[serde(default)]
    pub warranty_until: Option<NaiveDate>,
}

/// Automatic warranty calculation & override state (OpenAPI schema `RepairWarranty`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairWarranty {
    pub repair_id: Uuid,
    pub warranty: String,
    pub auto: String,
    #[serde(default)]
    pub auto_until: Option<NaiveDate>,
    #[serde(default)]
    pub auto_at: Option<DateTime<Utc>>,
    pub compared_with: NaiveDate,
    pub arrived: bool,
    #[serde(default)]
    pub serial_unit: Option<SerialUnitRef>,
    pub candidates: Vec<SerialUnitRef>,
    pub overridden: bool,
    #[serde(default)]
    pub override_by: Option<Uuid>,
    #[serde(default)]
    pub override_by_name: Option<String>,
    #[serde(default)]
    pub override_at: Option<DateTime<Utc>>,
    pub override_reason: String,
}

/// Request body for `PUT/DELETE /api/v1/repairs/{id}/warranty/override`
/// (OpenAPI schema `WarrantyOverrideInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarrantyOverrideInput {
    pub reason: String,
}

/// Query parameters for uploading photos (`POST /api/v1/repairs/{id}/photos` and
/// `POST /api/v1/packages/{id}/photos`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PhotoUploadParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<Uuid>,
}

/// Incoming parcel at dock / intake (OpenAPI schema `Package`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub id: Uuid,
    pub number: String,
    /// `registered | opened | linked | closed`
    pub status: String,
    /// `repair | other | return_to_sender`
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    #[serde(default)]
    pub customer_name: Option<String>,
    pub sender_name: String,
    pub carrier: String,
    pub tracking_number: String,
    pub parcel_count: i32,
    /// `intact | damaged | opened | wet`
    pub condition: String,
    pub condition_note: String,
    pub customer_reference: String,
    pub received_by: Uuid,
    pub received_by_name: String,
    pub received_at: DateTime<Utc>,
    #[serde(default)]
    pub opened_by: Option<Uuid>,
    #[serde(default)]
    pub opened_by_name: Option<String>,
    #[serde(default)]
    pub opened_at: Option<DateTime<Utc>>,
    pub notes: String,
    pub photo_count: i64,
    pub repair_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Package timeline event (OpenAPI schema `PackageEvent`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageEvent {
    pub id: Uuid,
    pub kind: String,
    #[serde(default)]
    pub from_status: Option<String>,
    #[serde(default)]
    pub to_status: Option<String>,
    #[serde(default)]
    pub repair_id: Option<Uuid>,
    #[serde(default)]
    pub repair_number: Option<String>,
    pub note: String,
    pub actor_name: String,
    pub created_at: DateTime<Utc>,
}

/// Summary of a repair linked to a package (OpenAPI schema `PackageRepairRef`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageRepairRef {
    pub id: Uuid,
    pub number: String,
    pub status: String,
    pub customer_name: String,
    pub product_description: String,
    pub serial_number: String,
    pub linked_at: DateTime<Utc>,
    #[serde(default)]
    pub linked_by_name: Option<String>,
}

/// Detailed incoming package view (OpenAPI schema `PackageDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageDetail {
    pub package: Package,
    pub photos: Vec<RepairPhoto>,
    pub events: Vec<PackageEvent>,
    pub repairs: Vec<PackageRepairRef>,
}

/// Paginated response for `GET /api/v1/packages` (OpenAPI schema `PackagePage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackagePage {
    pub items: Vec<Package>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/packages`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListPackagesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Create/update payload for `POST/PUT /api/v1/packages` (OpenAPI schema `PackageInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parcel_count: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Open parcel payload for `POST /api/v1/packages/{id}/open` (OpenAPI schema `PackageOpenInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageOpenInput {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Close parcel payload for `POST /api/v1/packages/{id}/close` (OpenAPI schema `PackageCloseInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageCloseInput {
    pub note: String,
}

/// Query parameters for `GET /api/v1/packages/{id}/repair-suggestions`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct RepairSuggestionsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

/// Ranked announced repair suggestion (OpenAPI schema `RepairSuggestion`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairSuggestion {
    pub repair: Repair,
    pub score: i32,
    pub reasons: Vec<String>,
}

/// Suggestions returned by `GET /api/v1/packages/{id}/repair-suggestions`
/// (OpenAPI schema `PackageRepairSuggestions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageRepairSuggestions {
    pub suggestions: Vec<RepairSuggestion>,
    #[serde(default)]
    pub proposed_customer_id: Option<Uuid>,
    #[serde(default)]
    pub proposed_customer_name: Option<String>,
}

/// Nested payload to create a repair from an incoming package (OpenAPI schema `PackageNewRepairInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageNewRepairInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
}

/// Request body for `POST /api/v1/packages/{id}/repairs` (OpenAPI schema `PackageRepairLinkInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageRepairLinkInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_repair: Option<PackageNewRepairInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm_customer_mismatch: Option<bool>,
}

impl Client {
    /// Lists workshop departments (`GET /api/v1/departments`).
    pub async fn list_departments(&self) -> Result<Vec<Department>, ApiError> {
        self.get_json("/api/v1/departments", &()).await
    }

    /// Creates a workshop department (`POST /api/v1/departments`).
    pub async fn create_department(&self, req: &DepartmentInput) -> Result<Department, ApiError> {
        self.post_json("/api/v1/departments", req).await
    }

    /// Updates a workshop department (`PUT /api/v1/departments/{id}`).
    pub async fn update_department(
        &self,
        id: Uuid,
        req: &DepartmentInput,
    ) -> Result<Department, ApiError> {
        self.put_json(&format!("/api/v1/departments/{id}"), req)
            .await
    }

    /// Lists repairs (`GET /api/v1/repairs`).
    pub async fn list_repairs(&self, params: &ListRepairsParams) -> Result<RepairPage, ApiError> {
        self.get_json("/api/v1/repairs", params).await
    }

    /// Creates a repair (`POST /api/v1/repairs`).
    pub async fn create_repair(&self, req: &NewRepairInput) -> Result<RepairDetail, ApiError> {
        self.post_json("/api/v1/repairs", req).await
    }

    /// Fetches a single repair (`GET /api/v1/repairs/{id}`).
    pub async fn get_repair(&self, id: Uuid) -> Result<RepairDetail, ApiError> {
        self.get_json(&format!("/api/v1/repairs/{id}"), &()).await
    }

    /// Updates editable repair metadata (`PUT /api/v1/repairs/{id}`).
    pub async fn update_repair(
        &self,
        id: Uuid,
        req: &RepairInput,
    ) -> Result<RepairDetail, ApiError> {
        self.put_json(&format!("/api/v1/repairs/{id}"), req).await
    }

    /// Saves workshop findings and diagnosis (`PUT /api/v1/repairs/{id}/findings`).
    pub async fn update_repair_findings(
        &self,
        id: Uuid,
        req: &FindingsInput,
    ) -> Result<RepairDetail, ApiError> {
        self.put_json(&format!("/api/v1/repairs/{id}/findings"), req)
            .await
    }

    /// Adds a repair note (`POST /api/v1/repairs/{id}/notes`).
    pub async fn add_repair_note(
        &self,
        id: Uuid,
        req: &RepairNoteInput,
    ) -> Result<RepairDetail, ApiError> {
        self.post_json(&format!("/api/v1/repairs/{id}/notes"), req)
            .await
    }

    /// Routes a repair to a department (`POST /api/v1/repairs/{id}/route`).
    pub async fn route_repair(
        &self,
        id: Uuid,
        req: &RepairRouteInput,
    ) -> Result<RepairDetail, ApiError> {
        self.post_json(&format!("/api/v1/repairs/{id}/route"), req)
            .await
    }

    /// Links or clears the engineering serial unit (`PUT /api/v1/repairs/{id}/serial-unit`).
    pub async fn set_repair_serial_unit(
        &self,
        id: Uuid,
        req: &SerialUnitInput,
    ) -> Result<RepairDetail, ApiError> {
        self.put_json(&format!("/api/v1/repairs/{id}/serial-unit"), req)
            .await
    }

    /// Changes repair workflow status (`POST /api/v1/repairs/{id}/status`).
    pub async fn change_repair_status(
        &self,
        id: Uuid,
        req: &RepairStatusInput,
    ) -> Result<RepairDetail, ApiError> {
        self.post_json(&format!("/api/v1/repairs/{id}/status"), req)
            .await
    }

    /// Fetches warranty state & candidates (`GET /api/v1/repairs/{id}/warranty`).
    pub async fn get_repair_warranty(&self, id: Uuid) -> Result<RepairWarranty, ApiError> {
        self.get_json(&format!("/api/v1/repairs/{id}/warranty"), &())
            .await
    }

    /// Overrides warranty as void (`PUT /api/v1/repairs/{id}/warranty/override`).
    pub async fn override_repair_warranty(
        &self,
        id: Uuid,
        req: &WarrantyOverrideInput,
    ) -> Result<RepairDetail, ApiError> {
        self.put_json(&format!("/api/v1/repairs/{id}/warranty/override"), req)
            .await
    }

    /// Clears a warranty void override (`DELETE /api/v1/repairs/{id}/warranty/override`).
    pub async fn clear_repair_warranty_override(
        &self,
        id: Uuid,
        req: &WarrantyOverrideInput,
    ) -> Result<RepairDetail, ApiError> {
        self.delete_json_with_body(&format!("/api/v1/repairs/{id}/warranty/override"), req)
            .await
    }

    /// Re-evaluates automatic warranty (`POST /api/v1/repairs/{id}/warranty/recheck`).
    pub async fn recheck_repair_warranty(&self, id: Uuid) -> Result<RepairWarranty, ApiError> {
        self.post_empty_json(&format!("/api/v1/repairs/{id}/warranty/recheck"))
            .await
    }

    /// Lists packages linked to a repair (`GET /api/v1/repairs/{id}/packages`).
    pub async fn list_repair_packages(&self, id: Uuid) -> Result<Vec<Package>, ApiError> {
        self.get_json(&format!("/api/v1/repairs/{id}/packages"), &())
            .await
    }

    /// Suggests matching packages for a repair (`GET /api/v1/repairs/{id}/package-suggestions`).
    pub async fn get_repair_package_suggestions(&self, id: Uuid) -> Result<Vec<Package>, ApiError> {
        self.get_json(&format!("/api/v1/repairs/{id}/package-suggestions"), &())
            .await
    }

    /// Uploads a repair photo (`POST /api/v1/repairs/{id}/photos`).
    pub async fn upload_repair_photo(
        &self,
        id: Uuid,
        params: &PhotoUploadParams,
        bytes: Vec<u8>,
    ) -> Result<RepairDetail, ApiError> {
        self.post_bytes(&format!("/api/v1/repairs/{id}/photos"), params, bytes)
            .await
    }

    /// Downloads a repair photo (`GET /api/v1/repairs/{id}/photos/{photo_id}`).
    pub async fn get_repair_photo(&self, id: Uuid, photo_id: Uuid) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!("/api/v1/repairs/{id}/photos/{photo_id}"))
            .await
    }

    /// Lists repairs linked to a helpdesk ticket (`GET /api/v1/tickets/{id}/repairs`).
    pub async fn list_ticket_repairs(&self, ticket_id: Uuid) -> Result<Vec<Repair>, ApiError> {
        self.get_json(&format!("/api/v1/tickets/{ticket_id}/repairs"), &())
            .await
    }

    /// Lists incoming packages (`GET /api/v1/packages`).
    pub async fn list_packages(
        &self,
        params: &ListPackagesParams,
    ) -> Result<PackagePage, ApiError> {
        self.get_json("/api/v1/packages", params).await
    }

    /// Registers an incoming package (`POST /api/v1/packages`).
    pub async fn create_package(&self, req: &PackageInput) -> Result<PackageDetail, ApiError> {
        self.post_json("/api/v1/packages", req).await
    }

    /// Fetches incoming package detail (`GET /api/v1/packages/{id}`).
    pub async fn get_package(&self, id: Uuid) -> Result<PackageDetail, ApiError> {
        self.get_json(&format!("/api/v1/packages/{id}"), &()).await
    }

    /// Updates an incoming package (`PUT /api/v1/packages/{id}`).
    pub async fn update_package(
        &self,
        id: Uuid,
        req: &PackageInput,
    ) -> Result<PackageDetail, ApiError> {
        self.put_json(&format!("/api/v1/packages/{id}"), req).await
    }

    /// Opens an incoming package (`POST /api/v1/packages/{id}/open`).
    pub async fn open_package(
        &self,
        id: Uuid,
        req: &PackageOpenInput,
    ) -> Result<PackageDetail, ApiError> {
        self.post_json(&format!("/api/v1/packages/{id}/open"), req)
            .await
    }

    /// Closes an incoming package (`POST /api/v1/packages/{id}/close`).
    pub async fn close_package(
        &self,
        id: Uuid,
        req: &PackageCloseInput,
    ) -> Result<PackageDetail, ApiError> {
        self.post_json(&format!("/api/v1/packages/{id}/close"), req)
            .await
    }

    /// Uploads a package photo (`POST /api/v1/packages/{id}/photos`).
    pub async fn upload_package_photo(
        &self,
        id: Uuid,
        params: &PhotoUploadParams,
        bytes: Vec<u8>,
    ) -> Result<PackageDetail, ApiError> {
        self.post_bytes(&format!("/api/v1/packages/{id}/photos"), params, bytes)
            .await
    }

    /// Downloads a package photo (`GET /api/v1/packages/{id}/photos/{photo_id}`).
    pub async fn get_package_photo(&self, id: Uuid, photo_id: Uuid) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!("/api/v1/packages/{id}/photos/{photo_id}"))
            .await
    }

    /// Fetches ranked repair suggestions for an incoming package
    /// (`GET /api/v1/packages/{id}/repair-suggestions`).
    pub async fn get_package_repair_suggestions(
        &self,
        id: Uuid,
        params: &RepairSuggestionsParams,
    ) -> Result<PackageRepairSuggestions, ApiError> {
        self.get_json(&format!("/api/v1/packages/{id}/repair-suggestions"), params)
            .await
    }

    /// Links an existing repair or creates & links a new repair from a package
    /// (`POST /api/v1/packages/{id}/repairs`).
    pub async fn link_package_repair(
        &self,
        id: Uuid,
        req: &PackageRepairLinkInput,
    ) -> Result<RepairDetail, ApiError> {
        self.post_json(&format!("/api/v1/packages/{id}/repairs"), req)
            .await
    }

    /// Unlinks a repair from an incoming package (`DELETE /api/v1/packages/{id}/repairs/{repair_id}`).
    pub async fn unlink_package_repair(
        &self,
        id: Uuid,
        repair_id: Uuid,
    ) -> Result<PackageDetail, ApiError> {
        self.delete_json(&format!("/api/v1/packages/{id}/repairs/{repair_id}"))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_repair_and_package_inputs_cleanly() {
        let new_rep = NewRepairInput {
            customer_id: Some(Uuid::nil()),
            product_description: Some("Pump X".to_string()),
            announced: Some(true),
            ..Default::default()
        };
        let v = serde_json::to_value(&new_rep).unwrap();
        assert_eq!(v["announced"], true);
        assert!(v.get("ticket_id").is_none());

        let link = PackageRepairLinkInput {
            new_repair: Some(PackageNewRepairInput {
                product_description: Some("Valve".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let lv = serde_json::to_value(&link).unwrap();
        assert_eq!(lv["new_repair"]["product_description"], "Valve");
        assert!(lv.get("repair_id").is_none());
    }

    #[test]
    fn decodes_repair_warranty_and_package_detail() {
        let json = serde_json::json!({
            "repair_id": Uuid::nil(),
            "warranty": "in_warranty",
            "auto": "in_warranty",
            "auto_until": "2028-01-01",
            "auto_at": null,
            "compared_with": "2026-11-28",
            "arrived": true,
            "serial_unit": null,
            "candidates": [],
            "overridden": false,
            "override_by": null,
            "override_by_name": null,
            "override_at": null,
            "override_reason": ""
        });
        let w: RepairWarranty = serde_json::from_value(json).unwrap();
        assert_eq!(w.warranty, "in_warranty");
        assert!(w.arrived);
    }
}
