use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    webview::{WebviewUrl, WebviewWindowBuilder},
    App, AppHandle, Manager, WindowEvent,
};

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // The overlay is created once and reused. Its frontend is selected by the query flag.
    WebviewWindowBuilder::new(
        app,
        "overlay",
        WebviewUrl::App("index.html?overlay=1".into()),
    )
    .title("MyLauncher Overlay")
    .fullscreen(true)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .visible(false)
    .build()?;

    let open = MenuItem::with_id(app, "open", "Открыть MyLauncher", true, None::<&str>)?;
    let overlay = MenuItem::with_id(app, "overlay", "Показать оверлей", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", "Выход", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &overlay, &exit])?;

    TrayIconBuilder::new()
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
        })
        .build(app)?;

    if let Some(main) = app.get_webview_window("main") {
        main.on_window_event(|window, event| {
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
