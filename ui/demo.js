// Dati simulati del prototipo. Nel programma vero arriveranno dal motore Rust.
const DEV=[
 {g:'Infrastruttura',id:'router',ic:'router',n:'Router',ip:'192.168.1.1',k:'Router fibra',s:['HTTPS 443','UPnP 1900'],web:1},
 {g:'Infrastruttura',id:'switch',ic:'sw',n:'Switch rack',ip:'192.168.1.2',k:'Switch gestito 16 porte',s:['SSH 22*','Telnet 23*','SNMP 161','HTTP 80'],sh:1,old:1},
 {g:'Infrastruttura',id:'console',ic:'ser',n:'Console COM3',ip:'COM3, 115200 8N1',k:'Porta seriale USB',s:['Seriale'],sh:1},
 {g:'Computer e archivi',id:'nas',ic:'nas',n:'NAS',ip:'192.168.1.20',k:'NAS a 5 dischi',s:['SSH 22','SFTP 22','SMB 445','WebDAV 5006','HTTPS 5001'],sh:1,fs:1},
 {g:'Computer e archivi',id:'pc',ic:'pc',n:'PC studio',ip:'192.168.1.31',k:'Computer Windows',s:['SMB 445','RDP 3389'],fs:1},
 {g:'Computer e archivi',id:'pi',ic:'pi',n:'Raspberry',ip:'192.168.1.40',k:'Mini computer Linux',s:['SSH 22','SFTP 22','VNC 5900'],sh:1,fs:1},
 {g:'Casa',id:'ha',ic:'home',n:'Domotica',ip:'192.168.1.50',k:'Centralina domotica',s:['SSH 22','HTTP 8123','MQTT 1883'],sh:1,fs:1,web:1},
 {g:'Casa',id:'prt',ic:'prt',n:'Stampante',ip:'192.168.1.60',k:'Stampante di rete',s:['IPP 631','RAW 9100','HTTP 80'],web:1},
 {g:'Casa',id:'cam',ic:'cam',n:'Telecamera',ip:'192.168.1.70',k:'Telecamera IP',s:['RTSP 554','HTTP 80'],web:1},
 {g:'Casa',id:'tv',ic:'tv',n:'TV salotto',ip:'192.168.1.80',k:'Televisore, spento',s:['Wake on LAN'],off:1}
];
const G='\x1b[92m',Y='\x1b[93m',C='\x1b[96m',D='\x1b[2m',B='\x1b[1m',R='\x1b[0m';
const BOOT={
 nas:['SSH-2.0  mlkem768x25519-sha256  chacha20-poly1305','Chiave host ssh-ed25519 verificata nello schedario.','',
  `${B}Benvenuto su nas${R}   Linux 6.6 x86_64`,'',`${C}Volume    Usato    Totale   Stato${R}`,
  `/volume1  9,1 TB   14,4 TB  ${G}[############--------] 63%${R}`,`/volume2  1,2 TB    3,6 TB  ${G}[######--------------] 33%${R}`,'',
  `${C}Rete${R}      bond0  4000 Mb/s  ${G}attiva${R}`,`${C}Dischi${R}    5 su 5 ${G}integri${R}   ${C}Temp.${R} 38 C   ${C}Accesa da${R} 41 giorni`,''],
 switch:[`${Y}ATTENZIONE: Telnet trasmette in chiaro. Consentito solo per questo apparecchio.${R}`,'Escape character is ^]','','Accesso riservato agli amministratori','',
  `${C}Porta   Stato   Velocita   VLAN${R}`,'1/0/1   up      1000M      1','1/0/2   up      1000M      1','1/0/3   up      1000M      LAG1','1/0/4   up      1000M      LAG1',`${D}1/0/5   down    -          1${R}`,''],
 pi:['SSH-2.0  curve25519-sha256  aes256-gcm','',`${B}raspberry${R}  Debian GNU/Linux aarch64`,`${C}CPU${R} 12%   ${C}RAM${R} 1,1 / 8 GB   ${C}Temp.${R} 46 C`,''],
 ha:['SSH-2.0  curve25519-sha256  chacha20-poly1305','',`${B}domotica${R}  128 entita attive, 0 avvisi`,''],
 console:['Apertura di COM3: 115200 baud, 8 bit, parita N, 1 stop, nessun controllo di flusso.','','U-Boot 2022.04','DRAM:  256 MiB','Hit any key to stop autoboot:  0','']
};
const PROMPT={nas:'admin@nas:~$ ',switch:'SWITCH# ',pi:'pi@raspberry:~ $ ',ha:'root@domotica:~# ',console:'=> '};
const FS={
 locale:{'/':['Documenti/','Download/','Progetti/','LEGGIMI.TXT 2|14/12/26'],'/Documenti/':['bollette-2026.pdf 412|02/12/26','garanzie.txt 6|19/11/26','casa.png 1840|03/10/26'],'/Download/':['firmware-switch.bin 9216|18/12/26','setup.exe 38912|20/12/26'],'/Progetti/':['backup.sh 3|21/12/26','note.txt 11|21/12/26']},
 nas:{'/':['backup/','film/','foto/','musica/','config.json 4|20/12/26'],'/backup/':['router-2026-12.cfg 88|01/12/26','switch-2026-12.cfg 21|01/12/26'],'/film/':['LEGGIMI.TXT 1|08/08/26'],'/foto/':['estate.png 5120|30/08/26','natale.png 4870|21/12/26'],'/musica/':['lista.txt 14|11/09/26']}
};
