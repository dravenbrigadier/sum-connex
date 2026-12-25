// Logo d'avvio. Un clic o un tasto lo saltano; si può spegnere da Opzioni.
(()=>{const s=document.getElementById('splash');let on=true;
 // L'aspetto si sceglie prima di disegnare, per non vedere un lampo di quello vecchio
 let sk='vetro';try{sk=JSON.parse(localStorage.getItem('sum.skin'))||sk}catch{}document.body.dataset.skin=['classico','mac','amiga'].includes(sk)?sk:'vetro';
 const[mk,md]={mac:['sum.monMac9','grafite'],amiga:['sum.monAmiga','casa']}[document.body.dataset.skin]||['sum.mon','ufficio'];let mo=md;try{mo=JSON.parse(localStorage.getItem(mk))||mo}catch{}document.body.dataset.case=mo;
 try{on=localStorage.getItem('sum.splash')!=='false'}catch{}
 if(!on){s.hidden=true;return}
 let over=false;const end=()=>{if(over)return;over=true;s.classList.add('out');removeEventListener('keydown',end,true);setTimeout(()=>s.hidden=true,430)};
 s.onclick=end;addEventListener('keydown',end,true);
 setTimeout(end,matchMedia('(prefers-reduced-motion:reduce)').matches?1200:3300)})();
