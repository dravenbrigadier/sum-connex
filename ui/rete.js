// Schedario degli apparecchi e ricerca in rete.
const Rete=(()=>{
 let pick=null,found=[];
 const SVC={21:'FTP',22:'SSH',23:'Telnet',80:'HTTP',139:'NetBIOS',443:'HTTPS',445:'SMB',548:'AFP',554:'RTSP',631:'IPP',1883:'MQTT',3389:'RDP',5000:'HTTP',5001:'HTTPS',5900:'VNC',8006:'HTTPS',8080:'HTTP',8123:'HTTP',9100:'Stampa',32400:'Plex'};
 const WEB=[[8123,'http'],[5001,'https'],[8006,'https'],[443,'https'],[80,'http'],[8080,'http'],[5000,'http']];
 const guess=p=>p.includes(8123)?'home':p.includes(5001)||p.includes(548)?'nas':p.includes(9100)||p.includes(631)?'prt':p.includes(554)?'cam':p.includes(23)?'sw':p.includes(3389)||p.includes(445)?'pc':p.includes(22)?'pi':'net';
 const blank=()=>({id:crypto.randomUUID(),name:'',group:'Casa',icon:'pc',proto:'ssh',host:'',port:0,user:'',key_path:'',legacy:false,web:'',notes:'',smb:false,smb_user:'',via:'',commands:[],watch:false,backup:[],backup_days:0,wake:false,mac:'',locked:false,wanted:[],tunnels:[],pve:false,baud:115200,bits:8,parity:'none',stop:1,flow:'none',phosphor:''});
 const ic=(id,i,n,b='')=>`<button data-d="${esc(id)}" aria-pressed="${id===pick}">${b}<i>${icon(IC[i]?i:'pc')}</i><span>${esc(n)}</span></button>`;
 function draw(){
  const G=[...new Set(devices.map(d=>d.group||'Casa'))],win=(t,h)=>`<div class="win group"><header class="title"><h2>${esc(t)}</h2></header>${h}</div>`;
  const F=found.filter(f=>!devices.some(d=>d.host===f.host));
  $('#groups').innerHTML=G.map(g=>win(g,`<div class="icons">${devices.filter(d=>(d.group||'Casa')===g).map(d=>ic(d.id,d.icon,d.name||d.host)).join('')}</div>`)).join('')
   +(F.length?win('Trovati in rete, non ancora nello schedario',`<div class="icons">${F.map(f=>ic('found:'+f.host,guess(f.ports),f.host,'<b class="q"></b>')).join('')}</div>`):'')
   ||win('Schedario','<div class="empty"><p><b>Lo schedario è vuoto.</b></p><p>Premi <b>Cerca in rete</b> per trovare gli apparecchi accesi, oppure <b>Nuovo apparecchio</b> per aggiungerne uno a mano.</p></div>');
  $$('[data-d]').forEach(b=>{b.onclick=()=>{pick=b.dataset.d;$$('[data-d]').forEach(x=>x.setAttribute('aria-pressed',x===b));card()};b.ondblclick=()=>main(b.dataset.d)});card()}
 const main=id=>{const d=dev(id);if(!d)return add(id);d.proto==='web'?web(d):d.proto==='smb'?Files.openDevice('smb:'+d.id):Term.open(d)};
 const web=d=>Api.demo?status('Nel programma si apre '+d.web):Api.call('open_web',{url:d.web}).catch(fail);
 function add(id){const f=found.find(f=>'found:'+f.host===id);if(!f)return;const w=WEB.find(([p])=>f.ports.includes(p)),d=blank();
  Object.assign(d,{host:f.host,icon:guess(f.ports),proto:f.ports.includes(22)?'ssh':f.ports.includes(445)?'smb':f.ports.includes(23)?'telnet':'web',smb:f.ports.includes(22)&&f.ports.includes(445),web:w?`${w[1]}://${f.host}${[80,443].includes(w[0])?'':':'+w[0]}`:'',pve:f.ports.includes(22)&&f.ports.includes(8006),notes:'Porte trovate: '+f.ports.join(', ')});edit(d,true)}
 async function card(){const c=$('#card');c.hidden=!pick;if(!pick)return;
  if(pick.startsWith('found:')){const f=found.find(f=>'found:'+f.host===pick);if(!f){pick=null;return card()}
   c.innerHTML=`<header class="title"><h2>Trovato in rete</h2></header><div class="in"><div class="who"><i>${icon(guess(f.ports))}</i><div><strong>${esc(f.host)}</strong></div></div><div>Porte aperte</div><ul class="svc">${f.ports.map(p=>`<li><span>${SVC[p]||''}</span><span>${p}</span></li>`).join('')}</ul><div class="acts"><button data-a="add">Aggiungi allo schedario</button></div></div>`;
   c.querySelector('[data-a=add]').onclick=()=>add(pick);return}
  const d=dev(pick);if(!d){pick=null;return card()}
  const p=d.port||PORT[d.proto],hk=await Api.call('host_key',{device:d}).catch(()=>null);if(pick!==d.id)return;
  const plain=d.proto==='telnet'||d.proto==='tcp';
  c.innerHTML=`<header class="title"><h2>Scheda apparecchio</h2></header><div class="in"><div class="who"><i>${icon(IC[d.icon]?d.icon:'pc')}</i><div><strong>${esc(d.name||d.host)}</strong><p>${esc(d.notes)}</p></div></div>
   <dl><dt>Tipo</dt><dd>${PNAME[d.proto]||'SSH'}</dd><dt>${d.proto==='serial'?'Porta':'Indirizzo'}</dt><dd>${esc(d.host)}${p?' : '+p:''}</dd>${d.proto==='serial'?`<dt>Velocità</dt><dd>${d.baud} baud</dd>`:''}${d.user?`<dt>Utente</dt><dd>${esc(d.user)}</dd>`:''}${d.wake&&d.mac?`<dt>MAC</dt><dd>${esc(d.mac)}</dd>`:''}</dl>
   ${plain?'<p>Attenzione: questo collegamento non è cifrato. Chi controlla la rete può leggere anche la password.</p>':''}${d.legacy&&d.proto==='ssh'?'<p>Cifrature superate consentite, solo per questo apparecchio.</p>':''}
   <div class="acts">${d.wake?`<button data-a="wk" ${Wol.busy(d.id)?'disabled':''}>${Wol.busy(d.id)?'Accensione in corso...':'Accendi'}</button>`:''}${d.proto==='web'||d.proto==='smb'?'':'<button data-a="t">Apri terminale</button>'}${d.proto==='ssh'?'<button data-a="f">Apri file</button>':''}${d.smb||d.proto==='smb'?'<button data-a="s">Apri condivisioni</button>':''}${d.web?'<button data-a="w">Pannello web</button>':''}
   <div class="two">${d.proto==='web'||d.proto==='smb'?'':'<button data-a="c">Comandi</button>'}${d.proto==='ssh'||d.proto==='smb'?'<button data-a="b">Copie</button>':''}</div>
   ${d.proto==='ssh'&&Pve.is(d)?'<button data-a="v">Macchine Proxmox</button>':''}${Tun.html(d)}<div class="two"><button data-a="e">Modifica</button><button data-a="x">Elimina</button></div>${d.proto==='ssh'||d.proto==='smb'?`<button data-a="p">Dimentica password</button>`:''}${hk?'<button data-a="k">Dimentica chiave host</button>':''}</div></div>`;
  const on=(a,f)=>{const b=c.querySelector(`[data-a=${a}]`);if(b)b.onclick=f};
  on('t',()=>Term.open(d));on('v',()=>Pve.open(d.id));Tun.bind(c,d);on('wk',()=>Wol.wake(d));on('f',()=>Files.openDevice(d.id));on('s',()=>Files.openDevice('smb:'+d.id));on('c',()=>Cmds.edit(d));on('b',()=>Copie.open(d));on('w',()=>web(d));on('e',()=>edit({...d}));
  on('x',async()=>{if(await sure('Elimina apparecchio',`Togliere ${d.name||d.host} dallo schedario? Verranno cancellate anche le password salvate.`,'Elimina')){try{devices=await Api.call('book_delete',{id:d.id});pick=null;draw();Files.devices();status((d.name||d.host)+' tolto dallo schedario')}catch(e){fail(e)}}});
  on('p',()=>Api.call('forget_secrets',{id:d.id}).then(()=>status('Password dimenticata per '+(d.name||d.host)),fail));
  on('k',async()=>{if(await sure('Dimentica chiave host',`Al prossimo collegamento a ${d.name||d.host} ti verrà chiesto di accettare la nuova chiave. Fallo solo se sai perché è cambiata.`,'Dimentica')){await Api.call('forget_host_key',{device:d}).catch(fail);card()}})}
 async function edit(d,isNew){
  const opt=(o,v)=>o.map(([k,t])=>`<option value="${k}" ${String(k)===String(v)?'selected':''}>${t}</option>`).join(''),ports=await Api.call('serial_ports').catch(()=>[])||[];
  const icons=['pc','nas','pi','router','sw','home','prt','cam','tv','ser','net'];let chosen=d.icon;
  const r=await Dlg.open({title:isNew?'Nuovo apparecchio':'Modifica '+(d.name||d.host),w:560,html:`
   <div class="f"><label for="e-n">Nome</label><input id="e-n" name="name" value="${esc(d.name)}" autofocus autocomplete="off">
   <label for="e-g">Gruppo</label><input id="e-g" name="group" value="${esc(d.group)}" list="gl" autocomplete="off"><datalist id="gl">${[...new Set(devices.map(x=>x.group))].map(g=>`<option value="${esc(g)}">`).join('')}</datalist>
   <label>Icona</label><div class="pick">${icons.map(i=>`<button type="button" data-i="${i}" aria-label="${i}" aria-pressed="${i===chosen}"><i>${icon(i)}</i></button>`).join('')}</div>
   <label for="e-p">Collegamento</label><select id="e-p" name="proto">${opt(Object.entries(PNAME),d.proto)}</select>
   <label for="e-h" data-l="host">Indirizzo</label><input id="e-h" name="host" value="${esc(d.host)}" list="pl" spellcheck="false" autocomplete="off"><datalist id="pl"></datalist></div>
   <div class="f" data-for="ssh telnet tcp smb"><label for="e-o">Porta</label><input id="e-o" name="port" inputmode="numeric" value="${d.port||''}"></div>
   <div class="f" data-for="ssh smb"><label for="e-u">Utente</label><input id="e-u" name="user" value="${esc(d.user)}" spellcheck="false" autocomplete="off"></div><div class="f" data-for="ssh"><label for="e-k">Chiave privata</label><div class="row2"><input id="e-k" name="key_path" value="${esc(d.key_path)}" placeholder="facoltativa, anche .ppk" spellcheck="false"><button type="button" id="e-b">Sfoglia</button></div></div>
   <label class="chk" data-for="ssh"><input type="checkbox" name="legacy" ${d.legacy?'checked':''}>Compatibilità con apparecchi vecchi: accetta cifrature superate, solo per questo</label>
   <label class="chk" data-for="ssh"><input type="checkbox" name="smb" ${d.smb?'checked':''}>Ha anche condivisioni Windows (SMB), come un NAS</label>
   <div class="f" data-for="ssh" id="e-smb"><label for="e-su">Utente SMB</label><input id="e-su" name="smb_user" value="${esc(d.smb_user)}" placeholder="se diverso da quello sopra" spellcheck="false" autocomplete="off"></div>
   <label class="chk" data-for="ssh"><input type="checkbox" name="pve" ${Pve.is(d)?'checked':''}>È un server Proxmox: mostra le sue macchine</label>
   <label class="chk" data-for="ssh telnet tcp web smb"><input type="checkbox" name="watch" ${d.watch?'checked':''}>Mostra nel quadro di controllo</label>
   <label class="chk" data-for="ssh telnet tcp web smb"><input type="checkbox" name="locked" ${d.locked||d.icon==='sw'?'checked':''}>Non toccare: nella sezione Salute guardalo solo da fuori, senza comandi (gli switch sempre)</label>
   <label class="chk" data-for="ssh telnet tcp web smb"><input type="checkbox" name="wake" ${d.wake?'checked':''}>Si può accendere dalla rete (Wake on LAN)</label>
   <div class="f" data-for="ssh telnet tcp web smb" id="e-wol"><label for="e-m">Indirizzo MAC</label><div class="row2"><input id="e-m" name="mac" value="${esc(d.mac)}" placeholder="00:11:22:33:44:55" spellcheck="false" autocomplete="off"><button type="button" id="e-mf">Rileva</button></div><span></span><p id="e-mt">Rileva funziona solo mentre l'apparecchio è acceso. Il Wake on LAN va attivato anche nelle sue impostazioni.</p></div>
   <div class="f" data-for="serial"><label for="e-ba">Velocità</label><input id="e-ba" name="baud" inputmode="numeric" list="bl" value="${d.baud}"><datalist id="bl">${[9600,19200,38400,57600,115200].map(b=>`<option value="${b}">`).join('')}</datalist><label for="e-bi">Bit di dati</label><select id="e-bi" name="bits">${opt([[8,8],[7,7],[6,6],[5,5]],d.bits)}</select><label for="e-pa">Parità</label><select id="e-pa" name="parity">${opt([['none','Nessuna'],['even','Pari'],['odd','Dispari']],d.parity)}</select><label for="e-s">Bit di stop</label><select id="e-s" name="stop">${opt([[1,1],[2,2]],d.stop)}</select><label for="e-f">Controllo flusso</label><select id="e-f" name="flow">${opt([['none','Nessuno'],['xonxoff','XON/XOFF'],['rtscts','RTS/CTS']],d.flow)}</select></div>
   <div class="f"><label for="e-w" data-for="ssh telnet tcp web smb">Pannello web</label><input id="e-w" name="web" data-for="ssh telnet tcp web smb" value="${esc(d.web)}" placeholder="http://192.168.1.20" spellcheck="false"><label for="e-no">Note</label><input id="e-no" name="notes" value="${esc(d.notes)}"></div>`,
   buttons:[['ok','Salva'],['','Annulla']],
   init:f=>{const sync=()=>{const p=f.proto.value;f.querySelectorAll('[data-for]').forEach(e=>e.style.display=e.dataset.for.split(' ').includes(p)?'':'none');f.querySelector('[data-l=host]').textContent=p==='serial'?'Porta seriale':'Indirizzo';f.port.placeholder=PORT[p]||'obbligatoria';$('#pl').innerHTML=p==='serial'?ports.map(([n,t])=>`<option value="${esc(n)}">${esc(t)}</option>`).join(''):''};const sm=()=>{if(!f.smb.checked)f.querySelector('#e-smb').style.display='none';if(!f.wake.checked)f.querySelector('#e-wol').style.display='none'},all=()=>{sync();sm()};f.proto.onchange=f.smb.onchange=all;all();
    const mf=async()=>{const t=f.querySelector('#e-mt'),b=f.querySelector('#e-mf'),h=f.host.value.trim()||(f.web.value.match(/^https?:\/\/([^\/:]+)/)||[])[1];if(!h){t.textContent='Scrivi prima l\'indirizzo dell\'apparecchio.';return}b.disabled=true;t.textContent='Ricerca in corso...';try{f.mac.value=await Api.call('mac_find',{host:h});t.textContent='Trovato. Ricorda di attivare il Wake on LAN nelle impostazioni dell\'apparecchio.'}catch(e){t.textContent=String(e)}b.disabled=false};
    f.querySelector('#e-mf').onclick=mf;f.wake.onchange=()=>{all();if(f.wake.checked&&!f.mac.value.trim())mf()};
    f.querySelectorAll('.pick button').forEach(b=>b.onclick=()=>{chosen=b.dataset.i;f.querySelectorAll('.pick button').forEach(x=>x.setAttribute('aria-pressed',x===b))});
    f.querySelector('#e-b').onclick=async()=>{const p=await Api.pickFile().catch(fail);if(p)f.key_path.value=p}},
   check:async(v,x)=>{x.host=x.host.trim();const port=+x.port||0;
    if(!x.host&&x.proto!=='web')return x.proto==='serial'?'Scrivi la porta seriale, per esempio COM3.':'Scrivi l\'indirizzo.';
    if(x.port.trim()&&!(Number.isInteger(+x.port)&&port>0&&port<65536))return'La porta deve essere un numero tra 1 e 65535.';
    if(x.proto==='tcp'&&!port)return'Per il TCP diretto serve la porta.';
    if(x.web&&!/^https?:\/\/\S+$/.test(x.web))return'Il pannello web deve iniziare con http:// o https://';
    if(x.proto==='web'&&!x.web)return'Scrivi l\'indirizzo del pannello web.';
    if(!(+x.baud>0))return'La velocità non è valida.';
    if(x.wake||x.mac.trim())try{x.mac=await Api.call('mac_check',{macs:x.mac})}catch(e){return String(e)}
    if(x.wake&&!x.mac)return'Per accenderlo dalla rete serve l\'indirizzo MAC. Premi Rileva mentre è acceso.';
    const n={...d,wake:x.wake,mac:x.mac,name:x.name.trim(),group:x.group.trim()||'Casa',icon:chosen,proto:x.proto,host:x.host,port,user:x.user.trim(),key_path:x.key_path.trim().replace(/^"|"$/g,''),legacy:x.legacy,smb:x.smb,smb_user:x.smb_user.trim(),watch:x.watch,locked:x.locked,pve:x.pve,web:x.web.trim(),notes:x.notes.trim(),baud:+x.baud,bits:+x.bits,parity:x.parity,stop:+x.stop,flow:x.flow};
    try{devices=await Api.call('book_put',{device:n})}catch(e){return String(e)}}});
  if(r){pick=d.id;draw();Files.devices();Quadro.refresh();Pve.nav();status((r.name||r.host)+' salvato nello schedario')}}
 async function scan(){const net=await Dlg.open({title:'Cerca in rete',html:`<p>Sum Connex prova le porte più comuni su tutti gli indirizzi della rete. Usalo solo su una rete tua.</p><div class="f"><label for="nt">Rete</label><input id="nt" name="net" value="${esc(info.net||'192.168.1.0/24')}" spellcheck="false"></div>`,buttons:[['ok','Cerca'],['','Annulla']]});
  if(!net)return;found=[];draw();const b=$('#b-scan');b.disabled=true;status('Ricerca in corso...');
  try{const n=await Api.call('scan_net',{net:net.net});status(n+(n===1?' apparecchio risponde':' apparecchi rispondono')+' nella rete '+net.net)}catch(e){fail(e)}b.disabled=false}
 $('#b-new').onclick=()=>edit(blank(),true);$('#b-scan').onclick=scan;
 return{draw,blank,card:()=>card(),onFound:f=>{found.push(f);found.sort((a,b)=>a.host.localeCompare(b.host,undefined,{numeric:true}));draw()},onScan:s=>status(`Ricerca in corso... ${Math.round(s.done/s.total*100)}%`)};
})();
