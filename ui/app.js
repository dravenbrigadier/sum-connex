// Avvio, sezioni e barra degli indirizzi.
const App={go(v){document.body.dataset.view=v;$$('[data-go]').forEach(b=>b.setAttribute('aria-current',b.dataset.go===v));
 if(v==='rete')status(devices.length?`${devices.length} ${devices.length===1?'apparecchio':'apparecchi'} nello schedario`:'Schedario vuoto',info.net?'Rete '+info.net:'');
 if(v==='terminale')Term.show();if(v==='file'){Dock.home();Files.show()}Quadro.view(v==='quadro');Salute.view(v==='salute');Pve.view(v==='pve')}};
$$('[data-ic]').forEach(i=>i.innerHTML=icon(i.dataset.ic));
Term.layout();
$$('[data-go]').forEach(b=>b.onclick=()=>App.go(b.dataset.go));

// ssh://utente@host:porta, sftp://, telnet://, tcp://, COM3, oppure solo un indirizzo o un nome dello schedario
$('#quick').onsubmit=async e=>{e.preventDefault();const v=$('#addr').value.trim();if(!v)return;
 const known=devices.find(d=>(d.name||'').toLowerCase()===v.toLowerCase()||d.host===v);if(known)return known.proto==='web'?Api.call('open_web',{url:known.web}).catch(fail):known.proto==='smb'?Files.openDevice('smb:'+known.id):Term.open(known);
 if(/^(serial:(\/\/)?)?COM\d+$/i.test(v)){const h=v.replace(/^serial:(\/\/)?/i,'').toUpperCase();return Term.open({...Rete.blank(),id:'tmp:'+h,proto:'serial',host:h})}
 if(/^https?:/i.test(v))return Api.call('open_web',{url:v}).catch(fail);
 const sm=v.match(/^(?:smb:\/\/|\\\\)(?:[^@\/\\]+@)?([^\/\\:]+)/i);if(sm){const d=devices.find(d=>d.host===sm[1]&&(d.smb||d.proto==='smb'));return d?Files.openDevice('smb:'+d.id):status('Per aprire le condivisioni aggiungi prima l\'apparecchio allo schedario.')}
 const m=v.match(/^(?:(\w+):\/\/)?(?:([^@\s/]+)@)?(\[[0-9a-f:]+\]|[^\s:/@]+)(?::(\d+))?\/?$/i);if(!m)return status('Indirizzo non riconosciuto. Esempio: ssh://utente@192.168.1.20');
 const s=(m[1]||'ssh').toLowerCase(),P={ssh:'ssh',sftp:'ssh',scp:'ssh',telnet:'telnet',tcp:'tcp',raw:'tcp'}[s];if(!P)return status(s.toUpperCase()+' non è ancora disponibile: arriverà con una delle prossime tappe.');
 if(m[2]?.includes(':'))return status('Non scrivere la password nell\'indirizzo: ti verrà chiesta dopo.');
 const host=m[3].replace(/^\[|\]$/g,''),port=+m[4]||0;if(port>65535)return status('La porta deve essere un numero tra 1 e 65535.');
 const same=devices.find(d=>d.host===host&&d.proto===P&&(d.port||PORT[P])===(port||PORT[P])&&(!m[2]||d.user===m[2]));
 if(s==='sftp'||s==='scp'){if(same)return Files.openDevice(same.id);return status('Per aprire i file aggiungi prima l\'apparecchio allo schedario.')}
 Term.open(same||{...Rete.blank(),id:`tmp:${m[2]||''}@${host}:${port}`,proto:P,host,port,user:m[2]||''})};

const ON={out:x=>Term.onOut(x),session:x=>Term.onSession(x),banner:x=>Term.onBanner(x),ask:onAsk,'ask-end':x=>Dlg.drop(x.id),notice:x=>status(x.text),job:x=>Files.onJob(x),found:x=>Rete.onFound(x),scan:x=>Rete.onScan(x),update:x=>Opt.onProgress(x),sync:x=>Sync.on(x),ai:x=>{Ia.on(x);Salute.on(x)}};
if(Api.win){$('#wb').hidden=false;$('#w-min').onclick=()=>Api.win.minimize();$('#w-max').onclick=()=>Api.win.toggleMaximize();
 $('#w-close').onclick=async()=>{const n=Term.active();if(!n||await sure('Esci',`${n===1?'C\'è una sessione aperta':'Ci sono '+n+' sessioni aperte'}. Chiudere Sum Connex?`,'Esci','Resta'))Api.win.close()};
 // Niente menu e ricarica del browser dentro il programma
 addEventListener('contextmenu',e=>{if(!e.target.closest('.xterm,input,textarea,pre'))e.preventDefault()});
 addEventListener('keydown',e=>{if(e.key==='F5'||(e.ctrlKey&&/^[rp]$/i.test(e.key)&&!e.target.closest('.xterm')))e.preventDefault()})}
else $('#proto').hidden=false;
const tick=()=>$('#clock').textContent=new Date().toLocaleTimeString('it-IT',{hour:'2-digit',minute:'2-digit'});tick();setInterval(tick,5000);
(async()=>{try{await Api.listen((e,x)=>ON[e](x));Tun.get();info=await Api.call('init');devices=info.devices;Pve.nav();Rete.draw();const h=location.hash.slice(1);App.go(['rete','terminale','file','quadro','salute','pve'].includes(h)?h:'rete');if(info.updated)status('Sum Connex è stato aggiornato alla versione '+info.version);Opt.auto();Quadro.start();Copie.start();Salute.start()}catch(e){fail(e)}})();
