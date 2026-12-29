import React from 'react';
import { invoke } from '@tauri-apps/api/core';
import './overlay.css';

type Section = 'overview' | 'music' | 'hardware' | 'notes' | 'tools';

const sections: { id: Section; label: string; icon: string }[] = [
  { id: 'overview', label: 'Обзор', icon: '◫' },
  { id: 'music', label: 'Музыка', icon: '♫' },
  { id: 'hardware', label: 'Оборудование', icon: '⌁' },
  { id: 'notes', label: 'Заметки', icon: '▤' },
  { id: 'tools', label: 'Инструменты', icon: '⌘' },
];

export default function OverlayApp() {
  const [active, setActive] = React.useState<Section>('overview');

  React.useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') void invoke('hide_overlay');
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  return (
    <main className="overlay-root">
      <div className="overlay-atmosphere" />
      <section className="overlay-frame">
        <header className="overlay-topbar">
          <div className="overlay-brand"><span className="overlay-mark">M</span><div><strong>MYLAUNCHER</strong><small>GAME CONTROL CENTER</small></div></div>
          <div className="overlay-context"><span className="live-dot" /> RUNTIME FOUNDATION <span className="overlay-divider">/</span> PREVIEW</div>
          <button className="overlay-close" onClick={() => void invoke('hide_overlay')}>Вернуться в игру <kbd>ESC</kbd></button>
        </header>

        <div className="overlay-layout">
          <nav className="overlay-nav" aria-label="Разделы оверлея">
            {sections.map(section => (
              <button key={section.id} className={active === section.id ? 'selected' : ''} onClick={() => setActive(section.id)}>
                <span className="overlay-nav-icon">{section.icon}</span><span>{section.label}</span>
              </button>
            ))}
            <div className="overlay-nav-foot"><span className="live-dot" /> BACKGROUND READY</div>
          </nav>

          <div className="overlay-content">
            {active === 'overview' && (
              <>
                <div className="overlay-heading"><div><p>MYLAUNCHER / OVERLAY</p><h1>Игровой центр</h1><span>Быстрые инструменты, не покидая игру.</span></div><div className="overlay-session"><small>ИГРОВАЯ СЕССИЯ</small><strong>Ожидание запуска</strong><span>Таймер подключим к Session Manager</span></div></div>
                <div className="overlay-stat-grid">
                  <article><small>FPS</small><strong>--</strong><span>Подключим в r0.8</span></article>
                  <article><small>GPU LOAD</small><strong>--</strong><span>Подключим в r0.8</span></article>
                  <article><small>CPU LOAD</small><strong>--</strong><span>Подключим в r0.8</span></article>
                  <article><small>RAM</small><strong>--</strong><span>Подключим в r0.8</span></article>
                </div>
                <div className="overlay-lower-grid">
                  <article className="overlay-feature-card"><div className="overlay-card-kicker">01 / MUSIC ENGINE</div><div className="overlay-card-title">BBFLP Music</div><p>Локальная музыкальная библиотека и управление воспроизведением появятся в r0.9.</p><span className="overlay-status">MODULE PLANNED</span></article>
                  <article className="overlay-feature-card"><div className="overlay-card-kicker">02 / SESSION TOOLS</div><div className="overlay-card-title">Игровая сессия</div><p>Заметки, история и статистика будут привязаны к текущей игре.</p><span className="overlay-status">MODULE PLANNED</span></article>
                </div>
              </>
            )}
            {active === 'music' && <div className="overlay-empty"><span>♫</span><h2>BBFLP Music</h2><p>Музыкальный движок будет подключён на этапе r0.9. Локальное воспроизведение останется доступно без интернета.</p></div>}
            {active === 'hardware' && <div className="overlay-empty"><span>⌁</span><h2>Hardware Monitor</h2><p>Сбор FPS, Frame Time, CPU, GPU, RAM и температур подключим в r0.8. Пока не показываем выдуманные показатели.</p></div>}
            {active === 'notes' && <div className="overlay-empty"><span>▤</span><h2>Быстрые заметки</h2><p>Локальное сохранение и привязка заметок к играм появятся в следующем этапе инструментов.</p></div>}
            {active === 'tools' && <div className="overlay-empty"><span>⌘</span><h2>Инструменты</h2><p>Скриншоты, аудиомикшер и сетевые показатели будут добавляться отдельными модулями.</p></div>}
          </div>
        </div>
        <footer className="overlay-footer"><span>LIQUID GLASS INTERFACE</span><span>ALT+C / ALT+X TOGGLE <i /> ESC TO CLOSE</span></footer>
      </section>
    </main>
  );
}
