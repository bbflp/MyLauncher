use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    webview::WebviewWindowBuilder,
    App, AppHandle, Manager, WebviewUrl, WindowEvent,
};

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // Create the overlay once and reuse its WebView for subsequent toggles.
    WebviewWindowBuilder::new(
        app,
        "overlay",
        WebviewUrl::App("index.html".into()),
    )
    .title("MyLauncher Overlay")
    .fullscreen(false)
    .inner_size(1600.0, 900.0)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .visible(false)
    .build()?;
    let margin = app.path().app_config_dir().ok().and_then(|d| std::fs::read_to_string(d.join("overlay-margin")).ok()).and_then(|s| s.parse().ok()).unwrap_or(64);
    let glass = app.path().app_config_dir().ok().and_then(|d| std::fs::read_to_string(d.join("overlay-glass")).ok()).and_then(|s| s.parse::<u8>().ok()).unwrap_or(110);
    fit_overlay(app.handle(), margin);
    #[cfg(target_os = "windows")]
    if let Some(window) = app.get_webview_window("overlay") { let _ = window_vibrancy::apply_blur(&window, Some((14, 18, 24, glass))); }
    #[cfg(target_os = "windows")]
    if let Some(window) = app.get_webview_window("overlay") { let _ = window_vibrancy::apply_blur(&window, Some((14, 18, 24, 110))); }

    let open = MenuItem::with_id(app, "open", "Открыть MyLauncher", true, None::<&str>)?;
    let overlay = MenuItem::with_id(app, "overlay", "Показать оверлей", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", "Выход", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &overlay, &exit])?;

    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "overlay" => toggle_overlay(app),
            "exit" => app.exit(0),
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;

    if let Some(main) = app.get_webview_window("main") {
        let window = main.clone();
        main.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        });
    }

    Ok(())
}

pub fn toggle_overlay(app: &AppHandle) {
    let Some(window) = app.get_webview_window("overlay") else {
        return;
    };

    match window.is_visible() {
        Ok(true) => {
            let _ = window.hide();
        }
        _ => {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

pub fn fit_overlay(app: &AppHandle, margin: u32) {
    if let Some(window) = app.get_webview_window("overlay") {
        if let Ok(Some(monitor)) = window.current_monitor() {
            let scale = monitor.scale_factor();
            let size = monitor.size();
            let m = margin.clamp(32, 140) as f64;
            let width = (size.width as f64 / scale - m * 2.0).max(640.0);
            let height = (size.height as f64 / scale - m * 2.0).max(420.0);
            let _ = window.set_size(tauri::LogicalSize::new(width, height));
            let _ = window.center();
        }
    }
}

#[tauri::command]
pub fn set_overlay_margin(app: AppHandle, margin: u32) -> Result<(), String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("overlay-margin"), margin.clamp(32, 140).to_string()).map_err(|e| e.to_string())?;
    fit_overlay(&app, margin);
    Ok(())
}

#[tauri::command]
pub fn set_overlay_glass(app: AppHandle, strength: u8) -> Result<(), String> {
    let strength = strength.min(220);
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("overlay-glass"), strength.to_string()).map_err(|e| e.to_string())?;
    if let Some(window) = app.get_webview_window("overlay") {
        #[cfg(target_os = "windows")]
        window_vibrancy::apply_blur(&window, Some((14, 18, 24, strength))).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn parse_shortcut(value: &str) -> Result<tauri_plugin_global_shortcut::Shortcut, String> {
    use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};
    let (mods, key) = match value {
        "ALT+C" => (Modifiers::ALT, Code::KeyC),
        "ALT+X" => (Modifiers::ALT, Code::KeyX),
        "ALT+F8" => (Modifiers::ALT, Code::F8),
        "ALT+F9" => (Modifiers::ALT, Code::F9),
        "CTRL+SHIFT+SPACE" => (Modifiers::CONTROL | Modifiers::SHIFT, Code::Space),
        "CTRL+SHIFT+F8" => (Modifiers::CONTROL | Modifiers::SHIFT, Code::F8),
        "CTRL+SHIFT+F9" => (Modifiers::CONTROL | Modifiers::SHIFT, Code::F9),
        _ => return Err("Неподдерживаемое сочетание клавиш".into()),
    };
    Ok(Shortcut::new(Some(mods), key))
}

fn shortcut_config_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("overlay-shortcuts.json"))
}

pub fn register_shortcuts(app: &AppHandle) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    let defaults = serde_json::json!({"first":"ALT+C","second":"ALT+X"});
    let config = shortcut_config_path(app).ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .unwrap_or(defaults);
    let first = parse_shortcut(config["first"].as_str().unwrap_or("ALT+C"))?;
    let second = parse_shortcut(config["second"].as_str().unwrap_or("ALT+X"))?;
    app.global_shortcut().register(first).map_err(|e| e.to_string())?;
    app.global_shortcut().register(second).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn set_overlay_shortcuts(app: AppHandle, first: String, second: String) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    if first == second { return Err("Для двух действий выбери разные сочетания".into()); }
    let a = parse_shortcut(&first)?;
    let b = parse_shortcut(&second)?;
    let manager = app.global_shortcut();
    manager.unregister_all().map_err(|e| e.to_string())?;
    manager.register(a).map_err(|e| e.to_string())?;
    if let Err(error) = manager.register(b) {
        let _ = manager.unregister_all();
        let _ = manager.register(parse_shortcut("ALT+C").unwrap());
        let _ = manager.register(parse_shortcut("ALT+X").unwrap());
        return Err(error.to_string());
    }
    let path = shortcut_config_path(&app)?;
    std::fs::write(path, serde_json::to_vec(&serde_json::json!({"first":first,"second":second})).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(())
}
