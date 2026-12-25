// Motore simulato: stessi comandi del motore Rust, dati inventati.
// Serve per provare l'interfaccia nel browser e per le schermate del progetto.
const Demo=(()=>{
let UPD=0;
const Dv=(group,icon,name,host,proto,port,x={})=>({id:name.toLowerCase().replace(/\W/g,''),group,icon,name,host,proto,port,user:'',key_path:'',legacy:false,smb:false,smb_user:'',via:'',commands:[],watch:false,backup:[],backup_days:0,wake:false,mac:'',web:'',notes:'',baud:115200,bits:8,parity:'none',stop:1,flow:'none',phosphor:'',...x});
let devices=[
 Dv('Infrastruttura','router','Router','192.168.1.1','web',0,{web:'https://192.168.1.1',notes:'Router fibra'}),
 Dv('Infrastruttura','sw','Switch rack','192.168.1.2','telnet',23,{legacy:true,phosphor:'ambra',web:'http://192.168.1.2',notes:'Switch gestito 16 porte'}),
 Dv('Infrastruttura','ser','Console COM3','COM3','serial',0,{notes:'Cavo USB nel rack'}),
 Dv('Computer e archivi','nas','NAS','192.168.1.20','ssh',22,{user:'admin',smb:true,watch:true,commands:[{name:'Spazio su disco',text:'df -h',confirm:false},{name:'Stato dei dischi',text:'cat /proc/mdstat',confirm:false},{name:'Riavvia',text:'sudo reboot',confirm:true}],backup:['/config.json'],backup_days:7,web:'https://192.168.1.20:5001',notes:'NAS a 5 dischi'}),
 Dv('Computer e archivi','pi','Raspberry','192.168.1.40','ssh',22,{user:'pi',watch:true,notes:'Mini computer Linux'}),
 Dv('Computer e archivi','pc','PC studio','192.168.1.30','ssh',22,{user:'stefano',watch:true,wake:true,mac:'02:1A:2B:3C:4D:5E',notes:'Computer da scrivania'}),
 Dv('Computer e archivi','sw0','Proxmox','192.168.1.10','ssh',22,{icon:'nas',user:'root',watch:true,pve:true,web:'https://192.168.1.10:8006',notes:'Server delle macchine virtuali',tunnels:[{id:'t1',name:'Grafana',local:8081,host:'127.0.0.1',port:8081,web:'http'}]}),
 Dv('Casa','home','Domotica','192.168.1.50','ssh',22,{user:'root',watch:true,web:'http://192.168.1.50:8123',notes:'Centralina domotica'}),
 Dv('Casa','prt','Stampante','192.168.1.60','web',0,{web:'http://192.168.1.60'}),
 Dv('Casa','cam','Telecamera','192.168.1.70','web',0,{web:'http://192.168.1.70'})
];
const G='\x1b[92m',Y='\x1b[93m',C='\x1b[96m',D='\x1b[2m',B='\x1b[1m',R='\x1b[0m';
const BOOT={
 proxmox:[`${B}pve${R}  Proxmox VE 9`,`${C}Macchine attive${R}  4 su 5`,''],
 nas:[
  `${B}Benvenuto su nas${R}   Linux 6.6 x86_64`,'',`${C}Volume    Usato    Totale   Stato${R}`,
  `/volume1  9,1 TB   14,4 TB  ${G}[############--------] 63%${R}`,`/volume2  1,2 TB    3,6 TB  ${G}[######--------------] 33%${R}`,'',
  `${C}Rete${R}      bond0  4000 Mb/s  ${G}attiva${R}`,`${C}Dischi${R}    5 su 5 ${G}integri${R}   ${C}Temp.${R} 38 C   ${C}Accesa da${R} 41 giorni`,''],
 switchrack:['Accesso riservato agli amministratori','',
  `${C}Porta   Stato   Velocita   VLAN${R}`,'1/0/1   up      1000M      1','1/0/2   up      1000M      1','1/0/3   up      1000M      LAG1','1/0/4   up      1000M      LAG1',`${D}1/0/5   down    -          1${R}`,''],
 raspberry:[`${B}raspberry${R}  Debian GNU/Linux aarch64`,`${C}CPU${R} 12%   ${C}RAM${R} 1,1 / 8 GB   ${C}Temp.${R} 46 C`,''],
 domotica:[`${B}domotica${R}  128 entita attive, 0 avvisi`,''],
 consolecom3:['U-Boot 2022.04','DRAM:  256 MiB','Hit any key to stop autoboot:  0','']
};
const PROMPT={proxmox:'root@pve:~# ',nas:'admin@nas:~$ ',switchrack:'SWITCH# ',raspberry:'pi@raspberry:~ $ ',domotica:'root@domotica:~# ',consolecom3:'=> '};

const INFO={ssh:'SSH-2, mlkem768x25519-sha256, chacha20-poly1305@openssh.com',telnet:'Telnet, in chiaro',serial:'Seriale COM3, 115200 baud',tcp:'TCP diretto, in chiaro'};
const FS={
 locale:{'/':['Documenti/','Download/','Progetti/','LEGGIMI.TXT 2|14/12/26'],'/Documenti/':['bollette-2026.pdf 412|02/12/26','garanzie.txt 6|19/11/26','casa.png 1840|03/10/26'],'/Download/':['firmware-switch.bin 9216|18/12/26','setup.exe 38912|20/12/26'],'/Progetti/':['backup.sh 3|21/12/26','note.txt 11|21/12/26']},
 nas:{'/':['backup/','film/','foto/','musica/','config.json 4|20/12/26'],'/backup/':['router-2026-12.cfg 88|01/12/26','switch-2026-12.cfg 21|01/12/26'],'/film/':['LEGGIMI.TXT 1|08/08/26'],'/foto/':['estate.png 5120|30/08/26','natale.png 4870|21/12/26'],'/musica/':['lista.txt 14|11/09/26']}
};

FS.raspberry=FS.proxmox=FS.domotica={'/':['config/','log/','avvio.sh 2|01/12/26'],'/config/':['rete.yaml 3|11/12/26'],'/log/':[]};
let on=()=>{};const S={};let job=1;const wait=ms=>new Promise(r=>setTimeout(r,ms));
const b64=t=>btoa(String.fromCharCode(...new TextEncoder().encode(t)));
const out=(sid,t)=>on('out',{sid,b64:b64(t)});
const T=d=>{const[g,m,a]=d.split('/');return Date.UTC(2000+ +a,m-1,g,9,30)/1e3};
const fsOf=d=>FS[d?d.id:'locale']||(FS[d.id]={'/':[]});
const abs=(d,p)=>!p?'/':d?p.replace(/\/?$/,'/'):p.replace('C:\\Casa','').replace(/\\/g,'/').replace(/\/?$/,'/');
const V=[{time:T('07/12/26'),size:310,sha:'a',why:'copia'},{time:T('20/12/26'),size:334,sha:'b',why:'copia'}],VT={a:'{\n  "nome": "nas",\n  "rete": "bond0",\n  "mtu": 1500\n}\n',b:'{\n  "nome": "nas",\n  "rete": "bond0",\n  "mtu": 9000,\n  "avvisi": true\n}\n'};let aiOn=false,pcOn=false;const txt={};
const show=(d,p)=>d?(p.replace(/\/$/,'')||'/'):('C:\\Casa'+p.replace(/\//g,'\\')).replace(/\\$/,'');
const parse=(x,d)=>x.endsWith('/')?{name:x.slice(0,-1),dir:true,link:false,size:0,time:T('21/12/26'),mode:d?'rwxr-xr-x':'D'}:(m=>({name:m[1],dir:false,link:false,size:m[2]*1024,time:T(m[3]),mode:d?'rw-r--r--':'A'}))(x.match(/^(.*) (\d+)\|(.*)$/));
const name=x=>x.endsWith('/')?x.slice(0,-1):x.replace(/ \d+\|.*$/,'');
const cmd={
 init:()=>({devices,drives:['C:\\','D:\\'],home:'C:\\Casa',net:'192.168.1.0/24',version:'demo'}),
 book_put:({device})=>{const i=devices.findIndex(d=>d.id===device.id);i<0?devices.push(device):devices[i]=device;return[...devices]},
 book_delete:({id})=>devices=devices.filter(d=>d.id!==id),
 host_key:({device})=>device.proto==='ssh'?'SHA256:esempio0000simulato0000':null,
 term_open:async({sid,device})=>{const s=S[sid]={d:device,line:''};await wait(250);on('session',{sid,state:'open',text:INFO[device.proto]});for(const l of BOOT[device.id]||['Sessione simulata.','']){await wait(40);out(sid,l+'\r\n')}out(sid,s.p=PROMPT[device.id]||'$ ')},
 term_write:({sid,data})=>{const s=S[sid];for(const k of data){if(k==='\r'){const c=s.line.trim();s.line='';let r=[];
   if(c==='ls')r=(fsOf(s.d)['/']).map(name);else if(/^exec (sudo )?pct enter/.test(c)){s.p='root@container:~# ';r=[]}else if(c==='rete')r=devices.map(d=>d.host.padEnd(16)+d.name.padEnd(16)+d.proto);else if(c==='exit'||c==='esci'){out(sid,'\r\n');on('session',{sid,state:'closed',text:'Sessione terminata.'});return}
   else if(c)r=[c==='aiuto'?'Comandi della dimostrazione: ls, rete, esci':c+': comando non presente nella dimostrazione. Scrivi "aiuto".'];
   out(sid,'\r\n'+r.map(x=>x+'\r\n').join('')+s.p)}
  else if(k==='\x7f'){if(s.line){s.line=s.line.slice(0,-1);out(sid,'\b \b')}}else if(k>=' '){s.line+=k;out(sid,k)}}},
 serial_ports:()=>[['COM3','USB Serial Port']],
 fs_list:async({device,path})=>{const F=fsOf(device),p=abs(device,path);await wait(60);if(!F[p])throw'Il file o la cartella non esiste.';const E=F[p].map(x=>parse(x,device)).sort((a,b)=>b.dir-a.dir||a.name.localeCompare(b.name));return{path:show(device,p),parent:p==='/'?null:show(device,p.replace(/[^/]+\/$/,'')),entries:E}},
 fs_mkdir:({device,dir,name:n})=>{const F=fsOf(device),p=abs(device,dir);F[p].push(n+'/');F[p+n+'/']=[]},
 fs_rename:({device,dir,from,to})=>{const F=fsOf(device),p=abs(device,dir);F[p]=F[p].map(x=>name(x)===from?x.replace(from,to):x);if(F[p+from+'/']){F[p+to+'/']=F[p+from+'/'];delete F[p+from+'/']}},
 fs_delete:({device,dir,names})=>{const F=fsOf(device),p=abs(device,dir);F[p]=F[p].filter(x=>!names.includes(name(x)))},
 fs_peek:({name:n})=>['Contenuto simulato di '+n+'.\n\nNel programma vero qui si legge il file.',false],
 edit_open:({device,dir,name:n})=>{const k=(device?.id||'')+dir+n;return[dir.replace(/[\\/]$/,'')+(device?'/':'\\')+n,{text:txt[k]??=VT.b,crlf:false,bom:false,sha:'x'}]},
 edit_save:()=>'x',copies_list:({id})=>id==='nas'?[{path:'/config.json',checked:V[1].time,versions:V}]:[],copies_read:({sha})=>({text:VT[sha]}),copies_run:()=>[0,1,[]],copies_due:()=>[],
 probe:async({device:d})=>{await wait(200+Math.random()*300);const r=(a,b)=>a+Math.random()*b,o={id:d.id,up:d.id!=='pcstudio'||pcOn,ms:Math.round(r(1,6)),time:0,load:null,cores:4,mem:null,temp:null,uptime:null,disks:[],note:''};if(d.proto!=='ssh')return o;const n=d.id==='nas';return{...o,load:r(n?.9:.3,.5),mem:r(n?46:31,4),temp:r(n?38:47,2),uptime:n?3571200:86400*9,disks:n?[{name:'/volume1',total:14.4e12,used:9.1e12},{name:'/volume2',total:3.6e12,used:3.4e12}]:[{name:'/',total:62e9,used:21e9}]}},
 alive:async({device:d})=>{await wait(150);return d.id==='pcstudio'&&!pcOn?null:true},wake:async()=>{setTimeout(()=>pcOn=true,5000);return''},mac_find:async()=>{await wait(500);return'02:1A:2B:3C:4D:5E'},mac_check:({macs:m})=>m.trim().toUpperCase(),
 ai_find:()=>({on:aiOn,url:'',model:'',api:'',ports:23,why:'',key:false,found:[{name:'Basalt',url:'http://127.0.0.1:7232',models:['qwen4'],state:''},{name:'Ollama',url:'http://127.0.0.1:11434',models:['qwen:8b'],state:''}]}),ai_check:async({url})=>{await wait(400);return{name:'Basalt',url,models:['qwen4'],state:''}},ai_lan:async()=>{await wait(900);return[{name:'Strata',url:'http://192.168.1.31:8080',models:[],state:'chiave'}]},ai_set:({on:o})=>{aiOn=o},
 ai_ask:async({id})=>{on('ai',{id,from:'Basalt, qwen4 (simulato)'});for(const w of 'Il volume **/volume2** è quasi pieno: restano circa 200 GB. Per vedere quali cartelle occupano di più:\n```\ndu -xh --max-depth=1 /volume2 | sort -h | tail\n```\nIl comando legge soltanto. Se trovi vecchie copie che non servono, valuta tu che cosa togliere.'.split(/(?<= )/)){await wait(25);on('ai',{id,delta:w})}},
 copy:({from,dir,names,to,to_dir,toDir,dest,mv})=>{const id=job++,A=fsOf(from),B=fsOf(to),a=abs(from,dir),b=abs(to,toDir),L=A[a].filter(x=>names.includes(name(x))),total=L.reduce((s,x)=>s+(parse(x).size||0),0)||1;
  setTimeout(async()=>{on('job',{id,title:names[0],dest,state:'wait'});for(let k=0;k<20;k++){await wait(70);on('job',{id,state:'run',done:total*k/20,total,speed:48e6})}
   for(const x of L){if(!B[b].some(y=>name(y)===name(x)))B[b].push(x);if(x.endsWith('/'))B[b+x]??=[...(A[a+x]||[])]}if(mv)A[a]=A[a].filter(x=>!L.includes(x));on('job',{id,state:'done',text:'Fatto',done:total,total})});return id},
 options:()=>({auto_update:true,token:false}),
 update_check:()=>new URLSearchParams(location.search).has('nuova')||UPD++?{version:'9.9.9',notes:'- Novità simulata, solo per vedere la finestra.',date:'2026-12-22',size:5e6}:null,
 update_install:async()=>{for(let i=1;i<=20;i++){await wait(60);on('update',{done:i*25e4,total:5e6})}throw'Nella dimostrazione non si installa niente.'},
 scan_net:async()=>{for(let i=1;i<=10;i++){await wait(110);on('scan',{done:i*25,total:254});if(i===4)on('found',{host:'192.168.1.31',ports:[445,3389]});if(i===8)on('found',{host:'192.168.1.80',ports:[80,8080]})}return 2}
};
Object.assign(cmd,DemoSalute((e,x)=>on(e,x),()=>devices),DemoLab((e,x)=>on(e,x),()=>devices));
return{demo:true,call:async(c,a={})=>cmd[c]?structuredClone(await cmd[c](a)??null):null,listen:f=>{on=f},pickFile:async()=>'C:\\Casa\\chiave.ppk'};
})();
