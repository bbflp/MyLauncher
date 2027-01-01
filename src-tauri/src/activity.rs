use std::{time::{Duration,SystemTime,UNIX_EPOCH},sync::{Mutex,OnceLock},collections::HashSet};
fn now()->i64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64}
static ACTIVE:OnceLock<Mutex<HashSet<String>>>=OnceLock::new();
static CURRENT:OnceLock<Mutex<Option<serde_json::Value>>>=OnceLock::new();
#[tauri::command]
pub fn current_session()->Option<serde_json::Value>{
 CURRENT.get_or_init(||Mutex::new(None)).lock().ok().and_then(|v|v.clone())
}
fn running(dir:&str)->bool{
 use std::os::windows::process::CommandExt;
 let out=std::process::Command::new("powershell.exe").creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-Command","Get-CimInstance Win32_Process | ForEach-Object { $_.ExecutablePath }"]).output();
 let prefix=format!("{}\\",dir.trim_end_matches(['\\','/']).replace('/' ,"\\").to_lowercase());
 out.map(|o|o.status.success()&&String::from_utf8_lossy(&o.stdout).lines().any(|p|p.trim().to_lowercase().starts_with(&prefix))).unwrap_or(false)
}
#[tauri::command]
pub fn track_game(app:tauri::AppHandle,id:String,name:String,dir:String)->Result<(),String>{
 if dir.is_empty()||!std::path::Path::new(&dir).is_dir(){return Err("Папка игры неизвестна. Повторите поиск Steam.".into())}
 let active=ACTIVE.get_or_init(||Mutex::new(HashSet::new()));if !active.lock().map_err(|e|e.to_string())?.insert(id.clone()){return Ok(())}
 std::thread::spawn(move||{let work=||->Result<(),String>{
 let c=super::db(&app)?;c.execute_batch("CREATE TABLE IF NOT EXISTS sessions(id TEXT,name TEXT,start INTEGER,seconds INTEGER)").map_err(|e|e.to_string())?;
 for _ in 0..60{if running(&dir){let start=now();c.execute("INSERT INTO sessions VALUES(?1,?2,?3,0)",rusqlite::params![id,name,start]).map_err(|e|e.to_string())?;let row=c.last_insert_rowid();if let Ok(mut v)=CURRENT.get_or_init(||Mutex::new(None)).lock(){*v=Some(serde_json::json!({"id":id,"name":name,"start":start}));}loop{std::thread::sleep(Duration::from_secs(5));if !running(&dir){break}c.execute("UPDATE sessions SET seconds=?1 WHERE rowid=?2",rusqlite::params![now()-start,row]).map_err(|e|e.to_string())?;}return Ok(())}std::thread::sleep(Duration::from_secs(3));}Ok(())};let _=work();if let Ok(mut v)=CURRENT.get_or_init(||Mutex::new(None)).lock(){if v.as_ref().and_then(|s|s["id"].as_str())==Some(id.as_str()){*v=None;}}if let Ok(mut a)=active.lock(){a.remove(&id);}});Ok(())
}
#[tauri::command]
pub fn sessions(app:tauri::AppHandle)->Result<Vec<serde_json::Value>,String>{let c=super::db(&app)?;c.execute_batch("CREATE TABLE IF NOT EXISTS sessions(id TEXT,name TEXT,start INTEGER,seconds INTEGER)").map_err(|e|e.to_string())?;let mut q=c.prepare("SELECT id,name,start,seconds FROM sessions ORDER BY start DESC").map_err(|e|e.to_string())?;let rows=q.query_map([],|r|Ok(serde_json::json!({"id":r.get::<_,String>(0)?,"name":r.get::<_,String>(1)?,"start":r.get::<_,i64>(2)?,"seconds":r.get::<_,i64>(3)?}))).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
