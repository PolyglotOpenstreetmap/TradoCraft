use leptos::prelude::*;
use serde_json::{json, Value};
use tradocraft_api_client::reports::{ReportSchedule, ReportScheduleInput};
use uuid::Uuid;

use super::{ui, Field, FieldType};

#[component]
pub fn ReportSchedules() -> impl IntoView {
    view! {
        {ui::link("Reports", "/reports")}
        <h1 class="tc-page-title">"Report schedules"</h1>
        <Show when=|| ui::can("reports.schedule") fallback=|| view! {
            <p role="alert">"You do not have permission to manage report schedules."</p>
        }><Schedules /></Show>
    }
}

#[component]
fn Schedules() -> impl IntoView {
    let reload = RwSignal::new(0);
    let mutation = ui::Mutation::new(reload);
    let reports = ui::load(RwSignal::new(0), |api| {
        let can_read_reports = ui::can("reports.read");
        async move {
            if can_read_reports {
                api.list_reports().await
            } else {
                Ok(Vec::new())
            }
        }
    });
    let report_choices = Memo::new(move |_| {
        reports.with(|result| {
            result
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .into_iter()
                .flatten()
                .map(|report| (report.id.to_string(), report.name.clone()))
                .collect()
        })
    });
    let schedules = ui::load(
        reload,
        |api| async move { api.list_report_schedules().await },
    );
    view! {
        <ui::Status mutation=mutation />
        <Show when=move || reports.with(|result| result.as_ref().is_some_and(Result::is_err))>
            <p role="status">"Saved reports are unavailable."</p>
        </Show>
        {schedule_editor(report_choices.into(), None, mutation)}
        {ui::loaded(schedules, move |schedules| {
            ui::table(&["Schedule", "Source", "Cadence", "Next run (UTC)", "Last run", "Actions"],
                schedules.into_iter().map(|schedule| {
                    let id = schedule.id;
                    let edit = schedule_editor(report_choices.into(), Some(&schedule), mutation);
                    let send = view! { <TestSend id mutation /> };
                    let delete = ui::action(mutation, "Delete", Some("Delete this report schedule?"), move |api| async move {
                        api.delete_report_schedule(id).await
                    });
                    let source = schedule.report_name.or_else(|| schedule.helpdesk.map(|spec| format!("Helpdesk · {}", spec.table))).unwrap_or_default();
                    let cadence = format!("{} · {} {}", schedule.frequency, schedule.send_time, schedule.time_zone);
                    vec![ui::text(schedule.name), ui::text(source), ui::text(cadence),
                        ui::text(if schedule.active { schedule.next_run_at.to_string() } else { "Paused".into() }),
                        ui::text(schedule.last_error.or(schedule.last_status).unwrap_or_else(|| "—".into())),
                        view! { <div class="tc-phase-actions">{edit}{send}{delete}</div> }.into_any(),
                    ]
                }).collect(), "No report schedules.")
        })}
    }
}

