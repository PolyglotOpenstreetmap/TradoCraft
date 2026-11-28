//! Planning settings (`/planning/settings`): general config, working hours, absences, and skills.

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::planning::{
    Absence, AbsenceInput, AbsenceParams, Board, BoardParams, BoardTechnician, HoursParams,
    HoursSlotInput, PlanningSettings, Skill, SkillInput, TechnicianHours, UserSkill,
    UserSkillInput, UserSkillsInput, WorkingHoursInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::shell::app_href;
use crate::components::tabs::{
    resolve_active_segment, visible_segments, SegmentTab, SegmentedTabs,
};
use crate::pages::planning::today_date;
use crate::pages::{opt_trimmed, parse_i32};
use crate::state::AppContext;

const ABSENCE_KINDS: &[(&str, &str)] = &[
    ("vacation", "Vacation"),
    ("sick", "Sick leave"),
    ("training", "Training"),
    ("other", "Other"),
];

const WEEKDAYS: &[(i32, &str)] = &[
    (1, "Monday"),
    (2, "Tuesday"),
    (3, "Wednesday"),
    (4, "Thursday"),
    (5, "Friday"),
    (6, "Saturday"),
    (7, "Sunday"),
];

fn normalize_time_hms(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Time cannot be empty (use HH:MM or HH:MM:SS).".to_string());
    }
    let parts: Vec<&str> = trimmed.split(':').collect();
    match parts.as_slice() {
        [hh, mm] => {
            let h: u8 = hh
                .parse()
                .map_err(|_| "Invalid hour in time.".to_string())?;
            let m: u8 = mm
                .parse()
                .map_err(|_| "Invalid minute in time.".to_string())?;
            if h > 23 || m > 59 {
                return Err("Time hour must be 00-23 and minute 00-59.".to_string());
            }
            Ok(format!("{h:02}:{m:02}:00"))
        }
        [hh, mm, ss] => {
            let h: u8 = hh
                .parse()
                .map_err(|_| "Invalid hour in time.".to_string())?;
            let m: u8 = mm
                .parse()
                .map_err(|_| "Invalid minute in time.".to_string())?;
            let s: u8 = ss
                .parse()
                .map_err(|_| "Invalid second in time.".to_string())?;
            if h > 23 || m > 59 || s > 59 {
                return Err("Time must have valid HH:MM:SS components.".to_string());
            }
            Ok(format!("{h:02}:{m:02}:{s:02}"))
        }
        _ => Err("Time must use HH:MM or HH:MM:SS format.".to_string()),
    }
}

fn short_time(value: &str) -> String {
    value.get(..5).unwrap_or(value).to_string()
}

#[derive(Clone, Debug)]
struct EditableSlot {
    weekday: i32,
    start_time: String,
    end_time: String,
}

fn slots_from_hours(rows: Vec<TechnicianHours>) -> Vec<EditableSlot> {
    rows.into_iter()
        .map(|r| EditableSlot {
            weekday: r.weekday,
            start_time: short_time(&r.start_time),
            end_time: short_time(&r.end_time),
        })
        .collect()
}

