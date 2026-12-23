// Quadro di controllo: spie, lancette e avvisi.
const Quadro=(()=>{
 const el=$('#quadro'),S=new Map(),bad=new Map(),alerts=[];let seen=false,t=null,alarm=store.get('alarm',true);
 const list=()=>devices.filter(d=>d.watch);
 const gauge=(n,v,max,unit,warn)=>{const f=v==null?0:Math.max(0,Math.min(1,v/max)),a=-60+f*120,P=(r,g)=>[60+r*Math.sin(g*Math.PI/180),62-r*Math.cos(g*Math.PI/180)].map(x=>x.toFixed(1)).join(' ');const w=-60+warn/max*120;
  return`<figure class="${v==null?'na':v>=warn?'hot':''}"><svg viewBox="0 0 120 74" role="img" aria-label="${n}: ${v==null?'non disponibile':Math.round(v)+unit}"><rect x="1" y="1" width="118" height="72" rx="4" class="gb"/><path d="M${P(44,-60)}A44 44 0 0 1 ${P(44,60)}" class="ga"/><path d="M${P(44,w)}A44 44 0 0 1 ${P(44,60)}" class="gr"/>${[0,1,2,3,4,5,6,7,8].map(i=>`<path d="M${P(i%2?41:38,-60+i*15)}L${P(47,-60+i*15)}" class="gt"/>`).join('')}<g class="gn" style="transform:rotate(${a}deg)"><path d="M60 62V22"/></g><circle cx="60" cy="62" r="5"/></svg><figcaption>${n}<b>${v==null?'n.d.':Math.round(v)+unit}</b></figcaption></figure>`};
 const up=s=>{const d=Math.floor(s/86400),h=Math.floor(s/3600)%24;return d?`${d} g ${h} h`:h?`${h} h ${Math.floor(s/60)%60} min`:`${Math.floor(s/60)} min`};
 function panel(d){const p=S.get(d.id),st=!p?'wait':bad.get(d.id)>=2||(!p.up&&bad.get(d.id))?'off':p.up?'on':'off';
  return`<div class="win qp"><header class="title"><h2>${esc(d.name||d.host)}</h2></header><div class="qb"><div class="ql"><i class="lamp ${st}"></i><span>${!p?'Controllo...':p.up?`Acceso, risponde in ${p.ms} ms`:'Non risponde'}</span>${p?.uptime?`<span class="r">da ${up(p.uptime)}</span>`:''}</div>
   ${p?.up&&p.load!=null?`<div class="gs">${gauge('Carico',p.cores?p.load/p.cores*100:null,150,'%',100)}${gauge('Memoria',p.mem,100,'%',88)}${gauge('Temperatura',p.temp,100,'°',75)}</div>${p.disks.map(k=>{const v=k.used/k.total*100;return`<div class="dk1 ${v>=90?'hot':''}"><span title="${esc(k.name)}">${esc(k.name)}</span><div class="bar"><u style="width:${v.toFixed(0)}%"></u></div><span>${bytes(k.total-k.used)} liberi</span></div>`}).join('')}`:''}${p?.note?`<p>${esc(p.note)}</p>`:''}
   <div class="qa">${d.proto==='web'||d.proto==='smb'?'':`<button data-q="t" data-id="${esc(d.id)}">Terminale</button>`}${d.proto==='ssh'?`<button data-q="f" data-id="${esc(d.id)}">File</button>`:''}${d.web?`<button data-q="w" data-id="${esc(d.id)}">Pannello web</button>`:''}</div></div></div>`}
 function draw(){if(document.body.dataset.view!=='quadro')return;const L=list();
  el.innerHTML=`<div class="qh"><button id="q-pick">Scegli apparecchi</button><label class="chk"><input type="checkbox" id="q-al" ${alarm?'checked':''}>Avvisami se qualcosa si spegne</label></div>${alerts.length?`<div class="win qal"><header class="title"><h2>Avvisi</h2></header><div>${alerts.slice(0,6).map(a=>`<p class="${a.ok?'':'err'}">${a.t} ${esc(a.x)}</p>`).join('')}<button id="q-clr">Segna come letti</button></div></div>`:''}<div class="qg">${L.map(panel).join('')||'<div class="win"><div class="empty"><p><b>Il quadro è vuoto.</b></p><p>Premi <b>Scegli apparecchi</b> e indica quali tenere d\'occhio.</p></div></div>'}</div>`;
  $('#q-pick').onclick=pick;$('#q-al').onchange=e=>{alarm=e.target.checked;store.set('alarm',alarm);plan()};const c=$('#q-clr');if(c)c.onclick=()=>{alerts.length=0;badge();draw()}}
 el.onclick=e=>{const b=e.target.closest('[data-q]');if(!b)return;const d=dev(b.dataset.id);if(b.dataset.q==='t')Term.open(d);else if(b.dataset.q==='f')Files.openDevice(d.id);else Api.demo?status('Nel programma si apre '+d.web):Api.call('open_web',{url:d.web}).catch(fail)};
 const badge=()=>$('#b-qua').classList.toggle('alert',alerts.some(a=>!a.ok));
 const note=(x,ok)=>{alerts.unshift({t:new Date().toLocaleTimeString('it-IT',{hour:'2-digit',minute:'2-digit'}),x,ok});alerts.length=Math.min(alerts.length,30);if(!ok)Sfx.alarm();status(x);badge()};
 let busy=false;
 async function tick(){if(busy)return;busy=true;try{await Promise.all(list().map(async d=>{const p=await Api.call('probe',{device:d}).catch(()=>null);if(!p)return;const had=S.has(d.id),n=bad.get(d.id)||0,name=d.name||d.host;S.set(d.id,p);
   // Due controlli mancati di fila, per non gridare per un singolo pacchetto perso
   if(p.up){if(n>=2&&alarm)note(name+' risponde di nuovo',true);bad.set(d.id,0)}else{bad.set(d.id,n+1);if(n+1===2&&had&&alarm)note(name+' non risponde più',false)}
   if(!seen||document.body.dataset.view==='quadro')draw()}))}finally{busy=false}draw()}
 // Sezione aperta: ogni 15 secondi. Chiusa: ogni minuto, solo se servono gli avvisi.
 function plan(){clearInterval(t);t=null;const L=list().length;if(!L)return;if(seen)t=setInterval(tick,15000);else if(alarm)t=setInterval(tick,60000);else Api.call('probe_stop')}
 async function pick(){const C=devices.filter(d=>d.proto!=='serial');if(!C.length)return say('Quadro','Lo schedario è vuoto: aggiungi prima gli apparecchi dalla sezione Rete.');
  const r=await Dlg.open({title:'Apparecchi nel quadro',html:C.map((d,i)=>`<label class="chk"><input type="checkbox" name="w${i}" ${d.watch?'checked':''}>${esc(d.name||d.host)}</label>`).join('')+'<p>Di quelli con SSH si vedono anche carico, memoria, temperatura e dischi. Serve aver ricordato la password, o usare una chiave.</p>',buttons:[['ok','Salva'],['','Annulla']]});if(!r)return;
  for(const[i,d]of C.entries())if(!!d.watch!==r['w'+i])try{devices=await Api.call('book_put',{device:{...d,watch:r['w'+i]}})}catch(e){fail(e)}refresh()}
 function refresh(){plan();draw();if(seen||alarm)tick()}
 return{refresh,view:v=>{seen=v;if(v){status(list().length===1?'1 apparecchio nel quadro':`${list().length} apparecchi nel quadro`,'Aggiornato ogni 15 secondi');draw();tick()}plan()},start:()=>{plan();if(alarm)setTimeout(tick,4000)}}})();
