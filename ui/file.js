// File: due pannelli, ognuno su questo computer o su un apparecchio.
const Files=(()=>{
 const P=[0,1].map(()=>({src:'',path:'',parent:null,L:[],sel:new Set(),cur:0,err:null,busy:false,seq:0,ready:false}));let act=0,drag=null;
 const D=p=>{if(!p.src)return null;const s=p.src.startsWith('smb:'),d=dev(s?p.src.slice(4):p.src);return d?{...d,via:s?'smb':''}:null},label=p=>p.src?(D(p)?.name||D(p)?.host||'')+(p.src.startsWith('smb:')?' (condivisioni)':''):'Questo computer';
 const sources=()=>devices.flatMap(d=>[...(d.proto==='ssh'?[[d.id,d.name||d.host]]:[]),...(d.smb||d.proto==='smb'?[['smb:'+d.id,(d.name||d.host)+' (condivisioni)']]:[])]);
 const ficon=f=>f.name==='..'?'up':f.dir?'dir':/\.(png|jpe?g|gif|webp|bmp)$/i.test(f.name)?'img':/\.(exe|bin|sh|bat|cmd|img|iso)$/i.test(f.name)?'exe':'txt';
 const rows=p=>[...(p.parent!=null?[{name:'..',dir:true}]:[]),...p.L];
 async function load(k,path,focusName){const p=P[k],seq=++p.seq;p.busy=true;p.err=null;p.ready=true;draw(k);
  try{const r=await Api.call('fs_list',{device:D(p),path});if(seq!==p.seq)return;const back=focusName;Object.assign(p,{path:r.path,parent:r.parent,L:r.entries,sel:new Set(),busy:false,cur:0});if(p.src&&!path)p.home=r.path;
   if(back){const i=rows(p).findIndex(f=>f.name===back);if(i>=0)p.cur=i}if(!p.src)store.set('dir'+k,r.path);status(p.src?`${p.src.startsWith('smb:')?'SMB':'SFTP'}, collegato a ${label(p)}`:r.path)}
  catch(e){if(seq!==p.seq)return;p.busy=false;p.failed=path;
   // Una cartella non accessibile non deve far perdere quella aperta
   if(!p.path)p.err=String(e);status(String(e))}
  draw(k);if(k===act&&!document.querySelector('dialog[open]'))$('#p'+k+' .list')?.focus({preventScroll:true});$('#p'+k+' .cur')?.scrollIntoView({block:'nearest'})}
 function draw(k){const p=P[k],el=$('#p'+k),R=rows(p),keep=el.querySelector('.list')?.scrollTop;
  el.classList.toggle('off',k!==act);
  el.innerHTML=`<header class="title"><h2>${esc(label(p))}</h2></header><div class="drives"><select aria-label="Origine del pannello"><option value="">Questo computer</option>${sources().map(([v,n])=>`<option value="${esc(v)}" ${v===p.src?'selected':''}>${esc(n)}</option>`).join('')}</select>${p.src?`<button type="button" data-home><i>${icon('home')}</i>Inizio</button><button type="button" data-off>Scollega</button>`:(info.drives||[]).map(d=>`<button type="button" data-dr="${esc(d)}" aria-pressed="${p.path.toUpperCase().startsWith(d.toUpperCase())}"><i>${icon('disk')}</i>${esc(d.replace('\\',''))}</button>`).join('')}</div><div class="path"><input value="${esc(p.path)}" aria-label="Percorso" spellcheck="false"></div>
  <div class="list" tabindex="0" role="listbox" aria-multiselectable="true" aria-label="${esc(label(p))}">${p.err?`<div class="msg">${esc(p.err)}\n<button type="button" data-retry>Riprova</button></div>`:p.busy&&!R.length?'<div class="msg">Attendi...</div>':`<div class="row head"><span></span><span>Nome</span><span>Dimens.</span><span>Data</span><span>${p.src&&!p.src.startsWith('smb:')?'Permessi':'Attributi'}</span></div>`+R.map((f,i)=>`<div class="row ${p.sel.has(f.name)?'sel':''} ${i===p.cur?'cur':''}" role="option" aria-selected="${p.sel.has(f.name)}" data-i="${i}" draggable="${f.name!=='..'}"><i>${icon(ficon(f))}</i><span>${esc(f.name)}${f.link?' →':''}</span><span>${f.dir?'':bytes(f.size)}</span><span>${date(f.time).slice(0,8)}</span><span>${esc(f.mode||'')}</span></div>`).join('')}</div>
  <div class="foot">${p.sel.size?`${p.sel.size} scelti, ${bytes(p.L.filter(f=>p.sel.has(f.name)).reduce((a,f)=>a+f.size,0))}`:`${p.L.length} elementi, ${bytes(p.L.reduce((a,f)=>a+f.size,0))}`}</div>`;
  const l=el.querySelector('.list');if(keep)l.scrollTop=keep;
  el.onpointerdown=()=>{if(act!==k){act=k;[0,1].forEach(i=>$('#p'+i).classList.toggle('off',i!==k))}};
  el.querySelector('select').onchange=e=>source(k,e.target.value);
  el.querySelectorAll('[data-dr]').forEach(b=>b.onclick=()=>load(k,b.dataset.dr));
  const on=(s,f)=>{const b=el.querySelector(s);if(b)b.onclick=f};on('[data-home]',()=>load(k,''));on('[data-retry]',()=>load(k,p.failed));
  on('[data-off]',()=>{Api.call('fs_close',{id:p.src.replace(/^smb:/,'')});for(const j of[0,1])if(P[j].src===p.src&&j!==k)source(j,'');source(k,'')});
  el.querySelector('.path input').onkeydown=e=>{e.stopPropagation();if(e.key==='Enter')load(k,e.target.value.trim());if(e.key==='Escape'){e.target.value=p.path;l.focus()}};
  l.onclick=e=>{const r=e.target.closest('[data-i]');if(!r)return;const i=+r.dataset.i,n=R[i].name;
   if(e.shiftKey){p.sel.clear();for(let j=Math.min(i,p.cur);j<=Math.max(i,p.cur);j++)if(R[j].name!=='..')p.sel.add(R[j].name);marks(k,true)}
   else{if(!e.ctrlKey)p.sel.clear();if(n!=='..')p.sel.has(n)?p.sel.delete(n):p.sel.add(n);p.cur=i;marks(k,true)}};
  l.ondblclick=e=>{const r=e.target.closest('[data-i]');if(r){p.cur=+r.dataset.i;enter(k)}};
  l.onkeydown=e=>key(e,k);
  l.ondragstart=e=>{const r=e.target.closest('[data-i]');if(!r)return;const n=R[+r.dataset.i].name;if(!p.sel.has(n)){p.sel=new Set([n]);marks(k)}drag=k;e.dataTransfer.setData('text/plain',n);e.dataTransfer.effectAllowed='copyMove'};
  el.ondragover=e=>{if(drag!=null&&drag!==k){e.preventDefault();e.dataTransfer.dropEffect=e.shiftKey?'move':'copy';el.classList.add('drop')}};
  el.ondragleave=e=>{if(!el.contains(e.relatedTarget))el.classList.remove('drop')};
  el.ondrop=e=>{e.preventDefault();el.classList.remove('drop');if(drag!=null&&drag!==k){act=drag;copy(e.shiftKey)}drag=null}}
 function marks(k,foot){const p=P[k],el=$('#p'+k),R=rows(p);el.querySelectorAll('[data-i]').forEach(r=>{const i=+r.dataset.i,s=p.sel.has(R[i].name);r.classList.toggle('sel',s);r.classList.toggle('cur',i===p.cur);r.setAttribute('aria-selected',s)});
  if(foot)el.querySelector('.foot').textContent=p.sel.size?`${p.sel.size} scelti, ${bytes(p.L.filter(f=>p.sel.has(f.name)).reduce((a,f)=>a+f.size,0))}`:`${p.L.length} elementi, ${bytes(p.L.reduce((a,f)=>a+f.size,0))}`;
  el.querySelector('.cur')?.scrollIntoView({block:'nearest'})}
 function key(e,k){const p=P[k],R=rows(p),K=e.key,page=Math.max(1,Math.floor($('#p'+k+' .list').clientHeight/27)-1);let to=null;
  if(K==='ArrowDown')to=p.cur+1;else if(K==='ArrowUp')to=p.cur-1;else if(K==='PageDown')to=p.cur+page;else if(K==='PageUp')to=p.cur-page;else if(K==='Home')to=0;else if(K==='End')to=R.length-1;
  if(to!=null){e.preventDefault();const old=p.cur;p.cur=Math.max(0,Math.min(R.length-1,to));if(e.shiftKey)for(let j=Math.min(old,p.cur);j<=Math.max(old,p.cur);j++)if(R[j]&&R[j].name!=='..')p.sel.add(R[j].name);return marks(k,true)}
  if(K==='Enter'){e.preventDefault();return enter(k)}if(K==='Backspace'){e.preventDefault();return up(k)}
  if(K===' '||K==='Insert'){e.preventDefault();const n=R[p.cur]?.name;if(n&&n!=='..')p.sel.has(n)?p.sel.delete(n):p.sel.add(n);if(K==='Insert')p.cur=Math.min(R.length-1,p.cur+1);return marks(k,true)}
  if(K==='Tab'&&!e.shiftKey){e.preventDefault();act=1-k;[0,1].forEach(i=>$('#p'+i).classList.toggle('off',i!==act));return $('#p'+act+' .list').focus()}
  if(e.ctrlKey&&K.toLowerCase()==='a'){e.preventDefault();p.sel=new Set(p.L.map(f=>f.name));return marks(k,true)}
  if(e.ctrlKey&&K.toLowerCase()==='r'){e.preventDefault();return load(k,p.path)}
  if(K==='Delete'){e.preventDefault();return del()}
  if(K.length===1&&!e.ctrlKey&&!e.altKey){const i=R.findIndex((f,j)=>j>p.cur&&f.name.toLowerCase().startsWith(K.toLowerCase())),j=i<0?R.findIndex(f=>f.name.toLowerCase().startsWith(K.toLowerCase())):i;if(j>=0){p.cur=j;marks(k)}}}
 const base=s=>s.replace(/[\\/]+$/,'').split(/[\\/]/).pop();
 const up=k=>{const p=P[k];if(p.parent!=null)load(k,p.parent,base(p.path))};
 const joinp=(p,n)=>p.src?p.path.replace(/\/$/,'')+'/'+n:p.path.replace(/[\\/]$/,'')+(p.path.includes('\\')||/^[A-Z]:/i.test(p.path)?'\\':'/')+n;
 function enter(k){const p=P[k],f=rows(p)[p.cur];if(!f)return;if(f.name==='..')return up(k);f.dir?load(k,joinp(p,f.name)):view()}
 const chosen=()=>{const p=P[act];if(p.sel.size)return[...p.sel];const f=rows(p)[p.cur];return f&&f.name!=='..'?[f.name]:[]};
 const one=()=>{const c=chosen();if(c.length!==1){status('Scegli un solo elemento.');return null}return c[0]};
 const args=()=>({device:D(P[act]),dir:P[act].path});
 async function view(){const n=one();if(!n)return;if(P[act].L.find(f=>f.name===n)?.dir)return enter(act);try{const[t,cut]=await Api.call('fs_peek',{...args(),name:n});await Dlg.open({title:n,w:900,html:`<pre tabindex="0">${esc(t)}</pre>${cut?'<p>Sono mostrati solo i primi 256 KB.</p>':''}`,buttons:[['ok','Chiudi']]})}catch(e){fail(e)}back()}
 function edit(){const n=one();if(!n)return;if(P[act].L.find(f=>f.name===n)?.dir)return enter(act);const k=act;Editor.open({...args(),name:n,where:label(P[k])},()=>load(k,P[k].path,n))}
 async function copy(mv){const a=P[act],b=P[1-act],names=chosen();if(!names.length)return status('Scegli almeno un elemento.');if(!b.path)return status('Nell\'altro pannello non è aperta nessuna cartella.');
  if(mv&&!await sure('Sposta',`Spostare ${names.length===1?names[0]:names.length+' elementi'} in ${label(b)}, ${b.path}?`,'Sposta'))return back();
  try{await Api.call('copy',{from:D(a),dir:a.path,names,to:D(b),toDir:b.path,dest:`${label(b)} ${b.path}`,mv:!!mv})}catch(e){fail(e)}back()}
 async function mk(){const k=act,n=await input('Nuova cartella','Nome');if(n)try{await Api.call('fs_mkdir',{...args(),name:n});await load(k,P[k].path,n)}catch(e){fail(e)}back()}
 async function ren(){const k=act,f=one();if(!f)return;const n=await input('Rinomina','Nuovo nome',f);if(n&&n!==f)try{await Api.call('fs_rename',{...args(),from:f,to:n});await load(k,P[k].path,n)}catch(e){fail(e)}back()}
 async function mode(){const k=act,p=P[k];if(!p.src||p.src.startsWith('smb:'))return status('I permessi si cambiano solo sugli apparecchi collegati con SSH.');const n=one();if(!n)return;const m=p.L.find(f=>f.name===n).mode.padEnd(9,'-');
  const r=await Dlg.open({title:'Permessi di '+n,w:400,html:['Proprietario','Gruppo','Altri'].map((g,i)=>`<div class="f"><label>${g}</label><div class="row2">${['Lettura','Scrittura','Esecuzione'].map((t,j)=>`<label class="chk"><input type="checkbox" name="b${i*3+j}" ${m[i*3+j]!=='-'?'checked':''}>${t}</label>`).join('')}</div></div>`).join(''),buttons:[['ok','Applica'],['','Annulla']]});
  if(r)try{let v=0;for(let i=0;i<9;i++)if(r['b'+i])v|=0o400>>i;await Api.call('fs_chmod',{...args(),name:n,mode:v});await load(k,p.path,n)}catch(e){fail(e)}back()}
 async function del(){const k=act,p=P[k],names=chosen();if(!names.length)return status('Scegli almeno un elemento.');const w=names.length===1?names[0]:names.length+' elementi';
  if(await sure('Elimina',p.src?`Eliminare ${w} da ${label(p)}?\nSull'apparecchio non c'è un cestino: non si può annullare.`:`Spostare ${w} nel Cestino?`,'Elimina'))try{status('Eliminazione in corso...');await Api.call('fs_delete',{...args(),names});await load(k,p.path);status(w+(names.length===1?' eliminato':' eliminati'))}catch(e){await load(k,p.path);fail(e)}back()}
 const back=()=>setTimeout(()=>$('#p'+act+' .list')?.focus({preventScroll:true}),20);
 const J=new Map();
 function onJob(j){let e=J.get(j.id);if(!e){$('#jobs .none')?.remove();e=document.createElement('div');e.className='job';e.innerHTML='<span></span><div class="bar"><u style="width:0"></u></div><b></b><button type="button">Ferma</button>';$('#jobs').prepend(e);J.set(j.id,e);e.lastChild.onclick=()=>{if(e.over){e.remove();J.delete(j.id)}else Api.call('job_cancel',{id:j.id})}}
  if(j.title){e.name=`${j.title} → ${j.dest}`;e.firstChild.textContent=e.name;e.firstChild.title=e.name}
  const pc=j.total?Math.min(100,j.done/j.total*100):j.state==='done'?100:0,b=e.querySelector('b');if(j.total||j.state==='done')e.querySelector('u').style.width=pc+'%';
  b.className=j.state==='error'?'bad':'';b.textContent=j.state==='wait'?'In attesa':j.state==='run'?`${Math.floor(pc)}%, ${bytes(j.speed)}/s`:j.state==='error'?'Non riuscito':j.text;
  if(['done','error','stopped'].includes(j.state)){e.over=true;e.lastChild.textContent='Togli';if(j.state==='error'){e.firstChild.textContent=j.text;e.firstChild.title=e.name+': '+j.text;status(j.text)}else status(`${e.name}: ${j.text.toLowerCase()}`);if(j.report?.length)Dlg.open({title:'Da vedere',w:640,html:`<p>${esc(e.name)}: ${esc(j.text)}. Questi elementi non sono stati toccati, o solo in parte:</p><pre tabindex="0">${esc(j.report.join('\n'))}</pre>`,buttons:[['ok','Chiudi']]});
   for(const k of[0,1])if(P[k].path&&!P[k].err){const c=rows(P[k])[P[k].cur]?.name;load(k,P[k].path,c)}}}
 function source(k,id){const p=P[k];Object.assign(p,{src:id,path:'',L:[],parent:null,sel:new Set(),cur:0});act=k;load(k,id?'':store.get('dir'+k,''))}
 const FK=[['F2 Rinomina',ren],['F3 Vedi',view],['F4 Modifica',edit],['F5 Copia',()=>copy()],['F6 Sposta',()=>copy(1)],['F7 Cartella',mk],['F8 Elimina',del],['F9 Terminale',()=>{const d=D(P[act])||D(P[1-act]);d?Term.open(d):status('Apri prima un apparecchio in uno dei pannelli.')}],['F10 Permessi',mode],['F11 Sincronizza',()=>Sync.open()]];
 $('#fkeys').innerHTML=FK.map(f=>`<button type="button">${f[0]}</button>`).join('');$$('#fkeys button').forEach((b,i)=>b.onclick=FK[i][1]);
 addEventListener('keydown',e=>{if(!(document.body.dataset.view==='file'||($('#p1').parentElement.id==='d-file'&&$('#p1').contains(e.target)))||document.querySelector('dialog[open]'))return;const f=FK.find(f=>f[0].startsWith(e.key+' '));if(f){e.preventDefault();f[1]()}});
 return{sources:()=>[['','Questo computer'],...sources()],panes:()=>P.map(p=>({src:p.src,path:p.path})),reload:()=>[0,1].forEach(k=>P[k].path&&load(k,P[k].path)),show:()=>{for(const k of[0,1])if(!P[k].ready)load(k,P[k].src?'':store.get('dir'+k,''));back()},openDevice:id=>{App.go('file');if(P[1].src!==id||P[1].err)source(1,id)},onJob,
  // Pannello accanto al terminale
  dock:id=>{act=1;if(P[1].src!==id||P[1].err)source(1,id)},pane:()=>({src:P[1].src,path:P[1].path}),
  follow:async(id,dir)=>{const p=P[1];if(p.src!==id||p.busy||!p.path)return;const to=dir==='~'?p.home:dir.startsWith('~/')?p.home?.replace(/\/$/,'')+dir.slice(1):dir;if(to&&to!==p.path){const a=act;act=0;await load(1,to);act=a}},
  act:n=>{act=1;const f=FK.find(f=>f[0]===n);f&&f[1]()},
  download:async()=>{act=1;if(!P[0].path)await load(0,'');act=1;copy()},
  upload:async()=>{const f=await Api.pickFile('Scegli il file da caricare').catch(fail);if(!f||!P[1].path)return;const i=Math.max(f.lastIndexOf('\\'),f.lastIndexOf('/'));Api.call('copy',{from:null,dir:f.slice(0,i+1),names:[f.slice(i+1)],to:D(P[1]),toDir:P[1].path,dest:label(P[1])+' '+P[1].path,mv:false}).catch(fail)},
  devices:()=>[0,1].forEach(k=>{if(P[k].src&&!D(P[k]))source(k,'');else if(P[k].ready)draw(k)})};
})();
