import React from 'react';
import { demoGames, demoProvider } from './discover/demoProvider';
import type { CatalogGame, DiscoverMode } from './discover/types';

export default function Discover() {
  const [mode, setMode] = React.useState<DiscoverMode>(() => localStorage.getItem('discoverMode') === 'list' ? 'list' : 'grid');
  const [query, setQuery] = React.useState('');
  const [genre, setGenre] = React.useState('all');
  const [platform, setPlatform] = React.useState('all');
  const [sort, setSort] = React.useState<'title' | 'updated'>('title');
  const [selected, setSelected] = React.useState<CatalogGame | null>(null);
  const [results, setResults] = React.useState<CatalogGame[]>(demoGames);
  React.useEffect(() => { localStorage.setItem('discoverMode', mode); }, [mode]);
  React.useEffect(() => { let active = true; void demoProvider.search(query).then(items => { if (active) setResults(items); }); return () => { active = false; }; }, [query]);

  const genres = Array.from(new Set(demoGames.flatMap(game => game.genres))).sort((a,b) => a.localeCompare(b, 'ru'));
  const platforms = Array.from(new Set(demoGames.flatMap(game => game.platforms))).sort();
  const visible = results.filter(game => (genre === 'all' || game.genres.includes(genre)) && (platform === 'all' || game.platforms.includes(platform)))
    .sort((a,b) => sort === 'title' ? a.title.localeCompare(b.title, 'ru') : b.updatedAt.localeCompare(a.updatedAt));

  return <div className="discover-page">
    <div className="discover-intro"><div><span className="discover-kicker">GAME CATALOG / EARLY ACCESS</span><h2>Найди следующую игру</h2><p>Каталог будет собирать проекты из разных источников в одном месте.</p></div><div className="discover-total"><strong>{visible.length}</strong><span>проектов</span></div></div>
    <div className="discover-toolbar"><label className="discover-search"><span>⌕</span><input aria-label="Поиск в Discover" placeholder="Название, разработчик или жанр…" value={query} onChange={e => setQuery(e.target.value)}/></label>
      <select aria-label="Жанр" value={genre} onChange={e => setGenre(e.target.value)}><option value="all">Все жанры</option>{genres.map(value => <option key={value} value={value}>{value}</option>)}</select>
      <select aria-label="Платформа" value={platform} onChange={e => setPlatform(e.target.value)}><option value="all">Все платформы</option>{platforms.map(value => <option key={value} value={value}>{value}</option>)}</select>
      <select aria-label="Сортировка" value={sort} onChange={e => setSort(e.target.value as 'title' | 'updated')}><option value="title">По названию</option><option value="updated">Недавно обновлялись</option></select>
      <div className="discover-view" role="group" aria-label="Режим отображения"><button className={mode === 'grid' ? 'selected' : ''} aria-pressed={mode === 'grid'} title="Сетка" onClick={() => setMode('grid')}>▦</button><button className={mode === 'list' ? 'selected' : ''} aria-pressed={mode === 'list'} title="Список" onClick={() => setMode('list')}>☰</button></div>
    </div>
    <div className="discover-notice"><span>i</span><p>Сейчас показаны демонстрационные записи. Подключение реальных источников и загрузок будет отдельным этапом. Кнопки загрузки пока не активны.</p></div>
    {!visible.length ? <article className="discover-empty"><h3>Ничего не найдено</h3><p>Попробуй изменить запрос или фильтры.</p><button onClick={() => { setQuery(''); setGenre('all'); setPlatform('all'); }}>Сбросить фильтры</button></article> : <div className={'discover-games ' + mode}>{visible.map(game => <button className="discover-game" key={game.id} onClick={() => setSelected(game)}>
      <div className={'discover-cover tone-' + game.coverTone}><span>{game.title.slice(0,1)}</span><small>OPEN PROJECT</small></div>
      <div className="discover-game-info"><div className="discover-game-heading"><strong>{game.title}</strong><span className="discover-source">DEMO</span></div><p>{game.summary}</p><div className="discover-tags">{game.genres.map(tag => <span key={tag}>{tag}</span>)}<span>{game.developer}</span></div></div>
      <span className="discover-arrow">↗</span>
    </button>)}</div>}
    {selected && <div className="discover-modal" role="presentation" onMouseDown={e => { if (e.target === e.currentTarget) setSelected(null); }}><article role="dialog" aria-modal="true" aria-label={selected.title}><button className="discover-close" onClick={() => setSelected(null)} aria-label="Закрыть">×</button><div className={'discover-detail-art tone-' + selected.coverTone}><span>{selected.title.slice(0,1)}</span></div><span className="discover-kicker">DEMO CATALOG ENTRY</span><h2>{selected.title}</h2><p>{selected.summary}</p><dl><div><dt>Разработчик</dt><dd>{selected.developer}</dd></div><div><dt>Жанры</dt><dd>{selected.genres.join(' · ')}</dd></div><div><dt>Платформы</dt><dd>{selected.platforms.join(' · ')}</dd></div><div><dt>Статус</dt><dd>Бесплатный проект (по данным проекта)</dd></div></dl><div className="discover-detail-actions"><button onClick={() => window.open(selected.officialUrl, '_blank', 'noopener,noreferrer')}>Официальный сайт ↗</button><button disabled title="Будет доступно после подключения источников">Скачать</button></div></article></div>}
  </div>;
}
