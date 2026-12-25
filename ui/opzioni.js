// Opzioni e aggiornamento del programma.
const Opt=(()=>{
 let bar=null;
 const mark=u=>{const b=$('#b-upd');b.hidden=!u;if(u){b.textContent='Aggiorna alla '+u.version;b.onclick=()=>offer(u)}};
 async function offer(u){const n=Term.active();
  const r=await Dlg.open({title:'Nuova versione',w:560,html:`<p><b>Sum Connex ${esc(u.version)}</b>, ${esc(u.date.split('-').reverse().join('/'))}, ${bytes(u.size)}\nHai la ${esc(info.version)}.</p>${u.notes?`<pre class="notes" tabindex="0">${esc(u.notes)}</pre>`:''}<p>Il programma si chiude, si aggiorna e si riapre da solo. Schedario, password e opzioni restano.${n?`\n${n===1?'La sessione aperta verrà chiusa.':`Le ${n} sessioni aperte verranno chiuse.`}`:''}</p>`,buttons:[['ok','Aggiorna ora'],['','Più tardi']]});
  if(!r)return;
  Dlg.open({id:'upd',title:'Aggiornamento',html:'<p id="u-t">Scaricamento in corso...</p><div class="bar"><u id="u-b" style="width:0"></u></div>',buttons:[['ok','Nascondi']],init:f=>bar=f});
  try{await Api.call('update_install')}catch(e){Dlg.drop('upd');bar=null;say('Aggiornamento non riuscito',String(e))}}
 async function open(){const o=await Api.call('options').catch(()=>({auto_update:true}));
  const r=await Dlg.open({title:'Opzioni',w:540,html:`<p><b>Sum Connex ${esc(info.version)}</b></p><div class="f"><label for="o-s">Aspetto</label><select id="o-s" name="skin">${Object.entries(Look.skins).map(([v,t])=>`<option value="${v}" ${v===document.body.dataset.skin?"selected":""}>${t}</option>`).join("")}</select><label for="o-m">Monitor</label><select id="o-m" name="mon">${Object.entries(Look.cases).map(([v,t])=>`<option value="${v}" ${v===Look.case?"selected":""}>${t}</option>`).join("")}</select></div><label class="chk"><input type="checkbox" name="auto" ${o.auto_update?'checked':''}>Cerca una nuova versione a ogni avvio</label><label class="chk"><input type="checkbox" name="splash" ${store.get('splash',true)?'checked':''}>Mostra il logo all'avvio</label><label class="chk"><input type="checkbox" name="snd" ${Sfx.on?'checked':''}>Suoni: tasti, collegamento, avvisi</label><label class="chk"><input type="checkbox" name="curve" ${store.get('curve',false)?'checked':''}>Schermo curvo nel terminale (più pesante per la scheda video)</label>
   <div class="f"><label for="o-k">Chiave GitHub</label><input id="o-k" name="key" type="password" autocomplete="off" placeholder="${o.token?'salvata: scrivi per cambiarla':'non serve se il repository è pubblico'}"></div>${o.token?'<label class="chk"><input type="checkbox" name="forget">Dimentica la chiave salvata</label>':''}
   <p>Lascia vuota la chiave: serve solo se il repository dovesse tornare privato.</p>`,buttons:[['ok','Salva'],['check','Salva e cerca aggiornamenti'],['ia','Assistente IA'],['','Annulla']]});
  if(!r)return;store.set('splash',r.splash);Sfx.set(r.snd);Look.curve(r.curve);if(r.mon!==Look.case)Look.mon(r.mon);if(r.skin!==document.body.dataset.skin)Look.skin(r.skin);if(r.v==='ia'){await Api.call('set_options',{autoUpdate:r.auto,token:null}).catch(fail);return Ia.setup()}
  try{await Api.call('set_options',{autoUpdate:r.auto,token:r.forget?'':r.key.trim()||null})}catch(e){return say('Opzioni',String(e))}
  if(r.v!=='check')return status('Opzioni salvate');
  status('Ricerca di una nuova versione...');
  try{const u=await Api.call('update_check');mark(u);if(u)return offer(u);status('Il programma è aggiornato');say('Aggiornamenti',`La versione ${info.version} è la più recente.`)}catch(e){status('Controllo non riuscito');say('Aggiornamenti',String(e))}}
 // A ogni avvio. Se la rete non è ancora pronta riprova, poi rinuncia senza disturbare
 async function auto(){if(!(await Api.call('options')).auto_update)return;let u;
  for(const t of [0,20,120]){await new Promise(r=>setTimeout(r,t*1e3));try{u=await Api.call('update_check');break}catch{}}
  if(u===undefined)return;mark(u);if(!u)return Term.active()||info.updated||status(`Sum Connex ${info.version} è aggiornato`);
  status(`È uscita la versione ${u.version}`);if(store.get('updVista')===u.version)return;
  // La finestra si apre da sola una volta per versione, dopo il logo e mai mentre stai lavorando: dopo resta il pulsante
  while(!$('#splash').hidden)await new Promise(r=>setTimeout(r,150));
  if(Term.active()||document.querySelector('dialog[open]')||document.activeElement?.matches('input,textarea,select'))return;
  store.set('updVista',u.version);offer(u)}
 $('#b-opt').onclick=open;
 return{auto:()=>auto().catch(()=>{}),
  onProgress:({done,total})=>{const b=bar?.querySelector('#u-b');if(b){b.style.width=Math.min(100,done/total*100)+'%';bar.querySelector('#u-t').textContent=done>=total?'Verifica e avvio dell\'installer...':`Scaricamento: ${bytes(done)} di ${bytes(total)}`}}};
})();
