use chrono::{Datelike, Duration, Local, NaiveDate};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Criterion {
    pub id: String,
    pub name: String,
    pub data_type: String, // "number" | "duration" | "boolean"
    pub min_val: f64,
    pub max_val: f64,
    pub unit: String,
    pub is_default: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCriterionInput {
    pub name: String,
    pub data_type: String,
    pub min_val: f64,
    pub max_val: f64,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurrenceRule {
    pub kind: String,           // "none" | "daily" | "weekdays" | "weekly" | "monthly"
    pub days_of_week: Vec<u32>, // 1=Mon .. 7=Sun
    pub until: Option<String>,  // "YYYY-MM-DD"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSlot {
    pub id: String,
    pub task_id: String,
    pub start_at: String, // "YYYY-MM-DDTHH:MM"
    pub end_at: String,   // "YYYY-MM-DDTHH:MM"
    pub status: String,   // "upcoming" | "active" | "done" | "missed"
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutItem {
    pub id: String,
    pub task_id: String,
    pub label: String,
    pub target_path: String,
    pub kind: String, // "file" | "folder"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFish {
    pub id: String,
    pub name: String,
    pub image_data: String, // PNG data URL
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeItem {
    pub task_id: String,
    pub title: String,
    pub short_name: String,
    pub fish_color: u32,
    pub fish_shape: String,
    pub custom_fish_image: Option<String>,
    pub completed_count: i64,
    pub last_completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskLink {
    pub id: String,
    pub from_task_id: String,
    pub to_task_id: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskBrief {
    pub id: String,
    pub title: String,
    pub short_name: String,
    pub fish_color: u32,
    pub fish_shape: String,
    pub custom_fish_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskItem {
    pub id: String,
    pub title: String,
    pub short_name: String,
    pub notes: String,
    pub fish_color: u32,
    pub fish_shape: String,
    pub custom_fish_id: Option<String>,
    pub custom_fish_image: Option<String>,
    pub recurrence: Option<RecurrenceRule>,
    pub active_slot: TaskSlot,
    pub slots: Vec<TaskSlot>,
    pub shortcuts: Vec<ShortcutItem>,
    pub criteria_values: HashMap<String, f64>,
    pub pomodoro_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub slot_id: String,
    pub task_id: String,
    pub title: String,
    pub short_name: String,
    pub fish_color: u32,
    pub date: String,
    pub start_at: String,
    pub end_at: String,
    pub status: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DueReminder {
    pub slot_id: String,
    pub task_id: String,
    pub title: String,
    pub short_name: String,
    pub start_at: String,
    pub end_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskInput {
    pub title: String,
    pub short_name: String,
    pub notes: String,
    pub fish_color: u32,
    pub fish_shape: String,
    pub custom_fish_id: Option<String>,
    pub start_at: String,
    pub end_at: String,
    pub recurrence: Option<RecurrenceRule>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTaskInput {
    pub id: String,
    pub title: String,
    pub short_name: String,
    pub notes: String,
    pub fish_color: u32,
    pub fish_shape: String,
    pub custom_fish_id: Option<String>,
}

pub fn init_db(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create app dir: {e}"))?;
    }
    let conn = Connection::open(db_path).map_err(|e| format!("Failed to open SQLite: {e}"))?;
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            short_name TEXT NOT NULL,
            notes TEXT NOT NULL DEFAULT '',
            fish_color INTEGER NOT NULL DEFAULT 16747069,
            fish_shape TEXT NOT NULL DEFAULT 'round',
            recurrence_json TEXT,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS task_slots (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            start_at TEXT NOT NULL,
            end_at TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'upcoming',
            completed_at TEXT,
            notified INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS shortcuts (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            label TEXT NOT NULL,
            target_path TEXT NOT NULL,
            kind TEXT NOT NULL DEFAULT 'file',
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_slots_task ON task_slots(task_id);
        CREATE INDEX IF NOT EXISTS idx_slots_range ON task_slots(start_at, end_at);
        CREATE INDEX IF NOT EXISTS idx_shortcuts_task ON shortcuts(task_id);

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS criteria (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            data_type TEXT NOT NULL DEFAULT 'number',
            min_val REAL NOT NULL DEFAULT 1,
            max_val REAL NOT NULL DEFAULT 5,
            unit TEXT NOT NULL DEFAULT '',
            is_default INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS task_criteria_values (
            task_id TEXT NOT NULL,
            criterion_id TEXT NOT NULL,
            value_num REAL NOT NULL,
            PRIMARY KEY (task_id, criterion_id),
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
            FOREIGN KEY (criterion_id) REFERENCES criteria(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS pomodoro_sessions (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            slot_id TEXT,
            duration_min INTEGER NOT NULL,
            completed_at TEXT NOT NULL,
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS custom_fishes (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            image_data TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS task_links (
            id TEXT PRIMARY KEY,
            from_task_id TEXT NOT NULL,
            to_task_id TEXT NOT NULL,
            label TEXT NOT NULL DEFAULT '',
            FOREIGN KEY (from_task_id) REFERENCES tasks(id) ON DELETE CASCADE,
            FOREIGN KEY (to_task_id) REFERENCES tasks(id) ON DELETE CASCADE
        );
        ",
    )
    .map_err(|e| format!("Failed to initialize schema: {e}"))?;

    ensure_column(&conn, "tasks", "recurrence_json", "TEXT")?;
    ensure_column(&conn, "tasks", "custom_fish_id", "TEXT")?;
    ensure_column(&conn, "task_slots", "notified", "INTEGER NOT NULL DEFAULT 0")?;

    seed_default_criteria(&conn)?;
    Ok(conn)
}

fn seed_default_criteria(conn: &Connection) -> Result<(), String> {
    let defaults = [
        ("importance", "Importance", "number", 1.0, 5.0, "★", 1),
        ("urgency", "Urgency", "number", 1.0, 5.0, "⚡", 2),
        ("duration", "Duration", "duration", 5.0, 480.0, "min", 3),
    ];
    for (id, name, dt, min_v, max_v, unit, order) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO criteria (id, name, data_type, min_val, max_val, unit, is_default, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)",
            params![id, name, dt, min_v, max_v, unit, order],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn ensure_column(conn: &Connection, table: &str, column: &str, def: &str) -> Result<(), String> {
    let sql = format!("PRAGMA table_info({table})");
    let has_col: bool = conn
        .prepare(&sql)
        .map_err(|e| e.to_string())?
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .any(|c| c == column);

    if !has_col {
        let alter = format!("ALTER TABLE {table} ADD COLUMN {column} {def}");
        conn.execute(&alter, []).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn validate_slot_range(start_at: &str, end_at: &str) -> Result<(), String> {
    if start_at.trim().is_empty() || end_at.trim().is_empty() {
        return Err("Start and end time are required.".into());
    }
    if start_at >= end_at {
        return Err("End time must be after start time.".into());
    }
    Ok(())
}

pub fn check_no_overlap(
    conn: &Connection,
    task_id: &str,
    start_at: &str,
    end_at: &str,
    exclude_slot_id: Option<&str>,
) -> Result<(), String> {
    let overlap_count: i64 = if let Some(excl) = exclude_slot_id {
        conn.query_row(
            "SELECT COUNT(*) FROM task_slots WHERE task_id = ?1 AND id != ?2 AND start_at < ?4 AND end_at > ?3",
            params![task_id, excl, start_at, end_at],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?
    } else {
        conn.query_row(
            "SELECT COUNT(*) FROM task_slots WHERE task_id = ?1 AND start_at < ?3 AND end_at > ?2",
            params![task_id, start_at, end_at],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?
    };

    if overlap_count > 0 {
        return Err("This time range overlaps with an existing slot for the same fish.".into());
    }
    Ok(())
}

pub fn sync_slot_statuses(conn: &Connection) -> Result<(String, bool), String> {
    let now_key = Local::now().format("%Y-%m-%dT%H:%M").to_string();
    let missed = conn
        .execute(
            "UPDATE task_slots SET status = 'missed' WHERE status IN ('upcoming', 'active') AND end_at < ?1",
            params![now_key],
        )
        .map_err(|e| e.to_string())?;
    let activated = conn
        .execute(
            "UPDATE task_slots SET status = 'active' WHERE status = 'upcoming' AND start_at <= ?1 AND end_at >= ?1",
            params![now_key],
        )
        .map_err(|e| e.to_string())?;
    Ok((now_key, missed > 0 || activated > 0))
}

pub fn poll_due_reminders(conn: &Connection) -> Result<(Vec<DueReminder>, bool), String> {
    let (now_key, changed) = sync_slot_statuses(conn)?;
    let mut stmt = conn
        .prepare(
            "SELECT s.id, t.id, t.title, t.short_name, s.start_at, s.end_at
             FROM task_slots s
             INNER JOIN tasks t ON t.id = s.task_id
             WHERE s.status = 'active' AND s.notified = 0 AND s.start_at <= ?1 AND s.end_at >= ?1",
        )
        .map_err(|e| e.to_string())?;

    let due: Vec<DueReminder> = stmt
        .query_map(params![now_key], |r| {
            Ok(DueReminder {
                slot_id: r.get(0)?,
                task_id: r.get(1)?,
                title: r.get(2)?,
                short_name: r.get(3)?,
                start_at: r.get(4)?,
                end_at: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    for item in &due {
        conn.execute(
            "UPDATE task_slots SET notified = 1 WHERE id = ?1",
            params![item.slot_id],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok((due, changed))
}

fn pick_display_slot(slots: &[TaskSlot], now_key: &str) -> TaskSlot {
    if let Some(s) = slots
        .iter()
        .find(|s| s.status != "done" && s.status != "missed" && s.start_at.as_str() <= now_key && s.end_at.as_str() >= now_key)
    {
        return s.clone();
    }
    if let Some(s) = slots
        .iter()
        .find(|s| s.status != "done" && s.status != "missed" && s.start_at.as_str() > now_key)
    {
        return s.clone();
    }
    if let Some(s) = slots.iter().find(|s| s.status != "done" && s.status != "missed") {
        return s.clone();
    }
    slots.last().cloned().expect("task must have at least one slot in range")
}

fn load_criteria_values_for_task(conn: &Connection, task_id: &str) -> Result<HashMap<String, f64>, String> {
    let mut stmt = conn
        .prepare("SELECT criterion_id, value_num FROM task_criteria_values WHERE task_id = ?1")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![task_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?)))
        .map_err(|e| e.to_string())?;
    let mut map = HashMap::new();
    for row in rows {
        let (k, v) = row.map_err(|e| e.to_string())?;
        map.insert(k, v);
    }
    Ok(map)
}

fn count_pomodoros_for_task(conn: &Connection, task_id: &str) -> Result<i64, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM pomodoro_sessions WHERE task_id = ?1",
        params![task_id],
        |r| r.get(0),
    )
    .map_err(|e| e.to_string())
}

fn load_shortcuts_for_task(conn: &Connection, task_id: &str) -> Result<Vec<ShortcutItem>, String> {
    let mut stmt = conn
        .prepare("SELECT id, task_id, label, target_path, kind FROM shortcuts WHERE task_id = ?1")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![task_id], |r| {
            Ok(ShortcutItem {
                id: r.get(0)?,
                task_id: r.get(1)?,
                label: r.get(2)?,
                target_path: r.get(3)?,
                kind: r.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn list_tasks_for_range(
    conn: &Connection,
    start_date: &str,
    end_date: &str,
    only_unfinished: bool,
) -> Result<Vec<TaskItem>, String> {
    NaiveDate::parse_from_str(start_date, "%Y-%m-%d").map_err(|_| "Invalid start_date".to_string())?;
    NaiveDate::parse_from_str(end_date, "%Y-%m-%d").map_err(|_| "Invalid end_date".to_string())?;

    let range_start = format!("{start_date}T00:00");
    let range_end = format!("{end_date}T23:59");
    let (now_key, _) = sync_slot_statuses(conn)?;

    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT t.id, t.title, t.short_name, t.notes, t.fish_color, t.fish_shape, t.recurrence_json, t.custom_fish_id, cf.image_data
             FROM tasks t
             INNER JOIN task_slots s ON s.task_id = t.id
             LEFT JOIN custom_fishes cf ON cf.id = t.custom_fish_id
             WHERE s.start_at <= ?2 AND s.end_at >= ?1
             ORDER BY t.created_at ASC",
        )
        .map_err(|e| e.to_string())?;

    let task_rows = stmt
        .query_map(params![range_start, range_end], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)? as u32,
                r.get::<_, String>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<String>>(7)?,
                r.get::<_, Option<String>>(8)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for row in task_rows {
        let (id, title, short_name, notes, fish_color, fish_shape, rec_json, custom_fish_id, custom_fish_image) =
            row.map_err(|e| e.to_string())?;
        let recurrence: Option<RecurrenceRule> = rec_json
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok());

        let mut s_stmt = conn
            .prepare(
                "SELECT id, task_id, start_at, end_at, status, completed_at
                 FROM task_slots WHERE task_id = ?1 ORDER BY start_at ASC",
            )
            .map_err(|e| e.to_string())?;

        let all_slots: Vec<TaskSlot> = s_stmt
            .query_map(params![id], |r| {
                Ok(TaskSlot {
                    id: r.get(0)?,
                    task_id: r.get(1)?,
                    start_at: r.get(2)?,
                    end_at: r.get(3)?,
                    status: r.get(4)?,
                    completed_at: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut range_slots: Vec<TaskSlot> = all_slots
            .iter()
            .filter(|s| s.start_at <= range_end && s.end_at >= range_start)
            .cloned()
            .collect();

        if only_unfinished {
            range_slots.retain(|s| s.status != "done" && s.status != "missed");
        }

        if range_slots.is_empty() {
            continue;
        }

        let active_slot = pick_display_slot(&range_slots, &now_key);
        let shortcuts = load_shortcuts_for_task(conn, &id)?;
        let criteria_values = load_criteria_values_for_task(conn, &id)?;
        let pomodoro_count = count_pomodoros_for_task(conn, &id)?;
        result.push(TaskItem {
            id,
            title,
            short_name,
            notes,
            fish_color,
            fish_shape,
            custom_fish_id,
            custom_fish_image,
            recurrence,
            active_slot,
            slots: all_slots,
            shortcuts,
            criteria_values,
            pomodoro_count,
        });
    }

    Ok(result)
}

pub fn list_tasks_for_day(conn: &Connection, date: &str) -> Result<Vec<TaskItem>, String> {
    list_tasks_for_range(conn, date, date, false)
}

/// History (Style 1): Today & past days, showing ALL statuses (ongoing/upcoming/active, done, missed).
pub fn list_history(conn: &Connection, limit: usize) -> Result<Vec<HistoryEntry>, String> {
    let today_end = format!("{}T23:59", Local::now().format("%Y-%m-%d"));
    let _ = sync_slot_statuses(conn)?;

    let mut stmt = conn
        .prepare(
            "SELECT s.id, t.id, t.title, t.short_name, t.fish_color, s.start_at, s.end_at, s.status, s.completed_at
             FROM task_slots s
             INNER JOIN tasks t ON t.id = s.task_id
             WHERE s.start_at <= ?1
             ORDER BY s.start_at DESC
             LIMIT ?2",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map(params![today_end, limit as i64], |r| {
            let start_at: String = r.get(5)?;
            let date = start_at.split('T').next().unwrap_or("").to_string();
            Ok(HistoryEntry {
                slot_id: r.get(0)?,
                task_id: r.get(1)?,
                title: r.get(2)?,
                short_name: r.get(3)?,
                fish_color: r.get::<_, i64>(4)? as u32,
                date,
                start_at,
                end_at: r.get(6)?,
                status: r.get(7)?,
                completed_at: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

fn generate_recurrence_slots(
    start_at: &str,
    end_at: &str,
    rule: &RecurrenceRule,
) -> Result<Vec<(String, String)>, String> {
    let (s_date_str, s_time) = start_at.split_once('T').ok_or("Invalid start_at")?;
    let (e_date_str, e_time) = end_at.split_once('T').ok_or("Invalid end_at")?;

    let base_start = NaiveDate::parse_from_str(s_date_str, "%Y-%m-%d").map_err(|_| "Invalid start date")?;
    let base_end = NaiveDate::parse_from_str(e_date_str, "%Y-%m-%d").map_err(|_| "Invalid end date")?;
    let span_days = (base_end - base_start).num_days();

    let until_date = match rule.until.as_deref() {
        Some(u) if !u.trim().is_empty() => {
            NaiveDate::parse_from_str(u.trim(), "%Y-%m-%d").map_err(|_| "Invalid recurrence until date")?
        }
        _ => base_start + Duration::days(60),
    };

    if until_date < base_start {
        return Err("Recurrence end date must be on or after the start date.".into());
    }

    let mut out: Vec<(String, String)> = Vec::new();
    let max_slots = 120usize;

    match rule.kind.as_str() {
        "none" | "" => out.push((start_at.to_string(), end_at.to_string())),
        "daily" => {
            let mut cur = base_start;
            while cur <= until_date && out.len() < max_slots {
                let end_d = cur + Duration::days(span_days);
                out.push((format!("{}T{}", cur.format("%Y-%m-%d"), s_time), format!("{}T{}", end_d.format("%Y-%m-%d"), e_time)));
                cur += Duration::days(1);
            }
        }
        "weekly" => {
            let mut cur = base_start;
            while cur <= until_date && out.len() < max_slots {
                let end_d = cur + Duration::days(span_days);
                out.push((format!("{}T{}", cur.format("%Y-%m-%d"), s_time), format!("{}T{}", end_d.format("%Y-%m-%d"), e_time)));
                cur += Duration::days(7);
            }
        }
        "weekdays" => {
            if rule.days_of_week.is_empty() {
                return Err("Please pick at least one day of the week.".into());
            }
            let mut cur = base_start;
            while cur <= until_date && out.len() < max_slots {
                let dow = cur.weekday().number_from_monday();
                if rule.days_of_week.contains(&dow) {
                    let end_d = cur + Duration::days(span_days);
                    out.push((format!("{}T{}", cur.format("%Y-%m-%d"), s_time), format!("{}T{}", end_d.format("%Y-%m-%d"), e_time)));
                }
                cur += Duration::days(1);
            }
        }
        "monthly" => {
            let target_day = base_start.day();
            let mut y = base_start.year();
            let mut m = base_start.month();
            while out.len() < max_slots {
                let mut d = target_day;
                let cur = loop {
                    if let Some(valid) = NaiveDate::from_ymd_opt(y, m, d) {
                        break valid;
                    }
                    d -= 1;
                };
                if cur > until_date {
                    break;
                }
                if cur >= base_start {
                    let end_d = cur + Duration::days(span_days);
                    out.push((format!("{}T{}", cur.format("%Y-%m-%d"), s_time), format!("{}T{}", end_d.format("%Y-%m-%d"), e_time)));
                }
                if m == 12 {
                    y += 1;
                    m = 1;
                } else {
                    m += 1;
                }
            }
        }
        other => return Err(format!("Unsupported recurrence kind: {other}")),
    }

    if out.is_empty() {
        return Err("No slots matched the selected recurrence range.".into());
    }
    Ok(out)
}

pub fn create_task(conn: &Connection, input: CreateTaskInput) -> Result<String, String> {
    if input.title.trim().is_empty() {
        return Err("Task title cannot be empty.".into());
    }
    validate_slot_range(&input.start_at, &input.end_at)?;

    let slots_to_create = match &input.recurrence {
        Some(rule) if rule.kind != "none" && !rule.kind.is_empty() => {
            generate_recurrence_slots(&input.start_at, &input.end_at, rule)?
        }
        _ => vec![(input.start_at.clone(), input.end_at.clone())],
    };

    for w in slots_to_create.windows(2) {
        if w[0].1 > w[1].0 {
            return Err("Generated recurring slots overlap each other. Shorten the slot duration or pick a wider interval.".into());
        }
    }

    let short_name = if input.short_name.trim().is_empty() {
        input.title.trim().chars().take(12).collect::<String>()
    } else {
        input.short_name.trim().to_string()
    };

    let rec_json = input
        .recurrence
        .as_ref()
        .filter(|r| r.kind != "none" && !r.kind.is_empty())
        .and_then(|r| serde_json::to_string(r).ok());

    let task_id = Uuid::new_v4().to_string();
    let now_str = Local::now().to_rfc3339();

    conn.execute(
        "INSERT INTO tasks (id, title, short_name, notes, fish_color, fish_shape, custom_fish_id, recurrence_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            task_id,
            input.title.trim(),
            short_name,
            input.notes.trim(),
            input.fish_color as i64,
            input.fish_shape,
            input.custom_fish_id,
            rec_json,
            now_str
        ],
    )
    .map_err(|e| e.to_string())?;

    for (st, en) in slots_to_create {
        let slot_id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO task_slots (id, task_id, start_at, end_at, status) VALUES (?1, ?2, ?3, ?4, 'upcoming')",
            params![slot_id, task_id, st, en],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(task_id)
}

pub fn update_task(conn: &Connection, input: UpdateTaskInput) -> Result<(), String> {
    if input.title.trim().is_empty() {
        return Err("Task title cannot be empty.".into());
    }
    let short_name = if input.short_name.trim().is_empty() {
        input.title.trim().chars().take(12).collect::<String>()
    } else {
        input.short_name.trim().to_string()
    };

    conn.execute(
        "UPDATE tasks SET title = ?2, short_name = ?3, notes = ?4, fish_color = ?5, fish_shape = ?6, custom_fish_id = ?7 WHERE id = ?1",
        params![
            input.id,
            input.title.trim(),
            short_name,
            input.notes.trim(),
            input.fish_color as i64,
            input.fish_shape,
            input.custom_fish_id
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_task(conn: &Connection, task_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM tasks WHERE id = ?1", params![task_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn add_slot(conn: &Connection, task_id: &str, start_at: &str, end_at: &str) -> Result<TaskSlot, String> {
    validate_slot_range(start_at, end_at)?;
    check_no_overlap(conn, task_id, start_at, end_at, None)?;

    let slot_id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO task_slots (id, task_id, start_at, end_at, status) VALUES (?1, ?2, ?3, ?4, 'upcoming')",
        params![slot_id, task_id, start_at, end_at],
    )
    .map_err(|e| e.to_string())?;

    Ok(TaskSlot {
        id: slot_id,
        task_id: task_id.to_string(),
        start_at: start_at.to_string(),
        end_at: end_at.to_string(),
        status: "upcoming".to_string(),
        completed_at: None,
    })
}

pub fn delete_slot(conn: &Connection, slot_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM task_slots WHERE id = ?1", params![slot_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn set_slot_status(conn: &Connection, slot_id: &str, status: &str) -> Result<(), String> {
    let completed_at = if status == "done" {
        Some(Local::now().to_rfc3339())
    } else {
        None
    };
    conn.execute(
        "UPDATE task_slots SET status = ?2, completed_at = ?3 WHERE id = ?1",
        params![slot_id, status, completed_at],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn add_shortcut(
    conn: &Connection,
    task_id: &str,
    label: &str,
    target_path: &str,
    kind: &str,
) -> Result<ShortcutItem, String> {
    let clean_path = target_path.trim();
    if clean_path.is_empty() {
        return Err("Path cannot be empty.".into());
    }
    let clean_label = if label.trim().is_empty() {
        Path::new(clean_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(clean_path)
            .to_string()
    } else {
        label.trim().to_string()
    };

    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO shortcuts (id, task_id, label, target_path, kind) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, task_id, clean_label, clean_path, kind],
    )
    .map_err(|e| e.to_string())?;

    Ok(ShortcutItem {
        id,
        task_id: task_id.to_string(),
        label: clean_label,
        target_path: clean_path.to_string(),
        kind: kind.to_string(),
    })
}

pub fn delete_shortcut(conn: &Connection, shortcut_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM shortcuts WHERE id = ?1", params![shortcut_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_setting(conn: &Connection, key: &str) -> Result<Option<String>, String> {
    let mut stmt = conn
        .prepare("SELECT value FROM settings WHERE key = ?1")
        .map_err(|e| e.to_string())?;
    let mut rows = stmt.query(params![key]).map_err(|e| e.to_string())?;
    if let Some(row) = rows.next().map_err(|e| e.to_string())? {
        Ok(Some(row.get(0).map_err(|e| e.to_string())?))
    } else {
        Ok(None)
    }
}

pub fn save_setting(conn: &Connection, key: &str, value: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_criteria(conn: &Connection) -> Result<Vec<Criterion>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, data_type, min_val, max_val, unit, is_default FROM criteria ORDER BY sort_order ASC, name ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Criterion {
                id: r.get(0)?,
                name: r.get(1)?,
                data_type: r.get(2)?,
                min_val: r.get(3)?,
                max_val: r.get(4)?,
                unit: r.get(5)?,
                is_default: r.get::<_, i64>(6)? != 0,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn create_criterion(conn: &Connection, input: CreateCriterionInput) -> Result<Criterion, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Criterion name cannot be empty.".into());
    }
    if input.max_val <= input.min_val && input.data_type != "boolean" {
        return Err("Max value must be greater than min value.".into());
    }
    let id = Uuid::new_v4().to_string();
    let max_order: i64 = conn
        .query_row("SELECT COALESCE(MAX(sort_order), 0) FROM criteria", [], |r| r.get(0))
        .unwrap_or(10);
    conn.execute(
        "INSERT INTO criteria (id, name, data_type, min_val, max_val, unit, is_default, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
        params![id, name, input.data_type, input.min_val, input.max_val, input.unit.trim(), max_order + 1],
    )
    .map_err(|e| e.to_string())?;

    Ok(Criterion {
        id,
        name: name.to_string(),
        data_type: input.data_type,
        min_val: input.min_val,
        max_val: input.max_val,
        unit: input.unit.trim().to_string(),
        is_default: false,
    })
}

pub fn delete_criterion(conn: &Connection, criterion_id: &str) -> Result<(), String> {
    let is_def: i64 = conn
        .query_row("SELECT is_default FROM criteria WHERE id = ?1", params![criterion_id], |r| r.get(0))
        .unwrap_or(0);
    if is_def != 0 {
        return Err("Default criteria cannot be deleted.".into());
    }
    conn.execute("DELETE FROM criteria WHERE id = ?1", params![criterion_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn set_task_criterion(conn: &Connection, task_id: &str, criterion_id: &str, value_num: f64) -> Result<(), String> {
    conn.execute(
        "INSERT INTO task_criteria_values (task_id, criterion_id, value_num)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(task_id, criterion_id) DO UPDATE SET value_num = excluded.value_num",
        params![task_id, criterion_id, value_num],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn record_pomodoro_session(conn: &Connection, task_id: &str, slot_id: Option<&str>, duration_min: i64) -> Result<i64, String> {
    let id = Uuid::new_v4().to_string();
    let now_str = Local::now().to_rfc3339();
    conn.execute(
        "INSERT INTO pomodoro_sessions (id, task_id, slot_id, duration_min, completed_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, task_id, slot_id, duration_min, now_str],
    )
    .map_err(|e| e.to_string())?;
    count_pomodoros_for_task(conn, task_id)
}

pub fn list_custom_fishes(conn: &Connection) -> Result<Vec<CustomFish>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, image_data, created_at FROM custom_fishes ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(CustomFish {
                id: r.get(0)?,
                name: r.get(1)?,
                image_data: r.get(2)?,
                created_at: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn save_custom_fish(
    conn: &Connection,
    id: Option<&str>,
    name: &str,
    image_data: &str,
) -> Result<CustomFish, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("Fish name cannot be empty.".into());
    }
    if !image_data.starts_with("data:image/") {
        return Err("Invalid fish image data.".into());
    }
    let now_str = Local::now().to_rfc3339();
    let fish_id = match id {
        Some(existing) if !existing.trim().is_empty() => existing.trim().to_string(),
        _ => Uuid::new_v4().to_string(),
    };

    conn.execute(
        "INSERT INTO custom_fishes (id, name, image_data, created_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, image_data = excluded.image_data",
        params![fish_id, clean_name, image_data, now_str],
    )
    .map_err(|e| e.to_string())?;

    Ok(CustomFish {
        id: fish_id,
        name: clean_name.to_string(),
        image_data: image_data.to_string(),
        created_at: now_str,
    })
}

pub fn delete_custom_fish(conn: &Connection, fish_id: &str) -> Result<(), String> {
    conn.execute("UPDATE tasks SET custom_fish_id = NULL WHERE custom_fish_id = ?1", params![fish_id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM custom_fishes WHERE id = ?1", params![fish_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_badges(conn: &Connection) -> Result<Vec<BadgeItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.title, t.short_name, t.fish_color, t.fish_shape, cf.image_data,
                    COUNT(s.id) AS done_count,
                    MAX(COALESCE(s.completed_at, s.end_at)) AS last_done
             FROM tasks t
             INNER JOIN task_slots s ON s.task_id = t.id AND s.status = 'done'
             LEFT JOIN custom_fishes cf ON cf.id = t.custom_fish_id
             GROUP BY t.id
             ORDER BY done_count DESC, last_done DESC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            Ok(BadgeItem {
                task_id: r.get(0)?,
                title: r.get(1)?,
                short_name: r.get(2)?,
                fish_color: r.get::<_, i64>(3)? as u32,
                fish_shape: r.get(4)?,
                custom_fish_image: r.get(5)?,
                completed_count: r.get(6)?,
                last_completed_at: r.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn list_all_tasks_brief(conn: &Connection) -> Result<Vec<TaskBrief>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.title, t.short_name, t.fish_color, t.fish_shape, cf.image_data
             FROM tasks t
             LEFT JOIN custom_fishes cf ON cf.id = t.custom_fish_id
             ORDER BY t.created_at ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(TaskBrief {
                id: r.get(0)?,
                title: r.get(1)?,
                short_name: r.get(2)?,
                fish_color: r.get::<_, i64>(3)? as u32,
                fish_shape: r.get(4)?,
                custom_fish_image: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn list_task_links(conn: &Connection) -> Result<Vec<TaskLink>, String> {
    let mut stmt = conn
        .prepare("SELECT id, from_task_id, to_task_id, label FROM task_links")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(TaskLink {
                id: r.get(0)?,
                from_task_id: r.get(1)?,
                to_task_id: r.get(2)?,
                label: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn add_task_link(
    conn: &Connection,
    from_task_id: &str,
    to_task_id: &str,
    label: &str,
) -> Result<TaskLink, String> {
    if from_task_id == to_task_id {
        return Err("Cannot link a fish to itself.".into());
    }
    let exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM task_links WHERE (from_task_id = ?1 AND to_task_id = ?2) OR (from_task_id = ?2 AND to_task_id = ?1)",
            params![from_task_id, to_task_id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if exists > 0 {
        return Err("These two fish are already linked.".into());
    }
    let id = Uuid::new_v4().to_string();
    let clean_label = label.trim().to_string();
    conn.execute(
        "INSERT INTO task_links (id, from_task_id, to_task_id, label) VALUES (?1, ?2, ?3, ?4)",
        params![id, from_task_id, to_task_id, clean_label],
    )
    .map_err(|e| e.to_string())?;
    Ok(TaskLink {
        id,
        from_task_id: from_task_id.to_string(),
        to_task_id: to_task_id.to_string(),
        label: clean_label,
    })
}

pub fn delete_task_link(conn: &Connection, link_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM task_links WHERE id = ?1", params![link_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            CREATE TABLE tasks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                short_name TEXT NOT NULL,
                notes TEXT NOT NULL DEFAULT '',
                fish_color INTEGER NOT NULL DEFAULT 0,
                fish_shape TEXT NOT NULL DEFAULT 'round',
                custom_fish_id TEXT,
                recurrence_json TEXT,
                created_at TEXT NOT NULL
            );
            CREATE TABLE custom_fishes (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                image_data TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE task_slots (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                start_at TEXT NOT NULL,
                end_at TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'upcoming',
                completed_at TEXT,
                notified INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
            );
            CREATE TABLE shortcuts (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                label TEXT NOT NULL,
                target_path TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'file',
                FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
            );
            CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            ",
        )
        .unwrap();
        conn
    }

    #[test]
    fn rejects_overlapping_slots_on_same_fish() {
        let conn = mem_db();
        let task_id = create_task(
            &conn,
            CreateTaskInput {
                title: "Piano".into(),
                short_name: "Piano".into(),
                notes: "".into(),
                fish_color: 0x4ecdc4,
                fish_shape: "long".into(),
                custom_fish_id: None,
                start_at: "2026-12-01T08:00".into(),
                end_at: "2026-12-01T09:00".into(),
                recurrence: None,
            },
        )
        .unwrap();

        assert!(add_slot(&conn, &task_id, "2026-12-01T08:30", "2026-12-01T09:30").is_err());
        assert!(add_slot(&conn, &task_id, "2026-12-01T09:00", "2026-12-01T10:00").is_ok());
    }

    #[test]
    fn generates_weekdays_recurrence_slots() {
        let conn = mem_db();
        let task_id = create_task(
            &conn,
            CreateTaskInput {
                title: "English".into(),
                short_name: "Eng".into(),
                notes: "".into(),
                fish_color: 0x7bd389,
                fish_shape: "tropical".into(),
                custom_fish_id: None,
                start_at: "2026-12-01T19:00".into(),
                end_at: "2026-12-01T20:00".into(),
                recurrence: Some(RecurrenceRule {
                    kind: "weekdays".into(),
                    days_of_week: vec![1, 3, 5],
                    until: Some("2026-12-07".into()),
                }),
            },
        )
        .unwrap();

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM task_slots WHERE task_id = ?1", params![task_id], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 3);
    }

    #[test]
    fn shortcuts_crud_and_cascade() {
        let conn = mem_db();
        let task_id = create_task(
            &conn,
            CreateTaskInput {
                title: "Math".into(),
                short_name: "Math".into(),
                notes: "".into(),
                fish_color: 0xff8a3d,
                fish_shape: "round".into(),
                custom_fish_id: None,
                start_at: "2026-12-01T14:00".into(),
                end_at: "2026-12-01T15:00".into(),
                recurrence: None,
            },
        )
        .unwrap();
        let sc = add_shortcut(&conn, &task_id, "", "D:\\Study\\Math.pdf", "file").unwrap();
        assert_eq!(sc.label, "Math.pdf");
        delete_task(&conn, &task_id).unwrap();
        let left: i64 = conn.query_row("SELECT COUNT(*) FROM shortcuts", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0);
    }

    #[test]
    fn picks_current_slot_when_two_slots_in_same_day() {
        let slots = vec![
            TaskSlot {
                id: "1".into(),
                task_id: "t".into(),
                start_at: "2026-12-01T07:00".into(),
                end_at: "2026-12-01T07:30".into(),
                status: "done".into(),
                completed_at: None,
            },
            TaskSlot {
                id: "2".into(),
                task_id: "t".into(),
                start_at: "2026-12-01T20:00".into(),
                end_at: "2026-12-01T20:30".into(),
                status: "upcoming".into(),
                completed_at: None,
            },
        ];
        let picked = pick_display_slot(&slots, "2026-12-01T12:00");
        assert_eq!(picked.id, "2");
    }
}
