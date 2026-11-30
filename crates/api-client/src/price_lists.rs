//! Price lists, chapters/groups tree, items, zone language assignments, export profiles,
//! export plan preview, and PDF/XLSX rendering (`/api/v1/price-lists/...`).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Behavior when an imported position has fewer segments than `import_group_levels`
/// (OpenAPI schema `ImportShortPosition`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportShortPosition {
    #[default]
    ShallowerGroup,
    Error,
}

impl ImportShortPosition {
    pub fn as_str(self) -> &'static str {
        match self {
            ImportShortPosition::ShallowerGroup => "shallower_group",
            ImportShortPosition::Error => "error",
        }
    }
}

/// Strategy when imported rows disagree on a group's title
/// (OpenAPI schema `ImportTitleConflict`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportTitleConflict {
    #[default]
    LowestPosition,
    FirstRow,
    Error,
}

impl ImportTitleConflict {
    pub fn as_str(self) -> &'static str {
        match self {
            ImportTitleConflict::LowestPosition => "lowest_position",
            ImportTitleConflict::FirstRow => "first_row",
            ImportTitleConflict::Error => "error",
        }
    }
}

/// Output format for price list rendering (OpenAPI schema `RenderFormat`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderFormat {
    #[default]
    Pdf,
    Xlsx,
}

impl RenderFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            RenderFormat::Pdf => "pdf",
            RenderFormat::Xlsx => "xlsx",
        }
    }

    pub fn mime_type(self) -> &'static str {
        match self {
            RenderFormat::Pdf => "application/pdf",
            RenderFormat::Xlsx => {
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            }
        }
    }
}

fn default_accent_color() -> String {
    "#1f4e79".to_string()
}

fn default_group_levels() -> i32 {
    2
}

fn default_true() -> bool {
    true
}

/// Presentation and import settings on a [`PriceList`] (OpenAPI schema `PriceListSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListSettings {
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    #[serde(default)]
    pub currency_symbol: String,
    #[serde(default)]
    pub footer_text: String,
    #[serde(default = "default_group_levels")]
    pub import_group_levels: i32,
    #[serde(default)]
    pub import_short_position: ImportShortPosition,
    #[serde(default)]
    pub import_title_conflict: ImportTitleConflict,
    #[serde(default = "default_true")]
    pub show_logo: bool,
    #[serde(default = "default_true")]
    pub show_unit: bool,
}

impl Default for PriceListSettings {
    fn default() -> Self {
        Self {
            accent_color: default_accent_color(),
            currency_symbol: String::new(),
            footer_text: String::new(),
            import_group_levels: default_group_levels(),
            import_short_position: ImportShortPosition::ShallowerGroup,
            import_title_conflict: ImportTitleConflict::LowestPosition,
            show_logo: true,
            show_unit: true,
        }
    }
}

/// Assigned zone and published languages for a price list (OpenAPI schema `PriceListZone`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListZone {
    pub price_zone_id: Uuid,
    pub price_zone_code: String,
    pub price_zone_name: String,
    pub languages: Vec<String>,
    pub sort_order: i32,
}

/// Zone assignment item for `PUT /api/v1/price-lists/{id}/zones`
/// (OpenAPI schema `PriceListZoneInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListZoneInput {
    pub price_zone_id: Uuid,
    pub languages: Vec<String>,
}

/// Price list header with zones and presentation settings (OpenAPI schema `PriceList`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceList {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub zones: Vec<PriceListZone>,
    pub valid_from: NaiveDate,
    pub settings: PriceListSettings,
    pub item_count: i64,
}

/// Request payload for `POST /api/v1/price-lists` and `PUT /api/v1/price-lists/{id}`
/// (OpenAPI schema `PriceListInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListInput {
    pub code: String,
    pub name: String,
    pub valid_from: NaiveDate,
    #[serde(default)]
    pub settings: PriceListSettings,
}

/// Chapter or nested section heading inside a price list (OpenAPI schema `PriceListGroup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListGroup {
    pub id: Uuid,
    #[serde(default)]
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,
    pub title: BTreeMap<String, String>,
    pub page_break: bool,
    pub show_title: bool,
    pub gap_mm: Decimal,
}

