use std::sync::{Mutex,OnceLock};
use sysinfo::System;
#[tauri::command]
pub fn hardware()->Result<serde_json::Value,String>{
 static SYS:OnceLock<Mutex<System>>=OnceLock::new();
 let mut s=SYS.get_or_init(||Mutex::new(System::new())).lock().map_err(|e|e.to_string())?;
 s.refresh_cpu_usage();s.refresh_memory();
 Ok(serde_json::json!({"cpu":s.global_cpu_usage(),"ram":s.used_memory(),"total":s.total_memory()}))
}
#[tauri::command]
pub fn load_note(app:tauri::AppHandle,id:String)->Result<String,String>{
 let c=super::db(&app)?;
 c.execute_batch("CREATE TABLE IF NOT EXISTS overlay_notes(id TEXT PRIMARY KEY,body TEXT NOT NULL)").map_err(|e|e.to_string())?;
 match c.query_row("SELECT body FROM overlay_notes WHERE id=?1",[id],|r|r.get(0)){
 Ok(v)=>Ok(v),Err(rusqlite::Error::QueryReturnedNoRows)=>Ok(String::new()),Err(e)=>Err(e.to_string())
 }
}
#[tauri::command]
pub fn save_note(app:tauri::AppHandle,id:String,body:String)->Result<(),String>{
 let c=super::db(&app)?;
 c.execute_batch("CREATE TABLE IF NOT EXISTS overlay_notes(id TEXT PRIMARY KEY,body TEXT NOT NULL)").map_err(|e|e.to_string())?;
 c.execute("INSERT INTO overlay_notes VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET body=excluded.body",rusqlite::params![id,body]).map_err(|e|e.to_string())?;
 Ok(())
}