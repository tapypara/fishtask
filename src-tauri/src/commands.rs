use crate::db::{
    self, BadgeItem, CreateCriterionInput, CreateTaskInput, Criterion, CustomFish, DueReminder,
    HistoryEntry, ShortcutItem, TaskBrief, TaskItem, TaskLink, TaskSlot, UpdateTaskInput,
};
use crate::os_win;
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub struct DbState(pub Mutex<Connection>);

#[tauri::command]
pub fn list_tasks_for_day(state: State<DbState>, date: String) -> Result<Vec<TaskItem>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_tasks_for_day(&conn, &date)
}

#[tauri::command]
pub fn list_tasks_for_range(
    state: State<DbState>,
    start_date: String,
    end_date: String,
    only_unfinished: bool,
) -> Result<Vec<TaskItem>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_tasks_for_range(&conn, &start_date, &end_date, only_unfinished)
}

#[tauri::command]
pub fn list_history(state: State<DbState>, limit: Option<usize>) -> Result<Vec<HistoryEntry>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_history(&conn, limit.unwrap_or(200))
}

#[tauri::command]
pub fn create_task(app: AppHandle, state: State<DbState>, input: CreateTaskInput) -> Result<String, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    let id = db::create_task(&conn, input)?;
    let _ = app.emit("tasks-updated", ());
    Ok(id)
}

#[tauri::command]
pub fn update_task(app: AppHandle, state: State<DbState>, input: UpdateTaskInput) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::update_task(&conn, input)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub fn delete_task(app: AppHandle, state: State<DbState>, task_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::delete_task(&conn, &task_id)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub fn add_slot(
    app: AppHandle,
    state: State<DbState>,
    task_id: String,
    start_at: String,
    end_at: String,
) -> Result<TaskSlot, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    let slot = db::add_slot(&conn, &task_id, &start_at, &end_at)?;
    let _ = app.emit("tasks-updated", ());
    Ok(slot)
}

#[tauri::command]
pub fn delete_slot(app: AppHandle, state: State<DbState>, slot_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::delete_slot(&conn, &slot_id)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub fn set_slot_status(
    app: AppHandle,
    state: State<DbState>,
    slot_id: String,
    status: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::set_slot_status(&conn, &slot_id, &status)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub fn add_shortcut(
    app: AppHandle,
    state: State<DbState>,
    task_id: String,
    label: String,
    target_path: String,
    kind: String,
) -> Result<ShortcutItem, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    let sc = db::add_shortcut(&conn, &task_id, &label, &target_path, &kind)?;
    let _ = app.emit("tasks-updated", ());
    Ok(sc)
}

#[tauri::command]
pub fn delete_shortcut(app: AppHandle, state: State<DbState>, shortcut_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::delete_shortcut(&conn, &shortcut_id)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub fn open_shortcut(target_path: String) -> Result<(), String> {
    os_win::open_local_path(&target_path)
}

#[tauri::command]
pub fn pick_path(kind: String) -> Result<Option<String>, String> {
    os_win::pick_local_path(&kind)
}

#[tauri::command]
pub fn read_image_data_url(path: String) -> Result<String, String> {
    os_win::read_image_as_data_url(&path)
}

#[tauri::command]
pub fn get_setting(state: State<DbState>, key: String) -> Result<Option<String>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::get_setting(&conn, &key)
}

#[tauri::command]
pub fn save_setting(state: State<DbState>, key: String, value: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::save_setting(&conn, &key, &value)
}

#[tauri::command]
pub fn list_criteria(state: State<DbState>) -> Result<Vec<Criterion>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_criteria(&conn)
}

#[tauri::command]
pub fn create_criterion(state: State<DbState>, input: CreateCriterionInput) -> Result<Criterion, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::create_criterion(&conn, input)
}

#[tauri::command]
pub fn delete_criterion(state: State<DbState>, criterion_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::delete_criterion(&conn, &criterion_id)
}

#[tauri::command]
pub fn set_task_criterion(
    app: AppHandle,
    state: State<DbState>,
    task_id: String,
    criterion_id: String,
    value_num: f64,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::set_task_criterion(&conn, &task_id, &criterion_id, value_num)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub fn record_pomodoro_session(
    app: AppHandle,
    state: State<DbState>,
    task_id: String,
    slot_id: Option<String>,
    duration_min: i64,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    let count = db::record_pomodoro_session(&conn, &task_id, slot_id.as_deref(), duration_min)?;
    let _ = app.emit("tasks-updated", ());
    Ok(count)
}

#[tauri::command]
pub fn list_custom_fishes(state: State<DbState>) -> Result<Vec<CustomFish>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_custom_fishes(&conn)
}