fn schedule_editor(
    report_choices: Signal<Vec<(String, String)>>,
    schedule: Option<&ReportSchedule>,
    mutation: ui::Mutation,
) -> AnyView {
    let id = schedule.map(|schedule| schedule.id);
    let mut initial = schedule.map(|schedule| json!(schedule)).unwrap_or_else(|| {
        json!({
            "source": if ui::can("reports.read") { "custom" } else { "helpdesk" },
            "frequency":"weekly", "weekday":1, "day_of_month":1,
            "format":"csv", "send_time":"07:00", "time_zone":"Europe/Brussels", "active":true,
        })
    });
    if initial["helpdesk"].is_null() {
        initial["helpdesk"] = json!({"table":"volume","period":"last_7_days","group":"day"});
    }
    let fields = vec![
        Field::text("name", "Name").required(),
        Field::select(
            "source",
            "Source",
            [("custom", "Saved report"), ("helpdesk", "Helpdesk")],
        )
        .required(),
        Field::new(
            "report_id",
            "Saved report",
            FieldType::SelectLive(report_choices),
        ),
        Field::new(
            "helpdesk",
            "Helpdesk source",
            FieldType::Group(vec![
                Field::select(
                    "table",
                    "Table",
                    [
                        ("volume", "Volume"),
                        ("backlog_status", "Backlog by status"),
                        ("backlog_priority", "Backlog by priority"),
                        ("backlog_team", "Backlog by team"),
                        ("backlog_owner", "Backlog by owner"),
                        ("times", "Times"),
                        ("sla", "SLA"),
                        ("breaches_by_team", "SLA breaches by team"),
                        ("top_categories", "Top categories"),
                        ("top_tags", "Top tags"),
                        ("time_by_user", "Time by user"),
                    ],
                ),
                Field::select(
                    "period",
                    "Period",
                    [
                        ("yesterday", "Yesterday"),
                        ("last_7_days", "Last 7 days"),
                        ("last_week", "Last week"),
                        ("last_30_days", "Last 30 days"),
                        ("last_month", "Last month"),
                    ],
                ),
                Field::select("group", "Group by", [("day", "Day"), ("week", "Week")]),
                Field::text("category", "Category"),
                Field::text("team_id", "Team ID"),
                Field::text("owner_id", "Owner ID"),
            ]),
        ),
        Field::select(
            "frequency",
            "Frequency",
            [
                ("daily", "Daily"),
                ("weekly", "Weekly"),
                ("monthly", "Monthly"),
            ],
        )
        .required(),
        Field::new(
            "weekday",
            "Weekday (1 = Monday, 7 = Sunday)",
            FieldType::Integer,
        ),
        Field::new("day_of_month", "Day of month (1–28)", FieldType::Integer),
        Field::text("send_time", "Send time (HH:MM)"),
        Field::text("time_zone", "Time zone"),
        Field::select("format", "Format", [("csv", "CSV"), ("pdf", "PDF")]).required(),
        Field::new(
            "addresses",
            "Email addresses (comma separated)",
            FieldType::List,
        ),
        Field::new("user_ids", "Member IDs (comma separated)", FieldType::List),
        Field::new("active", "Active", FieldType::Toggle),
    ];
    ui::editor(
        if id.is_some() {
            "Edit schedule"
        } else {
            "New schedule"
        },
        fields,
        initial,
        mutation,
        move |mut input, open| {
            prepare_schedule(&mut input);
            mutation.run(
                move |api| async move {
                    let input: ReportScheduleInput = ui::decode(input)?;
                    match id {
                        Some(id) => api.update_report_schedule(id, &input).await,
                        None => api.create_report_schedule(&input).await,
                    }
                },
                move |_| {
                    open.set(false);
                    mutation.saved("Schedule saved.");
                    Ok(())
                },
            );
        },
    )
}

fn prepare_schedule(input: &mut Value) {
    if input["source"] == "custom" {
        input["helpdesk"] = Value::Null;
    } else {
        input["report_id"] = Value::Null;
    }
    if input["frequency"] != "weekly" {
        input["weekday"] = Value::Null;
    }
    if input["frequency"] != "monthly" {
        input["day_of_month"] = Value::Null;
    }
}

#[component]
fn TestSend(id: Uuid, mutation: ui::Mutation) -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
            on:click=move |_| open.set(true)>"Test send"</button>
        <ui::DialogPanel title="Test send" open=Signal::derive(move || open.get())
            on_close=Callback::new(move |()| open.set(false))>
            <p>"Queue this report for the configured recipients?"</p>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" disabled=move || mutation.pending.get()
                    on:click=move |_| {
                        open.set(false);
                        mutation.run(move |api| async move { api.send_report_schedule(id).await },
                            move |response| { mutation.saved(&format!("Queued {} email(s).", response.mails)); Ok(()) });
                    }>"Queue report"</button>
                <button type="button" class="tc-btn" on:click=move |_| open.set(false)>"Cancel"</button>
            </div>
        </ui::DialogPanel>
    }
}
