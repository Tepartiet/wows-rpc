use std::{sync::Mutex, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager, Resource, WindowEvent, menu::{Menu, MenuItem}, tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent}};
use tauri_plugin_dialog::{DialogExt};
use tauri_plugin_fs::FsExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_store::StoreExt;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity::{Activity, Timestamps}};

struct AppState {
    client: Option<DiscordIpcClient>
}

fn send_notification(app: &AppHandle, title: &str, body: Option<&str>) {
    let _ = app
        .notification()
        .builder()
        .title(title)
        .body(body.unwrap_or(""))
        .show();
}

#[tauri::command]
fn select_folder(app: tauri::AppHandle) -> Option<String> {
    let file_path = app.dialog().file().blocking_pick_folder();

    match file_path {
        Some(val) => {
            let store = app.store("store.json").map_err(|_| send_notification(&app, "Error", Some("Failed to retrieve store.json"))).ok()?;
            store.set("replay_folder", val.to_string());
            store.close();

            send_notification(&app, format!("Set replay folder to {}.", val.to_string()).as_str(), None);
            return Some(val.to_string());
        },
        None => {
            send_notification(&app, "Error", Some("There was an error while selecting folder."));
            return None;
        }
    }
}

#[tauri::command]
fn get_folder(app: tauri::AppHandle) -> Option<String> {
    let store = app.store("store.json").map_err(|_| send_notification(&app, "Error", Some("Failed to retrieve store.json"))).ok()?;

    match store.get("replay_folder") {
        Some(value) => {
            let str = value.as_str().map(ToOwned::to_owned).unwrap();
            app.fs_scope().allow_directory(&str, false).ok()?;

            Some(str)
        },
        None => {
            send_notification(&app, "Error", Some("No replay folder selected!"));
            None
        }
    }
}

#[tauri::command]
async fn start_client(app: tauri::AppHandle) -> Option<bool> {
    let connect_task = tauri::async_runtime::spawn_blocking(move || {
        let mut client = DiscordIpcClient::new("1544618634155008020");
        client.connect().map(|_| client)
    });

    let client_res = tokio::time::timeout(Duration::from_secs(10), connect_task)
        .await
        .map_err(|_| send_notification(&app, "Error", Some("Timed out connecting to Discord RPC"))).ok()?
        .map_err(|e| send_notification(&app, "Error", Some(format!("Join Error: {}", e).as_str()))).ok()?;

    match client_res {
        Ok(client) => {
            let state = app.state::<Mutex<AppState>>();
            let mut state = state.lock().map_err(|_| send_notification(&app, "Error", Some("State lock poisoned"))).ok()?;
            state.client = Some(client);
            drop(state); // release lock before calling into AppHandle/notification APIs

            send_notification(&app, "Connected to Discord RPC.", None);
        }
        Err(e) => {
            send_notification(&app, "Error", Some(&e.to_string().as_str()));
        }
    }

    Some(true)
}

#[tauri::command]
fn stop_client(app: tauri::AppHandle) -> Option<()> {
    let state = app.state::<Mutex<AppState>>();
    let mut state = state.lock().map_err(|_| send_notification(&app, "Error", Some("State lock poisoned"))).ok()?;

    if let Some(client) = state.client.as_mut() {
        _ = client.close();
    }

    send_notification(&app, "Disconnected", None);

    state.client = None;
    Some(())
}

#[tauri::command]
fn set_activity(app: tauri::AppHandle, name: String, state: String, end_time: Option<i64>, same_ship_count: Option<i32>) -> Option<()> {
    let app_state = app.state::<Mutex<AppState>>();
    let mut app_state = app_state.lock().map_err(|_| send_notification(&app, "Error", Some("State lock poisoned"))).ok()?;

    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();

    if let Some(client) = app_state.client.as_mut() {
        let mut timestamp: Timestamps = Timestamps::new();
        if let Some(time) = end_time {
            timestamp = timestamp.end(time);
        } else {
            timestamp = timestamp.start(now as i64);
        }

        let mut count_str = "".to_string();
        if let Some(count) = same_ship_count && count > 2 {
            count_str = format!(" ({}x)", count);
        }

        let _ = client.set_activity(
            Activity::new()
                .name(name + count_str.as_str())
                .state(state)
                .timestamps(timestamp),
        );
    }

    Some(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit_i])?;

            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
              .build(app)?;

            tray.on_menu_event(|app, event| match event.id.as_ref() {
                "quit" => {
                  println!("quit menu item was clicked");
                  app.exit(0);
                }
                _ => {
                  println!("menu item {:?} not handled", event.id);
                }
            });

            app.manage(Mutex::new(AppState {
                client: None
            }));

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![select_folder, get_folder, start_client, stop_client, set_activity])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