#[component]
pub fn PlanningSettingsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let active_tab = RwSignal::new("general".to_string());
    let fb = Feedback::new();
    let loading = RwSignal::new(false);
    let busy_count = RwSignal::new(0_u32);
    let busy = Signal::derive(move || busy_count.get() > 0);

    let settings_loaded = RwSignal::new(false);
    let settings_error = RwSignal::new(Option::<String>::None);
    let buffer_input = RwSignal::new(String::from("15"));
    let default_minutes_input = RwSignal::new(String::from("120"));
    let timezone_input = RwSignal::new(String::from("Europe/Brussels"));

    let technicians = RwSignal::new(Vec::<BoardTechnician>::new());
    let skills = RwSignal::new(Vec::<Skill>::new());
    let absences = RwSignal::new(Vec::<Absence>::new());

    // Working hours editor state
    let hours_target_user = RwSignal::new(String::new());
    let hours_slots = RwSignal::new(Vec::<EditableSlot>::new());
    let hours_loading = RwSignal::new(false);
    let hours_loaded_for = RwSignal::new(Option::<String>::None);
    let hours_guard = RequestGuard::new();

    // Absences form state
    let abs_editing_id = RwSignal::new(Option::<Uuid>::None);
    let abs_user_id = RwSignal::new(String::new());
    let abs_from_date = RwSignal::new(today_date().to_string());
    let abs_to_date = RwSignal::new(today_date().to_string());
    let abs_kind = RwSignal::new("vacation".to_string());
    let abs_note = RwSignal::new(String::new());
    let abs_filter_user = RwSignal::new(String::new());

    // Skills catalog form state
    let skill_editing_id = RwSignal::new(Option::<Uuid>::None);
    let skill_code = RwSignal::new(String::new());
    let skill_name = RwSignal::new(String::new());

    // Technician skills assignment state
    let tech_skill_user = RwSignal::new(String::new());
    let tech_skills = RwSignal::new(Vec::<UserSkill>::new());
    let tech_skills_loading = RwSignal::new(false);
    let tech_skills_loaded_for = RwSignal::new(Option::<Uuid>::None);
    let tech_skills_guard = RequestGuard::new();
    let add_skill_id = RwSignal::new(String::new());
    let add_skill_level = RwSignal::new("2".to_string());

    let guard = RequestGuard::new();

    let has_perm = move |perm: &'static str| {
        ctx.session
            .with(|s| s.as_ref().is_some_and(|sess| sess.me.has_permission(perm)))
    };
    let can_read = move || has_perm("planning.read");
    let can_write = move || has_perm("planning.write");
    let can_admin = move || has_perm("planning.admin");

    let tabs_sig = Signal::derive(move || {
        visible_segments(vec![
            (SegmentTab::new("general", "General"), true),
            (SegmentTab::new("hours", "Working Hours"), true),
            (SegmentTab::new("absences", "Absences"), true),
            (SegmentTab::new("skills", "Skills"), true),
        ])
    });

    Effect::new(move |_| {
        let vis = tabs_sig.get();
        let current = active_tab.get();
        if let Some(next) = resolve_active_segment(Some(&current), &vis) {
            if next != current {
                active_tab.set(next);
            }
        }
    });

    let load_settings = Callback::new(move |_| {
        if !can_read() {
            return;
        }
        settings_error.set(None);
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move { client.get_planning_settings().await },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                match res {
                    Ok(cfg) => {
                        set_alive(buffer_input, cfg.travel_buffer_minutes.to_string());
                        set_alive(default_minutes_input, cfg.default_job_minutes.to_string());
                        set_alive(timezone_input, cfg.timezone);
                        set_alive(settings_loaded, true);
                        set_alive(settings_error, None);
                    }
                    Err(err) => {
                        set_alive(settings_loaded, false);
                        set_alive(settings_error, Some(err.to_string()));
                    }
                }
            },
        );
    });

    let load_working_hours = Callback::new(move |target: String| {
        set_alive(hours_slots, Vec::new());
        set_alive(hours_loaded_for, None);
        let parsed_uid = if target.is_empty() {
            None
        } else {
            match Uuid::parse_str(&target) {
                Ok(id) => Some(id),
                Err(_) => return,
            }
        };
        let defaults = parsed_uid.is_none();
        let seq = hours_guard.bump();
        let target_check = target.clone();
        set_alive(hours_loading, true);
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .list_working_hours(&HoursParams {
                        user_id: parsed_uid,
                        defaults,
                    })
                    .await
            },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                if !hours_guard.is_current(seq)
                    || hours_target_user.try_get_untracked().unwrap_or_default() != target_check
                {
                    return;
                }
                set_alive(hours_loading, false);
                match res {
                    Ok(rows) => {
                        set_alive(hours_slots, slots_from_hours(rows));
                        set_alive(hours_loaded_for, Some(target_check));
                    }
                    Err(err) => {
                        set_alive(hours_loaded_for, None);
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    });

    let load_user_skills = Callback::new(move |user_str: String| {
        set_alive(tech_skills, Vec::new());
        set_alive(tech_skills_loaded_for, None);
        let Ok(uid) = Uuid::parse_str(&user_str) else {
            set_alive(tech_skills_loading, false);
            return;
        };
        let seq = tech_skills_guard.bump();
        let user_check = user_str.clone();
        set_alive(tech_skills_loading, true);
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move { client.list_user_skills(uid).await },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                if !tech_skills_guard.is_current(seq)
                    || tech_skill_user.try_get_untracked().unwrap_or_default() != user_check
                {
                    return;
                }
                set_alive(tech_skills_loading, false);
                match res {
                    Ok(list) => {
                        set_alive(tech_skills, list);
                        set_alive(tech_skills_loaded_for, Some(uid));
                    }
                    Err(err) => {
                        set_alive(tech_skills_loaded_for, None);
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    });

    let load_absences = Callback::new(move |_| {
        let uid = Uuid::parse_str(abs_filter_user.get_untracked().trim()).ok();
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .list_absences(&AbsenceParams {
                        user_id: uid,
                        from: None,
                        to: None,
                    })
                    .await
            },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                match res {
                    Ok(list) => {
                        set_alive(absences, list);
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    });

    let reload_all = Callback::new(move |_| {
        if !can_read() {
            return;
        }
        load_settings.run(());
        let seq = guard.bump();
        let today = today_date();
        let to = today + chrono::Days::new(6);
        set_alive(loading, true);
        spawn_api(
            ctx,
            move |client| async move {
                let skill_list = client.list_skills().await?;
                let abs_list = client.list_absences(&AbsenceParams::default()).await?;
                let hours_list = client
                    .list_working_hours(&HoursParams {
                        user_id: None,
                        defaults: true,
                    })
                    .await?;
                let board: Board = client
                    .get_planning_board(&BoardParams { from: today, to })
                    .await?;
                Ok((skill_list, abs_list, hours_list, board))
            },
            move |res| {
                set_alive(loading, false);
                if !guard.is_current(seq) {
                    return;
                }
                match res {
                    Ok((skill_list, abs_list, hours_list, board)) => {
                        set_alive(skills, skill_list);
                        set_alive(absences, abs_list);
                        if hours_target_user
                            .try_get_untracked()
                            .unwrap_or_default()
                            .is_empty()
                        {
                            set_alive(hours_slots, slots_from_hours(hours_list));
                            set_alive(hours_loaded_for, Some(String::new()));
                        }
                        if abs_user_id
                            .try_get_untracked()
                            .unwrap_or_default()
                            .is_empty()
                        {
                            if let Some(first) = board.technicians.first() {
                                set_alive(abs_user_id, first.user_id.to_string());
                            }
                        }
                        if tech_skill_user
                            .try_get_untracked()
                            .unwrap_or_default()
                            .is_empty()
                        {
                            if let Some(first) = board.technicians.first() {
                                set_alive(tech_skill_user, first.user_id.to_string());
                                set_alive(tech_skills, first.skills.clone());
                                set_alive(tech_skills_loaded_for, Some(first.user_id));
                            }
                        }
                        set_alive(technicians, board.technicians);
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    });

    Effect::new(move |_| {
        let _ = ctx.session.get();
        reload_all.run(());
    });

    let save_settings = move |ev: SubmitEvent| {
        ev.prevent_default();
        fb.clear();
        let buffer = match parse_i32("Travel buffer (minutes)", &buffer_input.get_untracked(), 15) {
            Ok(v) => v,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let default_mins = match parse_i32(
            "Default job length (minutes)",
            &default_minutes_input.get_untracked(),
            120,
        ) {
            Ok(v) => v,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let tz = timezone_input.get_untracked().trim().to_string();
        if tz.is_empty() {
            fb.fail("Timezone is required.");
            return;
        }
        let input = PlanningSettings {
            travel_buffer_minutes: buffer,
            default_job_minutes: default_mins,
            timezone: tz,
        };
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move { client.update_planning_settings(&input).await },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                match res {
                    Ok(saved) => {
                        set_alive(buffer_input, saved.travel_buffer_minutes.to_string());
                        set_alive(default_minutes_input, saved.default_job_minutes.to_string());
                        set_alive(timezone_input, saved.timezone);
                        fb.ok("Planning settings saved.");
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    };

    let save_working_hours = move |_: leptos::ev::MouseEvent| {
        fb.clear();
        let target = hours_target_user.get_untracked();
        if hours_loaded_for.get_untracked().as_deref() != Some(target.as_str()) {
            fb.fail("Working hours are still loading for this target.");
            return;
        }
        let uid = if target.is_empty() {
            None
        } else {
            match Uuid::parse_str(&target) {
                Ok(id) => Some(id),
                Err(_) => {
                    fb.fail("Invalid technician selected.");
                    return;
                }
            }
        };
        let mut slots = Vec::new();
        for slot in hours_slots.get_untracked() {
            let start = match normalize_time_hms(&slot.start_time) {
                Ok(s) => s,
                Err(msg) => {
                    fb.fail(msg);
                    return;
                }
            };
            let end = match normalize_time_hms(&slot.end_time) {
                Ok(s) => s,
                Err(msg) => {
                    fb.fail(msg);
                    return;
                }
            };
            slots.push(HoursSlotInput {
                weekday: slot.weekday,
                start_time: start,
                end_time: end,
            });
        }
        let input = WorkingHoursInput {
            user_id: uid,
            slots,
        };
        let target_check = target;
        let seq = hours_guard.bump();
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move { client.set_working_hours(&input).await },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                let still_same = hours_guard.is_current(seq)
                    && hours_target_user.try_get_untracked().unwrap_or_default() == target_check;
                match res {
                    Ok(saved) => {
                        if still_same {
                            set_alive(hours_slots, slots_from_hours(saved));
                            set_alive(hours_loaded_for, Some(target_check));
                        }
                        fb.ok("Working hours saved.");
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    };

    let submit_absence = move |ev: SubmitEvent| {
        ev.prevent_default();
        fb.clear();
        let Ok(uid) = Uuid::parse_str(abs_user_id.get_untracked().trim()) else {
            fb.fail("Select a technician for the absence.");
            return;
        };
        let Ok(from_date) =
            NaiveDate::parse_from_str(abs_from_date.get_untracked().trim(), "%Y-%m-%d")
        else {
            fb.fail("From date must use YYYY-MM-DD.");
            return;
        };
        let Ok(to_date) = NaiveDate::parse_from_str(abs_to_date.get_untracked().trim(), "%Y-%m-%d")
        else {
            fb.fail("To date must use YYYY-MM-DD.");
            return;
        };
        let input = AbsenceInput {
            user_id: uid,
            from_date,
            to_date,
            kind: abs_kind.get_untracked(),
            note: opt_trimmed(&abs_note.get_untracked()),
        };
        let editing = abs_editing_id.get_untracked();
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move {
                if let Some(id) = editing {
                    client.update_absence(id, &input).await?;
                    Ok("Absence updated.")
                } else {
                    client.create_absence(&input).await?;
                    Ok("Absence created.")
                }
            },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                match res {
                    Ok(msg) => {
                        set_alive(abs_editing_id, None);
                        set_alive(abs_note, String::new());
                        fb.ok(msg);
                        load_absences.run(());
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    };

    let submit_skill = move |ev: SubmitEvent| {
        ev.prevent_default();
        fb.clear();
        let code = skill_code.get_untracked().trim().to_string();
        let name = skill_name.get_untracked().trim().to_string();
        if code.is_empty() || name.is_empty() {
            fb.fail("Skill code and name are required.");
            return;
        }
        let editing = skill_editing_id.get_untracked();
        let input = SkillInput { code, name };
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move {
                let msg = if let Some(id) = editing {
                    client.update_skill(id, &input).await?;
                    "Skill updated."
                } else {
                    client.create_skill(&input).await?;
                    "Skill created."
                };
                let refreshed = client.list_skills().await?;
                Ok((msg, refreshed))
            },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                match res {
                    Ok((msg, refreshed)) => {
                        set_alive(skills, refreshed);
                        set_alive(skill_editing_id, None);
                        set_alive(skill_code, String::new());
                        set_alive(skill_name, String::new());
                        fb.ok(msg);
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    };

    let save_tech_skills = move |next_list: Vec<UserSkillInput>| {
        fb.clear();
        let user_str = tech_skill_user.get_untracked();
        let Ok(uid) = Uuid::parse_str(user_str.trim()) else {
            fb.fail("Select a technician first.");
            return;
        };
        if tech_skills_loaded_for.get_untracked() != Some(uid) {
            fb.fail("Technician skills are still loading.");
            return;
        }
        let seq = tech_skills_guard.bump();
        busy_count.try_update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .set_user_skills(uid, &UserSkillsInput { skills: next_list })
                    .await
            },
            move |res| {
                busy_count.try_update(|c| *c = c.saturating_sub(1));
                let still_same = tech_skills_guard.is_current(seq)
                    && tech_skills_loaded_for.try_get_untracked().flatten() == Some(uid);
                match res {
                    Ok(saved) => {
                        if still_same {
                            set_alive(tech_skills, saved);
                        }
                        fb.ok("Technician skills updated.");
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    };

    view! {
        <section class="tc-page" data-target="planning-settings-page">
            <div class="tc-page-header">
                <div>
                    <div class="tc-inline-actions">
                        <A
                            href=app_href("/planning")
                            attr:class="tc-btn tc-btn-secondary"
                            attr:data-target="planning-back-link"
                        >
                            "Back to Planning"
                        </A>
                    </div>
                    <h1>"Planning Settings"</h1>
                    <p class="tc-muted">"Configure travel buffers, working hours, technician absences, and skills."</p>
                </div>
            </div>

            <Show
                when=can_read
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-muted">"You need planning.read permission to view planning settings."</p>
                    </div>
                }
            >
                <FeedbackView fb prefix="planning-settings" dismissible=true />

                <SegmentedTabs
                    tabs=tabs_sig
                    active=active_tab
                    on_select=Callback::new(move |tab| active_tab.set(tab))
                    target="planning-settings-tabs"
                />

                {move || match active_tab.get().as_str() {
                    "general" => view! {
                        <div class="tc-card" data-target="planning-settings-general">
                            <h2>"General Configuration"</h2>
                            {move || settings_error.get().map(|err| view! {
                                <div class="tc-inline-actions" style="margin-bottom: var(--space-sm);" data-target="planning-settings-error">
                                    <span class="tc-muted">{err}</span>
                                    <button type="button" class="tc-btn tc-btn-secondary" on:click=move |_| load_settings.run(())>"Retry"</button>
                                </div>
                            })}
                            <form class="tc-form" on:submit=save_settings>
                                <div class="tc-grid-3">
                                    <label class="tc-field">
                                        <span>"Travel buffer (minutes)"</span>
                                        <input
                                            class="tc-input"
                                            type="number"
                                            min="0"
                                            max="480"
                                            prop:value=move || buffer_input.get()
                                            on:input=move |ev| buffer_input.set(event_target_value(&ev))
                                            disabled=move || !can_admin() || !settings_loaded.get() || busy.get()
                                            data-target="planning-setting-buffer"
                                        />
                                    </label>
                                    <label class="tc-field">
                                        <span>"Default job duration (minutes)"</span>
                                        <input
                                            class="tc-input"
                                            type="number"
                                            min="15"
                                            max="1440"
                                            prop:value=move || default_minutes_input.get()
                                            on:input=move |ev| default_minutes_input.set(event_target_value(&ev))
                                            disabled=move || !can_admin() || !settings_loaded.get() || busy.get()
                                            data-target="planning-setting-default-mins"
                                        />
                                    </label>
                                    <label class="tc-field">
                                        <span>"Time zone"</span>
                                        <input
                                            class="tc-input"
                                            type="text"
                                            prop:value=move || timezone_input.get()
                                            on:input=move |ev| timezone_input.set(event_target_value(&ev))
                                            disabled=move || !can_admin() || !settings_loaded.get() || busy.get()
                                            data-target="planning-setting-timezone"
                                        />
                                    </label>
                                </div>
                                <Show when=can_admin>
                                    <div class="tc-form-actions">
                                        <button
                                            type="submit"
                                            class="tc-btn tc-btn-primary"
                                            disabled=move || !settings_loaded.get() || busy.get()
                                            data-target="planning-setting-save"
                                        >
                                            "Save Settings"
                                        </button>
                                    </div>
                                </Show>
                            </form>
                        </div>
                    }.into_any(),
                    "hours" => view! {
                        <div class="tc-card" data-target="planning-settings-hours">
                            <div class="tc-page-header">
                                <h2>"Working Hours"</h2>
                                <Show when=can_write>
                                    <div class="tc-inline-actions">
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-secondary"
                                            disabled=move || {
                                                hours_loading.get()
                                                    || hours_loaded_for.get().as_deref() != Some(&hours_target_user.get())
                                                    || busy.get()
                                            }
                                            on:click=move |_| {
                                                hours_slots.update(|list| {
                                                    list.push(EditableSlot {
                                                        weekday: 1,
                                                        start_time: "08:00".to_string(),
                                                        end_time: "17:00".to_string(),
                                                    });
                                                });
                                            }
                                            data-target="planning-hours-add-slot"
                                        >
                                            "+ Add Slot"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-primary"
                                            disabled=move || {
                                                hours_loading.get()
                                                    || hours_loaded_for.get().as_deref() != Some(&hours_target_user.get())
                                                    || busy.get()
                                            }
                                            on:click=save_working_hours
                                            data-target="planning-hours-save"
                                        >
                                            "Save Hours"
                                        </button>
                                    </div>
                                </Show>
                            </div>
                            <label class="tc-field">
                                <span>"Target schedule"</span>
                                <select
                                    class="tc-input"
                                    prop:value=move || hours_target_user.get()
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        hours_target_user.set(v.clone());
                                        load_working_hours.run(v);
                                    }
                                    data-target="planning-hours-target"
                                >
                                    <option value="">"Company Default"</option>
                                    {move || technicians.get().into_iter().map(|t| view! {
                                        <option value=t.user_id.to_string()>{t.display_name}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <Show
                                when=move || !hours_slots.get().is_empty()
                                fallback=move || view! {
                                    <p class="tc-muted">"No custom slots set (technician inherits company default when empty)."</p>
                                }
                            >
                                <table class="tc-table">
                                    <thead>
                                        <tr>
                                            <th>"Weekday"</th>
                                            <th>"Start (HH:MM)"</th>
                                            <th>"End (HH:MM)"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {move || hours_slots.get().into_iter().enumerate().map(|(idx, slot)| {
                                            let day_val = slot.weekday.to_string();
                                            let start_val = slot.start_time.clone();
                                            let end_val = slot.end_time.clone();
                                            view! {
                                                <tr>
                                                    <td>
                                                        <select
                                                            class="tc-input"
                                                            prop:value=day_val
                                                            disabled=move || !can_write()
                                                            on:change=move |ev| {
                                                                if let Ok(d) = event_target_value(&ev).parse::<i32>() {
                                                                    hours_slots.update(|list| {
                                                                        if let Some(item) = list.get_mut(idx) {
                                                                            item.weekday = d;
                                                                        }
                                                                    });
                                                                }
                                                            }
                                                        >
                                                            {WEEKDAYS.iter().map(|(d, label)| view! {
                                                                <option value=d.to_string()>{*label}</option>
                                                            }).collect_view()}
                                                        </select>
                                                    </td>
                                                    <td>
                                                        <input
                                                            class="tc-input"
                                                            type="text"
                                                            prop:value=start_val
                                                            disabled=move || !can_write()
                                                            on:input=move |ev| {
                                                                let v = event_target_value(&ev);
                                                                hours_slots.update(|list| {
                                                                    if let Some(item) = list.get_mut(idx) {
                                                                        item.start_time = v;
                                                                    }
                                                                });
                                                            }
                                                        />
                                                    </td>
                                                    <td>
                                                        <input
                                                            class="tc-input"
                                                            type="text"
                                                            prop:value=end_val
                                                            disabled=move || !can_write()
                                                            on:input=move |ev| {
                                                                let v = event_target_value(&ev);
                                                                hours_slots.update(|list| {
                                                                    if let Some(item) = list.get_mut(idx) {
                                                                        item.end_time = v;
                                                                    }
                                                                });
                                                            }
                                                        />
                                                    </td>
                                                    <td>
                                                        <Show when=can_write>
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-secondary"
                                                                on:click=move |_| {
                                                                    hours_slots.update(|list| {
                                                                        if idx < list.len() {
                                                                            list.remove(idx);
                                                                        }
                                                                    });
                                                                }
                                                            >
                                                                "Remove"
                                                            </button>
                                                        </Show>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </Show>
                        </div>
                    }.into_any(),
                    "absences" => view! {
                        <div class="tc-card" data-target="planning-settings-absences">
                            <h2>"Technician Absences"</h2>
                            <form class="tc-form" on:submit=submit_absence>
                                <div class="tc-grid-3">
                                    <label class="tc-field">
                                        <span>"Technician"</span>
                                        <select
                                            class="tc-input"
                                            prop:value=move || abs_user_id.get()
                                            on:change=move |ev| abs_user_id.set(event_target_value(&ev))
                                            data-target="planning-absence-user"
                                        >
                                            <option value="">"Select technician..."</option>
                                            {move || technicians.get().into_iter().map(|t| view! {
                                                <option value=t.user_id.to_string()>{t.display_name}</option>
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="tc-field">
                                        <span>"Kind"</span>
                                        <select
                                            class="tc-input"
                                            prop:value=move || abs_kind.get()
                                            on:change=move |ev| abs_kind.set(event_target_value(&ev))
                                            data-target="planning-absence-kind"
                                        >
                                            {ABSENCE_KINDS.iter().map(|(k, label)| view! {
                                                <option value=*k>{*label}</option>
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="tc-field">
                                        <span>"Note"</span>
                                        <input
                                            class="tc-input"
                                            type="text"
                                            prop:value=move || abs_note.get()
                                            on:input=move |ev| abs_note.set(event_target_value(&ev))
                                            data-target="planning-absence-note"
                                        />
                                    </label>
                                    <label class="tc-field">
                                        <span>"From"</span>
                                        <input
                                            class="tc-input"
                                            type="date"
                                            prop:value=move || abs_from_date.get()
                                            on:input=move |ev| abs_from_date.set(event_target_value(&ev))
                                            data-target="planning-absence-from"
                                        />
                                    </label>
                                    <label class="tc-field">
                                        <span>"To"</span>
                                        <input
                                            class="tc-input"
                                            type="date"
                                            prop:value=move || abs_to_date.get()
                                            on:input=move |ev| abs_to_date.set(event_target_value(&ev))
                                            data-target="planning-absence-to"
                                        />
                                    </label>
                                </div>
                                <div class="tc-form-actions">
                                    <button
                                        type="submit"
                                        class="tc-btn tc-btn-primary"
                                        disabled=move || busy.get()
                                        data-target="planning-absence-submit"
                                    >
                                        {move || if abs_editing_id.get().is_some() { "Update Absence" } else { "Record Absence" }}
                                    </button>
                                    <Show when=move || abs_editing_id.get().is_some()>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-secondary"
                                            on:click=move |_| {
                                                abs_editing_id.set(None);
                                                abs_note.set(String::new());
                                            }
                                        >
                                            "Cancel Edit"
                                        </button>
                                    </Show>
                                </div>
                            </form>

                            <div class="tc-inline-actions">
                                <label class="tc-field">
                                    <span>"Filter by technician"</span>
                                    <select
                                        class="tc-input"
                                        prop:value=move || abs_filter_user.get()
                                        on:change=move |ev| {
                                            abs_filter_user.set(event_target_value(&ev));
                                            load_absences.run(());
                                        }
                                    >
                                        <option value="">"All technicians"</option>
                                        {move || technicians.get().into_iter().map(|t| view! {
                                            <option value=t.user_id.to_string()>{t.display_name}</option>
                                        }).collect_view()}
                                    </select>
                                </label>
                            </div>

                            <Show
                                when=move || !absences.get().is_empty()
                                fallback=move || view! { <p class="tc-muted">"No absences recorded."</p> }
                            >
                                <table class="tc-table">
                                    <thead>
                                        <tr>
                                            <th>"Technician"</th>
                                            <th>"From"</th>
                                            <th>"To"</th>
                                            <th>"Kind"</th>
                                            <th>"Note"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {move || absences.get().into_iter().map(|a| {
                                            let a_edit = a.clone();
                                            let id_del = a.id;
                                            let del_target = format!("planning-absence-delete-{}", a.id);
                                            view! {
                                                <tr>
                                                    <td>{a.user_name}</td>
                                                    <td>{a.from_date.to_string()}</td>
                                                    <td>{a.to_date.to_string()}</td>
                                                    <td><span class="tc-badge">{a.kind}</span></td>
                                                    <td>{a.note}</td>
                                                    <td class="tc-inline-actions">
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-secondary"
                                                            on:click=move |_| {
                                                                abs_editing_id.set(Some(a_edit.id));
                                                                abs_user_id.set(a_edit.user_id.to_string());
                                                                abs_from_date.set(a_edit.from_date.to_string());
                                                                abs_to_date.set(a_edit.to_date.to_string());
                                                                abs_kind.set(a_edit.kind.clone());
                                                                abs_note.set(a_edit.note.clone());
                                                            }
                                                        >
                                                            "Edit"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-secondary"
                                                            disabled=move || busy.get()
                                                            on:click=move |_| {
                                                                busy_count.try_update(|c| *c = c.saturating_add(1));
                                                                spawn_api(
                                                                    ctx,
                                                                    move |client| async move {
                                                                        client.delete_absence(id_del).await
                                                                    },
                                                                    move |res| {
                                                                        busy_count.try_update(|c| *c = c.saturating_sub(1));
                                                                        match res {
                                                                            Ok(()) => {
                                                                                fb.ok("Absence deleted.");
                                                                                load_absences.run(());
                                                                            }
                                                                            Err(err) => {
                                                                                fb.fail(err.to_string());
                                                                            }
                                                                        }
                                                                    },
                                                                );
                                                            }
                                                            attr:data-target=del_target
                                                        >
                                                            "Delete"
                                                        </button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </Show>
                        </div>
                    }.into_any(),
                    _ => view! {
                        <div class="tc-stack" data-target="planning-settings-skills">
                            <div class="tc-card">
                                <h2>"Skills Catalogue"</h2>
                                <Show when=can_admin>
                                    <form class="tc-form" on:submit=submit_skill>
                                        <div class="tc-grid-3">
                                            <label class="tc-field">
                                                <span>"Code"</span>
                                                <input
                                                    class="tc-input"
                                                    type="text"
                                                    placeholder="HVAC"
                                                    prop:value=move || skill_code.get()
                                                    on:input=move |ev| skill_code.set(event_target_value(&ev))
                                                    data-target="planning-skill-code"
                                                />
                                            </label>
                                            <label class="tc-field">
                                                <span>"Name"</span>
                                                <input
                                                    class="tc-input"
                                                    type="text"
                                                    placeholder="Heat Pump Certification"
                                                    prop:value=move || skill_name.get()
                                                    on:input=move |ev| skill_name.set(event_target_value(&ev))
                                                    data-target="planning-skill-name"
                                                />
                                            </label>
                                            <div class="tc-form-actions">
                                                <button
                                                    type="submit"
                                                    class="tc-btn tc-btn-primary"
                                                    disabled=move || busy.get()
                                                    data-target="planning-skill-submit"
                                                >
                                                    {move || if skill_editing_id.get().is_some() { "Update Skill" } else { "Add Skill" }}
                                                </button>
                                            </div>
                                        </div>
                                    </form>
                                </Show>

                                <Show
                                    when=move || !skills.get().is_empty()
                                    fallback=move || view! { <p class="tc-muted">"No skills defined yet."</p> }
                                >
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Code"</th>
                                                <th>"Name"</th>
                                                <th>"Actions"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || skills.get().into_iter().map(|s| {
                                                let s_edit = s.clone();
                                                let s_del = s.id;
                                                let del_target = format!("planning-skill-delete-{}", s.code);
                                                view! {
                                                    <tr>
                                                        <td><code>{s.code.clone()}</code></td>
                                                        <td>{s.name.clone()}</td>
                                                        <td class="tc-inline-actions">
                                                            {can_admin().then(move || view! {
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-secondary"
                                                                    on:click=move |_| {
                                                                        skill_editing_id.set(Some(s_edit.id));
                                                                        skill_code.set(s_edit.code.clone());
                                                                        skill_name.set(s_edit.name.clone());
                                                                    }
                                                                >
                                                                    "Edit"
                                                                </button>
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-secondary"
                                                                    disabled=move || {
                                                                        tech_skills_loading.get()
                                                                            || tech_skills_loaded_for
                                                                                .get()
                                                                                .is_none_or(|u| u.to_string() != tech_skill_user.get())
                                                                            || busy.get()
                                                                    }
                                                                    on:click=move |_| {
                                                                        busy_count.try_update(|c| *c = c.saturating_add(1));
                                                                        spawn_api(
                                                                            ctx,
                                                                            move |client| async move {
                                                                                client.delete_skill(s_del).await?;
                                                                                client.list_skills().await
                                                                            },
                                                                            move |res| {
                                                                                busy_count.try_update(|c| *c = c.saturating_sub(1));
                                                                                match res {
                                                                                    Ok(list) => {
                                                                                        set_alive(skills, list);
                                                                                        fb.ok("Skill deleted.");
                                                                                    }
                                                                                    Err(err) => {
                                                                                        fb.fail(err.to_string());
                                                                                    }
                                                                                }
                                                                            },
                                                                        );
                                                                    }
                                                                    attr:data-target=del_target
                                                                >
                                                                    "Delete"
                                                                </button>
                                                            })}
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </Show>
                            </div>

                            <div class="tc-card">
                                <h2>"Technician Skill Levels"</h2>
                                <label class="tc-field">
                                    <span>"Technician"</span>
                                    <select
                                        class="tc-input"
                                        prop:value=move || tech_skill_user.get()
                                        on:change=move |ev| {
                                            let v = event_target_value(&ev);
                                            tech_skill_user.set(v.clone());
                                            load_user_skills.run(v);
                                        }
                                        data-target="planning-tech-skill-user"
                                    >
                                        <option value="">"Select technician..."</option>
                                        {move || technicians.get().into_iter().map(|t| view! {
                                            <option value=t.user_id.to_string()>{t.display_name}</option>
                                        }).collect_view()}
                                    </select>
                                </label>

                                <Show when=can_write>
                                    <div class="tc-grid-3">
                                        <label class="tc-field">
                                            <span>"Skill"</span>
                                            <select
                                                class="tc-input"
                                                prop:value=move || add_skill_id.get()
                                                on:change=move |ev| add_skill_id.set(event_target_value(&ev))
                                            >
                                                <option value="">"Select skill..."</option>
                                                {move || skills.get().into_iter().map(|s| view! {
                                                    <option value=s.id.to_string()>{format!("{} - {}", s.code, s.name)}</option>
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        <label class="tc-field">
                                            <span>"Level (1-3)"</span>
                                            <select
                                                class="tc-input"
                                                prop:value=move || add_skill_level.get()
                                                on:change=move |ev| add_skill_level.set(event_target_value(&ev))
                                            >
                                                <option value="1">"1 - Basic"</option>
                                                <option value="2">"2 - Proficient"</option>
                                                <option value="3">"3 - Expert"</option>
                                            </select>
                                        </label>
                                        <div class="tc-form-actions">
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-secondary"
                                                disabled=move || {
                                                    tech_skills_loading.get()
                                                        || tech_skills_loaded_for
                                                            .get()
                                                            .is_none_or(|u| u.to_string() != tech_skill_user.get())
                                                        || busy.get()
                                                }
                                                on:click=move |_| {
                                                    let Ok(sid) = Uuid::parse_str(add_skill_id.get_untracked().trim()) else {
                                                        fb.fail("Select a skill to assign.");
                                                        return;
                                                    };
                                                    let level = add_skill_level.get_untracked().parse::<i32>().unwrap_or(1);
                                                    let mut next: Vec<UserSkillInput> = tech_skills
                                                        .get_untracked()
                                                        .into_iter()
                                                        .filter(|s| s.skill_id != sid)
                                                        .map(|s| UserSkillInput {
                                                            skill_id: s.skill_id,
                                                            level: s.level,
                                                        })
                                                        .collect();
                                                    next.push(UserSkillInput { skill_id: sid, level });
                                                    save_tech_skills(next);
                                                }
                                            >
                                                "Assign Skill"
                                            </button>
                                        </div>
                                    </div>
                                </Show>

                                <Show
                                    when=move || !tech_skills.get().is_empty()
                                    fallback=move || view! { <p class="tc-muted">"No skills assigned to this technician."</p> }
                                >
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Code"</th>
                                                <th>"Skill"</th>
                                                <th>"Level"</th>
                                                <th>"Actions"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || tech_skills.get().into_iter().map(|us| {
                                                let sid = us.skill_id;
                                                view! {
                                                    <tr>
                                                        <td><code>{us.code}</code></td>
                                                        <td>{us.name}</td>
                                                        <td>{format!("Level {}", us.level)}</td>
                                                        <td>
                                                            <Show when=can_write>
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-secondary"
                                                                    disabled=move || {
                                                                        tech_skills_loading.get()
                                                                            || tech_skills_loaded_for
                                                                                .get()
                                                                                .is_none_or(|u| u.to_string() != tech_skill_user.get())
                                                                            || busy.get()
                                                                    }
                                                                    on:click=move |_| {
                                                                        let next: Vec<UserSkillInput> = tech_skills
                                                                            .get_untracked()
                                                                            .into_iter()
                                                                            .filter(|item| item.skill_id != sid)
                                                                            .map(|item| UserSkillInput {
                                                                                skill_id: item.skill_id,
                                                                                level: item.level,
                                                                            })
                                                                            .collect();
                                                                        save_tech_skills(next);
                                                                    }
                                                                >
                                                                    "Remove"
                                                                </button>
                                                            </Show>
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </Show>
                            </div>
                        </div>
                    }.into_any(),
                }}
            </Show>
        </section>
    }
}
