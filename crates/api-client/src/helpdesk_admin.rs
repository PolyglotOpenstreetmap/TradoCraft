//! Helpdesk admin, checklists, automation, reports, calendar, and deep ticket actions
//! (`/api/v1/helpdesk/...`, `/api/v1/tickets/...`).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;
use crate::helpdesk::{RenderedAnswer, TicketDetail};
use crate::kb::KbEntrySummary;

/// `GET/PUT /api/v1/helpdesk/settings` (OpenAPI schema `HelpdeskSettings` / `SettingsInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelpdeskSettings {
    pub csat_enabled: bool,
    #[serde(default)]
    pub default_team_id: Option<Uuid>,
}

/// Helpdesk email mailbox (OpenAPI schema `Mailbox`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mailbox {
    pub id: Uuid,
    pub name: String,
    pub address: String,
    pub kind: String,
    pub is_default: bool,
    pub active: bool,
    pub inbound_enabled: bool,
    pub secret_ref: String,
    pub imap_tls: bool,
    pub imap_folder: String,
    pub smtp_security: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub team_id: Option<Uuid>,
    #[serde(default)]
    pub team_name: Option<String>,
    #[serde(default)]
    pub imap_host: Option<String>,
    #[serde(default)]
    pub imap_port: Option<i32>,
    #[serde(default)]
    pub smtp_host: Option<String>,
    #[serde(default)]
    pub smtp_port: Option<i32>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub tenant_id: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub last_ok_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_poll_at: Option<DateTime<Utc>>,
}

/// Create/update payload for mailboxes (OpenAPI schema `MailboxInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailboxInput {
    pub name: String,
    pub address: String,
    pub kind: String,
    pub secret_ref: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub inbound_enabled: bool,
    #[serde(default)]
    pub imap_tls: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imap_host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imap_port: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imap_folder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smtp_host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smtp_port: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smtp_security: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

/// SLA target per priority (OpenAPI schema `SlaPolicy`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlaPolicy {
    pub priority: String,
    pub first_response_minutes: i32,
    pub resolution_minutes: i32,
}

/// Wrapper for `PUT /api/v1/helpdesk/sla-policies`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlaPoliciesInput {
    pub policies: Vec<SlaPolicy>,
}

/// SLA notice rule (OpenAPI schema `SlaNoticeRule`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlaNoticeRule {
    pub ack_enabled: bool,
    pub breach_enabled: bool,
    #[serde(default)]
    pub ack_answer_id: Option<Uuid>,
    #[serde(default)]
    pub breach_answer_id: Option<Uuid>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub team_id: Option<Uuid>,
}

/// SLA notice settings (OpenAPI schema `SlaNoticeSettings`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlaNoticeSettings {
    pub rules: Vec<SlaNoticeRule>,
}

/// Working hours slot (OpenAPI schema `WorkingHours`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelpdeskWorkingHours {
    pub weekday: i32,
    pub start_time: String,
    pub end_time: String,
}

/// Calendar holiday (OpenAPI schema `Holiday`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holiday {
    pub id: Uuid,
    pub day: NaiveDate,
    pub name: String,
}

/// Create payload for holiday (OpenAPI schema `HolidayInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HolidayInput {
    pub day: NaiveDate,
    pub name: String,
}

/// Business calendar response (OpenAPI schema `BusinessCalendar`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusinessCalendar {
    pub inherited: bool,
    pub holidays_inherited: bool,
    pub enabled: bool,
    pub time_zone: String,
    pub hours: Vec<HelpdeskWorkingHours>,
    pub holidays: Vec<Holiday>,
    #[serde(default)]
    pub team_id: Option<Uuid>,
}

/// Update payload for business calendar (OpenAPI schema `CalendarInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarInput {
    pub enabled: bool,
    pub time_zone: String,
    pub hours: Vec<HelpdeskWorkingHours>,
}

/// Automation rule conditions (OpenAPI schema `RuleConditions`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleConditions {
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub channels: Vec<String>,
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    #[serde(default)]
    pub customer_languages: Vec<String>,
    #[serde(default)]
    pub link_relations: Vec<String>,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub priorities: Vec<String>,
    #[serde(default)]
    pub sender_domain: Option<String>,
    #[serde(default)]
    pub statuses: Vec<String>,
    #[serde(default)]
    pub subject_contains: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub team_id: Option<Uuid>,
    #[serde(default)]
    pub ticket_languages: Vec<String>,
}

