// Motore simulato: stessi comandi del motore Rust, dati inventati.
// Serve per provare l'interfaccia nel browser e per le schermate del progetto.
const Demo=(()=>{
const Dv=(group,icon,name,host,proto,port,x={})=>({id:name.toLowerCase().replace(/\W/g,''),group,icon,name,host,proto,port,user:'',key_path:'',legacy:false,web:'',notes:'',baud:115200,bits:8,parity:'none',stop:1,flow:'none',phosphor:'',...x});
let devices=[
 Dv('Infrastruttura','router','Router','192.168.1.1','web',0,{web:'https://192.168.1.1',notes:'Router fibra'}),
 Dv('Infrastruttura','sw','Switch rack','192.168.1.2','telnet',23,{legacy:true,phosphor:'ambra',web:'http://192.168.1.2',notes:'Switch gestito 16 porte'}),
 Dv('Infrastruttura','ser','Console COM3','COM3','serial',0,{notes:'Cavo USB nel rack'}),
 Dv('Computer e archivi','nas','NAS','192.168.1.20','ssh',22,{user:'admin',web:'https://192.168.1.20:5001',notes:'NAS a 5 dischi'}),
 Dv('Computer e archivi','pi','Raspberry','192.168.1.40','ssh',22,{user:'pi',notes:'Mini computer Linux'}),
 Dv('Casa','home','Domotica','192.168.1.50','ssh',22,{user:'root',web:'http://192.168.1.50:8123',notes:'Centralina domotica'}),
 Dv('Casa','prt','Stampante','192.168.1.60','web',0,{web:'http://192.168.1.60'}),
 Dv('Casa','cam','Telecamera','192.168.1.70','web',0,{web:'http://192.168.1.70'})
];
const G='\x1b[92m',Y='\x1b[93m',C='\x1b[96m',D='\x1b[2m',B='\x1b[1m',R='\x1b[0m';
const BOOT={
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
const PROMPT={nas:'admin@nas:~$ ',switchrack:'SWITCH# ',raspberry:'pi@raspberry:~ $ ',domotica:'root@domotica:~# ',consolecom3:'=> '};

const INFO={ssh:'SSH-2, mlkem768x25519-sha256, chacha20-poly1305@openssh.com',telnet:'Telnet, in chiaro',serial:'Seriale COM3, 115200 baud',tcp:'TCP diretto, in chiaro'};
const FS={
 locale:{'/':['Documenti/','Download/','Progetti/','LEGGIMI.TXT 2|14/12/26'],'/Documenti/':['bollette-2026.pdf 412|02/12/26','garanzie.txt 6|19/11/26','casa.png 1840|03/10/26'],'/Download/':['firmware-switch.bin 9216|18/12/26','setup.exe 38912|20/12/26'],'/Progetti/':['backup.sh 3|21/12/26','note.txt 11|21/12/26']},
 nas:{'/':['backup/','film/','foto/','musica/','config.json 4|20/12/26'],'/backup/':['router-2026-12.cfg 88|01/12/26','switch-2026-12.cfg 21|01/12/26'],'/film/':['LEGGIMI.TXT 1|08/08/26'],'/foto/':['estate.png 5120|30/08/26','natale.png 4870|21/12/26'],'/musica/':['lista.txt 14|11/09/26']}
};

FS.raspberry=FS.domotica={'/':['config/','log/','avvio.sh 2|01/12/26'],'/config/':['rete.yaml 3|11/12/26'],'/log/':[]};
let on=()=>{};const S={};let job=1;const wait=ms=>new Promise(r=>setTimeout(r,ms));
const b64=t=>btoa(String.fromCharCode(...new TextEncoder().encode(t)));
const out=(sid,t)=>on('out',{sid,b64:b64(t)});
const T=d=>{const[g,m,a]=d.split('/');return Date.UTC(2000+ +a,m-1,g,9,30)/1e3};
const fsOf=d=>FS[d?d.id:'locale']||(FS[d.id]={'/':[]});
const abs=(d,p)=>!p?'/':d?p.replace(/\/?$/,'/'):p.replace('C:\\Casa','').replace(/\\/g,'/').replace(/\/?$/,'/');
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
   if(c==='ls')r=(fsOf(s.d)['/']).map(name);else if(c==='rete')r=devices.map(d=>d.host.padEnd(16)+d.name.padEnd(16)+d.proto);else if(c==='exit'||c==='esci'){out(sid,'\r\n');on('session',{sid,state:'closed',text:'Sessione terminata.'});return}
   else if(c)r=[c==='aiuto'?'Comandi della dimostrazione: ls, rete, esci':c+': comando non presente nella dimostrazione. Scrivi "aiuto".'];
   out(sid,'\r\n'+r.map(x=>x+'\r\n').join('')+s.p)}
  else if(k==='\x7f'){if(s.line){s.line=s.line.slice(0,-1);out(sid,'\b \b')}}else if(k>=' '){s.line+=k;out(sid,k)}}},
 serial_ports:()=>[['COM3','USB Serial Port']],
 fs_list:async({device,path})=>{const F=fsOf(device),p=abs(device,path);await wait(60);if(!F[p])throw'Il file o la cartella non esiste.';const E=F[p].map(x=>parse(x,device)).sort((a,b)=>b.dir-a.dir||a.name.localeCompare(b.name));return{path:show(device,p),parent:p==='/'?null:show(device,p.replace(/[^/]+\/$/,'')),entries:E}},
 fs_mkdir:({device,dir,name:n})=>{const F=fsOf(device),p=abs(device,dir);F[p].push(n+'/');F[p+n+'/']=[]},
 fs_rename:({device,dir,from,to})=>{const F=fsOf(device),p=abs(device,dir);F[p]=F[p].map(x=>name(x)===from?x.replace(from,to):x);if(F[p+from+'/']){F[p+to+'/']=F[p+from+'/'];delete F[p+from+'/']}},
 fs_delete:({device,dir,names})=>{const F=fsOf(device),p=abs(device,dir);F[p]=F[p].filter(x=>!names.includes(name(x)))},
 fs_peek:({name:n})=>['Contenuto simulato di '+n+'.\n\nNel programma vero qui si legge il file.',false],
 copy:({from,dir,names,to,to_dir,toDir,dest,mv})=>{const id=job++,A=fsOf(from),B=fsOf(to),a=abs(from,dir),b=abs(to,toDir),L=A[a].filter(x=>names.includes(name(x))),total=L.reduce((s,x)=>s+(parse(x).size||0),0)||1;
  setTimeout(async()=>{on('job',{id,title:names[0],dest,state:'wait'});for(let k=0;k<20;k++){await wait(70);on('job',{id,state:'run',done:total*k/20,total,speed:48e6})}
   for(const x of L){if(!B[b].some(y=>name(y)===name(x)))B[b].push(x);if(x.endsWith('/'))B[b+x]??=[...(A[a+x]||[])]}if(mv)A[a]=A[a].filter(x=>!L.includes(x));on('job',{id,state:'done',text:'Fatto',done:total,total})});return id},
 options:()=>({auto_update:true,token:false}),
 update_check:({auto})=>auto?null:{version:'9.9.9',notes:'- Novità simulata, solo per vedere la finestra.',date:'2026-12-22',size:5e6},
 update_install:async()=>{for(let i=1;i<=20;i++){await wait(60);on('update',{done:i*25e4,total:5e6})}throw'Nella dimostrazione non si installa niente.'},
 scan_net:async()=>{for(let i=1;i<=10;i++){await wait(110);on('scan',{done:i*25,total:254});if(i===4)on('found',{host:'192.168.1.31',ports:[445,3389]});if(i===8)on('found',{host:'192.168.1.80',ports:[80,8080]})}return 2}
};
return{demo:true,call:async(c,a={})=>cmd[c]?structuredClone(await cmd[c](a)??null):null,listen:f=>{on=f},pickFile:async()=>'C:\\Casa\\chiave.ppk'};
})();