/// Request payload for creating or updating a group
/// (OpenAPI schema `PriceListGroupInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListGroupInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    #[serde(default)]
    pub sort_order: i32,
    pub title: BTreeMap<String, String>,
    #[serde(default)]
    pub page_break: bool,
    #[serde(default = "default_true")]
    pub show_title: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap_mm: Option<Decimal>,
}

/// One product entry placed under a group in a price list (OpenAPI schema `PriceListItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListItem {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub group_id: Uuid,
    pub sort_key: String,
    pub price_on_request: bool,
    pub net: bool,
    pub indicative: bool,
    pub hidden: bool,
    pub description: BTreeMap<String, String>,
}

/// Request payload for `POST /api/v1/price-lists/{id}/items`
/// (OpenAPI schema `PriceListItemInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListItemInput {
    pub product_id: Uuid,
    pub group_id: Uuid,
    #[serde(default)]
    pub sort_key: String,
    #[serde(default)]
    pub price_on_request: bool,
    #[serde(default)]
    pub net: bool,
    #[serde(default)]
    pub indicative: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub description: BTreeMap<String, String>,
}

/// Request payload for `PUT /api/v1/price-lists/{id}/items/{item_id}`
/// (OpenAPI schema `PriceListItemUpdate`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListItemUpdate {
    pub group_id: Uuid,
    #[serde(default)]
    pub sort_key: String,
    #[serde(default)]
    pub price_on_request: bool,
    #[serde(default)]
    pub net: bool,
    #[serde(default)]
    pub indicative: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub description: BTreeMap<String, String>,
}

/// Export profile selecting which chapters belong in one generated file
/// (OpenAPI schema `PriceListExport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListExport {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub file_name: Option<String>,
    pub sort_order: i32,
    pub group_ids: Vec<Uuid>,
}

/// Request payload for `POST/PUT /api/v1/price-lists/{id}/exports`
/// (OpenAPI schema `PriceListExportInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceListExportInput {
    pub code: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub group_ids: Vec<Uuid>,
}

/// Planned render artifact entry returned by `GET /api/v1/price-lists/{id}/export-plan`
/// (OpenAPI schema `ExportPlanEntry`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPlanEntry {
    pub zone_id: Uuid,
    pub zone_code: String,
    pub lang: String,
    #[serde(default)]
    pub export_id: Option<Uuid>,
    pub format: RenderFormat,
    pub relative_path: String,
}

/// Query parameters for `POST /api/v1/price-lists/{id}/exports/per-chapter`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PerChapterParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i32>,
}

/// Query parameters for `GET /api/v1/price-lists/{id}/export-plan`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ExportPlanParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<RenderFormat>,
}

/// Query parameters for `POST /api/v1/price-lists/{id}/render`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct RenderPriceListParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<RenderFormat>,
}

impl Client {
    /// Lists all price lists (`GET /api/v1/price-lists`).
    pub async fn list_price_lists(&self) -> Result<Vec<PriceList>, ApiError> {
        self.get_json("/api/v1/price-lists", &()).await
    }

    /// Creates a price list (`POST /api/v1/price-lists`).
    pub async fn create_price_list(&self, req: &PriceListInput) -> Result<PriceList, ApiError> {
        self.post_json("/api/v1/price-lists", req).await
    }

    /// Fetches one price list (`GET /api/v1/price-lists/{id}`).
    pub async fn get_price_list(&self, id: Uuid) -> Result<PriceList, ApiError> {
        self.get_json(&format!("/api/v1/price-lists/{id}"), &())
            .await
    }

    /// Updates a price list header and settings (`PUT /api/v1/price-lists/{id}`).
    pub async fn update_price_list(
        &self,
        id: Uuid,
        req: &PriceListInput,
    ) -> Result<PriceList, ApiError> {
        self.put_json(&format!("/api/v1/price-lists/{id}"), req)
            .await
    }

    /// Deletes a price list (`DELETE /api/v1/price-lists/{id}`).
    pub async fn delete_price_list(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/price-lists/{id}"))
            .await
    }

