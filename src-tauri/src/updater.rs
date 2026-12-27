use base64::{Engine as _, engine::general_purpose::STANDARD};
use rsa::{RsaPublicKey, BigUint, pkcs1v15::{VerifyingKey, Signature}, signature::Verifier};
use sha2::{Sha256, Digest};
use std::{io::Read, sync::atomic::{AtomicBool, Ordering}};
use serde_json::Value;
static BUSY: AtomicBool = AtomicBool::new(false);
const LIMIT: usize = 200 * 1024 * 1024;
fn hash(b: &[u8]) -> String { format!("{:x}", Sha256::digest(b)) }
fn verify(m: &[u8], s: &[u8]) -> Result<(),String> {
 let xml=include_str!("../../updates/public-key.xml");
 let part=|tag:&str| -> Result<Vec<u8>,String> {
  let start=format!("<{}>",tag); let end=format!("</{}>",tag);
  let v=xml.split_once(&start).and_then(|(_,v)|v.split_once(&end)).ok_or("Invalid public key")?.0;
  STANDARD.decode(v).map_err(|e|e.to_string())
 };
 let key=RsaPublicKey::new(BigUint::from_bytes_be(&part("Modulus")?),BigUint::from_bytes_be(&part("Exponent")?)).map_err(|e|e.to_string())?;
 let sig=Signature::try_from(s).map_err(|e|e.to_string())?;
 VerifyingKey::<Sha256>::new(key).verify(m,&sig).map_err(|_|"Invalid update signature".into())
}
fn delta(old:&[u8], p:&[u8], size:usize)->Result<Vec<u8>,String>{
 if p.len()<76 || &p[..4]!=b"MLD1" || Sha256::digest(old).as_slice()!=&p[4..36] || u64::from_le_bytes(p[68..76].try_into().unwrap())!=size as u64 {return Err("Invalid delta header".into())}
 let mut d=Vec::new();
 flate2::read::ZlibDecoder::new(&p[76..]).take((LIMIT*2+1) as u64).read_to_end(&mut d).map_err(|e|e.to_string())?;
 if d.len()>LIMIT*2{return Err("Delta too large".into())}
 let mut i=0;let mut out=Vec::with_capacity(size);
 fn num(d:&[u8],i:&mut usize)->Result<usize,String>{let v=d.get(*i..*i+4).ok_or("Truncated delta")?;*i+=4;Ok(u32::from_le_bytes(v.try_into().unwrap()) as usize)}
 while i<d.len(){let op=d[i];i+=1;let (src,off,n)=match op{b'C'=>{let off=num(&d,&mut i)?;let n=num(&d,&mut i)?;(old,off,n)},b'L'=>{let n=num(&d,&mut i)?;let off=i;i=i.checked_add(n).ok_or("Overflow")?;(&d[..],off,n)},_=>return Err("Invalid opcode".into())};
 if n>size-out.len(){return Err("Invalid delta size".into())}
 out.extend_from_slice(src.get(off..off.checked_add(n).ok_or("Overflow")?).ok_or("Invalid delta range")?);
 }
 if out.len()!=size || Sha256::digest(&out).as_slice()!=&p[36..68]{return Err("Invalid delta output".into())} Ok(out)
}
async fn download(c:&reqwest::Client,tag:&str,name:&str)->Result<Vec<u8>,String>{
 let mut r=c.get(format!("https://github.com/bbflp/MyLauncher/releases/download/{tag}/{name}")).send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?;
 let mut b=Vec::new();while let Some(chunk)=r.chunk().await.map_err(|e|e.to_string())?{if chunk.len()>LIMIT-b.len(){return Err("Asset too large".into())}b.extend_from_slice(&chunk);}Ok(b)
}
async fn prepare(app:&tauri::AppHandle)->Result<(),String>{
 let c=reqwest::Client::builder().user_agent("MyLauncher").timeout(std::time::Duration::from_secs(180)).build().map_err(|e|e.to_string())?;
 let release=super::check_update().await?;
 if release["available"]!=true{return Err("No newer version".into())}
 let tag=release["version"].as_str().ok_or("Missing tag")?;
 let v=semver::Version::parse(tag.trim_start_matches('v')).map_err(|e|e.to_string())?;
 if tag!=format!("v{v}"){return Err("Invalid tag".into())}
 let m=download(&c,tag,"manifest.json").await?;let s=download(&c,tag,"manifest.sig").await?;verify(&m,&s)?;
 let j:Value=serde_json::from_slice(&m).map_err(|e|e.to_string())?;
 if j["version"].as_str()!=Some(v.to_string().as_str()) || j["schema"]!=2 || j["file"]!="mylauncher.exe"{return Err("Invalid manifest".into())}
 let size=j["size"].as_u64().filter(|n|*n>0 && *n<=LIMIT as u64).ok_or("Invalid size")? as usize;
 let expected=j["sha256"].as_str().ok_or("Missing hash")?;
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 let old=std::fs::read(&exe).map_err(|e|e.to_string())?;
 let d=&j["delta"];
 let mut result=None;
 if d["base_version"].as_str()==Some(env!("CARGO_PKG_VERSION")) && d["base_sha256"].as_str()==Some(hash(&old).as_str()) && d["file"]=="update.mldelta" {
  if let Ok(p)=download(&c,tag,"update.mldelta").await {if d["sha256"].as_str()==Some(hash(&p).as_str()){if let Ok(b)=delta(&old,&p,size){if hash(&b)==expected{result=Some(b)}}}}
 }
 let b=match result{Some(b)=>b,None=>download(&c,tag,"mylauncher.exe").await?};
 if b.len()!=size || hash(&b)!=expected{return Err("Invalid executable hash".into())}
 let staged=exe.with_extension("update-new");let backup=exe.with_extension("update-old");
 std::fs::write(&staged,&b).map_err(|e|e.to_string())?;
 let script=r#"$ErrorActionPreference='Stop'
 try {
 Wait-Process -Id ([int]$env:ML_PID) -Timeout 30 -ErrorAction SilentlyContinue
 if (Get-Process -Id ([int]$env:ML_PID) -ErrorAction SilentlyContinue) { throw 'Launcher still running' }
 if ((Get-FileHash -LiteralPath $env:ML_NEW -Algorithm SHA256).Hash -ne $env:ML_HASH) { throw 'Staged file hash mismatch' }
 [IO.File]::Replace($env:ML_NEW,$env:ML_EXE,$env:ML_OLD)
 try { Start-Process -FilePath $env:ML_EXE -WorkingDirectory ([IO.Path]::GetDirectoryName($env:ML_EXE)) } catch { [IO.File]::Replace($env:ML_OLD,$env:ML_EXE,$null); throw }
 } catch { Add-Content -LiteralPath ($env:ML_EXE+'.update-error.log') -Value $_.ToString(); if (-not (Get-Process -Id ([int]$env:ML_PID) -ErrorAction SilentlyContinue)) { Start-Process -FilePath $env:ML_EXE } }
 "#;
 let encoded=STANDARD.encode(script.encode_utf16().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>());
 use std::os::windows::process::CommandExt;
 std::process::Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-EncodedCommand",&encoded]).env("ML_PID",std::process::id().to_string()).env("ML_EXE",&exe).env("ML_NEW",&staged).env("ML_OLD",&backup).env("ML_HASH",expected).creation_flags(0x08000000).spawn().map_err(|e|e.to_string())?;
 app.exit(0);Ok(())
}
#[tauri::command]
pub async fn install_update(app:tauri::AppHandle)->Result<(),String>{
 if BUSY.swap(true,Ordering::SeqCst){return Err("Update already running".into())}
 let r=prepare(&app).await;BUSY.store(false,Ordering::SeqCst);r
}
