import React from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { CatalogGame, DiscoverMode } from './discover/types';
type ProviderInfo = { id: string; name: string; status: string; capabilities: { search: boolean; categories: boolean; details: boolean; download_offers: boolean } };
const regions = [{value:'auto',label:'Авто'}, {value:'RU',label:'RUB · Россия'}, {value:'US',label:'USD · США'}, {value:'SE',label:'SEK · Швеция'}, {value:'DE',label:'EUR · Германия'}, {value:'GB',label:'GBP · Британия'}];
export default function Discover() {
  const [mode, setMode] = React.useState<DiscoverMode>(() => localStorage.getItem('discoverMode') === 'list' ? 'list' : 'grid');
  const [query, setQuery] = React.useState('');
  const [genre, setGenre] = React.useState('all');
  const [platform, setPlatform] = React.useState('all');
  const [source, setSource] = React.useState('all');
  const [country, setCountry] = React.useState(() => localStorage.getItem('steamRegion') || 'auto');
  const [sort, setSort] = React.useState<'title' | 'updated'>('title');
  const [selected, setSelected] = React.useState<CatalogGame | null>(null);
  const [results, setResults] = React.useState<CatalogGame[]>([]);
  const [allGames, setAllGames] = React.useState<CatalogGame[]>([]);
  const [providers, setProviders] = React.useState<ProviderInfo[]>([]);
  const [loading, setLoading] = React.useState(true);
  const [error, setError] = React.useState('');
  React.useEffect(() => { localStorage.setItem('discoverMode', mode); }, [mode]);
  React.useEffect(() => { localStorage.setItem('steamRegion', country); }, [country]);
  React.useEffect(() => {
    let active = true;
    invoke<ProviderInfo[]>('discover_providers').then(sources => { if (active) setProviders(sources); })
      .catch(e => { if (active) setError(String(e)); });
    return () => { active = false; };
  }, []);
  React.useEffect(() => {
    let active = true;
    invoke<CatalogGame[]>('discover_catalog', { query: '', genre: 'all', platform: 'all', sort: 'title' })
      .then(games => { if (active) setAllGames(games); })
      .catch(e => { if (active) setError(String(e)); });
    return () => { active = false; };
  }, []);
  React.useEffect(() => {
    let active = true;
    setLoading(true); setError('');
    const timer = window.setTimeout(async () => {
      try {
        const tasks: Promise<CatalogGame[]>[] = [];
        if (source === 'all' || source === 'demo') tasks.push(invoke<CatalogGame[]>('discover_catalog', { query, genre, platform, sort }));
        else tasks.push(Promise.resolve([]));
        if (source === 'all' || source === 'steam') tasks.push(invoke<CatalogGame[]>('discover_steam_catalog', { query, country }).catch(e => { if (active) setError('Steam: ' + String(e)); return []; }));
        else tasks.push(Promise.resolve([]));
        const [demo, steam] = await Promise.all(tasks);
        if (!active) return;
        const combined = [...demo, ...steam].filter(game =>
          (genre === 'all' || game.genres.includes(genre)) &&
          (platform === 'all' || game.platforms.includes(platform))
        );
        if (sort === 'title') combined.sort((a,b) => a.title.localeCompare(b.title, 'ru'));
        else combined.sort((a,b) => b.updatedAt.localeCompare(a.updatedAt));
        setResults(combined);
      } catch (e) { if (active) setError(String(e)); }
      finally { if (active) setLoading(false); }
    }, 350);
    return () => { active = false; window.clearTimeout(timer); };
  }, [query, genre, platform, sort, source, country]);
  const genres = React.useMemo(() => Array.from(new Set(allGames.flatMap(game => game.genres))).sort((a,b) => a.localeCompare(b, 'ru')), [allGames]);
  const platforms = React.useMemo(() => Array.from(new Set(allGames.flatMap(game => game.platforms))).sort(), [allGames]);
  const sourceName = (id: string) => providers.find(p => p.id === id)?.name || id;
  const reset = () => { setQuery(''); setGenre('all'); setPlatform('all'); setSource('all'); };
  return <div className="discover-page">
    <div className="discover-intro"><div><span className="discover-kicker">GAME CATALOG / EARLY ACCESS</span><h2>Найди следующую игру</h2><p>Steam и независимые игровые проекты в одном каталоге.</p></div><div className="discover-total"><strong>{results.length}</strong><span>игр найдено</span></div></div>
    <div className="discover-toolbar"><label className="discover-search"><span>⌕</span><input aria-label="Поиск в Discover" placeholder="Название, разработчик или жанр…" value={query} onChange={e => setQuery(e.target.value)}/></label>
      <select aria-label="Источник" value={source} onChange={e => setSource(e.target.value)}><option value="all">Все источники</option>{providers.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}</select>
      <select aria-label="Жанр" value={genre} onChange={e => setGenre(e.target.value)}><option value="all">Все жанры</option>{genres.map(value => <option key={value} value={value}>{value}</option>)}</select>
      <select aria-label="Платформа" value={platform} onChange={e => setPlatform(e.target.value)}><option value="all">Все платформы</option>{platforms.map(value => <option key={value} value={value}>{value}</option>)}</select>
      <select aria-label="Сортировка" value={sort} onChange={e => setSort(e.target.value as 'title' | 'updated')}><option value="title">По названию</option><option value="updated">Недавно обновлялись</option></select>
      <div className="discover-view" role="group" aria-label="Режим отображения"><button className={mode === 'grid' ? 'selected' : ''} aria-pressed={mode === 'grid'} title="Сетка" onClick={() => setMode('grid')}>▦</button><button className={mode === 'list' ? 'selected' : ''} aria-pressed={mode === 'list'} title="Список" onClick={() => setMode('list')}>☰</button></div>
    </div>
    {(source === 'all' || source === 'steam') && <div className="discover-region"><span>Регион цен Steam</span><select aria-label="Регион цен Steam" value={country} onChange={e => setCountry(e.target.value)}>{regions.map(r => <option key={r.value} value={r.value}>{r.label}</option>)}</select></div>}
    <div className="discover-notice"><span>i</span><p>Steam получает актуальные цены из магазина. Покупка открывается на официальной странице Steam. Остальные записи пока демонстрационные.</p></div>
    {error && <div className="discover-notice"><span>!</span><p>Не удалось загрузить каталог: {error}</p></div>}
    {loading && <div className="discover-empty"><p>Загружаем каталог…</p></div>}
    {!loading && !results.length ? <article className="discover-empty"><h3>Ничего не найдено</h3><p>Попробуй изменить запрос или фильтры.</p><button onClick={reset}>Сбросить фильтры</button></article> : !loading && <div className={'discover-games ' + mode}>{results.map(game => <button className="discover-game" key={game.id} onClick={() => setSelected(game)}>
      <div className={'discover-cover tone-' + game.coverTone}>{game.coverUrl ? <img src={game.coverUrl} alt="" loading="lazy"/> : <span>{game.title.slice(0,1)}</span>}<small>{sourceName(game.providerId).toUpperCase()}</small></div>
      <div className="discover-game-info"><div className="discover-game-heading"><strong>{game.title}</strong><span className="discover-source">{sourceName(game.providerId)}</span></div><p>{game.summary}</p><div className="discover-tags">{game.genres.map(tag => <span key={tag}>{tag}</span>)}{game.developer && <span>{game.developer}</span>}</div>
      {game.providerId === 'steam' && <div className="discover-price-row"><strong>{game.priceLabel || (game.isFree ? 'Бесплатно' : 'Цена не указана')}</strong>{(game.discountPercent || 0) > 0 && <span>-{game.discountPercent}%</span>}</div>}</div>
      <span className="discover-arrow">↗</span>
    </button>)}</div>}
    {selected && <div className="discover-modal" role="presentation" onMouseDown={e => { if (e.target === e.currentTarget) setSelected(null); }}><article role="dialog" aria-modal="true" aria-label={selected.title}><button className="discover-close" onClick={() => setSelected(null)} aria-label="Закрыть">×</button><div className={'discover-detail-art tone-' + selected.coverTone}>{selected.coverUrl ? <img src={selected.coverUrl} alt=""/> : <span>{selected.title.slice(0,1)}</span>}</div><span className="discover-kicker">{sourceName(selected.providerId).toUpperCase()}</span><h2>{selected.title}</h2><p>{selected.summary}</p><dl><div><dt>Разработчик</dt><dd>{selected.developer || 'Не указан'}</dd></div><div><dt>Жанры</dt><dd>{selected.genres.length ? selected.genres.join(' · ') : 'Не указаны'}</dd></div><div><dt>Платформы</dt><dd>{selected.platforms.length ? selected.platforms.join(' · ') : 'Не указаны'}</dd></div>{selected.providerId === 'steam' && <div><dt>Цена</dt><dd>{selected.priceLabel || (selected.isFree ? 'Бесплатно' : 'Не указана')}{(selected.discountPercent || 0) > 0 ? ' · скидка '+selected.discountPercent+'%' : ''}</dd></div>}</dl><div className="discover-detail-actions">{selected.providerId === 'steam' ? <button onClick={() => window.open(selected.purchaseUrl || selected.officialUrl, '_blank', 'noopener,noreferrer')}>Открыть в Steam ↗</button> : <button onClick={() => window.open(selected.officialUrl, '_blank', 'noopener,noreferrer')}>Официальный сайт ↗</button>}<button disabled title="Центр загрузок появится в следующем этапе">Скачать</button></div></article></div>}
  </div>;
}