mod store;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::Manager;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

pub struct AppState(pub Mutex<store::Database>);

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput { pub name: String, pub project_id: Option<i64>, pub color: Option<String>, pub favorite: Option<bool> }

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInput { pub task_id: i64, pub started_at: String, pub ended_at: Option<String>, pub duration_seconds: Option<i64>, pub note: Option<String> }

#[tauri::command]
fn list_tasks(state: tauri::State<AppState>) -> Result<Vec<store::Task>, String> { state.0.lock().map_err(|e|e.to_string())?.list_tasks().map_err(|e|e.to_string()) }
#[tauri::command]
fn create_task(input: TaskInput, state: tauri::State<AppState>) -> Result<store::Task, String> { state.0.lock().map_err(|e|e.to_string())?.create_task(input.name, input.project_id, input.color, input.favorite.unwrap_or(false)).map_err(|e|e.to_string()) }
#[tauri::command]
fn set_favorite(task_id: i64, favorite: bool, state: tauri::State<AppState>) -> Result<(), String> { state.0.lock().map_err(|e|e.to_string())?.set_favorite(task_id, favorite).map_err(|e|e.to_string()) }
#[tauri::command]
fn archive_task(task_id: i64, state: tauri::State<AppState>) -> Result<(), String> { state.0.lock().map_err(|e|e.to_string())?.archive_task(task_id).map_err(|e|e.to_string()) }
#[tauri::command]
fn assign_task_project(task_id:i64, project_id:Option<i64>, state:tauri::State<AppState>)->Result<(),String>{state.0.lock().map_err(|e|e.to_string())?.assign_task_project(task_id,project_id).map_err(|e|e.to_string())}
#[tauri::command]
fn list_projects(state:tauri::State<AppState>)->Result<Vec<store::Project>,String>{state.0.lock().map_err(|e|e.to_string())?.list_projects().map_err(|e|e.to_string())}
#[tauri::command]
fn create_project(name:String,color:String,state:tauri::State<AppState>)->Result<store::Project,String>{state.0.lock().map_err(|e|e.to_string())?.create_project(name,color).map_err(|e|e.to_string())}
#[tauri::command]
fn active_session(state: tauri::State<AppState>) -> Result<Option<store::Session>, String> { state.0.lock().map_err(|e|e.to_string())?.active_session().map_err(|e|e.to_string()) }
#[tauri::command]
fn start_session(task_id: i64, state: tauri::State<AppState>) -> Result<store::Session, String> { state.0.lock().map_err(|e|e.to_string())?.start_session(task_id).map_err(|e|e.to_string()) }
#[tauri::command]
fn pause_session(state: tauri::State<AppState>) -> Result<Option<store::Session>, String> { state.0.lock().map_err(|e|e.to_string())?.pause_session().map_err(|e|e.to_string()) }
#[tauri::command]
fn resume_session(state: tauri::State<AppState>) -> Result<Option<store::Session>, String> { state.0.lock().map_err(|e|e.to_string())?.resume_session().map_err(|e|e.to_string()) }
#[tauri::command]
fn stop_session(state: tauri::State<AppState>) -> Result<Option<store::Session>, String> { state.0.lock().map_err(|e|e.to_string())?.stop_session().map_err(|e|e.to_string()) }
#[tauri::command]
fn list_sessions(from: String, to: String, state: tauri::State<AppState>) -> Result<Vec<store::Session>, String> { state.0.lock().map_err(|e|e.to_string())?.list_sessions(&from, &to).map_err(|e|e.to_string()) }
#[tauri::command]
fn delete_session(session_id: i64, state: tauri::State<AppState>) -> Result<(), String> { state.0.lock().map_err(|e|e.to_string())?.delete_session(session_id).map_err(|e|e.to_string()) }
#[tauri::command]
fn update_session(session_id: i64, task_id: i64, started_at: String, ended_at: String, state: tauri::State<AppState>) -> Result<(), String> { state.0.lock().map_err(|e|e.to_string())?.update_session(session_id, task_id, &started_at, &ended_at).map_err(|e|e.to_string()) }
#[tauri::command]
fn create_manual_session(input: SessionInput, state: tauri::State<AppState>) -> Result<store::Session, String> { state.0.lock().map_err(|e|e.to_string())?.create_manual_session(input.task_id, &input.started_at, input.ended_at.as_deref(), input.note.as_deref()).map_err(|e|e.to_string()) }
#[tauri::command]
fn export_data(state: tauri::State<AppState>) -> Result<String, String> { state.0.lock().map_err(|e|e.to_string())?.export_json().map_err(|e|e.to_string()) }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let db_path = app.path().app_data_dir()?.join("chrona.sqlite3");
            if let Some(parent) = db_path.parent() { std::fs::create_dir_all(parent)?; }
            let db = store::Database::new(&db_path).expect("initialize Chrona database");
            app.manage(AppState(Mutex::new(db)));
            let show = MenuItem::with_id(app, "show", "Show Chrona", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Chrona", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            let icon = app.default_window_icon().cloned().expect("Chrona window icon is configured");
            let tray = TrayIconBuilder::new().icon(icon).menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => { if let Some(window) = app.get_webview_window("main") { let _ = window.show(); let _ = window.set_focus(); } }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") { let _ = window.show(); let _ = window.set_focus(); }
                    }
                }).build(app)?;
            app.manage(tray);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![list_tasks, create_task, set_favorite, archive_task, assign_task_project, list_projects, create_project, active_session, start_session, pause_session, resume_session, stop_session, list_sessions, delete_session, update_session, create_manual_session, export_data])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Chrona");
}
