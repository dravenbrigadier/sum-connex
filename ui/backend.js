// Sceglie il motore: quello Rust nel programma, quello simulato nel browser.
const $=s=>document.querySelector(s),$$=s=>[...document.querySelectorAll(s)];
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const EV=['out','session','ask','ask-end','banner','notice','job','found','scan','update','ai','sync'];
const Api=window.__TAURI__?(T=>({demo:false,
 call:(c,a)=>T.core.invoke(c,a),
 listen:f=>Promise.all(EV.map(e=>T.event.listen(e,x=>f(e,x.payload)))),
 pickFile:t=>T.dialog.open({title:t||'Scegli la chiave privata',multiple:false}),
 win:T.window.getCurrentWindow()}))(window.__TAURI__):Demo;
const status=(a,b)=>{if(a!=null)$('#st1').textContent=a;if(b!=null)$('#st2').textContent=b};
const fail=e=>{status(String(e?.message||e))};
let devices=[],info={};
const dev=id=>devices.find(d=>d.id===id);
const store={get:(k,d)=>{try{return JSON.parse(localStorage.getItem('sum.'+k))??d}catch{return d}},set:(k,v)=>{try{localStorage.setItem('sum.'+k,JSON.stringify(v))}catch{}}};
const PORT={ssh:22,telnet:23,tcp:0,serial:0,web:0,smb:445};
const PNAME={ssh:'SSH e SFTP',telnet:'Telnet',tcp:'TCP diretto',serial:'Seriale',web:'Solo pannello web',smb:'Condivisioni Windows (SMB)'};
