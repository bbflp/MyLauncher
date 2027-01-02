use std::{
    sync::{Mutex, OnceLock},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use sysinfo::{ProcessesToUpdate, System};

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64
}

static CURRENT: OnceLock<Mutex<Option<serde_json::Value>>> = OnceLock::new();
static ACTIVE_PID: OnceLock<Mutex<Option<u32>>> = OnceLock::new();
static STARTED: OnceLock<()> = OnceLock::new();

#[tauri::command]
pub fn current_session() -> Option<serde_json::Value> {
    CURRENT.get_or_init(|| Mutex::new(None)).lock().ok().and_then(|v| v.clone())
}

pub fn active_pid() -> Option<u32> {
    ACTIVE_PID.get_or_init(|| Mutex::new(None)).lock().ok().and_then(|v| *v)
}

fn games(app: &tauri::AppHandle) -> Vec<serde_json::Value> {
    let Ok(c) = super::db(app) else { return Vec::new() };
    let data = c.query_row("SELECT data FROM library WHERE id=1", [], |r| r.get::<_, String>(0))
        .unwrap_or_else(|_| "[]".into());
    serde_json::from_str(&data).unwrap_or_default()
}

// Windows may expose process paths with the extended \\?\ prefix, while
// Steam's appmanifest paths do not. Normalize both sides before comparing.
fn normalize_windows_path(path: &str) -> String {
    let mut value = path.trim().replace('/', "\\").to_lowercase();
    if let Some(rest) = value.strip_prefix(r"\\?\unc\") {
        value = format!(r"\\{}", rest);
    } else if let Some(rest) = value.strip_prefix(r"\\?\") {
        value = rest.to_string();
    } else if let Some(rest) = value.strip_prefix(r"\??\") {
        value = rest.to_string();
    }
    while value.len() > 3 && value.ends_with('\\') {
        value.pop();
    }
    value
}

fn path_matches(exe: &str, game: &serde_json::Value) -> bool {
    if let Some(path) = game.get("localExe").and_then(|v| v.as_str()) {
        if !path.trim().is_empty() && exe == normalize_windows_path(path) { return true; }
    }
    if let Some(dir) = game.get("installDir").and_then(|v| v.as_str()) {
        if !dir.trim().is_empty() {
            let dir = normalize_windows_path(dir);
            if exe == dir || exe.strip_prefix(&dir).is_some_and(|tail| tail.starts_with('\\')) {
                return true;
            }
        }
    }

    // Manually-added games store their executable in path, not installDir.
    if let Some(path) = game.get("path").and_then(|v| v.as_str()) {
        if !path.starts_with("steam://") && path.to_ascii_lowercase().ends_with(".exe") {
            return exe == normalize_windows_path(path);
        }
    }
    false
}

fn is_wallpaper(id: &str, name: &str) -> bool {
    id.split(|c: char| !c.is_ascii_digit()).any(|part| part == "431960")
        || name.to_ascii_lowercase().replace([' ', '_', '-'], "").contains("wallpaperengine")
}

fn is_excluded_process(exe: &str) -> bool {
    if exe.split('\\').any(|part| part == "wallpaper_engine" || part == "wallpaper engine" || part == "wallpaperengine") { return true; }
    let name = std::path::Path::new(exe).file_name()
        .and_then(|v| v.to_str()).unwrap_or_default();
    matches!(name,
        "wallpaper64.exe" | "wallpaper32.exe" | "wallpaper_engine.exe" |
        "wallpaperengine.exe" | "wallpaper_engine_x64.exe" | "wallpaper64" | "wallpaper32"
    )
}

fn find_game(system: &System, games: &[serde_json::Value]) -> Option<(String, String, u32)> {
    for (pid, process) in system.processes() {
        let Some(exe) = process.exe() else { continue };
        let exe = normalize_windows_path(&exe.to_string_lossy());
        if is_excluded_process(&exe) { continue; }
        for game in games {
            let (Some(id), Some(name)) = (
                game.get("id").and_then(|v| v.as_str()),
                game.get("name").and_then(|v| v.as_str()),
            ) else { continue };
            if is_wallpaper(id, name) { continue; }
            if path_matches(&exe, game) {
                return Some((id.to_string(), name.to_string(), pid.as_u32()));
            }
        }
    }
    None
}

