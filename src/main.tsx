import React from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import './style.css';
import Library from './Library';
import Profile,{type Identity} from './Profile';
const pages=['Библиотека','Профиль','Hardware Lab','Настройки'];
const icons=['M3 4h7v16H3z M14 4h7v16h-7z','M4 20V10 M12 20V4 M20 20v-7','M7 7h10v10H7z M9 2v5 M15 2v5 M9 17v5 M15 17v5 M2 9h5 M2 15h5 M17 9h5 M17 15h5','M4 7h16 M4 17h16 M9 4v6 M15 14v6'];
type Update={available:boolean;version:string;notes:string};
function App(){
 const [identity,I]=React.useState<Identity>(()=>{try{return JSON.parse(localStorage.getItem('identity')||'null')||{name:'Игрок',avatar:'',banner:''}}catch{return {name:'Игрок',avatar:'',banner:''}}});function setIdentity(v:Identity){try{localStorage.setItem('identity',JSON.stringify(v));I(v)}catch{setStatus('Не удалось сохранить профиль')}}
 const [page,setPage]=React.useState(0),[collapsed,setCollapsed]=React.useState(()=>localStorage.getItem('collapsed')==='true'),[auto,setAuto]=React.useState(()=>localStorage.getItem('autoUpdate')!=='false'),[update,setUpdate]=React.useState<Update|null>(null),[status,setStatus]=React.useState(''),[busy,setBusy]=React.useState(false);
 async function check(){setBusy(true);setStatus('Проверяем релизы…');try{const u=await invoke<Update>('check_update');setUpdate(u);setStatus(u.available?'Доступна новая версия '+u.version:'Установлена актуальная версия');}catch{setStatus('Не удалось проверить обновления. Офлайн-режим доступен.');}finally{setBusy(false)}}
 async function install(){setBusy(true);setStatus('Скачивание и проверка обновления…');try{await invoke('install_update');setStatus('Перезапуск…')}catch(e){setStatus('Ошибка обновления: '+String(e));setBusy(false)}}
 React.useEffect(()=>{if(auto)void check()},[]);
 React.useEffect(()=>{localStorage.setItem('collapsed',String(collapsed))},[collapsed]);
 React.useEffect(()=>{localStorage.setItem('autoUpdate',String(auto))},[auto]);
 return <main className={collapsed?'compact':''}><aside><div className="brand"><b>M</b><span>MYLAUNCHER</span></div><button className="toggle" title="Свернуть или раскрыть меню" onClick={()=>setCollapsed(!collapsed)}><svg viewBox="0 0 24 24"><path d={collapsed?'M9 5l7 7-7 7':'M15 5l-7 7 7 7'}/></svg><span>Свернуть меню</span></button><nav>{pages.map((p,i)=><button key={p} title={p} aria-label={p} aria-current={page===i?'page':undefined} className={page===i?'active':''} onClick={()=>setPage(i)}><svg viewBox="0 0 24 24"><path d={icons[i]}/></svg><span>{p}</span></button>)}</nav><small>r0.8</small></aside><section><header><span>MYLAUNCHER / OFFLINE</span><button onClick={()=>setPage(1)}>{identity.avatar&&<img className="miniavatar" src={identity.avatar}/>} {identity.name}</button>{update?.available&&<button onClick={()=>setPage(3)}>Обновление {update.version}</button>}</header><h1>{pages[page]}</h1><div className="content" key={page}>{page===3?<article className="settings"><h2>Центр обновлений</h2><p>Текущая версия: r0.8</p><label><input type="checkbox" checked={auto} onChange={e=>setAuto(e.target.checked)}/> Проверять при запуске</label><button disabled={busy} onClick={()=>void check()}>Проверить обновления</button><p role="status">{status}</p>{update?.available&&<><pre>{update.notes}</pre><button disabled={busy} onClick={()=>void install()}>Установить обновление</button></>}</article>:page===0?<Library/>:page===1?<Profile identity={identity} setIdentity={setIdentity}/>:<article className="empty"><div className="orb">M</div><h2>{page===0?'Твоя игровая библиотека':'Раздел в разработке'}</h2><p>{page===0?'Игры появятся на следующем этапе.':'Новая архитектура MyLauncher.'}</p></article>}</div></section></main>
}
createRoot(document.getElementById('root')!).render(<App/>);
