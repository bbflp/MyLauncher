import React from 'react';
import { invoke } from '@tauri-apps/api/core';
const queues=new Map<string,Promise<unknown>>();
export function Notes({id,name}:{id:string;name:string}){
 const [body,setBody]=React.useState('');
 const [status,setStatus]=React.useState('Загрузка...');
 const [ready,setReady]=React.useState(false);
 React.useEffect(()=>{let alive=true;(queues.get(id)||Promise.resolve()).catch(()=>{}).then(()=>invoke<string>('load_note',{id})).then(v=>{if(alive){setBody(v);setReady(true);setStatus('Сохранено');}}).catch(()=>{if(alive)setStatus('Ошибка загрузки');});return()=>{alive=false;};},[id]);
 function change(value:string){
 setBody(value);setStatus('Сохранение...');
 const task=(queues.get(id)||Promise.resolve()).catch(()=>{}).then(()=>invoke('save_note',{id,body:value}));
 queues.set(id,task);
 task.then(()=>{if(queues.get(id)===task)setStatus('Сохранено');}).catch(()=>setStatus('Ошибка сохранения'));
 }
 return <article className="overlay-feature-card"><h2>{name}</h2><textarea aria-label="Заметка" disabled={!ready} value={body} onChange={e=>change(e.target.value)} style={{width:'100%',minHeight:240,resize:'vertical',boxSizing:'border-box',background:'rgba(0,0,0,.25)',color:'inherit',border:'1px solid rgba(255,255,255,.2)',borderRadius:16,padding:16,font:'inherit'}}/><p>{status}</p></article>;
}