/// Automation rule action (OpenAPI schema `RuleAction`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleAction {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_hours: Option<i32>,
}

/// Helpdesk automation rule (OpenAPI schema `Rule`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationRule {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
    pub position: i32,
    pub trigger: String,
    pub conditions: RuleConditions,
    pub actions: Vec<RuleAction>,
    pub stop_on_match: bool,
    pub updated_at: DateTime<Utc>,
}

/// Create/update payload for automation rule (OpenAPI schema `RuleInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationRuleInput {
    pub name: String,
    pub trigger: String,
    pub active: bool,
    pub stop_on_match: bool,
    pub conditions: RuleConditions,
    pub actions: Vec<RuleAction>,
}

/// Reorder payload (OpenAPI schema `RuleOrder`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleOrder {
    pub ids: Vec<Uuid>,
}

/// Dry-run input (OpenAPI schema `DryRunInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DryRunInput {
    pub ticket_id: Uuid,
    pub trigger: String,
}

/// Dry-run outcome per rule (OpenAPI schema `RuleOutcome`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleOutcome {
    pub rule_id: Uuid,
    pub rule_name: String,
    pub result: String,
    pub changes: Vec<serde_json::Value>,
}

/// Dry-run response (OpenAPI schema `DryRun`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationDryRun {
    pub ticket_number: String,
    pub trigger: String,
    pub rules: Vec<RuleOutcome>,
}

