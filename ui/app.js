const $=s=>document.querySelector(s),$$=s=>[...document.querySelectorAll(s)];
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
$$('[data-ic]').forEach(i=>i.innerHTML=icon(i.dataset.ic));
const status=(a,b)=>{$('#st1').textContent=a;if(b!=null)$('#st2').textContent=b};
const dev=id=>DEV.find(d=>d.id===id);

/* sezioni */
function go(v){document.body.dataset.view=v;$$('[data-go]').forEach(b=>b.setAttribute('aria-current',b.dataset.go===v));
 if(v==='terminale'){startTerm();status('Sessione '+dev(cur).n+', '+dev(cur).ip,'Terminale xterm-256color')}
 if(v==='rete')status(DEV.length+' apparecchi trovati nella rete 192.168.1.0/24','Scansione completata');
 if(v==='file'){status('SFTP su SSH-2, connesso a '+dev('nas').ip,'2 trasferimenti alla volta');$('#p'+act+' .list').focus()}}
$$('[data-go]').forEach(b=>b.onclick=()=>go(b.dataset.go));

/* rete */
let pick='nas';
function net(){
 $('#groups').innerHTML=[...new Set(DEV.map(d=>d.g))].map(g=>`<div class="win group"><header class="title"><h2>${g}</h2></header><div class="icons">${DEV.filter(d=>d.g===g).map(d=>`<button data-d="${d.id}" aria-pressed="${d.id===pick}"><b class="${d.off?'no':''}"></b><i>${icon(d.ic)}</i><span>${d.n}</span></button>`).join('')}</div></div>`).join('');
 $$('[data-d]').forEach(b=>{b.onclick=()=>{pick=b.dataset.d;$$('[data-d]').forEach(x=>x.setAttribute('aria-pressed',x===b));card()};b.ondblclick=()=>{const d=dev(b.dataset.d);d.sh?openTerm(d.id):d.fs&&go('file')}});card()}
function card(){const d=dev(pick);
 $('#card').innerHTML=`<header class="title"><h2>Scheda apparecchio</h2></header><div class="in"><div class="who"><i>${icon(d.ic)}</i><div><strong>${d.n}</strong><p>${d.k}</p></div></div><dl><dt>Indirizzo</dt><dd>${d.ip}</dd><dt>Stato</dt><dd>${d.off?'Spento':'Acceso'}</dd></dl><div>Servizi trovati</div><ul class="svc">${d.s.map(s=>{const o=s.endsWith('*'),[n,p='']=s.replace('*','').split(/ (?=\d)/);return`<li class="${o?'old':''}"><span>${n}${o?' (vecchio)':''}</span><span>${p}</span></li>`}).join('')}</ul>${d.old?'<p>Usa cifrature o protocolli superati: si abilitano solo per questo apparecchio.</p>':''}<div class="acts"><button data-a="t" ${d.sh?'':'disabled'}>Apri terminale</button><button data-a="f" ${d.fs?'':'disabled'}>Apri file</button><button data-a="w" ${d.web||d.off?'':'disabled'}>${d.off?'Accendi':'Pannello web'}</button></div></div>`;
 $('[data-a=t]').onclick=()=>openTerm(d.id);$('[data-a=f]').onclick=()=>go('file');
 $('[data-a=w]').onclick=()=>{if(d.off){d.off=0;d.k='Televisore, acceso';net();status('Pacchetto Wake on LAN inviato a '+d.n)}else status('Nel programma vero qui si apre http://'+d.ip)}}
$('#quick').onsubmit=e=>{e.preventDefault();const v=$('#addr').value,d=DEV.find(d=>v.includes(d.ip)||v.toLowerCase().includes(d.id));
 if(!d)return status('Il prototipo conosce solo gli apparecchi simulati: '+v);/^(sftp|ftp|smb|scp|s3|dav)/i.test(v)&&d.fs?go('file'):d.sh?openTerm(d.id):(pick=d.id,net(),go('rete'))};

