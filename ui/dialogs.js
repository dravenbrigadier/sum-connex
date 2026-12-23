// Finestre di dialogo: una alla volta, le altre aspettano in coda.
const Dlg=(()=>{
 const q=[];let cur=null;
 function next(){if(cur||!q.length)return;cur=q.shift();const{title,html,buttons,w,init}=cur,d=$('#dlg');
  d.innerHTML=`<form class="win dlgw" style="--w:${w||460}px"><header class="title"><h2>${esc(title)}</h2></header><div class="body">${html}<div class="btns">${buttons.map(([v,t],i)=>`<button type="${i?'button':'submit'}" data-v="${v}">${esc(t)}</button>`).join('')}</div></div></form>`;
  const f=d.firstElementChild,me=cur;
  const end=async v=>{if(cur!==me)return;const data=Object.fromEntries([...f.querySelectorAll('[name]')].map(e=>[e.name,e.type==='checkbox'?e.checked:e.value]));
   if(v!=null&&me.check){const e=await me.check(v,data);if(e){let p=f.querySelector('.err');if(!p){p=document.createElement('p');p.className='err';f.querySelector('.btns').before(p)}p.textContent=e;return}}
   close();me.res(v==null?null:{v,...data})};
  me.end=end;
  f.onsubmit=e=>{e.preventDefault();end(buttons[0][0])};
  f.querySelectorAll('.btns [type=button]').forEach(b=>b.onclick=()=>end(b.dataset.v||null));
  d.oncancel=e=>{e.preventDefault();end(null)};
  d.showModal();init?.(f);(f.querySelector('[autofocus]')||f.querySelector('input:not([type=checkbox]),button')).focus()}
 function close(){cur=null;$('#dlg').close();$('#dlg').innerHTML='';setTimeout(next)}
 // Una seconda finestra sopra quella aperta, che resta com'è
 const over=(title,html,yes)=>new Promise(res=>{const d=document.createElement('dialog');d.innerHTML=`<form class="win dlgw" style="--w:${yes?460:900}px"><header class="title"><h2>${esc(title)}</h2></header><div class="body">${html}<div class="btns"><button>${esc(yes||'Chiudi')}</button>${yes?'<button type="button">Annulla</button>':''}</div></div></form>`;document.body.append(d);const end=v=>{d.close();d.remove();res(v)};d.querySelector('form').onsubmit=e=>{e.preventDefault();end(true)};const n=d.querySelector('[type=button]');if(n)n.onclick=()=>end(false);d.oncancel=e=>{e.preventDefault();end(false)};d.showModal();d.querySelector('.btns button').focus()});
 return{over,close:()=>cur?.end(null),open:o=>new Promise(res=>{q.push({...o,res});next()}),
  drop:id=>{const i=q.findIndex(x=>x.id===id);if(i>=0)q.splice(i,1)[0].res(null);else if(cur?.id===id){const m=cur;close();m.res(null)}}};
})();
const say=(title,text)=>Dlg.open({title,html:`<p>${esc(text)}</p>`,buttons:[['ok','Ho capito']]});
const sure=(title,text,yes,no='Annulla')=>Dlg.open({title,html:`<p>${esc(text)}</p>`,buttons:[['ok',yes],['',no]]}).then(r=>!!r);
const input=(title,label,value='')=>Dlg.open({title,html:`<div class="f"><label for="iv">${esc(label)}</label><input id="iv" name="x" value="${esc(value)}" spellcheck="false" autofocus></div>`,buttons:[['ok','OK'],['','Annulla']],init:f=>f.x.select(),check:(v,d)=>d.x.trim()?'':'Scrivi un nome.'}).then(r=>r?.x.trim());

const bytes=n=>n<1024?n+' byte':n<1048576?(n/1024).toFixed(0)+' KB':n<1073741824?(n/1048576).toFixed(1).replace('.',',')+' MB':n<1099511627776?(n/1073741824).toFixed(2).replace('.',',')+' GB':(n/1099511627776).toFixed(2).replace('.',',')+' TB';
const date=t=>t?new Date(t*1e3).toLocaleString('it-IT',{day:'2-digit',month:'2-digit',year:'2-digit',hour:'2-digit',minute:'2-digit'}).replace(',',''):'';

// Domande del motore durante un collegamento o una copia
async function onAsk(a){
 const save=a.can_save?'<label class="chk"><input type="checkbox" name="save">Ricordala su questo computer, protetta da Windows</label>':'';
 const secret=(label)=>`<div class="f"><label for="pw">${label}</label><input id="pw" name="pw" type="password" autocomplete="off" autofocus></div>${save}`;
 let o,map;
 if(a.kind==='hostkey'){o={title:'Primo collegamento',w:540,html:`<p>È la prima volta che ti colleghi a <b>${esc(a.device)}</b> (${esc(a.addr)}). Questa è l'impronta della sua chiave ${esc(a.algo)}:</p><code>${esc(a.fingerprint)}</code><p>Se sei nella tua rete e l'indirizzo è giusto puoi accettarla. Dalle prossime volte Sum Connex controllerà che non cambi.</p>`,buttons:[['save','Accetta e ricorda'],['once','Solo questa volta'],['','Annulla']]};map=r=>[r.v]}
 else if(a.kind==='password'){o={title:'Password per '+a.device,html:(a.retry?'<p class="err">Password non accettata. Riprova.</p>':'')+`<p>Utente: <b>${esc(a.user)}</b></p>`+secret('Password'),buttons:[['ok','Collegati'],['','Annulla']]};map=r=>[r.pw,r.save?'save':'']}
 else if(a.kind==='passphrase'){o={title:'Chiave protetta',html:(a.retry?'<p class="err">Frase segreta non corretta. Riprova.</p>':'')+`<p>La chiave di <b>${esc(a.device)}</b> è protetta da una frase segreta.</p>`+secret('Frase segreta'),buttons:[['ok','Apri'],['','Annulla']]};map=r=>[r.pw,r.save?'save':'']}
 else if(a.kind==='user'){o={title:'Utente per '+a.device,html:'<div class="f"><label for="us">Nome utente</label><input id="us" name="u" autocomplete="off" spellcheck="false" autofocus></div>',buttons:[['ok','Continua'],['','Annulla']]};map=r=>[r.u.trim()]}
 else if(a.kind==='prompts'){o={title:a.name||'Verifica per '+a.device,html:(a.text?`<p>${esc(a.text)}</p>`:'')+'<div class="f">'+a.prompts.map((p,i)=>`<label for="q${i}">${esc(p.text)}</label><input id="q${i}" name="q${i}" type="${p.echo?'text':'password'}" autocomplete="off">`).join('')+'</div>',buttons:[['ok','Continua'],['','Annulla']]};map=r=>a.prompts.map((_,i)=>r['q'+i])}
 else if(a.kind==='conflict'){o={title:'Il file esiste già',html:`<p><b>${esc(a.name)}</b></p><p>Nella destinazione: ${bytes(a.old_size)}, ${date(a.old_time)}\nDa copiare: ${bytes(a.new_size)}, ${date(a.new_time)}</p><label class="chk"><input type="checkbox" name="all">Fai lo stesso per tutti gli altri</label>`,buttons:[['over','Sostituisci'],['skip','Salta'],['','Ferma tutto']]};map=r=>[r.v,r.all?'all':'']}
 else return Api.call('answer',{id:a.id,values:null});
 const r=await Dlg.open({...o,id:a.id});Api.call('answer',{id:a.id,values:r?map(r):null});
}
