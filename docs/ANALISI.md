# Analisi tecnica

Studio dei sorgenti di PuTTY e WinSCP (dicembre 2026) e scelte per Sum Connex.

## Che cosa c'è nei due progetti

| | PuTTY | WinSCP |
|---|---|---|
| Linguaggio | C | C++ (C++Builder), .NET per l'automazione |
| Licenza | MIT | GPL 3 |
| Connessioni | SSH, Telnet, rlogin, SUPDUP, raw, seriale | SFTP, SCP, FTP/FTPS, WebDAV, S3 |
| Proxy | SOCKS, HTTP, Telnet, comando | SOCKS 4/5, HTTP, Telnet, comando, tunnel SSH |
| Parte SSH | propria | quella di PuTTY, inclusa nei sorgenti |

- Il repository `github/putty` è una copia archiviata, ferma alla versione 0.74 del 2020. Il riferimento da seguire è il [sito ufficiale](https://www.chiark.greenend.org.uk/~sgtatham/putty/): la 0.85 (agosto 2026) corregge problemi di sicurezza.
- I sorgenti attuali di WinSCP includono la parte SSH di PuTTY 0.85, con scambio di chiavi ibrido post-quantistico (ML-KEM e NTRU Prime).
- Per compilare WinSCP serve C++Builder, un prodotto commerciale.

## Che cosa prendiamo

| Da PuTTY | Da WinSCP |
|---|---|
| Un solo modello di sessione per tutti i tipi di connessione | Un'unica interfaccia "file system" dietro ogni protocollo |
| Ordine di preferenza delle cifrature, con soglia di avviso | Vista a due pannelli e tasti funzione |
| Correzioni per server con difetti noti | Coda in secondo piano e trasferimenti paralleli |
| Controllo fine di tastiera, terminale e registro | Confronto e sincronizzazione con elenco delle modifiche |
| Agente delle chiavi | Modifica remota, siti salvati, URL di sessione |

## Perché riscrivere

1. **Licenza.** Usare codice di WinSCP obbligherebbe a distribuire tutto Sum Connex con licenza GPL 3. Prendendo solo idee e comportamento, il progetto resta MIT.
2. **Compilazione.** C++Builder e C con interfaccia Win32 non si combinano con Tauri.
3. **Sicurezza.** Un client di rete analizza dati non fidati: Rust elimina intere classi di errori di memoria.

## Architettura

```
interfaccia (Tauri, xterm.js)
        │ comandi ed eventi
motore Rust
  sessione   ── ssh · telnet · seriale · tcp · ...
  archivio   ── sftp · ftp · smb · webdav · s3 · locale
  rete       ── scoperta · riconoscimento · wake on lan
  schedario  ── file JSON + Gestore credenziali di Windows
  coda       ── trasferimenti, ripresa, verifica
```

Due contratti tengono insieme tutto: `session` (flusso di byte con ridimensionamento) e `files::Fs` (elenco, lettura, scrittura, permessi). Un protocollo nuovo si aggiunge a uno dei due. Terminale e file dello stesso apparecchio condividono la connessione SSH.

## Librerie candidate

| Compito | Libreria | Licenza |
|---|---|---|
| SSH, SFTP | `russh`, `russh-sftp` | Apache 2.0 |
| Seriale | `serialport` | MPL 2.0 |
| FTP, FTPS | `suppaftp` | MIT / Apache 2.0 |
| SMB 2/3 | `smb2` | MIT / Apache 2.0 |
| WebDAV | `reqwest_dav` | MIT / Apache 2.0 |
| S3 | `rust-s3` | MIT |
| mDNS | `mdns-sd` | MIT / Apache 2.0 |
| SNMP | `snmp2` | MIT / Apache 2.0 |
| NFS 3, TFTP, ZMODEM | `nfs3_client`, `async-tftp`, `zmodem2` | Unlicense, MIT, MIT / Apache 2.0 |
| VNC, RDP | `vnc-rs`, `ironrdp` | MIT / Apache 2.0 |
| Credenziali | `keyring` | MIT / Apache 2.0 |
| Terminale | `xterm.js` | MIT |

Telnet, rlogin, SUPDUP, XMODEM e YMODEM sono abbastanza piccoli da scriverli nel progetto. Ogni libreria va provata su apparecchi veri prima di adottarla.

## Rischi

| Rischio | Come lo affrontiamo |
|---|---|
| Apparecchi vecchi con cifrature superate | `russh` ne supporta diverse, disattivate di base: si abilitano per singolo apparecchio, con avviso. |
| SSH-1 | `russh` parla solo SSH-2. Si valuta alla fine, solo se serve davvero. |
| SMB 1 | Obsoleto e insicuro, assente dalla libreria scelta. Non è previsto. |
| Protocolli in chiaro (Telnet, FTP, rlogin) | Avviso visibile e autorizzazione per apparecchio. |
| RDP e VNC completi | Sono quasi un progetto a sé: tappa 5, dopo che il resto è solido. |
| Effetti grafici pesanti | Tutti regolabili e disattivabili, rispetto dell'opzione di Windows che riduce le animazioni. |
| Ampiezza del progetto | Tappe piccole: ognuna deve dare un programma usabile. |