fn start_session(app: &tauri::AppHandle, id: &str, name: &str) -> Option<(i64, i64)> {
    if is_wallpaper(id, name) { return None; }
    let c = super::db(app).ok()?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS sessions(id TEXT,name TEXT,start INTEGER,seconds INTEGER)").ok()?;
    let start = now();
    c.execute("INSERT INTO sessions VALUES(?1,?2,?3,0)", rusqlite::params![id, name, start]).ok()?;
    Some((c.last_insert_rowid(), start))
}

fn update_session(app: &tauri::AppHandle, row: i64, start: i64) {
    if let Ok(c) = super::db(app) {
        let _ = c.execute("UPDATE sessions SET seconds=?1 WHERE rowid=?2", rusqlite::params![now() - start, row]);
    }
}

pub fn start_monitor(app: tauri::AppHandle) {
    if STARTED.set(()).is_err() { return; }
    thread::spawn(move || {
        let mut system = System::new();
        let mut known_games = Vec::new();
        let mut last_library_read = 0i64;
        let mut active: Option<(String, String, i64, i64)> = None;
        let mut last_saved = 0i64;

        loop {
            let timestamp = now();
            if timestamp - last_library_read >= 5 {
                known_games = games(&app);
                last_library_read = timestamp;
            }

            system.refresh_processes(ProcessesToUpdate::All, true);
            let found = find_game(&system, &known_games);
            let active_id = active.as_ref().map(|v| v.0.clone());

            match found {
                Some((id, name, pid)) if active_id.as_deref() == Some(id.as_str()) => {
                    if let Some((_, _, row, start)) = active.as_ref() {
                        if let Ok(mut current) = CURRENT.get_or_init(|| Mutex::new(None)).lock() {
                            *current = Some(serde_json::json!({"id":id,"name":name,"start":*start}));
                        }
                        if let Ok(mut active_pid) = ACTIVE_PID.get_or_init(|| Mutex::new(None)).lock() {
                            *active_pid = Some(pid);
                        }
                        if timestamp - last_saved >= 5 {
                            update_session(&app, *row, *start);
                            last_saved = timestamp;
                        }
                    }
                }
                Some((id, name, pid)) => {
                    if let Some((_, _, row, start)) = active.take() {
                        update_session(&app, row, start);
                    }
                    if let Some((row, start)) = start_session(&app, &id, &name) {
                        active = Some((id.clone(), name.clone(), row, start));
                        last_saved = timestamp;
                        if let Ok(mut current) = CURRENT.get_or_init(|| Mutex::new(None)).lock() {
                            *current = Some(serde_json::json!({"id":id,"name":name,"start":start}));
                        }
                        if let Ok(mut active_pid) = ACTIVE_PID.get_or_init(|| Mutex::new(None)).lock() {
                            *active_pid = Some(pid);
                        }
                    }
                }
                None => {
                    if let Some((_, _, row, start)) = active.take() {
                        update_session(&app, row, start);
                    }
                    if let Ok(mut current) = CURRENT.get_or_init(|| Mutex::new(None)).lock() { *current = None; }
                    if let Ok(mut active_pid) = ACTIVE_PID.get_or_init(|| Mutex::new(None)).lock() { *active_pid = None; }
                }
            }

            thread::sleep(Duration::from_secs(2));
        }
    });
}

#[tauri::command]
pub fn sessions(app: tauri::AppHandle) -> Result<Vec<serde_json::Value>, String> {
    let c = super::db(&app)?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS sessions(id TEXT,name TEXT,start INTEGER,seconds INTEGER)").map_err(|e| e.to_string())?;
    let mut q = c.prepare("SELECT id,name,start,seconds FROM sessions ORDER BY start DESC").map_err(|e| e.to_string())?;
    let rows = q.query_map([], |r| Ok(serde_json::json!({
        "id":r.get::<_,String>(0)?,
        "name":r.get::<_,String>(1)?,
        "start":r.get::<_,i64>(2)?,
        "seconds":r.get::<_,i64>(3)?
    }))).map_err(|e| e.to_string())?;
    let mut result = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    result.retain(|v| !is_wallpaper(v["id"].as_str().unwrap_or_default(), v["name"].as_str().unwrap_or_default()));
    Ok(result)
}
