<p align="center">
  <img src="docs/banner.jpg" alt="Sum Connex" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/stato-in%20progettazione-c08000?style=for-the-badge&labelColor=00007b" alt="Stato: in progettazione">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0b7a78?style=for-the-badge&labelColor=00007b" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-0b7a78?style=for-the-badge&labelColor=00007b&logo=rust&logoColor=white" alt="Rust + Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licenza-MIT-0b7a78?style=for-the-badge&labelColor=00007b" alt="Licenza MIT"></a>
</p>

<p align="center">
  <b>Un solo programma per collegarsi a tutti gli apparecchi di casa</b><br>
  Terminale in un monitor a fosfori · file manager a due pannelli in stile primi Windows · protocolli nuovi e vecchi
</p>

<p align="center">
  <a href="#schermate">Schermate</a> ·
  <a href="#funzioni-previste">Funzioni</a> ·
  <a href="#protocolli">Protocolli</a> ·
  <a href="#tappe">Tappe</a> ·
  <a href="docs/ANALISI.md">Analisi tecnica</a> ·
  🇬🇧 <a href="README.en.md">English</a>
</p>

---

> [!IMPORTANT]
> **Il programma non è ancora utilizzabile.** Oggi il repository contiene il progetto e un prototipo dell'interfaccia con dati simulati, che non apre connessioni vere. Le funzioni descritte qui sotto sono quelle previste: le [tappe](#tappe) dicono che cosa è pronto.

## In breve

<table>
<tr>
<td width="50%" valign="top">

### 🖥️ Terminale
SSH, Telnet, seriale e connessioni dirette dentro un monitor degli anni 70/80: vetro curvo, righe di scansione e fosfori verdi, ambra, bianchi o a colori.

</td>
<td width="50%" valign="top">

### 🗂️ File
Due pannelli affiancati, questo computer e l'apparecchio, con finestre e icone da primi Windows. Copia, sincronizzazione e coda dei trasferimenti.

</td>
</tr>
<tr>
<td valign="top">

### 🏠 Rete
Trova gli apparecchi accesi in casa, riconosce i servizi che offrono e propone il modo giusto per collegarsi. Un doppio clic e sei dentro.

</td>
<td valign="top">

### 🔐 Nuovo e vecchio insieme
Cifrature recenti, anche post-quantistiche, per ciò che è aggiornato. I protocolli superati restano spenti e si abilitano un apparecchio alla volta.

</td>
</tr>
</table>

## Schermate

Immagini del prototipo: apparecchi, indirizzi e file sono inventati.

<table>
<tr>
<td width="50%"><a href="docs/screenshots/02-terminale-verde.jpg"><img src="docs/screenshots/02-terminale-verde.jpg" alt="Terminale a fosfori verdi"></a><p align="center"><sub><b>Terminale</b> · fosfori verdi, sessioni come etichette in rilievo</sub></p></td>
<td width="50%"><a href="docs/screenshots/04-file.jpg"><img src="docs/screenshots/04-file.jpg" alt="File manager a due pannelli"></a><p align="center"><sub><b>File</b> · due pannelli, coda e tasti funzione</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/01-rete.jpg"><img src="docs/screenshots/01-rete.jpg" alt="Apparecchi della rete"></a><p align="center"><sub><b>Rete</b> · apparecchi per gruppo e servizi trovati</sub></p></td>
<td><a href="docs/screenshots/03-terminale-ambra.jpg"><img src="docs/screenshots/03-terminale-ambra.jpg" alt="Terminale a fosfori ambra"></a><p align="center"><sub><b>Terminale</b> · fosfori ambra, avviso su Telnet</sub></p></td>
</tr>
</table>

Per provare il prototipo scarica il repository e apri `ui/index.html` nel browser.

## Che cos'è

**Sum Connex** nasce da una domanda pratica: perché servono un programma per il terminale, uno per i file, uno per la porta seriale e una lista di indirizzi a parte? In una casa di oggi convivono NAS, router, switch, mini computer, centraline domotiche, stampanti e telecamere, ognuno con il suo modo di farsi raggiungere.

Il progetto prende come riferimento due programmi storici:

