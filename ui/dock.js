// Pannello accanto al terminale: file, comandi pronti, assistente.
const Dock=(()=>{
 let on=store.get('dock',null);const el=$('#dock'),p1=$('#p1'),home=p1.parentElement;
 const T={file:'File',cmd:'Comandi pronti',ia:'Assistente'};
 // Il pannello destro dei file si sposta qui e torna al suo posto nella sezione File
 const back=()=>{if(p1.parentElement!==home)home.append(p1)};
 function draw(){back();$$('[data-dock]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.dock===on));el.hidden=!on;$('#terminale').classList.toggle('docked',!!on);if(!on){el.innerHTML='';return Term.refit()}
  const t=Term.current(),d=t&&(dev(t.d.id)||t.d);el.innerHTML=`<div class="win"><header class="title"><h2>${T[on]}</h2></header><div id="d-${on}" class="dk"></div></div>`;const b=el.querySelector('.dk');
  if(on==='ia')Ia.mount(b);
  else if(on==='cmd'){b.innerHTML=`<div class="in">${!d?'<p>Apri prima una sessione.</p>':d.commands?.length?d.commands.map((c,i)=>`<button data-c="${i}" title="${esc(c.text)}">${esc(c.name)}</button>`).join(''):'<p>Nessun comando per questo apparecchio.</p>'}${d&&dev(d.id)?'<button data-ed>Modifica elenco</button>':t.guest?'':d?'<p>Aggiungi l\'apparecchio allo schedario per salvare i suoi comandi.</p>':''}</div>`;
   b.querySelectorAll('[data-c]').forEach(x=>x.onclick=()=>Cmds.run(d,d.commands[+x.dataset.c]));const e=b.querySelector('[data-ed]');if(e)e.onclick=()=>Cmds.edit(d)}
  else if(!d||d.proto!=='ssh'||!dev(d.id)){b.innerHTML=`<div class="in"><p>${!d?'Apri prima una sessione SSH.':d.proto!=='ssh'?'I file accanto al terminale funzionano con SSH.':t.guest?'Qui sei dentro una macchina ospite: i suoi file non sono raggiungibili da qui.':'Aggiungi l\'apparecchio allo schedario per vedere qui i suoi file.'}</p></div>`}
  else{b.append(p1);b.insertAdjacentHTML('beforeend','<div class="dkb"><button data-x="F4 Modifica">Modifica</button><button data-x="dl">Scarica</button><button data-x="up">Carica</button><button data-x="F8 Elimina">Elimina</button><button data-x="cd">Vai qui nel terminale</button></div>');
   b.querySelector('.dkb').onclick=e=>{const x=e.target.dataset.x;if(!x)return;if(x==='dl')Files.download();else if(x==='up')Files.upload();else if(x==='cd'){const p=Files.pane().path;if(p)Term.put(`cd '${p.replace(/[\x00-\x1f]/g,'').replace(/'/g,"'\\''")}'`)}else Files.act(x)};
   if(t.open)Files.dock(d.id)}
  Term.refit()}
 $$('[data-dock]').forEach(b=>b.onclick=()=>{on=on===b.dataset.dock?null:b.dataset.dock;store.set('dock',on);Sfx.switch();draw();cwd()});
 let key='';const session=f=>{if(document.body.dataset.view!=='terminale'&&!f)return;const t=Term.current(),k=on+'|'+(t?t.d.id+t.open+JSON.stringify(dev(t.d.id)?.commands||[]):'');if(k===key&&!f&&p1.parentElement!==home)return;if(k===key&&!f&&on!=='file')return;key=k;draw()};
 const cwd=()=>{const t=Term.current();if(on==='file'&&t?.cwd)Files.follow(t.d.id,t.cwd)};
 return{session,cwd,home:()=>{back();key=''}}})();