    /// Replaces the zones and published languages of a price list
    /// (`PUT /api/v1/price-lists/{id}/zones`).
    pub async fn set_price_list_zones(
        &self,
        id: Uuid,
        zones: &[PriceListZoneInput],
    ) -> Result<PriceList, ApiError> {
        self.put_json(&format!("/api/v1/price-lists/{id}/zones"), zones)
            .await
    }

    /// Assigns zones only if the price list still has none.
    pub async fn set_price_list_zones_if_empty(
        &self,
        id: Uuid,
        zones: &[PriceListZoneInput],
    ) -> Result<PriceList, ApiError> {
        self.post_json(&format!("/api/v1/price-lists/{id}/zones"), zones)
            .await
    }

    /// Lists all groups/chapters of a price list (`GET /api/v1/price-lists/{id}/groups`).
    pub async fn list_price_list_groups(&self, id: Uuid) -> Result<Vec<PriceListGroup>, ApiError> {
        self.get_json(&format!("/api/v1/price-lists/{id}/groups"), &())
            .await
    }

    /// Creates a group/chapter in a price list (`POST /api/v1/price-lists/{id}/groups`).
    pub async fn create_price_list_group(
        &self,
        id: Uuid,
        req: &PriceListGroupInput,
    ) -> Result<PriceListGroup, ApiError> {
        self.post_json(&format!("/api/v1/price-lists/{id}/groups"), req)
            .await
    }

    /// Updates a group/chapter in a price list
    /// (`PUT /api/v1/price-lists/{id}/groups/{group_id}`).
    pub async fn update_price_list_group(
        &self,
        id: Uuid,
        group_id: Uuid,
        req: &PriceListGroupInput,
    ) -> Result<PriceListGroup, ApiError> {
        self.put_json(&format!("/api/v1/price-lists/{id}/groups/{group_id}"), req)
            .await
    }

    /// Deletes a group/chapter from a price list
    /// (`DELETE /api/v1/price-lists/{id}/groups/{group_id}`).
    pub async fn delete_price_list_group(&self, id: Uuid, group_id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/price-lists/{id}/groups/{group_id}"))
            .await
    }

    /// Lists items inside a price list (`GET /api/v1/price-lists/{id}/items`).
    pub async fn list_price_list_items(&self, id: Uuid) -> Result<Vec<PriceListItem>, ApiError> {
        self.get_json(&format!("/api/v1/price-lists/{id}/items"), &())
            .await
    }

    /// Adds a product item to a price list (`POST /api/v1/price-lists/{id}/items`).
    pub async fn create_price_list_item(
        &self,
        id: Uuid,
        req: &PriceListItemInput,
    ) -> Result<PriceListItem, ApiError> {
        self.post_json(&format!("/api/v1/price-lists/{id}/items"), req)
            .await
    }

    /// Updates an item inside a price list
    /// (`PUT /api/v1/price-lists/{id}/items/{item_id}`).
    pub async fn update_price_list_item(
        &self,
        id: Uuid,
        item_id: Uuid,
        req: &PriceListItemUpdate,
    ) -> Result<PriceListItem, ApiError> {
        self.put_json(&format!("/api/v1/price-lists/{id}/items/{item_id}"), req)
            .await
    }

    /// Deletes an item from a price list
    /// (`DELETE /api/v1/price-lists/{id}/items/{item_id}`).
    pub async fn delete_price_list_item(&self, id: Uuid, item_id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/price-lists/{id}/items/{item_id}"))
            .await
    }

    /// Lists export profiles of a price list (`GET /api/v1/price-lists/{id}/exports`).
    pub async fn list_price_list_exports(
        &self,
        id: Uuid,
    ) -> Result<Vec<PriceListExport>, ApiError> {
        self.get_json(&format!("/api/v1/price-lists/{id}/exports"), &())
            .await
    }

    /// Creates an export profile (`POST /api/v1/price-lists/{id}/exports`).
    pub async fn create_price_list_export(
        &self,
        id: Uuid,
        req: &PriceListExportInput,
    ) -> Result<PriceListExport, ApiError> {
        self.post_json(&format!("/api/v1/price-lists/{id}/exports"), req)
            .await
    }

