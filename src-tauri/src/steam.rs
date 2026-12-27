use std::{path::PathBuf,fs,collections::BTreeSet};
use base64::Engine;
fn pairs(s:&str)->Vec<(String,String)>{
 let mut tokens=Vec::new();let mut it=s.chars();
 while let Some(c)=it.next(){if c=='"'{let mut t=String::new();while let Some(x)=it.next(){if x=='"'{break}if x=='\\'{if let Some(y)=it.next(){if y!='\\'&&y!='"'{t.push('\\')}t.push(y)}}else{t.push(x)}}tokens.push(t)}else if c=='{'||c=='}'{tokens.push(c.to_string())}}
 let mut out=Vec::new();let mut i=0;while i+1<tokens.len(){if tokens[i]=="{"||tokens[i]=="}"||tokens[i+1]=="{"||tokens[i+1]=="}"{i+=1;continue}out.push((tokens[i].clone(),tokens[i+1].clone()));i+=2}out
}
#[tauri::command]
pub fn scan_steam()->Result<Vec<serde_json::Value>,String>{
 let mut roots=BTreeSet::new();
 for key in ["HKCU\\Software\\Valve\\Steam","HKLM\\SOFTWARE\\WOW6432Node\\Valve\\Steam"]{
 if let Ok(o)=std::process::Command::new("reg.exe").args(["query",key]).output(){for line in String::from_utf8_lossy(&o.stdout).lines(){if let Some((name,value))=line.split_once("REG_SZ"){if ["SteamPath","InstallPath"].iter().any(|k|name.trim().eq_ignore_ascii_case(k)){roots.insert(PathBuf::from(value.trim()));}}}}
 }
 for key in ["ProgramFiles(x86)","ProgramFiles"]{if let Some(p)=std::env::var_os(key){roots.insert(PathBuf::from(p).join("Steam"));}}
 let mut libs=roots.clone();
 for root in &roots{if let Ok(s)=fs::read_to_string(root.join("steamapps/libraryfolders.vdf")){for(k,v)in pairs(&s){if k=="path"{libs.insert(PathBuf::from(v));}}}}
 let mut seen=BTreeSet::new();let mut games=Vec::new();
 for lib in libs{let Ok(files)=fs::read_dir(lib.join("steamapps"))else{continue};for f in files.flatten(){let p=f.path();let Some(n)=p.file_name().and_then(|x|x.to_str())else{continue};if !n.starts_with("appmanifest_")||!n.ends_with(".acf"){continue}
 let Ok(s)=fs::read_to_string(&p)else{continue};let fields=pairs(&s);let get=|k:&str|fields.iter().find(|(a,_)|a==k).map(|(_,b)|b.as_str()).unwrap_or("");
 let id=get("appid");let name=get("name");let dir=get("installdir");if id.is_empty()||!id.bytes().all(|b|b.is_ascii_digit())||name.is_empty()||dir.is_empty()||!lib.join("steamapps/common").join(dir).is_dir()||!seen.insert(id.to_owned()){continue}
 let mut cover=String::new();for root in &roots{let cache=root.join("appcache/librarycache");let mut candidates=vec![cache.join(format!("{id}_library_600x900.jpg")),cache.join(id).join("library_600x900.jpg")];if let Ok(ds)=fs::read_dir(cache.join(id)){for d in ds.flatten(){candidates.push(d.path().join("library_600x900.jpg"));}}for c in candidates{if let Ok(b)=fs::read(c){if b.len()<8_000_000{cover=format!("data:image/jpeg;base64,{}",base64::engine::general_purpose::STANDARD.encode(b));break}}}if !cover.is_empty(){break}}
 games.push(serde_json::json!({"id":format!("steam-{id}"),"name":name,"path":format!("steam://rungameid/{id}"),"cover":cover,"installDir":lib.join("steamapps/common").join(dir).to_string_lossy(),"source":"Steam","favorite":false,"last":0}));
 }}
 Ok(games)
}