- **[PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/)** per il terminale: molti tipi di connessione, controllo minuzioso della sessione, compatibilità con apparecchi vecchi.
- **[WinSCP](https://github.com/winscp/winscp)** per i file: due pannelli, sincronizzazione, coda, modifica dei file remoti.

Sum Connex è scritto da zero in **Rust + Tauri** e non contiene il loro codice. Aggiunge la scoperta degli apparecchi, uno schedario unico e il passaggio immediato da terminale a file sulla stessa connessione.

## Funzioni previste

### Terminale
- Emulazione xterm a 256 colori e colori reali, UTF-8, mouse, ricerca nello storico.
- Più sessioni aperte, registrazione su file, riconnessione automatica.
- Inoltro di porte (locale, remoto, dinamico SOCKS), passaggio da un host intermedio, inoltro dell'agente e X11.
- Porta seriale con velocità, bit, parità e controllo di flusso; invio di file con XMODEM, YMODEM e ZMODEM.
- Monitor regolabile: fosfori, luminosità, righe, curvatura. Gli effetti si possono spegnere.

### File
- Due pannelli con comandi da tastiera (F3, F5, F6, F7, F8) e trascinamento.
- Coda con più trasferimenti insieme, ripresa di quelli interrotti e verifica dell'impronta.
- Confronto e sincronizzazione delle cartelle, con anteprima delle modifiche.
- Modifica di un file remoto con salvataggio automatico, permessi, collegamenti simbolici, ricerca.
- Copia da un apparecchio all'altro.

### Rete
- Scoperta con ARP, mDNS, SSDP/UPnP, WS-Discovery e NetBIOS, più il controllo delle porte note.
- Scheda di ogni apparecchio con servizi, produttore, note e stato.
- Accensione a distanza con Wake on LAN e apertura del pannello web.
- La scansione parte solo su richiesta e resta nella rete locale.

### Schedario e sicurezza
- Un solo elenco di apparecchi con utente, chiavi, protocollo preferito e aspetto.
- Password e chiavi protette dal Gestore credenziali di Windows, mai in chiaro nei file.
- Controllo della chiave dell'host a ogni accesso, con blocco se cambia.
- Importazione delle sessioni di PuTTY e WinSCP, delle chiavi `.ppk` e di `~/.ssh/config`.
- Nessuna telemetria e nessun account.

## Protocolli

| Ambito | Protocolli | Tappa |
|---|---|:---:|
| Terminale | SSH-2, Telnet, seriale, TCP diretto | 1 |
| File | SFTP | 1 |
| File | SCP, FTP, FTPS, SMB 2/3, WebDAV, S3 | 2 |
| Scoperta | ARP, mDNS, SSDP/UPnP, WS-Discovery, NetBIOS, SNMP, Wake on LAN | 3 |
| D'epoca | rlogin, SUPDUP, TFTP, NFS 3, XMODEM, YMODEM, ZMODEM | 4 |
| Schermo remoto | VNC, RDP | 5 |
| Da valutare | SSH-1, Mosh, MQTT, Bluetooth seriale | — |

### Che cosa non può fare
Sum Connex si collega agli apparecchi che offrono almeno un servizio di rete o una porta seriale, con le tue credenziali. Molti dispositivi domestici (lampadine, elettrodomestici, TV) parlano solo con il cloud del produttore: in quel caso il programma li riconosce e li elenca, ma non può aprire un terminale che non esiste.

## Tappe

- [x] **0. Progetto**: studio di PuTTY e WinSCP, scelte tecniche, prototipo dell'interfaccia
- [ ] **1. Base**: terminale SSH, Telnet, seriale e TCP; file con SFTP; schedario e credenziali
- [ ] **2. File**: altri protocolli, coda, sincronizzazione, modifica remota
- [ ] **3. Rete**: scoperta degli apparecchi, riconoscimento dei servizi, Wake on LAN
- [ ] **4. D'epoca**: protocolli storici e trasferimenti su seriale
- [ ] **5. Schermo remoto e accesso da fuori**: VNC, RDP, host intermedi, VPN già presenti sul PC
- [ ] **6. Prima versione**: installer, aggiornamento dalle Release, interfaccia in inglese

## Struttura del progetto

```
ui/                 interfaccia (HTML, CSS e JavaScript senza framework)
  app.js            sezioni Rete, Terminale e File
  demo.js           dati simulati del prototipo
  icons.js          icone originali a 32x32
  vendor/, fonts/   xterm.js e caratteri, con le loro licenze
docs/ANALISI.md     studio di PuTTY e WinSCP, architettura e rischi
```

Il motore in Rust arriverà con la tappa 1.

## Riconoscimenti

Grazie a Simon Tatham e agli autori di [PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/), e a Martin Přikryl e agli autori di [WinSCP](https://winscp.net), che sono il punto di riferimento del progetto. Sum Connex è indipendente e non è affiliato a nessuno dei due.

Il prototipo usa [xterm.js](https://xtermjs.org) (MIT) e i caratteri [VT323](https://fonts.google.com/specimen/VT323), [Silkscreen](https://fonts.google.com/specimen/Silkscreen) e [Arimo](https://fonts.google.com/specimen/Arimo) (OFL).

## Licenza

Il codice di Sum Connex è distribuito con licenza [MIT](LICENSE). I componenti di terzi restano soggetti alle loro licenze.
