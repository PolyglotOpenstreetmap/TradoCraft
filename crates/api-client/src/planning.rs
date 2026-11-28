//! Planning board, scheduling, conflicts, slot suggestions, working hours, absences, and skills.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictKind {
    DoubleBooked,
    OutsideHours,
    OnAbsence,
    MissingSkill,
    CrossesDays,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflict {
    pub kind: ConflictKind,
    pub severity: Severity,
    #[serde(default)]
    pub technician_id: Option<Uuid>,
    pub message_key: String,
    #[serde(default)]
    pub other_job_id: Option<Uuid>,
    #[serde(default)]
    pub skill_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanningSettings {
    pub travel_buffer_minutes: i32,
    pub default_job_minutes: i32,
    pub timezone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillInput {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSkill {
    pub skill_id: Uuid,
    pub code: String,
    pub name: String,
    pub level: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSkillInput {
    pub skill_id: Uuid,
    pub level: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSkillsInput {
    pub skills: Vec<UserSkillInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobSkillsInput {
    pub skill_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechnicianHours {
    pub id: Uuid,
    #[serde(default)]
    pub user_id: Option<Uuid>,
    pub weekday: i32,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoursSlotInput {
    pub weekday: i32,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkingHoursInput {
    #[serde(default)]
    pub user_id: Option<Uuid>,
    pub slots: Vec<HoursSlotInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Absence {
    pub id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub kind: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbsenceInput {
    pub user_id: Uuid,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardJob {
    pub id: Uuid,
    pub number: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub priority: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub city: String,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub scheduled_start: Option<DateTime<Utc>>,
    #[serde(default)]
    pub scheduled_end: Option<DateTime<Utc>>,
    pub technician_ids: Vec<Uuid>,
    pub required_skill_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardTechnician {
    pub user_id: Uuid,
    pub display_name: String,
    pub skills: Vec<UserSkill>,
    pub working_hours: Vec<TechnicianHours>,
    pub hours_are_default: bool,
    pub absences: Vec<Absence>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub settings: PlanningSettings,
    pub technicians: Vec<BoardTechnician>,
    pub skills: Vec<Skill>,
    pub jobs: Vec<BoardJob>,
    pub backlog: Vec<BoardJob>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleInput {
    pub scheduled_start: DateTime<Utc>,
    pub scheduled_end: DateTime<Utc>,
    pub technician_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleResult {
    pub applied: bool,
    pub conflicts: Vec<Conflict>,
    #[serde(default)]
    pub job: Option<BoardJob>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuggestionOut {
    pub technician_id: Uuid,
    pub technician_name: String,
    pub scheduled_start: DateTime<Utc>,
    pub scheduled_end: DateTime<Utc>,
    pub missing_skill_ids: Vec<Uuid>,
    pub slack_minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardParams {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ScheduleParams {
    pub dry_run: bool,
    pub force: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SuggestParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<NaiveDate>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct HoursParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    pub defaults: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AbsenceParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<NaiveDate>,
}

impl Client {
    pub async fn get_planning_board(&self, params: &BoardParams) -> Result<Board, ApiError> {
        self.get_json("/api/v1/planning/board", params).await
    }

    pub async fn schedule_job(
        &self,
        job_id: Uuid,
        params: &ScheduleParams,
        input: &ScheduleInput,
    ) -> Result<ScheduleResult, ApiError> {
        self.put_json_with_query(
            &format!("/api/v1/planning/jobs/{job_id}/schedule"),
            params,
            input,
        )
        .await
    }

    pub async fn list_job_skills(&self, job_id: Uuid) -> Result<Vec<Skill>, ApiError> {
        self.get_json(&format!("/api/v1/planning/jobs/{job_id}/skills"), &())
            .await
    }

    pub async fn set_job_skills(
        &self,
        job_id: Uuid,
        input: &JobSkillsInput,
    ) -> Result<Vec<Skill>, ApiError> {
        self.put_json(&format!("/api/v1/planning/jobs/{job_id}/skills"), input)
            .await
    }

    pub async fn get_planning_suggestions(
        &self,
        job_id: Uuid,
        params: &SuggestParams,
    ) -> Result<Vec<SuggestionOut>, ApiError> {
        self.get_json(&format!("/api/v1/planning/suggestions/{job_id}"), params)
            .await
    }

    pub async fn get_planning_settings(&self) -> Result<PlanningSettings, ApiError> {
        self.get_json("/api/v1/planning/settings", &()).await
    }

    pub async fn update_planning_settings(
        &self,
        input: &PlanningSettings,
    ) -> Result<PlanningSettings, ApiError> {
        self.put_json("/api/v1/planning/settings", input).await
    }

    pub async fn list_skills(&self) -> Result<Vec<Skill>, ApiError> {
        self.get_json("/api/v1/planning/skills", &()).await
    }

    pub async fn create_skill(&self, input: &SkillInput) -> Result<Skill, ApiError> {
        self.post_json("/api/v1/planning/skills", input).await
    }

    pub async fn update_skill(&self, id: Uuid, input: &SkillInput) -> Result<Skill, ApiError> {
        self.put_json(&format!("/api/v1/planning/skills/{id}"), input)
            .await
    }

    pub async fn delete_skill(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/planning/skills/{id}"))
            .await
    }

    pub async fn list_user_skills(&self, user_id: Uuid) -> Result<Vec<UserSkill>, ApiError> {
        self.get_json(&format!("/api/v1/planning/users/{user_id}/skills"), &())
            .await
    }

    pub async fn set_user_skills(
        &self,
        user_id: Uuid,
        input: &UserSkillsInput,
    ) -> Result<Vec<UserSkill>, ApiError> {
        self.put_json(&format!("/api/v1/planning/users/{user_id}/skills"), input)
            .await
    }

    pub async fn list_working_hours(
        &self,
        params: &HoursParams,
    ) -> Result<Vec<TechnicianHours>, ApiError> {
        self.get_json("/api/v1/planning/working-hours", params)
            .await
    }

    pub async fn set_working_hours(
        &self,
        input: &WorkingHoursInput,
    ) -> Result<Vec<TechnicianHours>, ApiError> {
        self.put_json("/api/v1/planning/working-hours", input).await
    }

    pub async fn list_absences(&self, params: &AbsenceParams) -> Result<Vec<Absence>, ApiError> {
        self.get_json("/api/v1/planning/absences", params).await
    }

    pub async fn create_absence(&self, input: &AbsenceInput) -> Result<Absence, ApiError> {
        self.post_json("/api/v1/planning/absences", input).await
    }

    pub async fn update_absence(
        &self,
        id: Uuid,
        input: &AbsenceInput,
    ) -> Result<Absence, ApiError> {
        self.put_json(&format!("/api/v1/planning/absences/{id}"), input)
            .await
    }

    pub async fn delete_absence(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/planning/absences/{id}"))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_schedule_and_absence_inputs_cleanly() {
        let tech_id = Uuid::nil();
        let sched = ScheduleInput {
            scheduled_start: DateTime::parse_from_rfc3339("2026-12-01T08:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            scheduled_end: DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            technician_ids: vec![tech_id],
        };
        let encoded = serde_json::to_value(&sched).unwrap();
        assert_eq!(encoded["technician_ids"][0], tech_id.to_string());

        let abs = AbsenceInput {
            user_id: tech_id,
            from_date: NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
            to_date: NaiveDate::from_ymd_opt(2026, 12, 12).unwrap(),
            kind: "vacation".into(),
            note: None,
        };
        let abs_val = serde_json::to_value(&abs).unwrap();
        assert!(abs_val.get("note").is_none());
    }

    #[test]
    fn decodes_board_schedule_result_and_conflicts() {
        let json = serde_json::json!({
            "applied": false,
            "conflicts": [
                {
                    "kind": "double_booked",
                    "severity": "error",
                    "technician_id": Uuid::nil(),
                    "message_key": "planning.conflict.double_booked",
                    "other_job_id": Uuid::nil(),
                    "skill_id": null
                }
            ],
            "job": null
        });
        let result: ScheduleResult = serde_json::from_value(json).unwrap();
        assert!(!result.applied);
        assert_eq!(result.conflicts[0].kind, ConflictKind::DoubleBooked);
        assert_eq!(result.conflicts[0].severity, Severity::Error);
    }
}
