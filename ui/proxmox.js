// Macchine e container di Proxmox. Avvio e arresto chiedono sempre conferma.
const Pve=(()=>{
 const el=$('#pve');let pick=null,v=null,err='',seen=false,t=null,busy={},load_=false;
 const is=d=>d.proto==='ssh'&&!(d.locked||d.icon==='sw')&&(!!d.pve||/:8006\b/.test(d.web||'')),list=()=>devices.filter(is);
 const nav=()=>{$('#b-pve').hidden=!list().length};
 const up=s=>s>=172800?Math.floor(s/86400)+' giorni':s>=3600?Math.floor(s/3600)+' ore':Math.floor(s/60)+' min';
 const bar=(n,p,x)=>`<div class="pb"><span>${n}</span><div class="bar ${p>=90?'hot':''}"><u style="width:${Math.min(100,p).toFixed(0)}%"></u></div><span>${x}</span></div>`;
 const ST={running:['ok','Attiva'],stopped:['unk','Spenta'],paused:['warn','In pausa'],suspended:['warn','Sospesa']};
 function guest(g){const on=g.status==='running',s=ST[g.status]||['warn',g.status],b=busy[g.id];
  return`<article class="pg ${on?'':'off'}"><header><b class="sd ${s[0]}" aria-hidden="true"></b><strong>${esc(g.name||'senza nome')}</strong><span>${g.id}, ${g.kind==='lxc'?'container':'macchina virtuale'}</span></header><p>${b||s[1]}${on&&g.up&&!b?` da ${up(g.up)}`:''}${g.here?'':`, sul nodo ${esc(g.node)}`}${g.tags?`, ${esc(g.tags.replace(/;/g,', '))}`:''}</p>
   ${on?bar('CPU',g.cpu*100,(g.cpu*100).toFixed(0)+'%')+bar('Memoria',g.mem_max?g.mem/g.mem_max*100:0,bytes(g.mem))+(g.disk?bar('Disco',g.disk/g.disk_max*100,bytes(g.disk_max-g.disk)+' liberi'):''):''}
   ${g.here?`<div class="sbar">${on?`<button data-m="con" data-id="${g.id}">Console</button><button data-m="shutdown" data-id="${g.id}" ${b?'disabled':''}>Spegni</button><button data-m="reboot" data-id="${g.id}" ${b?'disabled':''}>Riavvia</button><button data-m="stop" data-id="${g.id}" ${b?'disabled':''}>Forza</button>`:`<button data-m="start" data-id="${g.id}" ${b?'disabled':''}>Avvia</button>`}</div>`:''}</article>`}
 function draw(){if(!seen)return;const L=list(),d=dev(pick),G=(v?.guests||[]).filter(g=>!g.template),n=G.filter(g=>g.status==='running').length;
  el.innerHTML=`<div class="qh">${L.length>1?L.map(x=>`<button data-h="${esc(x.id)}" aria-pressed="${x.id===pick}">${esc(x.name||x.host)}</button>`).join(''):''}<button data-m="re" ${load_?'disabled':''}>${load_?'Lettura...':'Aggiorna'}</button>${d?'<button data-m="web">Pannello di Proxmox</button>':''}${v?`<span>${esc(v.version)}: ${n} ${n===1?'attiva':'attive'} su ${G.length}</span>`:''}</div>
   ${err?`<div class="win"><div class="empty"><p class="err">${esc(err)}</p><p>Premi Aggiorna per riprovare.</p></div></div>`:!v?'<div class="win"><div class="empty"><p>Lettura delle macchine...</p></div></div>':`<div class="pgs"><div class="win"><header class="title"><h2>Macchine e container</h2></header><div class="pgg">${G.map(guest).join('')||'<p>Nessuna macchina.</p>'}</div></div>
   <div class="win pns"><header class="title"><h2>${v.nodes.length>1?'Nodi':'Server'}</h2></header><div class="in">${v.nodes.map(([n,o,c,m,x])=>`<div><b>${esc(n)}</b>${o?bar('CPU',c*100,(c*100).toFixed(0)+'%')+bar('Memoria',m/x*100,`${bytes(m)} su ${bytes(x)}`):'<p>Non raggiungibile</p>'}</div>`).join('')}${v.stores.length?`<h3>Spazio</h3>${v.stores.map(([n,o,u,x])=>bar(esc(n)+(v.nodes.length>1?', '+esc(o):''),u/x*100,bytes(x-u)+' liberi')).join('')}`:''}</div></div></div>`}`}
 async function load(){if(load_||!pick)return;const id=pick;load_=true;if(!v)draw();try{const r=await Api.call('pve_view',{device:id});if(id===pick){v=r;err=''}}catch(e){if(id===pick){err=String(e);v=null;clearInterval(t);t=null}}load_=false;
  // Non si ridisegna sotto le dita di chi sta usando la tastiera
  const f=document.activeElement,k=f&&el.contains(f)?[f.dataset.m,f.dataset.id]:null;draw();if(k)el.querySelector(`[data-m="${k[0]}"]${k[1]?`[data-id="${k[1]}"]`:''}`)?.focus({preventScroll:true})}
 const loop=()=>{clearInterval(t);t=seen?setInterval(load,10000):null};
 const host=d=>/^https?:/.test(d.web||'')&&/:8006/.test(d.web)?d.web.replace(/\/+$/,''):`https://${d.host}:8006`;
 const web=u=>Api.demo?status('Nel programma si apre '+u):Api.call('open_web',{url:u}).catch(fail);
 const ASK={start:['Avvia','Avviare'],shutdown:['Spegni','Spegnere'],reboot:['Riavvia','Riavviare'],stop:['Forza spegnimento','Spegnere di colpo']},DO={start:'Avvio in corso...',shutdown:'Spegnimento in corso...',reboot:'Riavvio in corso...',stop:'Arresto forzato...'};
 async function act(g,a){const d=dev(pick);if(!await sure(ASK[a][0],`${ASK[a][1]} ${g.name} (${g.id}) su ${d.name||d.host}?${a==='shutdown'||a==='reboot'?'\nChi la sta usando verrà scollegato.':a==='stop'?'\nÈ come togliere la corrente: si possono perdere dati. Usalo solo se Spegni non funziona.':''}`,ASK[a][0]))return;
  busy[g.id]=DO[a];draw();try{await Api.call('pve_act',{device:d.id,id:g.id,name:g.name,act:a});status(`${g.name}: fatto`)}catch(e){fail(e);await say('Non riuscito',String(e))}delete busy[g.id];load()}
 el.onclick=e=>{const b=e.target.closest('button');if(!b||b.disabled)return;const m=b.dataset.m,g=v?.guests.find(g=>g.id===+b.dataset.id),d=dev(pick);
  if(b.dataset.h){pick=b.dataset.h;v=null;err='';load();loop()}else if(m==='re'){err='';load();loop()}else if(m==='web')web(host(d));
  else if(m==='con'){if(g.kind==='lxc')Term.open(d,`exec ${d.user.trim()==='root'?'':'sudo '}pct enter ${g.id}\r`,g.name);else web(`${host(d)}/?console=kvm&novnc=1&vmid=${g.id}&vmname=${encodeURIComponent(g.name)}&node=${encodeURIComponent(g.node)}`)}
  else if(g&&ASK[m])act(g,m)};
 return{is,nav,open:id=>{pick=id;v=null;err='';App.go('pve')},view:x=>{const was=seen;seen=x;if(!x){if(was){clearInterval(t);t=null;Api.call('pve_leave').catch(()=>{})}return}if(!dev(pick)||!is(dev(pick))){pick=list()[0]?.id||null;v=null}status('Macchine e container','');if(!err)load();draw();loop()}}})();