    /// Updates an export profile (`PUT /api/v1/price-lists/{id}/exports/{export_id}`).
    pub async fn update_price_list_export(
        &self,
        id: Uuid,
        export_id: Uuid,
        req: &PriceListExportInput,
    ) -> Result<PriceListExport, ApiError> {
        self.put_json(
            &format!("/api/v1/price-lists/{id}/exports/{export_id}"),
            req,
        )
        .await
    }

    /// Deletes an export profile (`DELETE /api/v1/price-lists/{id}/exports/{export_id}`).
    pub async fn delete_price_list_export(
        &self,
        id: Uuid,
        export_id: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/price-lists/{id}/exports/{export_id}"))
            .await
    }

    /// Generates one export profile per chapter at the requested group level
    /// (`POST /api/v1/price-lists/{id}/exports/per-chapter`).
    pub async fn create_price_list_per_chapter_exports(
        &self,
        id: Uuid,
        params: &PerChapterParams,
    ) -> Result<Vec<PriceListExport>, ApiError> {
        self.post_empty_with_query_json(
            &format!("/api/v1/price-lists/{id}/exports/per-chapter"),
            params,
        )
        .await
    }

    /// Computes the full list of files to be generated (`GET /api/v1/price-lists/{id}/export-plan`).
    pub async fn get_price_list_export_plan(
        &self,
        id: Uuid,
        params: &ExportPlanParams,
    ) -> Result<Vec<ExportPlanEntry>, ApiError> {
        self.get_json(&format!("/api/v1/price-lists/{id}/export-plan"), params)
            .await
    }

    /// Renders a price list or export profile as PDF or XLSX bytes
    /// (`POST /api/v1/price-lists/{id}/render`).
    pub async fn render_price_list(
        &self,
        id: Uuid,
        params: &RenderPriceListParams,
    ) -> Result<Vec<u8>, ApiError> {
        self.post_empty_with_query_bytes(&format!("/api/v1/price-lists/{id}/render"), params)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_price_list_groups_items_and_plan() {
        let pl_json = r##"{
            "id": "01900000-0000-7000-8000-000000001001",
            "code": "PL-2026",
            "name": "Catalog 2026",
            "valid_from": "2026-01-01",
            "item_count": 4,
            "zones": [
                {
                    "price_zone_id": "01900000-0000-7000-8000-000000000301",
                    "price_zone_code": "BE",
                    "price_zone_name": "Belgium",
                    "languages": ["nl", "fr"],
                    "sort_order": 1
                }
            ],
            "settings": {
                "accent_color": "#1f4e79",
                "currency_symbol": "EUR",
                "footer_text": "Valid 2026",
                "import_group_levels": 2,
                "import_short_position": "shallower_group",
                "import_title_conflict": "lowest_position",
                "show_logo": true,
                "show_unit": true
            }
        }"##;
        let pl: PriceList = serde_json::from_str(pl_json).unwrap();
        assert_eq!(pl.code, "PL-2026");
        assert_eq!(
            pl.settings.import_short_position,
            ImportShortPosition::ShallowerGroup
        );

        let plan_json = r#"[{
            "zone_id": "01900000-0000-7000-8000-000000000301",
            "zone_code": "BE",
            "lang": "nl",
            "export_id": null,
            "format": "xlsx",
            "relative_path": "PL-2026/BE/nl/PL-2026.xlsx"
        }]"#;
        let plan: Vec<ExportPlanEntry> = serde_json::from_str(plan_json).unwrap();
        assert_eq!(plan[0].format, RenderFormat::Xlsx);
    }

    #[test]
    fn encodes_price_list_inputs_cleanly() {
        let mut title = BTreeMap::new();
        title.insert("en".to_string(), "Solar Panels".to_string());
        let group = PriceListGroupInput {
            parent_id: None,
            sort_order: 10,
            title,
            page_break: false,
            show_title: true,
            gap_mm: None,
        };
        let val = serde_json::to_value(&group).unwrap();
        assert_eq!(val["title"]["en"], "Solar Panels");
        assert!(val.get("parent_id").is_none());
    }
}