#[tauri::command]
pub fn save_custom_fish(
    app: AppHandle,
    state: State<DbState>,
    id: Option<String>,
    name: String,
    image_data: String,
) -> Result<CustomFish, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    let fish = db::save_custom_fish(&conn, id.as_deref(), &name, &image_data)?;
    let _ = app.emit("tasks-updated", ());
    Ok(fish)
}

#[tauri::command]
pub fn delete_custom_fish(
    app: AppHandle,
    state: State<DbState>,
    fish_id: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::delete_custom_fish(&conn, &fish_id)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub fn list_badges(state: State<DbState>) -> Result<Vec<BadgeItem>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_badges(&conn)
}

#[tauri::command]
pub fn list_all_tasks_brief(state: State<DbState>) -> Result<Vec<TaskBrief>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_all_tasks_brief(&conn)
}

#[tauri::command]
pub fn list_task_links(state: State<DbState>) -> Result<Vec<TaskLink>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::list_task_links(&conn)
}

#[tauri::command]
pub fn add_task_link(
    app: AppHandle,
    state: State<DbState>,
    from_task_id: String,
    to_task_id: String,
    label: String,
) -> Result<TaskLink, String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    let link = db::add_task_link(&conn, &from_task_id, &to_task_id, &label)?;
    let _ = app.emit("tasks-updated", ());
    Ok(link)
}

#[tauri::command]
pub fn delete_task_link(
    app: AppHandle,
    state: State<DbState>,
    link_id: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
    db::delete_task_link(&conn, &link_id)?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub async fn open_mini_tank(app: AppHandle, state: State<'_, DbState>) -> Result<(), String> {
    if let Some(mini) = app.get_webview_window("mini") {
        let _ = mini.show();
        let _ = mini.set_focus();
    } else {
        let (saved_x, saved_y) = {
            let conn = state.0.lock().map_err(|_| "DB lock poisoned".to_string())?;
            let x = db::get_setting(&conn, "mini_x").ok().flatten().and_then(|v| v.parse::<f64>().ok());
            let y = db::get_setting(&conn, "mini_y").ok().flatten().and_then(|v| v.parse::<f64>().ok());
            (x, y)
        };

        let mut builder = WebviewWindowBuilder::new(&app, "mini", WebviewUrl::default())
            .title("FishTask Mini")
            .inner_size(340.0, 220.0)
            .min_inner_size(240.0, 160.0)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .resizable(true);

        if let (Some(x), Some(y)) = (saved_x, saved_y) {
            builder = builder.position(x, y);
        }

        let mini = builder.build().map_err(|e| format!("Failed to open mini tank: {e}"))?;
        let app_clone = app.clone();
        mini.on_window_event(move |event| {
            match event {
                WindowEvent::Moved(pos) => {
                    if let Some(db_state) = app_clone.try_state::<DbState>() {
                        if let Ok(conn) = db_state.0.lock() {
                            let _ = db::save_setting(&conn, "mini_x", &pos.x.to_string());
                            let _ = db::save_setting(&conn, "mini_y", &pos.y.to_string());
                        }
                    }
                }
                WindowEvent::Destroyed => {
                    if let Some(main_win) = app_clone.get_webview_window("main") {
                        let _ = main_win.show();
                    }
                }
                _ => {}
            }
        });
    }

    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.hide();
    }
    Ok(())
}

#[tauri::command]
pub async fn restore_main_tank(app: AppHandle, select_task_id: Option<String>) -> Result<(), String> {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.show();
        let _ = main_win.unminimize();
        let _ = main_win.set_focus();
    }
    if let Some(mini) = app.get_webview_window("mini") {
        let _ = mini.close();
    }
    if let Some(tid) = select_task_id {
        let _ = app.emit("open-task", tid);
    }
    Ok(())
}

#[tauri::command]
pub fn test_reminder(app: AppHandle, task_id: String, title: String, short_name: String, start_at: String, end_at: String) -> Result<(), String> {
    let reminder = DueReminder {
        slot_id: "test".into(),
        task_id,
        title: title.clone(),
        short_name: short_name.clone(),
        start_at: start_at.clone(),
        end_at: end_at.clone(),
    };
    let st = start_at.split('T').nth(1).unwrap_or(&start_at);
    let en = end_at.split('T').nth(1).unwrap_or(&end_at);
    os_win::send_windows_toast(
        &format!("FishTask: {short_name}"),
        &format!("Time for {title} ({st} - {en})"),
    );
    let _ = app.emit("fish-remind", reminder);
    Ok(())
}
