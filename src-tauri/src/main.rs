#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
async fn check_update() -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .user_agent("MyLauncher")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let release: serde_json::Value = client
        .get("https://api.github.com/repos/bbflp/MyLauncher/releases/latest")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let tag = release["tag_name"].as_str().ok_or("Missing version")?;
    let latest = semver::Version::parse(tag.trim_start_matches('v')).map_err(|e| e.to_string())?;
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({
        "available": latest > current,
        "version": tag,
        "notes": release["body"]
    }))
}

#[tauri::command]
fn open_releases() -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg("https://github.com/bbflp/MyLauncher/releases/latest")
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

mod activity;
mod overlay_tools;
mod catalog;
mod runtime;
mod steam;
mod updater;

use tauri::Manager;

fn db(app: &tauri::AppHandle) -> Result<rusqlite::Connection, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let c = rusqlite::Connection::open(dir.join("library.sqlite")).map_err(|e| e.to_string())?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS library (id INTEGER PRIMARY KEY CHECK(id=1), data TEXT NOT NULL);")
        .map_err(|e| e.to_string())?;
    Ok(c)
}

#[tauri::command]
fn load_library(app: tauri::AppHandle) -> Result<String, String> {
    let c = db(&app)?;
    match c.query_row("SELECT data FROM library WHERE id=1", [], |r| r.get::<_, String>(0)) {
        Ok(s) => Ok(s),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok("[]".into()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn save_library(app: tauri::AppHandle, data: String) -> Result<(), String> {
    let c = db(&app)?;
    c.execute(
        "INSERT INTO library(id,data) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET data=excluded.data",
        [data],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn hide_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[tauri::command]
async fn choose_game_exe() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new().add_filter("EXE", &["exe"]).pick_file()
            .map(|p| p.to_string_lossy().into_owned())
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn launch_game(app: tauri::AppHandle, path: String) -> Result<(), String> {
    if let Some(id) = path.strip_prefix("steam://rungameid/") {
        if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) {
            std::process::Command::new("explorer.exe")
                .arg(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
            hide_main_window(&app);
            return Ok(());
        }
    }

    let p = std::path::Path::new(&path);
    if !p.is_file()
        || !p.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("exe"))
            .unwrap_or(false)
    {
        return Err("Укажите существующий EXE-файл".into());
    }

    let mut cmd = std::process::Command::new(p);
    if let Some(dir) = p.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn().map_err(|e| e.to_string())?;
    hide_main_window(&app);
    Ok(())
}

#[tauri::command]
fn show_main_window(app: tauri::AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("Main window not found")?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn toggle_overlay(app: tauri::AppHandle) {
    runtime::toggle_overlay(&app);
}

#[tauri::command]
fn hide_overlay(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.hide();
    }
}

fn main() {
    use tauri_plugin_global_shortcut::ShortcutState;

    tauri::Builder::default()
        // The single-instance plugin must be registered before other plugins.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let _ = show_main_window(app.clone());
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        runtime::toggle_overlay(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            runtime::setup(app)?;
            activity::start_monitor(app.handle().clone());
            if let Err(error) = runtime::register_shortcuts(app.handle()) { eprintln!("Could not register overlay shortcuts: {error}"); }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            check_update,
            open_releases,
            updater::install_update,
            load_library,
            save_library,
            launch_game,
            choose_game_exe,
            show_main_window,
            toggle_overlay,
            hide_overlay,
            runtime::set_overlay_margin,
            runtime::set_overlay_glass,
            runtime::set_overlay_shortcuts,
            steam::scan_steam,
            activity::sessions,
            activity::current_session,
            overlay_tools::hardware,
            overlay_tools::choose_presentmon,
            overlay_tools::load_note,
            overlay_tools::save_note,
            catalog::discover_catalog,
            catalog::discover_steam_catalog,
            catalog::discover_providers
        ])
        .run(tauri::generate_context!())
        .expect("MyLauncher failed");
}
