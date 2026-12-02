mod commands;
mod db;
mod os_win;

use commands::DbState;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            let db_path = app_dir.join("fishtask.db");
            let conn = db::init_db(&db_path).expect("failed to initialize SQLite database");
            app.manage(DbState(Mutex::new(conn)));

            // Background reminder & status scheduler (ticks every 15s)
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(15));
                if let Some(state) = handle.try_state::<DbState>() {
                    let polled = {
                        if let Ok(conn) = state.0.lock() {
                            db::poll_due_reminders(&conn).ok()
                        } else {
                            None
                        }
                    };
                    if let Some((due_list, changed)) = polled {
                        if changed {
                            let _ = handle.emit("tasks-updated", ());
                        }
                        for item in due_list {
                            let st = item.start_at.split('T').nth(1).unwrap_or(&item.start_at);
                            let en = item.end_at.split('T').nth(1).unwrap_or(&item.end_at);
                            os_win::send_windows_toast(
                                &format!("FishTask: {}", item.short_name),
                                &format!("Time for {} ({} - {})", item.title, st, en),
                            );
                            let _ = handle.emit("fish-remind", item);
                        }
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_tasks_for_day,
            commands::list_tasks_for_range,
            commands::list_history,
            commands::create_task,
            commands::update_task,
            commands::delete_task,
            commands::add_slot,
            commands::delete_slot,
            commands::set_slot_status,
            commands::add_shortcut,
            commands::delete_shortcut,
            commands::open_shortcut,
            commands::pick_path,
            commands::read_image_data_url,
            commands::get_setting,
            commands::save_setting,
            commands::list_criteria,
            commands::create_criterion,
            commands::delete_criterion,
            commands::set_task_criterion,
            commands::record_pomodoro_session,
            commands::list_custom_fishes,
            commands::save_custom_fish,
            commands::delete_custom_fish,
            commands::list_badges,
            commands::list_all_tasks_brief,
            commands::list_task_links,
            commands::add_task_link,
            commands::delete_task_link,
            commands::open_mini_tank,
            commands::restore_main_tank,
            commands::test_reminder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running FishTask");
}
