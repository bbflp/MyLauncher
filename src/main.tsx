import React from 'react';
import {createRoot} from 'react-dom/client';
import './style.css';
const pages=['Библиотека','Статистика','Hardware Lab','Настройки'];
function App(){const [page,setPage]=React.useState(0);return <main><aside><strong>MY<span>LAUNCHER</span></strong>{pages.map((p,i)=><button key={p} className={page===i?'active':''} onClick={()=>setPage(i)}>{p}</button>)}<small>r0.1 · Foundation</small></aside><section><header>MYLAUNCHER / OFFLINE</header><h1>{pages[page]}</h1><article><div className="orb">M</div><h2>{page===0?'Новая библиотека':'Раздел в разработке'}</h2><p>{page===0?'Импорт игр появится в следующем этапе разработки библиотеки.':'Основа интерфейса готова к расширению.'}</p></article></section></main>}
createRoot(document.getElementById('root')!).render(<App/>);