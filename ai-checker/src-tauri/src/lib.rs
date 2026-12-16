use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_notification::NotificationExt;

/// Единственный источник истины — state.json в папке данных приложения.
/// Копия хранится в памяти; таймер работает в Rust и не зависит от окна.
struct Store {
    path: PathBuf,
    data: Mutex<String>,
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}

fn persist(path: &PathBuf, s: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, s).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn load_state(store: State<Store>) -> String {
    store.data.lock().unwrap().clone()
}

#[tauri::command]
fn save_state(store: State<Store>, state: String) -> Result<(), String> {
    serde_json::from_str::<Value>(&state).map_err(|e| e.to_string())?;
    persist(&store.path, &state)?;
    *store.data.lock().unwrap() = state;
    Ok(())
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> {
    let m = app.autolaunch();
    let r = if on { m.enable() } else { m.disable() };
    r.map_err(|e| e.to_string())
}

/// Глобальная горячая клавиша. Пустая строка снимает назначение.
#[tauri::command]
fn set_hotkey(app: AppHandle, keys: String) -> Result<(), String> {
    let g = app.global_shortcut();
    g.unregister_all().map_err(|e| e.to_string())?;
    if !keys.is_empty() {
        g.register(keys.as_str()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Раз в секунду сравнивает сохранённые дедлайны (UTC, мс) с системным временем.
/// После сна, перезапуска или перезагрузки просроченные сети переводятся в «ready»,
/// уведомление отправляется один раз (флаг notified).
fn worker(app: AppHandle) {
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let store = app.state::<Store>();
        let mut guard = store.data.lock().unwrap();
        if guard.is_empty() {
            continue;
        }
        let Ok(mut v) = serde_json::from_str::<Value>(&guard) else { continue };
        let provs = v["providers"].clone();
        let now = now_ms();
        let mut notes: Vec<String> = vec![];
        let mut changed = false;

        if let Some(bs) = v.get_mut("browsers").and_then(|x| x.as_array_mut()) {
            for b in bs {
                let bname = b["name"].as_str().unwrap_or("").to_string();
                let Some(nets) = b.get_mut("nets").and_then(|x| x.as_array_mut()) else { continue };
                for n in nets {
                    let due = n["status"] == "blocked"
                        && n["deadline"].as_f64().map_or(false, |d| d <= now);
                    if !due {
                        continue;
                    }
                    n["status"] = json!("ready");
                    n["deadline"] = Value::Null;
                    changed = true;
                    if n["bell"].as_bool() == Some(true) && n["notified"].as_bool() != Some(true) {
                        n["notified"] = json!(true);
                        let pname = provs
                            .as_array()
                            .and_then(|a| a.iter().find(|p| p["id"] == n["prov"]))
                            .and_then(|p| p["name"].as_str())
                            .unwrap_or("Нейросеть");
                        notes.push(format!("{} снова доступен ({})", pname, bname));
                    }
                }
            }
        }

        if changed {
            let s = v.to_string();
            *guard = s.clone();
            drop(guard);
            let _ = persist(&store.path, &s);
            for body in notes {
                let _ = app
                    .notification()
                    .builder()
                    .title("AI Checker — Готово!")
                    .body(body)
                    .show();
            }
            let _ = app.emit("state-changed", ());
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        show_main(app);
                        let _ = app.emit("quick", ());
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            load_state,
            save_state,
            get_autostart,
            set_autostart,
            set_hotkey
        ])
        // Крестик скрывает окно в трей, процесс продолжает работать.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            fs::create_dir_all(&dir)?;
            let path = dir.join("state.json");
            let data = fs::read_to_string(&path).unwrap_or_default();
            app.manage(Store { path, data: Mutex::new(data) });

            let open = MenuItem::with_id(app, "open", "Открыть AI Checker", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("AI Checker")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, ev| match ev.id.as_ref() {
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, ev| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = ev
                    {
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;

            if std::env::args().any(|a| a == "--hidden") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }

            let handle = app.handle().clone();
            std::thread::spawn(move || worker(handle));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("ошибка запуска AI Checker");
}
