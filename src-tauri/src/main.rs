#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[tauri::command]
async fn check_update() -> Result<serde_json::Value, String> {
 let client = reqwest::Client::builder().user_agent("MyLauncher").timeout(std::time::Duration::from_secs(10)).build().map_err(|e|e.to_string())?;
 let release: serde_json::Value = client.get("https://api.github.com/repos/bbflp/MyLauncher/releases/latest").send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().await.map_err(|e|e.to_string())?;
 let tag = release["tag_name"].as_str().ok_or("Missing version")?;
 let latest = semver::Version::parse(tag.trim_start_matches('v')).map_err(|e|e.to_string())?;
 let current = semver::Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e|e.to_string())?;
 Ok(serde_json::json!({"available":latest>current,"version":tag,"notes":release["body"]}))
}
#[tauri::command]
fn open_releases() -> Result<(), String> {
 std::process::Command::new("explorer.exe").arg("https://github.com/bbflp/MyLauncher/releases/latest").spawn().map_err(|e|e.to_string())?;
 Ok(())
}
fn main(){tauri::Builder::default().invoke_handler(tauri::generate_handler![check_update,open_releases]).run(tauri::generate_context!()).expect("MyLauncher failed");}
