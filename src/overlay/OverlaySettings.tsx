import React from 'react';
import { invoke } from '@tauri-apps/api/core';
type Prefs={margin:number;panelOpacity:number;glassStrength:number;first:string;second:string};
const defaults:Prefs={margin:64,panelOpacity:18,glassStrength:110,first:'ALT+C',second:'ALT+X'};
const choices=[['ALT+C','Alt + C'],['ALT+X','Alt + X'],['ALT+F8','Alt + F8'],['ALT+F9','Alt + F9'],['CTRL+SHIFT+SPACE','Ctrl + Shift + Space'],['CTRL+SHIFT+F8','Ctrl + Shift + F8'],['CTRL+SHIFT+F9','Ctrl + Shift + F9']];
export default function OverlaySettings(){
 const [p,setP]=React.useState<Prefs>(()=>{try{return {...defaults,...JSON.parse(localStorage.getItem('overlayPrefs')||'{}')}}catch{return defaults}});
 const [status,setStatus]=React.useState('');
 const [presentMonPath,setPresentMonPath]=React.useState<string>(()=>localStorage.getItem('presentMonPath')||'');
 React.useEffect(()=>{localStorage.setItem('overlayPrefs',JSON.stringify(p));},[p]);
 React.useEffect(()=>{localStorage.setItem('presentMonPath',presentMonPath);},[presentMonPath]);
 async function choosePresentMon(){
  try{const selected=await invoke<string|null>('choose_presentmon');if(selected){setPresentMonPath(selected);setStatus('PresentMon выбран');}}
  catch(e){setStatus('Не удалось выбрать PresentMon: '+String(e));}
 }
 async function save(){
  setStatus('Применение настроек…');
  try{await invoke('set_overlay_margin',{margin:p.margin});await invoke('set_overlay_glass',{strength:p.glassStrength});await invoke('set_overlay_shortcuts',{first:p.first,second:p.second});setStatus('Настройки применены');}
  catch(e){setStatus('Не удалось применить: '+String(e));}
 }
 return <div className="overlay-settings">
  <p className="overlay-settings-kicker">MYLAUNCHER / PERSONALIZATION</p><h2>Оверлей</h2><p className="overlay-settings-intro">Внешний вид игрового окна и управление горячими клавишами.</p>
  <h3>Внутренний интерфейс</h3>
  <label className="overlay-setting">Отступ от краёв экрана <strong>{p.margin} px</strong><input type="range" min="32" max="120" step="4" value={p.margin} onChange={e=>setP({...p,margin:+e.target.value})}/><small>За пределами рамки игровой экран остаётся открытым.</small></label>
  <label className="overlay-setting">Прозрачность панели <strong>{p.panelOpacity}%</strong><input type="range" min="5" max="40" value={p.panelOpacity} onChange={e=>setP({...p,panelOpacity:+e.target.value})}/></label>
  <label className="overlay-setting">Плотность стеклянной тонировки <strong>{p.glassStrength}</strong><input type="range" min="0" max="220" step="5" value={p.glassStrength} onChange={e=>setP({...p,glassStrength:+e.target.value})}/><small>Регулирует плотность тонировки. Радиус размытия задаёт Windows.</small></label>
  <h3>Источник FPS</h3>
  <div className="overlay-setting"><strong>PresentMon.exe</strong><small>{presentMonPath||'Используется встроенный PresentMon. Если он не найден, выбери файл вручную.'}</small><button type="button" onClick={()=>void choosePresentMon()}>Выбрать PresentMon.exe</button></div>
  <h3>Горячие клавиши</h3>
  <div className="overlay-hotkeys"><label>Открыть / закрыть<select value={p.first} onChange={e=>setP({...p,first:e.target.value})}>{choices.map(([v,l])=><option key={v} value={v}>{l}</option>)}</select></label><label>Второе сочетание<select value={p.second} onChange={e=>setP({...p,second:e.target.value})}>{choices.map(([v,l])=><option key={v} value={v}>{l}</option>)}</select></label></div>
  <button onClick={()=>void save()}>Применить настройки</button><p role="status">{status}</p>
 </div>;
}