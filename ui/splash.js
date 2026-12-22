// Logo d'avvio. Un clic o un tasto lo saltano; si può spegnere da Opzioni.
(()=>{const s=document.getElementById('splash');let on=true;
 try{on=localStorage.getItem('sum.splash')!=='false'}catch{}
 if(!on){s.hidden=true;return}
 let over=false;const end=()=>{if(over)return;over=true;s.classList.add('out');removeEventListener('keydown',end,true);setTimeout(()=>s.hidden=true,430)};
 s.onclick=end;addEventListener('keydown',end,true);
 setTimeout(end,matchMedia('(prefers-reduced-motion:reduce)').matches?1200:3300)})();
