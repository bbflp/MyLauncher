use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Serialize)]
pub struct ProviderCapabilities { pub search: bool, pub categories: bool, pub details: bool, pub download_offers: bool }
#[derive(Clone, Serialize)]
pub struct ProviderInfo { pub id: String, pub name: String, pub capabilities: ProviderCapabilities, pub status: String }
pub trait CatalogProvider: Send + Sync { fn info(&self) -> ProviderInfo; }
struct DemoProvider;
impl CatalogProvider for DemoProvider {
    fn info(&self) -> ProviderInfo { ProviderInfo { id:"demo".into(), name:"Открытые проекты".into(), capabilities:ProviderCapabilities { search:true,categories:true,details:true,download_offers:false }, status:"demo".into() } }
}
struct SteamProvider;
impl CatalogProvider for SteamProvider {
    fn info(&self) -> ProviderInfo { ProviderInfo { id:"steam".into(), name:"Steam".into(), capabilities:ProviderCapabilities { search:true,categories:true,details:true,download_offers:true }, status:"live".into() } }
}
struct ProviderRegistry { providers: Vec<Box<dyn CatalogProvider>> }
impl ProviderRegistry {
    fn new() -> Self { Self { providers:vec![Box::new(SteamProvider),Box::new(DemoProvider)] } }
    fn list(&self) -> Vec<ProviderInfo> { self.providers.iter().map(|p|p.info()).collect() }
}
#[derive(Serialize, Clone)]
pub struct CatalogGame {
    pub id:String, #[serde(rename="providerId")] pub provider_id:String, #[serde(rename="sourceGameId")] pub source_game_id:String,
    pub title:String, pub summary:String, pub developer:String, pub genres:Vec<String>, pub platforms:Vec<String>,
    #[serde(rename="coverTone")] pub cover_tone:String, #[serde(rename="updatedAt")] pub updated_at:String,
    #[serde(rename="officialUrl")] pub official_url:String, #[serde(rename="isFree")] pub is_free:Option<bool>,
    #[serde(rename="coverUrl")] pub cover_url:Option<String>, #[serde(rename="priceLabel")] pub price_label:Option<String>,
    #[serde(rename="discountPercent")] pub discount_percent:Option<u64>, pub currency:Option<String>,
    #[serde(rename="purchaseUrl")] pub purchase_url:Option<String>,
}
fn fixtures() -> Vec<CatalogGame> {
    let rows = vec![
        ("openra","OpenRA","Стратегия в реальном времени на основе классических RTS-механик.","OpenRA Team","Стратегия","coral","2026-12-10","https://www.openra.net/"),
        ("0ad","0 A.D.","Историческая стратегия с масштабными сражениями и развитием цивилизации.","Wildfire Games","Стратегия","sand","2026-11-18","https://play0ad.com/"),
        ("supertuxkart","SuperTuxKart","Аркадные гонки с трассами, персонажами и локальным мультиплеером.","SuperTuxKart Team","Гонки,Аркада","mint","2026-10-29","https://supertuxkart.net/"),
        ("xonotic","Xonotic","Быстрый аренный шутер с открытым исходным кодом.","Team Xonotic","Шутер","violet","2026-09-22","https://xonotic.org/"),
        ("luanti","Luanti","Открытая voxel-платформа с исследованием мира и пользовательскими режимами.","Luanti Team","Песочница","blue","2026-12-02","https://www.luanti.org/"),
        ("hedgewars","Hedgewars","Пошаговая тактическая игра с разрушаемыми аренами.","Hedgewars Project","Тактика,Аркада","pink","2026-08-14","https://www.hedgewars.org/"),
        ("mindustry","Mindustry","Строительство производственных цепочек и защита базы.","Anuken","Стратегия,Песочница","amber","2026-11-05","https://mindustrygame.github.io/"),
        ("teeworlds","Teeworlds","Многопользовательский платформенный экшен с динамичными матчами.","Teeworlds Team","Экшен,Платформер","cyan","2026-07-30","https://www.teeworlds.com/")
    ];
    rows.into_iter().map(|(id,title,summary,developer,genres,tone,date,url)| CatalogGame {
        id:id.into(),provider_id:"demo".into(),source_game_id:id.into(),title:title.into(),summary:summary.into(),developer:developer.into(),
        genres:genres.split(',').map(str::to_string).collect(),platforms:vec!["Windows".into(),"Linux".into(),"macOS".into()],
        cover_tone:tone.into(),updated_at:date.into(),official_url:url.into(),is_free:Some(true),
        cover_url:None,price_label:None,discount_percent:None,currency:None,purchase_url:None
    }).collect()
}
fn migrate(c:&Connection)->Result<(),String>{
 c.execute_batch("PRAGMA foreign_keys=ON;
 CREATE TABLE IF NOT EXISTS discover_providers(id TEXT PRIMARY KEY,name TEXT NOT NULL,status TEXT NOT NULL DEFAULT 'planned',capabilities_json TEXT NOT NULL DEFAULT '{}',created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
 CREATE TABLE IF NOT EXISTS discover_games(id TEXT PRIMARY KEY,provider_id TEXT NOT NULL REFERENCES discover_providers(id) ON DELETE CASCADE,source_game_id TEXT NOT NULL,title TEXT NOT NULL,summary TEXT NOT NULL DEFAULT '',developer TEXT NOT NULL DEFAULT '',genres_json TEXT NOT NULL DEFAULT '[]',platforms_json TEXT NOT NULL DEFAULT '[]',cover_tone TEXT NOT NULL DEFAULT 'blue',updated_at TEXT NOT NULL DEFAULT '',official_url TEXT NOT NULL DEFAULT '',is_free INTEGER,UNIQUE(provider_id,source_game_id));
 CREATE INDEX IF NOT EXISTS idx_discover_games_title ON discover_games(title COLLATE NOCASE);
 CREATE INDEX IF NOT EXISTS idx_discover_games_provider ON discover_games(provider_id);
 PRAGMA user_version=1;").map_err(|e|e.to_string())?; Ok(())
}
fn ensure_seeded(c:&Connection)->Result<(),String>{
 migrate(c)?;
 for p in ProviderRegistry::new().list(){let caps=serde_json::to_string(&p.capabilities).map_err(|e|e.to_string())?;
  c.execute("INSERT INTO discover_providers(id,name,status,capabilities_json) VALUES(?1,?2,?3,?4) ON CONFLICT(id) DO NOTHING",params![p.id,p.name,p.status,caps]).map_err(|e|e.to_string())?;}
 let seeded:bool=c.query_row("SELECT EXISTS(SELECT 1 FROM discover_games WHERE provider_id='demo')",[],|r|r.get(0)).map_err(|e|e.to_string())?;
 if !seeded {
  for g in fixtures(){let genres=serde_json::to_string(&g.genres).map_err(|e|e.to_string())?;let platforms=serde_json::to_string(&g.platforms).map_err(|e|e.to_string())?;
   c.execute("INSERT INTO discover_games(id,provider_id,source_game_id,title,summary,developer,genres_json,platforms_json,cover_tone,updated_at,official_url,is_free) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(id) DO NOTHING",params![g.id,g.provider_id,g.source_game_id,g.title,g.summary,g.developer,genres,platforms,g.cover_tone,g.updated_at,g.official_url,g.is_free.map(|v|if v{1}else{0})]).map_err(|e|e.to_string())?;}
 }
 Ok(())
}
#[tauri::command]
pub fn discover_catalog(app:tauri::AppHandle,query:String,genre:String,platform:String,sort:String)->Result<Vec<CatalogGame>,String>{
 let c=super::db(&app)?;ensure_seeded(&c)?;
 let mut stmt=c.prepare("SELECT id,provider_id,source_game_id,title,summary,developer,genres_json,platforms_json,cover_tone,updated_at,official_url,is_free FROM discover_games").map_err(|e|e.to_string())?;
 let rows=stmt.query_map([],|r|{let genres:String=r.get(6)?;let platforms:String=r.get(7)?;let free:Option<i64>=r.get(11)?;
  Ok(CatalogGame{id:r.get(0)?,provider_id:r.get(1)?,source_game_id:r.get(2)?,title:r.get(3)?,summary:r.get(4)?,developer:r.get(5)?,genres:serde_json::from_str(&genres).unwrap_or_default(),platforms:serde_json::from_str(&platforms).unwrap_or_default(),cover_tone:r.get(8)?,updated_at:r.get(9)?,official_url:r.get(10)?,is_free:free.map(|v|v!=0),cover_url:None,price_label:None,discount_percent:None,currency:None,purchase_url:None})
 }).map_err(|e|e.to_string())?;
 let q=query.trim().to_lowercase();
 let mut games=rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?.into_iter().filter(|g|{
  let text=format!("{} {} {} {}",g.title,g.summary,g.developer,g.genres.join(" ")).to_lowercase();
  (q.is_empty()||text.contains(&q))&&(genre.is_empty()||genre=="all"||g.genres.iter().any(|x|x==&genre))&&(platform.is_empty()||platform=="all"||g.platforms.iter().any(|x|x==&platform))
 }).collect::<Vec<_>>();
 if sort=="updated"{games.sort_by(|a,b|b.updated_at.cmp(&a.updated_at));}else{games.sort_by(|a,b|a.title.to_lowercase().cmp(&b.title.to_lowercase()));} Ok(games)
}
fn parse_price(item:&Value)->(Option<String>,Option<u64>,Option<String>,Option<bool>){
 let p=&item["price"];
 let currency=p["currency"].as_str().or_else(||item["currency"].as_str()).map(str::to_string);
 let discount=p["discount_percent"].as_u64().or_else(||item["discount_percent"].as_u64()).filter(|v|*v>0);
 let final_value=p["final"].as_u64().or_else(||item["final_price"].as_u64());
 let label=p["final_formatted"].as_str().filter(|s|!s.is_empty()).map(str::to_string).or_else(||{
  let amount=final_value? as f64 / 100.0;
  let code=currency.as_deref().unwrap_or("");
  Some(match code{"RUB"=>format!("{:.0} ₽",amount),"SEK"=>format!("{:.0} kr",amount),"EUR"=>format!("€{:.2}",amount),"GBP"=>format!("£{:.2}",amount),"USD"=>format!("{}{}", "$", format!("{:.2}",amount)),_=>format!("{:.2} {}",amount,code)})
 });
 let free=final_value.map(|v|v==0);(label,discount,currency,free)
}
fn steam_item(item:&Value,country:&str)->Option<CatalogGame>{
 let appid=item["id"].as_u64()?;let title=item["name"].as_str()?.to_string();
 let (price,discount,currency,free)=parse_price(item);
 let image=item["header_image"].as_str().or_else(||item["large_capsule_image"].as_str()).map(str::to_string)
   .or_else(||Some(format!("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{appid}/header.jpg")))
   .or_else(||item["tiny_image"].as_str().map(str::to_string));
 let cc=if country=="auto"{String::new()}else{format!("?cc={country}")};
 let url=format!("https://store.steampowered.com/app/{appid}/{cc}");
 Some(CatalogGame{id:format!("steam-{appid}"),provider_id:"steam".into(),source_game_id:appid.to_string(),title,
  summary:item["short_description"].as_str().unwrap_or("Страница игры в Steam.").to_string(),
  developer:item["developers"].as_array().and_then(|a|a.first()).and_then(Value::as_str).unwrap_or("Steam").to_string(),
  genres:item["genres"].as_array().map(|a|a.iter().filter_map(|v|v["description"].as_str().map(str::to_string)).collect()).unwrap_or_default(),
  platforms:if item["platforms"]["windows"].as_bool()==Some(true) || item["windows_available"].as_bool()==Some(true){vec!["Windows".into()]}else{Vec::new()},
  cover_tone:"blue".into(),updated_at:String::new(),official_url:url.clone(),is_free:free,cover_url:image,price_label:price,
  discount_percent:discount,currency,purchase_url:Some(url)})
}
fn search_tokens(value:&str)->Vec<String>{
 value.to_lowercase().chars().map(|ch|if ch.is_alphanumeric(){ch}else{' '}).collect::<String>()
  .split_whitespace().map(str::to_string).collect()
}
fn edit_distance(a:&str,b:&str)->usize{
 let aa:Vec<char>=a.chars().collect();let bb:Vec<char>=b.chars().collect();
 let mut prev:(Vec<usize>)=(0..=bb.len()).collect();
 for (i,ca) in aa.iter().enumerate(){
  let mut cur=vec![i+1;bb.len()+1];
  for (j,cb) in bb.iter().enumerate(){
   cur[j+1]=(prev[j+1]+1).min(cur[j]+1).min(prev[j]+usize::from(ca!=cb));
  }
  prev=cur;
 }
 prev[bb.len()]
}
fn fuzzy_title_score(query:&str,title:&str)->f64{
 let wanted=search_tokens(query);let actual=search_tokens(title);
 if wanted.is_empty()||actual.is_empty(){return 0.0}
 let mut total=0.0;
 for token in &wanted{
  let best=actual.iter().map(|candidate|{
   if candidate==token{1.0}else{
    let distance=edit_distance(token,candidate);
    let longest=token.chars().count().max(candidate.chars().count()).max(1);
    1.0-(distance as f64/longest as f64)
   }
  }).fold(0.0,f64::max);
  total+=best;
 }
 total/wanted.len() as f64
}
#[tauri::command]
pub async fn discover_steam_catalog(query:String,country:String)->Result<Vec<CatalogGame>,String>{
 let cc=match country.as_str(){"RU"|"US"|"SE"|"DE"|"GB"=>country.as_str(),_=>"auto"};
 let client=reqwest::Client::builder().user_agent("MyLauncher/1.0 (+https://github.com/bbflp/MyLauncher)").timeout(std::time::Duration::from_secs(18)).build().map_err(|e|e.to_string())?;
 let q=query.trim();
 if q.is_empty(){
  let endpoint=format!("https://store.steampowered.com/api/featuredcategories/?l=english{}",if cc=="auto"{String::new()}else{format!("&cc={cc}")});
  let response=client.get(endpoint).send().await.map_err(|e|format!("Steam недоступен: {e}"))?.error_for_status().map_err(|e|format!("Steam вернул ошибку: {e}"))?;
  let data:Value=response.json().await.map_err(|e|format!("Не удалось прочитать ответ Steam: {e}"))?;
  let items=data["top_sellers"]["items"].as_array().or_else(||data["specials"]["items"].as_array()).cloned().unwrap_or_default();
  let mut games=Vec::new();
  for item in items.into_iter().take(30){if let Some(game)=steam_item(&item,cc){games.push(game)}}
  return Ok(games);
 }
 // Search original phrase and individual words. This recovers results when one part of a title is mistyped.
 let mut terms=vec![q.to_string()];
 for token in search_tokens(q).into_iter().filter(|t|t.chars().count()>=3){
  if !terms.iter().any(|existing|existing.eq_ignore_ascii_case(&token)){terms.push(token);}
 }
 terms.truncate(5);
 let mut items_by_id=std::collections::BTreeMap::<u64,Value>::new();
 let mut errors=Vec::new();
 for term in &terms {
  for language in ["english","russian"] {
   let endpoint=format!("https://store.steampowered.com/api/storesearch/?term={}&l={language}{}",urlencoding::encode(term),if cc=="auto"{String::new()}else{format!("&cc={cc}")});
   match client.get(endpoint).send().await {
    Ok(response)=>match response.error_for_status(){
     Ok(response)=>match response.json::<Value>().await{
      Ok(data)=>if let Some(items)=data["items"].as_array(){for item in items.iter().take(30){if let Some(id)=item["id"].as_u64(){items_by_id.entry(id).or_insert_with(||item.clone());}}},
      Err(e)=>errors.push(format!("{language}/{term}: {e}"))
     },
     Err(e)=>errors.push(format!("{language}/{term}: {e}"))
    },
    Err(e)=>errors.push(format!("{language}/{term}: {e}"))
   }
  }
 }
 if items_by_id.is_empty() && !errors.is_empty(){return Err(format!("Steam search failed: {}",errors.join("; ")))}
 let mut ranked=items_by_id.into_values().filter_map(|item|{
  let game=steam_item(&item,cc)?;
  let score=fuzzy_title_score(q,&game.title);
  if score>=0.58{Some((score,game))}else{None}
 }).collect::<Vec<_>>();
 ranked.sort_by(|a,b|b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then_with(||a.1.title.cmp(&b.1.title)));
 Ok(ranked.into_iter().take(50).map(|(_,game)|game).collect())
}
#[tauri::command]
pub fn discover_providers(app:tauri::AppHandle)->Result<Vec<ProviderInfo>,String>{let c=super::db(&app)?;ensure_seeded(&c)?;Ok(ProviderRegistry::new().list())}
