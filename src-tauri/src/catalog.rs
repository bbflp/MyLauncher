use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct ProviderCapabilities { pub search: bool, pub categories: bool, pub details: bool, pub download_offers: bool }
#[derive(Clone, Serialize)]
pub struct ProviderInfo { pub id: String, pub name: String, pub capabilities: ProviderCapabilities, pub status: String }
pub trait CatalogProvider: Send + Sync { fn info(&self) -> ProviderInfo; }
struct DemoProvider;
impl CatalogProvider for DemoProvider {
    fn info(&self) -> ProviderInfo {
        ProviderInfo { id: "demo".into(), name: "Демонстрационный каталог".into(),
            capabilities: ProviderCapabilities { search: true, categories: true, details: true, download_offers: false }, status: "demo".into() }
    }
}
struct ProviderRegistry { providers: Vec<Box<dyn CatalogProvider>> }
impl ProviderRegistry {
    fn new() -> Self { Self { providers: vec![Box::new(DemoProvider)] } }
    fn list(&self) -> Vec<ProviderInfo> { self.providers.iter().map(|p| p.info()).collect() }
}
#[derive(Serialize)]
pub struct CatalogGame {
    pub id: String,
    #[serde(rename = "providerId")] pub provider_id: String,
    #[serde(rename = "sourceGameId")] pub source_game_id: String,
    pub title: String, pub summary: String, pub developer: String,
    pub genres: Vec<String>, pub platforms: Vec<String>,
    #[serde(rename = "coverTone")] pub cover_tone: String,
    #[serde(rename = "updatedAt")] pub updated_at: String,
    #[serde(rename = "officialUrl")] pub official_url: String,
    #[serde(rename = "isFree")] pub is_free: Option<bool>,
}
fn fixtures() -> Vec<CatalogGame> {
    vec![
        CatalogGame { id:"openra".into(),provider_id:"demo".into(),source_game_id:"openra".into(),title:"OpenRA".into(),summary:"Стратегия в реальном времени на основе классических RTS-механик.".into(),developer:"OpenRA Team".into(),genres:vec!["Стратегия".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into()],cover_tone:"coral".into(),updated_at:"2026-12-10".into(),official_url:"https://www.openra.net/".into(),is_free:Some(true) },
        CatalogGame { id:"0ad".into(),provider_id:"demo".into(),source_game_id:"0ad".into(),title:"0 A.D.".into(),summary:"Историческая стратегия с масштабными сражениями и развитием цивилизации.".into(),developer:"Wildfire Games".into(),genres:vec!["Стратегия".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into()],cover_tone:"sand".into(),updated_at:"2026-11-18".into(),official_url:"https://play0ad.com/".into(),is_free:Some(true) },
        CatalogGame { id:"supertuxkart".into(),provider_id:"demo".into(),source_game_id:"supertuxkart".into(),title:"SuperTuxKart".into(),summary:"Аркадные гонки с трассами, персонажами и локальным мультиплеером.".into(),developer:"SuperTuxKart Team".into(),genres:vec!["Гонки".into(),"Аркада".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into()],cover_tone:"mint".into(),updated_at:"2026-10-29".into(),official_url:"https://supertuxkart.net/".into(),is_free:Some(true) },
        CatalogGame { id:"xonotic".into(),provider_id:"demo".into(),source_game_id:"xonotic".into(),title:"Xonotic".into(),summary:"Быстрый аренный шутер с открытым исходным кодом.".into(),developer:"Team Xonotic".into(),genres:vec!["Шутер".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into()],cover_tone:"violet".into(),updated_at:"2026-09-22".into(),official_url:"https://xonotic.org/".into(),is_free:Some(true) },
        CatalogGame { id:"luanti".into(),provider_id:"demo".into(),source_game_id:"luanti".into(),title:"Luanti".into(),summary:"Открытая voxel-платформа с исследованием мира и пользовательскими режимами.".into(),developer:"Luanti Team".into(),genres:vec!["Песочница".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into(),"Android".into()],cover_tone:"blue".into(),updated_at:"2026-12-02".into(),official_url:"https://www.luanti.org/".into(),is_free:Some(true) },
        CatalogGame { id:"hedgewars".into(),provider_id:"demo".into(),source_game_id:"hedgewars".into(),title:"Hedgewars".into(),summary:"Пошаговая тактическая игра с разрушаемыми аренами.".into(),developer:"Hedgewars Project".into(),genres:vec!["Тактика".into(),"Аркада".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into()],cover_tone:"pink".into(),updated_at:"2026-08-14".into(),official_url:"https://www.hedgewars.org/".into(),is_free:Some(true) },
        CatalogGame { id:"mindustry".into(),provider_id:"demo".into(),source_game_id:"mindustry".into(),title:"Mindustry".into(),summary:"Строительство производственных цепочек и защита базы.".into(),developer:"Anuken".into(),genres:vec!["Стратегия".into(),"Песочница".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into(),"Android".into()],cover_tone:"amber".into(),updated_at:"2026-11-05".into(),official_url:"https://mindustrygame.github.io/".into(),is_free:Some(true) },
        CatalogGame { id:"teeworlds".into(),provider_id:"demo".into(),source_game_id:"teeworlds".into(),title:"Teeworlds".into(),summary:"Многопользовательский платформенный экшен с динамичными матчами.".into(),developer:"Teeworlds Team".into(),genres:vec!["Экшен".into(),"Платформер".into()],platforms:vec!["Windows".into(),"Linux".into(),"macOS".into()],cover_tone:"cyan".into(),updated_at:"2026-07-30".into(),official_url:"https://www.teeworlds.com/".into(),is_free:Some(true) },
    ]
}
fn migrate(c: &Connection) -> Result<(), String> {
    c.execute_batch("PRAGMA foreign_keys=ON;
      CREATE TABLE IF NOT EXISTS discover_providers (id TEXT PRIMARY KEY,name TEXT NOT NULL,status TEXT NOT NULL DEFAULT 'planned',capabilities_json TEXT NOT NULL DEFAULT '{}',created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
      CREATE TABLE IF NOT EXISTS discover_games (id TEXT PRIMARY KEY,provider_id TEXT NOT NULL REFERENCES discover_providers(id) ON DELETE CASCADE,source_game_id TEXT NOT NULL,title TEXT NOT NULL,summary TEXT NOT NULL DEFAULT '',developer TEXT NOT NULL DEFAULT '',genres_json TEXT NOT NULL DEFAULT '[]',platforms_json TEXT NOT NULL DEFAULT '[]',cover_tone TEXT NOT NULL DEFAULT 'blue',updated_at TEXT NOT NULL DEFAULT '',official_url TEXT NOT NULL DEFAULT '',is_free INTEGER,UNIQUE(provider_id,source_game_id));
      CREATE INDEX IF NOT EXISTS idx_discover_games_title ON discover_games(title COLLATE NOCASE);
      CREATE INDEX IF NOT EXISTS idx_discover_games_provider ON discover_games(provider_id);
      PRAGMA user_version=1;").map_err(|e|e.to_string())?;
    Ok(())
}
fn ensure_seeded(c: &Connection) -> Result<(), String> {
    migrate(c)?;
    let p=DemoProvider.info();
    let caps=serde_json::to_string(&p.capabilities).map_err(|e|e.to_string())?;
    c.execute("INSERT INTO discover_providers(id,name,status,capabilities_json) VALUES(?1,?2,?3,?4) ON CONFLICT(id) DO UPDATE SET name=excluded.name,status=excluded.status,capabilities_json=excluded.capabilities_json",params![p.id,p.name,p.status,caps]).map_err(|e|e.to_string())?;
    for g in fixtures() {
        let genres=serde_json::to_string(&g.genres).map_err(|e|e.to_string())?;
        let platforms=serde_json::to_string(&g.platforms).map_err(|e|e.to_string())?;
        c.execute("INSERT INTO discover_games(id,provider_id,source_game_id,title,summary,developer,genres_json,platforms_json,cover_tone,updated_at,official_url,is_free) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(id) DO NOTHING",params![g.id,g.provider_id,g.source_game_id,g.title,g.summary,g.developer,genres,platforms,g.cover_tone,g.updated_at,g.official_url,g.is_free.map(|v|if v{1}else{0})]).map_err(|e|e.to_string())?;
    }
    Ok(())
}
#[tauri::command]
pub fn discover_catalog(app:tauri::AppHandle,query:String,genre:String,platform:String,sort:String)->Result<Vec<CatalogGame>,String>{
    let c=super::db(&app)?;ensure_seeded(&c)?;
    let mut stmt=c.prepare("SELECT id,provider_id,source_game_id,title,summary,developer,genres_json,platforms_json,cover_tone,updated_at,official_url,is_free FROM discover_games").map_err(|e|e.to_string())?;
    let rows=stmt.query_map([],|r|{
        let genres:String=r.get(6)?;let platforms:String=r.get(7)?;let free:Option<i64>=r.get(11)?;
        Ok(CatalogGame{id:r.get(0)?,provider_id:r.get(1)?,source_game_id:r.get(2)?,title:r.get(3)?,summary:r.get(4)?,developer:r.get(5)?,genres:serde_json::from_str(&genres).unwrap_or_default(),platforms:serde_json::from_str(&platforms).unwrap_or_default(),cover_tone:r.get(8)?,updated_at:r.get(9)?,official_url:r.get(10)?,is_free:free.map(|v|v!=0)})
    }).map_err(|e|e.to_string())?;
    let q=query.trim().to_lowercase();
    let mut games=rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?.into_iter().filter(|g|{
        let text=format!("{} {} {} {}",g.title,g.summary,g.developer,g.genres.join(" ")).to_lowercase();
        (q.is_empty()||text.contains(&q))&&(genre.is_empty()||genre=="all"||g.genres.iter().any(|x|x==&genre))&&(platform.is_empty()||platform=="all"||g.platforms.iter().any(|x|x==&platform))
    }).collect::<Vec<_>>();
    if sort=="updated"{games.sort_by(|a,b|b.updated_at.cmp(&a.updated_at));}else{games.sort_by(|a,b|a.title.to_lowercase().cmp(&b.title.to_lowercase()));}
    Ok(games)
}
#[tauri::command]
pub fn discover_providers(app:tauri::AppHandle)->Result<Vec<ProviderInfo>,String>{let c=super::db(&app)?;ensure_seeded(&c)?;Ok(ProviderRegistry::new().list())}