/* terminale */
const PH={verde:['#4dff88','77,255,136'],ambra:['#ffb52e','255,170,40'],bianco:['#e6f0ff','205,222,255'],colore:['#d8e2dc','120,200,190']};
let term,fit,cur='nas',ph='verde',line='',open=['nas','switch','console'];
const buf={};
function theme(){const[c,g]=PH[ph],r=document.documentElement.style;r.setProperty('--ph',c);r.setProperty('--glow',g);
 $$('[data-ph]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.ph===ph));if(!term)return;
 const t={background:'#00000000',foreground:c,cursor:c,cursorAccent:'#000',selectionBackground:`rgba(${g},.35)`};
 if(ph!=='colore')for(const n of['black','red','green','yellow','blue','magenta','cyan','white','brightBlack','brightRed','brightGreen','brightYellow','brightBlue','brightMagenta','brightCyan','brightWhite'])t[n]=c;
 term.options.theme=t}
const led=(id,ms=90)=>{const e=$(id);e.classList.add('on');clearTimeout(e.t);e.t=setTimeout(()=>e.classList.remove('on'),ms)};
function startTerm(){if(term){fit.fit();term.focus();return}
 document.fonts.load('24px VT323').then(()=>{
 term=new Terminal({fontFamily:'VT323, monospace',fontSize:innerWidth<900?17:25,lineHeight:1,cursorBlink:true,allowTransparency:true,scrollback:2000});
 fit=new FitAddon.FitAddon();term.loadAddon(fit);term.open($('#xterm'));theme();fit.fit();term.onData(key);tapes();boot();term.focus();
 new ResizeObserver(()=>document.body.dataset.view==='terminale'&&fit.fit()).observe($('#xterm'))})}
function tapes(){$('#tapes').innerHTML=open.map(i=>`<button role="tab" data-t="${i}" aria-selected="${i===cur}">${dev(i).n}</button>`).join('');$$('[data-t]').forEach(b=>b.onclick=()=>openTerm(b.dataset.t))}
function openTerm(id){if(!open.includes(id))open.push(id);cur=id;line='';const ready=!!term;go('terminale');if(ready){tapes();boot()}}
let bt;function boot(){clearInterval(bt);term.reset();$('#l-on').classList.add('on');const L=[...(BOOT[cur]||[])];
 bt=setInterval(()=>{if(L.length){term.writeln(L.shift());led('#l-rx')}else{clearInterval(bt);term.write(PROMPT[cur])}},45)}
const CMD={
 aiuto:()=>['Comandi del prototipo: aiuto, ls, rete, uname, pulisci, esci'],help:()=>CMD.aiuto(),
 ls:()=>(FS[cur]||{'/':['config/','log/']})['/'].map(x=>x.split(' ')[0]),
 rete:()=>DEV.map(d=>d.ip.padEnd(24)+d.n.padEnd(16)+d.s.map(s=>s.replace('*','')).join(', ')),
 uname:()=>['Linux '+cur+' 6.6 (simulato)'],esci:()=>{setTimeout(()=>go('rete'),200);return['Connessione chiusa.']},exit:()=>CMD.esci()};
function key(k){led('#l-tx');if(k==='\r'){term.write('\r\n');const c=line.trim();line='';if(c==='pulisci'||c==='clear')term.reset();else if(c)(Object.hasOwn(CMD,c)?CMD[c]():[c+': comando non presente nel prototipo. Scrivi "aiuto".']).forEach(l=>term.writeln(l));led('#l-rx',160);term.write(PROMPT[cur])}
 else if(k==='\x7f'){if(line){line=line.slice(0,-1);term.write('\b \b')}}else if(k>=' '&&!k.startsWith('\x1b')){line+=k;term.write(k)}}
$$('[data-ph]').forEach(b=>b.onclick=()=>{ph=b.dataset.ph;theme();term?.focus()});
$('#lum').oninput=e=>document.documentElement.style.setProperty('--lum',e.target.value/100);
$('#scan').oninput=e=>document.documentElement.style.setProperty('--scan',e.target.value/100);

/* file */
let act=0;const P=[{fs:'locale',dir:'/',i:0},{fs:'nas',dir:'/',i:0}];
const items=p=>[...(p.dir==='/'?[]:[{n:'..',d:1}]),...FS[p.fs][p.dir].map(x=>{if(x.endsWith('/'))return{n:x.slice(0,-1),d:1,raw:x,t:'21/12/26'};const m=x.match(/^(.*) (\d+)\|(.*)$/);return{n:m[1],kb:+m[2],t:m[3],raw:x}})];
const size=k=>k==null?'':k>=1024?(k/1024).toFixed(1).replace('.',',')+' MB':k+' KB';
const ficon=f=>f.n==='..'?'up':f.d?'dir':/\.(png|jpg)$/.test(f.n)?'img':/\.(exe|bin|sh)$/.test(f.n)?'exe':'txt';
function pane(k){const p=P[k],L=items(p);p.i=Math.max(0,Math.min(p.i,L.length-1));const el=$('#p'+k),tot=L.reduce((a,f)=>a+(f.kb||0),0);
 const path=k?'sftp://admin@192.168.1.20'+p.dir:'C:\\Casa'+p.dir.replace(/\//g,'\\');
 el.classList.toggle('off',k!==act);
 el.innerHTML=`<header class="title"><h2>${k?'NAS':'Questo computer'}</h2></header><div class="drives">${(k?[['nas','NAS'],['pi','Raspberry'],['pc','PC studio']]:[['disk','C:'],['disk','D:'],['net','Rete']]).map(([c,n],i)=>`<button tabindex="-1" aria-pressed="${!i}"><i>${icon(c)}</i>${n}</button>`).join('')}</div><div class="path">${esc(path)}</div><div class="list" tabindex="0" role="listbox" aria-label="${k?'NAS':'Questo computer'}"><div class="row head"><span></span><span>Nome</span><span>Dimens.</span><span>Data</span><span>${k?'Permessi':'Attributi'}</span></div>${L.map((f,i)=>`<div class="row ${i===p.i?'sel':''}" role="option" aria-selected="${i===p.i}" data-i="${i}"><i>${icon(ficon(f))}</i><span>${esc(f.n)}</span><span>${f.d?'':size(f.kb)}</span><span>${f.t||''}</span><span>${f.n==='..'?'':k?(f.d?'rwxr-xr-x':'rw-r--r--'):(f.d?'D':'A')}</span></div>`).join('')}</div><div class="foot">${L.filter(f=>f.n!=='..').length} elementi, ${size(tot)}</div>`;
 el.querySelectorAll('.drives button').forEach((b,i)=>b.onclick=()=>i&&status(b.textContent+': unità non presente nel prototipo'));
 const l=el.querySelector('.list');
 l.onpointerdown=()=>focusP(k);
 el.querySelectorAll('[data-i]').forEach(r=>{r.onclick=()=>{p.i=+r.dataset.i;el.querySelectorAll('.row').forEach(x=>x.classList.toggle('sel',x===r))};r.ondblclick=()=>enter(k)});
 l.onkeydown=e=>{const K=e.key;if(K==='ArrowDown'||K==='ArrowUp')p.i+=K==='ArrowDown'?1:-1;else if(K==='Enter')return enter(k);else if(K==='Tab'&&!e.shiftKey){e.preventDefault();return focusP(1-k)}else return;e.preventDefault();pane(k);$('#p'+k+' .list').focus();$('#p'+k+' .sel').scrollIntoView({block:'nearest'})}}
function focusP(k){act=k;[0,1].forEach(i=>$('#p'+i).classList.toggle('off',i!==k));$('#p'+k+' .list').focus({preventScroll:true})}
function enter(k){const p=P[k],f=items(p)[p.i];if(!f.d)return status(f.n+': nel programma vero si apre nell\'editor interno');
 const to=f.n==='..'?p.dir.replace(/[^/]+\/$/,''):p.dir+f.n+'/';FS[p.fs][to]??=[];p.dir=to;p.i=0;pane(k);focusP(k)}
function job(name,dest,pct,done){const j=document.createElement('div');j.className='job';j.innerHTML='<span></span><div class="bar"><u></u></div><b></b>';j.firstChild.textContent=name+' → '+dest;$('#jobs').prepend(j);
 const set=v=>{j.querySelector('u').style.width=v+'%';j.lastChild.textContent=v>=100?'Fatto':Math.floor(v)+'%'};set(pct);
 if(done){const t=setInterval(()=>{pct+=4+Math.random()*7;set(Math.min(pct,100));if(pct>=100){clearInterval(t);done()}},70)}}
function copy(move){const a=P[act],b=P[1-act],f=items(a)[a.i];if(f.d)return status('Il prototipo copia solo singoli file. Il programma vero copierà anche le cartelle.');
 const dir=b.dir,src=a.dir,k=act;job(f.n,1-k?'NAS '+dir:'C:\\Casa'+dir.replace(/\//g,'\\'),0,()=>{const D=FS[b.fs][dir];if(!D.some(x=>x.startsWith(f.n+' ')))D.push(f.raw);if(move)FS[a.fs][src]=FS[a.fs][src].filter(x=>x!==f.raw);pane(0);pane(1);status(f.n+(move?' spostato':' copiato')+', impronta SHA-256 verificata')})}
function mk(){const p=P[act];let n='nuova',i=1;while(FS[p.fs][p.dir].includes(n+'/'))n='nuova'+ ++i;FS[p.fs][p.dir].unshift(n+'/');pane(act);status('Cartella '+n+' creata')}
function del(){const p=P[act],f=items(p)[p.i];if(f.n==='..')return;FS[p.fs][p.dir]=FS[p.fs][p.dir].filter(x=>x!==f.raw);pane(act);focusP(act);status(f.n+' spostato nel cestino')}
const FK=[['F3 Vedi',()=>enter(act)],['F5 Copia',()=>copy()],['F6 Sposta',()=>copy(1)],['F7 Cartella',mk],['F8 Elimina',del],['F9 Terminale',()=>openTerm('nas')]];
$('#fkeys').innerHTML=FK.map(f=>`<button>${f[0]}</button>`).join('');$$('#fkeys button').forEach((b,i)=>b.onclick=FK[i][1]);
addEventListener('keydown',e=>{if(document.body.dataset.view!=='file')return;const f=FK.find(f=>f[0].startsWith(e.key+' '));if(f){e.preventDefault();f[1]()}});

const tick=()=>$('#clock').textContent=new Date().toLocaleTimeString('it-IT',{hour:'2-digit',minute:'2-digit'});tick();setInterval(tick,5000);
net();pane(0);pane(1);theme();job('switch-2026-12.cfg','NAS /backup/',100);job('film-vacanze.mkv','NAS /film/',46);
go(['rete','terminale','file'].includes(location.hash.slice(1))?location.hash.slice(1):'rete');