/// Query params for `GET /api/v1/helpdesk/reports`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct HelpdeskReportParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelpdeskCountRow {
    pub key: String,
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DurationStats {
    pub count: i64,
    #[serde(default)]
    pub average_minutes: Option<f64>,
    #[serde(default)]
    pub p90_minutes: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlaStats {
    pub tickets: i64,
    pub breached: i64,
    pub compliant: i64,
    #[serde(default)]
    pub compliance_percent: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CsatStats {
    pub responses: i64,
    pub good: i64,
    pub bad: i64,
    #[serde(default)]
    pub average_percent: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamBreaches {
    #[serde(default)]
    pub team_id: Option<Uuid>,
    pub team: String,
    pub tickets: i64,
    pub breached: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeRow {
    pub user_id: Uuid,
    pub name: String,
    pub total_minutes: i64,
    pub billable_minutes: i64,
    pub non_billable_minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VolumePoint {
    pub period: NaiveDate,
    pub created: i64,
    pub closed: i64,
}

/// Helpdesk reports summary (OpenAPI schema `Report`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HelpdeskReport {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub group: String,
    pub basis: String,
    pub volume: Vec<VolumePoint>,
    pub backlog_by_status: Vec<HelpdeskCountRow>,
    pub backlog_by_priority: Vec<HelpdeskCountRow>,
    pub backlog_by_team: Vec<HelpdeskCountRow>,
    pub backlog_by_owner: Vec<HelpdeskCountRow>,
    pub first_response: DurationStats,
    pub resolution: DurationStats,
    pub sla: SlaStats,
    pub breaches_by_team: Vec<TeamBreaches>,
    pub csat: CsatStats,
    pub top_categories: Vec<HelpdeskCountRow>,
    pub top_tags: Vec<HelpdeskCountRow>,
    pub time_by_user: Vec<TimeRow>,
    pub time_billable_minutes: i64,
    pub time_non_billable_minutes: i64,
}

/// Checklist template item (OpenAPI schema `ChecklistTemplateItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistTemplateItem {
    pub id: Uuid,
    pub position: i32,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistTemplateItemInput {
    pub description: String,
}

/// Checklist template (OpenAPI schema `ChecklistTemplate`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistTemplate {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub team_id: Option<Uuid>,
    #[serde(default)]
    pub team_name: Option<String>,
    pub items: Vec<ChecklistTemplateItem>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistTemplateInput {
    pub name: String,
    pub active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    pub items: Vec<ChecklistTemplateItemInput>,
}

/// Ticket checklist item (OpenAPI schema `ChecklistItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistItem {
    pub id: Uuid,
    pub ticket_id: Uuid,
    pub position: i32,
    pub description: String,
    pub done: bool,
    #[serde(default)]
    pub done_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub done_by: Option<Uuid>,
    #[serde(default)]
    pub done_by_name: Option<String>,
    #[serde(default)]
    pub template_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddChecklistItemInput {
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateChecklistItemInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyTemplateInput {
    pub template_id: Uuid,
}

/// Helpdesk tag count (`GET /api/v1/helpdesk/tags`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagCount {
    pub tag: String,
    pub count: i64,
}

/// Call log payload (`POST /api/v1/helpdesk/calls`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallInput {
    pub direction: String,
    pub summary: String,
    #[serde(default)]
    pub phone_number: String,
    #[serde(default)]
    pub category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelegateInput {
    pub to_user_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeInput {
    pub target_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitInput {
    pub article_ids: Vec<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkInput {
    pub target_id: Uuid,
    pub relation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkedTicket {
    pub link_id: Uuid,
    pub ticket_id: Uuid,
    pub number: String,
    pub subject: String,
    pub status: String,
    pub priority: String,
    pub merged: bool,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub customer_name: Option<String>,
    #[serde(default)]
    pub owner_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketLinks {
    #[serde(default)]
    pub parent: Option<LinkedTicket>,
    pub children: Vec<LinkedTicket>,
    pub related: Vec<LinkedTicket>,
    #[serde(default)]
    pub duplicate_of: Option<LinkedTicket>,
    pub duplicates: Vec<LinkedTicket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<super::helpdesk::TicketDetail>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MassUpdateInput {
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_tokens: Option<std::collections::BTreeMap<Uuid, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub child_ids: Option<Vec<Uuid>>,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MassUpdateItem {
    pub ticket_id: Uuid,
    pub number: String,
    pub subject: String,
    pub outcome: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub recipient: Option<String>,
    #[serde(default)]
    pub reply_preview: Option<BundleReplyPreview>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleReplyPreview {
    pub subject: String,
    pub body: String,
    pub language: String,
    pub fallback: bool,
    pub token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MassUpdateResult {
    pub dry_run: bool,
    pub items: Vec<MassUpdateItem>,
    pub updated: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceInput {
    pub mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceEntry {
    pub user_id: Uuid,
    pub user_name: String,
    pub mode: String,
    pub seen_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatcherInput {
    pub user_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineItem {
    pub id: Uuid,
    pub source: String,
    pub kind: String,
    pub at: DateTime<Utc>,
    pub comment: String,
    #[serde(default)]
    pub actor_user_id: Option<Uuid>,
    #[serde(default)]
    pub actor_name: Option<String>,
    #[serde(default)]
    pub from_value: Option<String>,
    #[serde(default)]
    pub to_value: Option<String>,
    #[serde(default)]
    pub target_user_name: Option<String>,
    #[serde(default)]
    pub target_team_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderedKbEntry {
    pub entry_id: Uuid,
    pub language: String,
    pub fallback: bool,
    pub title: String,
    pub summary: String,
    pub text: String,
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuggestedAnswer {
    pub answer_id: Uuid,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub language: String,
    pub fallback: bool,
    pub subject: String,
    pub body: String,
    pub score: i32,
    #[serde(default)]
    pub team_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeadInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl Client {
    pub async fn get_helpdesk_settings(&self) -> Result<HelpdeskSettings, ApiError> {
        self.get_json("/api/v1/helpdesk/settings", &()).await
    }

    pub async fn update_helpdesk_settings(
        &self,
        req: &HelpdeskSettings,
    ) -> Result<HelpdeskSettings, ApiError> {
        self.put_json("/api/v1/helpdesk/settings", req).await
    }

    pub async fn list_mailboxes(&self) -> Result<Vec<Mailbox>, ApiError> {
        self.get_json("/api/v1/helpdesk/mailboxes", &()).await
    }

    pub async fn create_mailbox(&self, req: &MailboxInput) -> Result<Mailbox, ApiError> {
        self.post_json("/api/v1/helpdesk/mailboxes", req).await
    }

    pub async fn update_mailbox(&self, id: Uuid, req: &MailboxInput) -> Result<Mailbox, ApiError> {
        self.put_json(&format!("/api/v1/helpdesk/mailboxes/{id}"), req)
            .await
    }

    pub async fn delete_mailbox(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/helpdesk/mailboxes/{id}"))
            .await
    }

    pub async fn list_sla_policies(&self) -> Result<Vec<SlaPolicy>, ApiError> {
        self.get_json("/api/v1/helpdesk/sla-policies", &()).await
    }

    pub async fn update_sla_policies(
        &self,
        req: &SlaPoliciesInput,
    ) -> Result<Vec<SlaPolicy>, ApiError> {
        self.put_json("/api/v1/helpdesk/sla-policies", req).await
    }

    pub async fn get_sla_notices(&self) -> Result<SlaNoticeSettings, ApiError> {
        self.get_json("/api/v1/helpdesk/sla-notices", &()).await
    }

    pub async fn update_sla_notices(
        &self,
        req: &SlaNoticeSettings,
    ) -> Result<SlaNoticeSettings, ApiError> {
        self.put_json("/api/v1/helpdesk/sla-notices", req).await
    }

    pub async fn get_helpdesk_calendar(
        &self,
        team_id: Option<Uuid>,
    ) -> Result<BusinessCalendar, ApiError> {
        let q: Vec<(&str, String)> = team_id
            .map(|id| vec![("team_id", id.to_string())])
            .unwrap_or_default();
        self.get_json("/api/v1/helpdesk/calendar", &q).await
    }

    pub async fn update_helpdesk_calendar(
        &self,
        team_id: Option<Uuid>,
        req: &CalendarInput,
    ) -> Result<BusinessCalendar, ApiError> {
        let path = match team_id {
            Some(id) => format!("/api/v1/helpdesk/calendar?team_id={id}"),
            None => "/api/v1/helpdesk/calendar".to_string(),
        };
        self.put_json(&path, req).await
    }

    pub async fn delete_helpdesk_calendar(
        &self,
        team_id: Uuid,
    ) -> Result<BusinessCalendar, ApiError> {
        self.delete_json(&format!("/api/v1/helpdesk/calendar?team_id={team_id}"))
            .await
    }

    pub async fn add_helpdesk_holiday(
        &self,
        team_id: Option<Uuid>,
        req: &HolidayInput,
    ) -> Result<Holiday, ApiError> {
        let path = match team_id {
            Some(id) => format!("/api/v1/helpdesk/calendar/holidays?team_id={id}"),
            None => "/api/v1/helpdesk/calendar/holidays".to_string(),
        };
        self.post_json(&path, req).await
    }

    pub async fn delete_helpdesk_holiday(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/helpdesk/calendar/holidays/{id}"))
            .await
    }

    pub async fn list_automation_rules(&self) -> Result<Vec<AutomationRule>, ApiError> {
        self.get_json("/api/v1/helpdesk/automation/rules", &())
            .await
    }

    pub async fn create_automation_rule(
        &self,
        req: &AutomationRuleInput,
    ) -> Result<AutomationRule, ApiError> {
        self.post_json("/api/v1/helpdesk/automation/rules", req)
            .await
    }

    pub async fn update_automation_rule(
        &self,
        id: Uuid,
        req: &AutomationRuleInput,
    ) -> Result<AutomationRule, ApiError> {
        self.put_json(&format!("/api/v1/helpdesk/automation/rules/{id}"), req)
            .await
    }

    pub async fn delete_automation_rule(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/helpdesk/automation/rules/{id}"))
            .await
    }

    pub async fn reorder_automation_rules(
        &self,
        req: &RuleOrder,
    ) -> Result<Vec<AutomationRule>, ApiError> {
        self.put_json("/api/v1/helpdesk/automation/order", req)
            .await
    }

    pub async fn dry_run_automation(
        &self,
        req: &DryRunInput,
    ) -> Result<AutomationDryRun, ApiError> {
        self.post_json("/api/v1/helpdesk/automation/dry-run", req)
            .await
    }

    pub async fn get_helpdesk_reports(
        &self,
        params: &HelpdeskReportParams,
    ) -> Result<HelpdeskReport, ApiError> {
        self.get_json("/api/v1/helpdesk/reports", params).await
    }

    pub async fn export_helpdesk_reports(
        &self,
        params: &HelpdeskReportParams,
        table: &str,
    ) -> Result<Vec<u8>, ApiError> {
        let mut with_table = params.clone();
        with_table.table = Some(table.to_string());
        self.get_bytes_with_query("/api/v1/helpdesk/reports/export", &with_table)
            .await
    }

    pub async fn list_checklist_templates(&self) -> Result<Vec<ChecklistTemplate>, ApiError> {
        self.get_json("/api/v1/helpdesk/checklist-templates", &())
            .await
    }

    pub async fn create_checklist_template(
        &self,
        req: &ChecklistTemplateInput,
    ) -> Result<ChecklistTemplate, ApiError> {
        self.post_json("/api/v1/helpdesk/checklist-templates", req)
            .await
    }

    pub async fn delete_checklist_template(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/helpdesk/checklist-templates/{id}"))
            .await
    }

    pub async fn list_helpdesk_tags(&self) -> Result<Vec<TagCount>, ApiError> {
        self.get_json("/api/v1/helpdesk/tags", &()).await
    }

    pub async fn log_helpdesk_call(&self, req: &CallInput) -> Result<TicketDetail, ApiError> {
        self.post_json("/api/v1/helpdesk/calls", req).await
    }

    pub async fn list_ticket_checklist(
        &self,
        ticket_id: Uuid,
    ) -> Result<Vec<ChecklistItem>, ApiError> {
        self.get_json(
            &format!("/api/v1/helpdesk/tickets/{ticket_id}/checklist"),
            &(),
        )
        .await
    }

    pub async fn add_ticket_checklist_item(
        &self,
        ticket_id: Uuid,
        req: &AddChecklistItemInput,
    ) -> Result<ChecklistItem, ApiError> {
        self.post_json(
            &format!("/api/v1/helpdesk/tickets/{ticket_id}/checklist"),
            req,
        )
        .await
    }

    pub async fn update_ticket_checklist_item(
        &self,
        ticket_id: Uuid,
        item_id: Uuid,
        req: &UpdateChecklistItemInput,
    ) -> Result<ChecklistItem, ApiError> {
        self.patch_json(
            &format!("/api/v1/helpdesk/tickets/{ticket_id}/checklist/{item_id}"),
            req,
        )
        .await
    }

    pub async fn delete_ticket_checklist_item(
        &self,
        ticket_id: Uuid,
        item_id: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/helpdesk/tickets/{ticket_id}/checklist/{item_id}"
        ))
        .await
    }

    pub async fn apply_ticket_checklist_template(
        &self,
        ticket_id: Uuid,
        template_id: Uuid,
    ) -> Result<Vec<ChecklistItem>, ApiError> {
        self.post_json(
            &format!("/api/v1/helpdesk/tickets/{ticket_id}/checklist/apply-template"),
            &ApplyTemplateInput { template_id },
        )
        .await
    }

    pub async fn delegate_ticket(
        &self,
        ticket_id: Uuid,
        req: &DelegateInput,
    ) -> Result<TicketDetail, ApiError> {
        self.post_json(&format!("/api/v1/tickets/{ticket_id}/delegate"), req)
            .await
    }

    pub async fn merge_ticket(
        &self,
        ticket_id: Uuid,
        target_id: Uuid,
    ) -> Result<TicketDetail, ApiError> {
        self.post_json(
            &format!("/api/v1/tickets/{ticket_id}/merge"),
            &MergeInput { target_id },
        )
        .await
    }

    pub async fn split_ticket(
        &self,
        ticket_id: Uuid,
        req: &SplitInput,
    ) -> Result<TicketDetail, ApiError> {
        self.post_json(&format!("/api/v1/tickets/{ticket_id}/split"), req)
            .await
    }

    pub async fn list_ticket_links(&self, ticket_id: Uuid) -> Result<TicketLinks, ApiError> {
        self.get_json(&format!("/api/v1/tickets/{ticket_id}/links"), &())
            .await
    }

    pub async fn add_ticket_link(
        &self,
        ticket_id: Uuid,
        req: &LinkInput,
    ) -> Result<TicketLinks, ApiError> {
        self.post_json(&format!("/api/v1/tickets/{ticket_id}/links"), req)
            .await
    }

    pub async fn delete_ticket_link(
        &self,
        ticket_id: Uuid,
        link_id: Uuid,
    ) -> Result<TicketLinks, ApiError> {
        self.delete_json(&format!("/api/v1/tickets/{ticket_id}/links/{link_id}"))
            .await
    }

    pub async fn bundle_update_ticket(
        &self,
        ticket_id: Uuid,
        req: &MassUpdateInput,
    ) -> Result<MassUpdateResult, ApiError> {
        self.post_json(&format!("/api/v1/tickets/{ticket_id}/bundle/update"), req)
            .await
    }

    pub async fn get_ticket_presence(
        &self,
        ticket_id: Uuid,
    ) -> Result<Vec<PresenceEntry>, ApiError> {
        self.get_json(&format!("/api/v1/tickets/{ticket_id}/presence"), &())
            .await
    }

    pub async fn set_ticket_presence(
        &self,
        ticket_id: Uuid,
        mode: &str,
    ) -> Result<Vec<PresenceEntry>, ApiError> {
        self.post_json(
            &format!("/api/v1/tickets/{ticket_id}/presence"),
            &PresenceInput {
                mode: mode.to_string(),
            },
        )
        .await
    }

    pub async fn mark_ticket_read(&self, ticket_id: Uuid) -> Result<(), ApiError> {
        self.post_empty(&format!("/api/v1/tickets/{ticket_id}/read"))
            .await
    }

    pub async fn list_ticket_events(&self, ticket_id: Uuid) -> Result<Vec<TimelineItem>, ApiError> {
        self.get_json(&format!("/api/v1/tickets/{ticket_id}/events"), &())
            .await
    }

    pub async fn watch_ticket(
        &self,
        ticket_id: Uuid,
    ) -> Result<Vec<crate::helpdesk::TicketWatcher>, ApiError> {
        self.put_json(&format!("/api/v1/tickets/{ticket_id}/watch"), &())
            .await
    }

    pub async fn unwatch_ticket(
        &self,
        ticket_id: Uuid,
    ) -> Result<Vec<crate::helpdesk::TicketWatcher>, ApiError> {
        self.delete_json(&format!("/api/v1/tickets/{ticket_id}/watch"))
            .await
    }

    pub async fn add_ticket_watcher(
        &self,
        ticket_id: Uuid,
        user_id: Uuid,
    ) -> Result<Vec<crate::helpdesk::TicketWatcher>, ApiError> {
        self.post_json(
            &format!("/api/v1/tickets/{ticket_id}/watchers"),
            &WatcherInput { user_id },
        )
        .await
    }

    pub async fn delete_ticket_tag(
        &self,
        ticket_id: Uuid,
        tag: &str,
    ) -> Result<TicketDetail, ApiError> {
        let seg = crate::customer_details::encode_segment(tag);
        self.delete_json(&format!("/api/v1/tickets/{ticket_id}/tags/{seg}"))
            .await
    }

    pub async fn delete_ticket_time_entry(
        &self,
        ticket_id: Uuid,
        entry_id: Uuid,
    ) -> Result<crate::helpdesk::TicketTimeEntries, ApiError> {
        self.delete_json(&format!(
            "/api/v1/tickets/{ticket_id}/time-entries/{entry_id}"
        ))
        .await
    }

    pub async fn convert_ticket_to_lead(
        &self,
        ticket_id: Uuid,
        req: &LeadInput,
    ) -> Result<TicketDetail, ApiError> {
        self.post_json(&format!("/api/v1/tickets/{ticket_id}/lead"), req)
            .await
    }

    pub async fn suggest_ticket_kb(
        &self,
        ticket_id: Uuid,
        limit: Option<i64>,
    ) -> Result<Vec<KbEntrySummary>, ApiError> {
        let q: Vec<(&str, String)> = limit
            .map(|l| vec![("limit", l.to_string())])
            .unwrap_or_default();
        self.get_json(&format!("/api/v1/tickets/{ticket_id}/kb-suggestions"), &q)
            .await
    }

    pub async fn render_ticket_kb_entry(
        &self,
        ticket_id: Uuid,
        entry_id: Uuid,
    ) -> Result<RenderedKbEntry, ApiError> {
        self.get_json(
            &format!("/api/v1/tickets/{ticket_id}/kb-entries/{entry_id}/render"),
            &(),
        )
        .await
    }

    pub async fn suggest_ticket_prepared_answers(
        &self,
        ticket_id: Uuid,
        q: Option<&str>,
    ) -> Result<Vec<SuggestedAnswer>, ApiError> {
        let params: Vec<(&str, String)> = q.map(|s| vec![("q", s.to_string())]).unwrap_or_default();
        self.get_json(
            &format!("/api/v1/tickets/{ticket_id}/prepared-answers/suggest"),
            &params,
        )
        .await
    }

    pub async fn render_ticket_prepared_answer(
        &self,
        ticket_id: Uuid,
        answer_id: Uuid,
    ) -> Result<RenderedAnswer, ApiError> {
        self.post_json(
            &format!("/api/v1/tickets/{ticket_id}/prepared-answers/{answer_id}/render"),
            &(),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_mailbox_and_automation_inputs() {
        let mb = MailboxInput {
            name: "Support".into(),
            address: "support@example.be".into(),
            kind: "imap".into(),
            secret_ref: "env:SUPPORT_PW".into(),
            active: true,
            ..MailboxInput::default()
        };
        assert_eq!(serde_json::to_value(&mb).unwrap()["name"], "Support");
        let dry = DryRunInput {
            ticket_id: Uuid::nil(),
            trigger: "created".into(),
        };
        assert_eq!(serde_json::to_value(&dry).unwrap()["trigger"], "created");
    }
}
