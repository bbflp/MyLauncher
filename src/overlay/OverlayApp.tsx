import React from 'react';
import { invoke } from '@tauri-apps/api/core';
import './overlay.css';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Notes } from './Notes';

type Section = 'overview' | 'music' | 'hardware' | 'notes' | 'tools';

const sections: { id: Section; label: string; icon: string }[] = [
  { id: 'overview', label: 'Обзор', icon: '◫' },
  { id: 'music', label: 'Музыка', icon: '♫' },
  { id: 'hardware', label: 'Оборудование', icon: '⌁' },
  { id: 'notes', label: 'Заметки', icon: '▤' },
  { id: 'tools', label: 'Инструменты', icon: '⌘' },
];

export default function OverlayApp() {
  const [noteScope,setNoteScope]=React.useState<'game'|'general'>('game');
  const [active, setActive] = React.useState<Section>('overview');
  React.useEffect(()=>{let stopped=false;const apply=()=>{try{const p=JSON.parse(localStorage.getItem('overlayPrefs')||'{}');document.documentElement.style.setProperty('--overlay-panel-alpha',String(Math.max(0,Math.min(40,Number(p.panelOpacity??18)))/100));}catch{}};apply();const timer=setInterval(apply,1200);return()=>{stopped=true;clearInterval(timer);};},[]);

  const [hw,setHw]=React.useState<{cpu:number;ram:number;total:number;gpu:number|null;gpuName:string|null;vramUsed:number|null;vramTotal:number|null;fps:number|null;fpsStatus:string}|null>(null);
  const [session,setSession]=React.useState<{id:string;name:string;start:number}|null>(null);
  const [clock,setClock]=React.useState(Date.now());
  React.useEffect(()=>{
    let stopped=false, busy=false;
    const tick=async()=>{
      if(busy||stopped)return;
      busy=true;
      try{
        if(!await getCurrentWindow().isVisible())return;
        const [h,g]=await Promise.all([invoke<{cpu:number;ram:number;total:number;gpu:number|null;gpuName:string|null;vramUsed:number|null;vramTotal:number|null;fps:number|null;fpsStatus:string}>('hardware'),invoke<{id:string;name:string;start:number}|null>('current_session')]);
        if(!stopped){setHw(h);setSession(g);setClock(Date.now());}
      }catch{if(!stopped)setHw(null);}finally{busy=false;}
    };
    void tick();const timer=setInterval(tick,2000);
    return()=>{stopped=true;clearInterval(timer);};
  },[]);
  const elapsed=session?Math.max(0,Math.floor(clock/1000-session.start)):0;
  const duration=[Math.floor(elapsed/3600),Math.floor(elapsed/60)%60,elapsed%60].map(n=>String(n).padStart(2,'0')).join(':');
  const metrics=<div className="overlay-stat-grid">
    <article><small>CPU LOAD</small><strong>{hw?Math.round(hw.cpu)+'%':'--'}</strong><span>Общая загрузка</span></article>
    <article><small>RAM</small><strong>{hw?(hw.ram/1073741824).toFixed(1)+' GB':'--'}</strong><span>{hw?'Из '+(hw.total/1073741824).toFixed(1)+' GB':'Нет данных'}</span></article>
    <article><small>FPS</small><strong>{hw?.fps != null ? Math.round(hw.fps) : '--'}</strong><span>{hw?.fpsStatus || 'Ожидание игры'}</span></article>
    <article><small>GPU LOAD</small><strong>{hw?.gpu != null ? Math.round(hw.gpu)+'%' : '--'}</strong><span>{hw?.gpuName || 'NVIDIA telemetry недоступна'}{hw?.vramUsed != null && hw?.vramTotal != null ? ' · '+(hw.vramUsed/1073741824).toFixed(1)+' / '+(hw.vramTotal/1073741824).toFixed(1)+' GB VRAM' : ''}</span></article>
  </div>;
  React.useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') void invoke('hide_overlay');
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  return (
    <main className="overlay-root">

      <section className="overlay-frame">
        <header className="overlay-topbar">
          <div className="overlay-brand"><span className="overlay-mark">M</span><div><strong>MYLAUNCHER</strong><small>GAME CONTROL CENTER</small></div></div>
          <div className="overlay-context"><span className="live-dot" /> OVERLAY TOOLS <span className="overlay-divider">/</span> 1.6.2</div>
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
                <div className="overlay-heading"><div><p>MYLAUNCHER / OVERLAY</p><h1>Игровой центр</h1><span>Быстрые инструменты, не покидая игру.</span></div><div className="overlay-session"><small>ИГРОВАЯ СЕССИЯ</small><strong>{session?.name||'Ожидание запуска'}</strong><span>{session?duration:'Нет отслеживаемой игры'}</span></div></div>
                {metrics}
                <div className="overlay-lower-grid">
                  <article className="overlay-feature-card"><div className="overlay-card-kicker">01 / MUSIC ENGINE</div><div className="overlay-card-title">BBFLP Music</div><p>Локальная музыкальная библиотека и управление воспроизведением появятся в будущем обновлении.</p><span className="overlay-status">MODULE PLANNED</span></article>
                  <article className="overlay-feature-card"><div className="overlay-card-kicker">02 / SESSION TOOLS</div><div className="overlay-card-title">Игровая сессия</div><p>Заметки сохраняются отдельно для каждой отслеживаемой игры.</p><span className="overlay-status">MODULE PLANNED</span></article>
                </div>
              </>
            )}
            {active === 'music' && <div className="overlay-empty"><span>♫</span><h2>BBFLP Music</h2><p>Музыкальный движок будет подключён в будущем обновлении. Локальное воспроизведение останется доступно без интернета.</p></div>}
            {active === 'hardware' && metrics}
            {active === 'notes' && <><div className="overlay-nav" style={{display:'flex',flexDirection:'row',gap:12,marginBottom:16}}><button className={noteScope==='general'||!session?'selected':''} onClick={()=>setNoteScope('general')}>Общие заметки</button><button disabled={!session} className={noteScope==='game'&&session?'selected':''} onClick={()=>setNoteScope('game')}>Заметки игры</button></div><Notes key={noteScope==='game'&&session?session.id:'general'} id={noteScope==='game'&&session?session.id:'general'} name={noteScope==='game'&&session?session.name:'Общие заметки'} /></>}
            {active === 'tools' && <div className="overlay-empty"><span>⌘</span><h2>Инструменты</h2><p>Скриншоты, аудиомикшер и сетевые показатели будут добавляться отдельными модулями.</p></div>}
          </div>
        </div>
        <footer className="overlay-footer"><span>LIQUID GLASS INTERFACE</span><span>ALT+C / ALT+X TOGGLE <i /> ESC TO CLOSE</span></footer>
      </section>
    </main>
  );
}
