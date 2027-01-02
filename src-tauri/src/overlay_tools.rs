use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Mutex, OnceLock},
};
use sysinfo::System;
use tauri::Manager;
use nvml_wrapper::Nvml;

struct PresentCapture {
    pid: u32,
    child: Child,
    csv: PathBuf,
}
static CAPTURE: OnceLock<Mutex<Option<PresentCapture>>> = OnceLock::new();
static NVML: OnceLock<Option<Nvml>> = OnceLock::new();

fn stop_capture(capture: &mut Option<PresentCapture>) {
    if let Some(mut old) = capture.take() {
        let _ = old.child.kill();
        let _ = old.child.wait();
        let _ = std::fs::remove_file(old.csv);
    }
}

fn presentmon_executable(app: &tauri::AppHandle) -> Option<PathBuf> {
    if let Ok(config) = app.path().app_config_dir() {
        if let Ok(saved) = std::fs::read_to_string(config.join("presentmon-path")) {
            let path = PathBuf::from(saved.trim());
            if path.is_file() { return Some(path); }
        }
    }
    let resources = app.path().resource_dir().ok()?;
    [resources.join("presentmon"), resources.join("resources").join("presentmon"), resources]
        .into_iter().find_map(|dir| {
            std::fs::read_dir(dir).ok()?.filter_map(Result::ok)
                .map(|entry| entry.path()).find(|path| is_presentmon(path))
        })
}

fn is_presentmon(path: &std::path::Path) -> bool {
    path.is_file() && path.file_name().and_then(|v| v.to_str()).is_some_and(|v| {
        let name = v.to_ascii_lowercase();
        name.starts_with("presentmon") && name.ends_with(".exe")
    })
}

#[tauri::command]
pub fn choose_presentmon(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("PresentMon executable", &["exe"])
        .set_title("Выберите PresentMon.exe")
        .pick_file() else { return Ok(None) };
    if !is_presentmon(&path) {
        return Err("Выберите файл PresentMon.exe".into());
    }
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("presentmon-path"), path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

fn capture_fps(app: &tauri::AppHandle, pid: Option<u32>) -> (Option<f64>, String) {
    let slot = CAPTURE.get_or_init(|| Mutex::new(None));
    let Ok(mut capture) = slot.lock() else { return (None, "Ошибка датчика".into()) };
    let Some(pid) = pid else {
        stop_capture(&mut capture);
        return (None, "Ожидание игры".into());
    };

    let needs_start = match capture.as_mut() {
        Some(c) => c.pid != pid || c.child.try_wait().map(|v| v.is_some()).unwrap_or(true),
        None => true,
    };
    if needs_start {
        stop_capture(&mut capture);
        let Some(exe) = presentmon_executable(app) else { return (None, "PresentMon не найден. Укажи путь в настройках оверлея".into()) };
        let Ok(cache) = app.path().app_cache_dir() else { return (None, "Нет папки кэша".into()) };
        if std::fs::create_dir_all(&cache).is_err() { return (None, "Нет папки кэша".into()); }
        let csv = cache.join(format!("mylauncher-presentmon-{pid}.csv"));
        let _ = std::fs::remove_file(&csv);
        let mut command = Command::new(&exe);
        if let Some(dir) = exe.parent() { command.current_dir(dir); }
        command.args([
            "--process_id", &pid.to_string(),
            "--output_file", csv.to_string_lossy().as_ref(),
            "--no_console_stats", "--v1_metrics", "--terminate_on_proc_exit"
        ]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        match command.spawn() {
            Ok(child) => *capture = Some(PresentCapture { pid, child, csv }),
            Err(e) => return (None, format!("Не удалось запустить PresentMon: {e}")),
        }
    }

    let Some(current) = capture.as_ref() else { return (None, "Сбор кадров".into()) };
    let Ok(content) = std::fs::read_to_string(&current.csv) else { return (None, "Сбор кадров".into()) };
    let mut lines = content.lines();
    let Some(header) = lines.next() else { return (None, "Сбор кадров".into()) };
    let Some(index) = header.split(',').position(|h| h.trim() == "MsBetweenPresents") else {
        return (None, "Нет данных PresentMon".into());
    };
    let mut deltas = Vec::new();
    for line in lines.rev().take(30) {
        if let Some(value) = line.split(',').nth(index).and_then(|v| v.trim().parse::<f64>().ok()) {
            if value.is_finite() && value > 0.1 && value < 1000.0 { deltas.push(value); }
        }
    }
    if deltas.is_empty() { return (None, "Ожидание кадров".into()); }
    let mean = deltas.iter().sum::<f64>() / deltas.len() as f64;
    (Some(1000.0 / mean), "PresentMon".into())
}

#[tauri::command]
pub fn hardware(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    static SYS: OnceLock<Mutex<System>> = OnceLock::new();
    let mut system = SYS.get_or_init(|| Mutex::new(System::new())).lock().map_err(|e| e.to_string())?;
    system.refresh_cpu_usage();
    system.refresh_memory();

    let mut gpu = None;
    let mut gpu_name = None;
    let mut vram_used = None;
    let mut vram_total = None;
    let nvml = NVML.get_or_init(|| Nvml::init().ok());
    if let Some(nvml) = nvml {
        if let Ok(device) = nvml.device_by_index(0) {
            gpu = device.utilization_rates().ok().map(|v| v.gpu as f64);
            gpu_name = device.name().ok();
            if let Ok(memory) = device.memory_info() {
                vram_used = Some(memory.used);
                vram_total = Some(memory.total);
            }
        }
    }

    let (fps, fps_status) = capture_fps(&app, super::activity::active_pid());
    Ok(serde_json::json!({
        "cpu": system.global_cpu_usage(),
        "ram": system.used_memory(),
        "total": system.total_memory(),
        "gpu": gpu,
        "gpuName": gpu_name,
        "vramUsed": vram_used,
        "vramTotal": vram_total,
        "fps": fps,
        "fpsStatus": fps_status
    }))
}

#[tauri::command]
pub fn load_note(app: tauri::AppHandle, id: String) -> Result<String, String> {
    let c = super::db(&app)?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS overlay_notes(id TEXT PRIMARY KEY,body TEXT NOT NULL)").map_err(|e| e.to_string())?;
    match c.query_row("SELECT body FROM overlay_notes WHERE id=?1", [id], |r| r.get(0)) {
        Ok(v) => Ok(v),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(String::new()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn save_note(app: tauri::AppHandle, id: String, body: String) -> Result<(), String> {
    let c = super::db(&app)?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS overlay_notes(id TEXT PRIMARY KEY,body TEXT NOT NULL)").map_err(|e| e.to_string())?;
    c.execute("INSERT INTO overlay_notes VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET body=excluded.body", rusqlite::params![id, body]).map_err(|e| e.to_string())?;
    Ok(())
}
