<p align="center">
  <img src="docs/banner.jpg" alt="Sum Connex" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/versione-0.9.0-c08000?style=for-the-badge&labelColor=00007b" alt="Versione 0.9.0">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0b7a78?style=for-the-badge&labelColor=00007b" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-0b7a78?style=for-the-badge&labelColor=00007b&logo=rust&logoColor=white" alt="Rust + Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licenza-MIT-0b7a78?style=for-the-badge&labelColor=00007b" alt="Licenza MIT"></a>
</p>

<p align="center">
  <b>Un solo programma per collegarsi a tutti gli apparecchi di casa</b><br>
  Terminale in un monitor a fosfori · file manager a due pannelli in stile Windows d'altri tempi · protocolli nuovi e vecchi
</p>

<p align="center">
  <a href="https://github.com/dravenbrigadier/sum-connex/releases/latest"><b>⬇ Scarica l'ultima versione</b></a> ·
  <a href="#schermate">Schermate</a> ·
  <a href="#funzioni">Funzioni</a> ·
  <a href="#protocolli">Protocolli</a> ·
  <a href="#tappe">Tappe</a> ·
  <a href="docs/ANALISI.md">Analisi tecnica</a> ·
  🇬🇧 <a href="README.en.md">English</a>
</p>

---

> [!NOTE]
> **Versione 0.9.0.** Oltre al terminale e ai file con SFTP ci sono le condivisioni Windows, la modifica diretta dei file, il quadro di controllo, la visita medica degli apparecchi, le copie delle configurazioni e un assistente con IA locale. Il resto arriva con le prossime [tappe](#tappe).

## In breve

<table>
<tr>
<td width="50%" valign="top">

### 🖥️ Terminale
SSH, Telnet, seriale e connessioni dirette dentro un monitor degli anni 70/80: vetro curvo, righe di scansione, fosfori verdi, ambra, bianchi o a colori e i caratteri originali di IBM e DEC.

</td>
<td width="50%" valign="top">

### 🗂️ File
Due pannelli affiancati, questo computer e l'apparecchio, con finestre di vetro e icone lucide, oppure con l'aspetto dei primi Windows. SFTP e condivisioni Windows, coda dei trasferimenti e modifica diretta.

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
<tr>
<td valign="top">

### 🎛️ Quadro di controllo
Lancette e spie: chi è acceso, carico, memoria, temperatura e dischi. Un avviso quando qualcosa smette di rispondere.

</td>
<td valign="top">

### 🤖 Assistente con IA locale
Spiega gli errori e propone comandi con Strata, Basalt, Ollama o LM Studio. Non esegue nulla e niente esce di casa.

</td>
</tr>
<tr>
<td valign="top">

### 🩺 Salute
Una visita che legge soltanto: dischi, RAID, temperature, servizi, aggiornamenti e sicurezza. Il diario prevede quando un disco si riempie.

</td>
<td valign="top">

### 🪜 Procedure guidate
Dici che cosa vuoi fare, l'IA prepara i passi, il programma li controlla e tu li approvi uno per uno.

</td>
</tr>
<tr>
<td valign="top">

### 🔁 Cartelle sincronizzate
Prima vedi che cosa verrebbe copiato, sostituito o tolto; parte solo dopo il tuo sì. Niente viene cancellato per sempre.

</td>
<td valign="top">

### 🖥️ Monitor affiancati, tunnel e Proxmox
Fino a quattro terminali vicini, servizi nascosti a un clic, macchine e container con console e avvio.

</td>
</tr>
</table>

## Schermate

Immagini della dimostrazione: apparecchi, indirizzi e file sono inventati.

<table>
<tr>
<td width="50%"><a href="docs/screenshots/02-terminale-verde.jpg"><img src="docs/screenshots/02-terminale-verde.jpg" alt="Terminale a fosfori verdi"></a><p align="center"><sub><b>Terminale</b> · fosfori verdi, sessioni come etichette in rilievo</sub></p></td>
<td width="50%"><a href="docs/screenshots/04-file.jpg"><img src="docs/screenshots/04-file.jpg" alt="File manager a due pannelli"></a><p align="center"><sub><b>File</b> · due pannelli, coda e tasti funzione</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/01-rete.jpg"><img src="docs/screenshots/01-rete.jpg" alt="Apparecchi della rete"></a><p align="center"><sub><b>Rete</b> · apparecchi per gruppo e servizi trovati</sub></p></td>
<td><a href="docs/screenshots/03-terminale-ambra.jpg"><img src="docs/screenshots/03-terminale-ambra.jpg" alt="Terminale a fosfori ambra"></a><p align="center"><sub><b>Terminale</b> · fosfori ambra, collegamento a uno switch</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/05-apparecchio.jpg"><img src="docs/screenshots/05-apparecchio.jpg" alt="Nuovo apparecchio"></a><p align="center"><sub><b>Schedario</b> · la scheda di un nuovo apparecchio</sub></p></td>
<td><a href="docs/screenshots/00-avvio.jpg"><img src="docs/screenshots/00-avvio.jpg" alt="Logo d'avvio"></a><p align="center"><sub><b>Avvio</b> · il fascio disegna il logo</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/06-quadro.jpg"><img src="docs/screenshots/06-quadro.jpg" alt="Quadro di controllo"></a><p align="center"><sub><b>Quadro</b> · lancette, spie e dischi</sub></p></td>
<td><a href="docs/screenshots/07-assistente.jpg"><img src="docs/screenshots/07-assistente.jpg" alt="Assistente accanto al terminale"></a><p align="center"><sub><b>Assistente</b> · accanto al terminale, monitor in legno</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/12-salute.jpg"><img src="docs/screenshots/12-salute.jpg" alt="Referto di un NAS"></a><p align="center"><sub><b>Salute</b> · ogni frase dell'IA porta al suo dato</sub></p></td>
<td><a href="docs/screenshots/13-procedura.jpg"><img src="docs/screenshots/13-procedura.jpg" alt="Procedura guidata"></a><p align="center"><sub><b>Procedure</b> · un passo alla volta, con il tuo consenso</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/14-monitor.jpg"><img src="docs/screenshots/14-monitor.jpg" alt="Quattro monitor affiancati"></a><p align="center"><sub><b>Monitor affiancati</b> · ognuno con i suoi fosfori</sub></p></td>
<td><a href="docs/screenshots/15-sincronizza.jpg"><img src="docs/screenshots/15-sincronizza.jpg" alt="Anteprima di una sincronizzazione"></a><p align="center"><sub><b>Sincronizzazione</b> · l'anteprima si approva riga per riga</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/16-proxmox.jpg"><img src="docs/screenshots/16-proxmox.jpg" alt="Macchine e container di Proxmox"></a><p align="center"><sub><b>Proxmox</b> · macchine e container di casa</sub></p></td>
<td></td>
</tr>
<tr>
<td><a href="docs/screenshots/08-classico.jpg"><img src="docs/screenshots/08-classico.jpg" alt="Aspetto Classico"></a><p align="center"><sub><b>Classico</b> · l'altro aspetto, da primi Windows</sub></p></td>
<td><a href="docs/screenshots/09-vt220.jpg"><img src="docs/screenshots/09-vt220.jpg" alt="Caratteri del DEC VT220"></a><p align="center"><sub><b>DEC VT220</b> · il carattere del 1983 a fosfori ambra</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/10-mac.jpg"><img src="docs/screenshots/10-mac.jpg" alt="Aspetto Mac anni 90"></a><p align="center"><sub><b>Mac anni 90</b> · schedario in grigio platino</sub></p></td>
<td><a href="docs/screenshots/11-mac-terminale.jpg"><img src="docs/screenshots/11-mac-terminale.jpg" alt="Monitor Platino 1999, nero su bianco"></a><p align="center"><sub><b>Mac anni 90</b> · monitor Platino 1999</sub></p></td>
</tr>
<tr>
<td><a href="docs/screenshots/17-amiga.jpg"><img src="docs/screenshots/17-amiga.jpg" alt="Aspetto Amiga"></a><p align="center"><sub><b>Amiga</b> · schedario in quattro colori</sub></p></td>
<td><a href="docs/screenshots/18-amiga-terminale.jpg"><img src="docs/screenshots/18-amiga-terminale.jpg" alt="Monitor Casa 1985, bianco su blu"></a><p align="center"><sub><b>Amiga</b> · monitor Casa 1985</sub></p></td>
</tr>
</table>

Aprendo `ui/index.html` nel browser parte una dimostrazione con dati simulati.

## Che cos'è

**Sum Connex** nasce da una domanda pratica: perché servono un programma per il terminale, uno per i file, uno per la porta seriale e una lista di indirizzi a parte? In una casa di oggi convivono NAS, router, switch, mini computer, centraline domotiche, stampanti e telecamere, ognuno con il suo modo di farsi raggiungere.

Il progetto prende come riferimento due programmi storici:

- **[PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/)** per il terminale: molti tipi di connessione, controllo minuzioso della sessione, compatibilità con apparecchi vecchi.
- **[WinSCP](https://github.com/winscp/winscp)** per i file: due pannelli, sincronizzazione, coda, modifica dei file remoti.

Sum Connex è scritto da zero in **Rust + Tauri** e non contiene il loro codice. Aggiunge la scoperta degli apparecchi, uno schedario unico e il passaggio immediato da terminale a file sulla stessa connessione.

## Funzioni

### Terminale
- **SSH-2** con password, chiavi OpenSSH e PuTTY (`.ppk`), verifica in due passaggi.
- Scambio di chiavi anche **post-quantistico** (ML-KEM e NTRU Prime) quando l'apparecchio lo supporta.
- **Telnet**, **porta seriale** (velocità, bit, parità, stop, controllo di flusso) e **TCP diretto**.
- Più sessioni insieme, 10.000 righe di storico, ricollegamento con Invio.
- Emulazione xterm con 256 colori e colori reali; a fosfori diventano sfumature della stessa tinta.
- Monitor regolabile: fosfori per ogni apparecchio, luminosità, righe, dimensione del testo e nove caratteri.
- **Caratteri originali**, punto per punto e con le proporzioni di allora: schede IBM MDA, CGA, EGA e VGA, terminale DEC VT220.
- Cinque monitor a scelta, suoni e schermo curvo facoltativi.
- **File accanto al terminale**, sullo stesso apparecchio: il pannello segue la cartella della shell quando questa la scrive nel titolo, come fanno Debian, Ubuntu e Raspberry Pi OS.
- **Comandi pronti** per ogni apparecchio, con conferma per quelli delicati.

### Aspetto
- **Vetro**: cornici trasparenti e riflessi, nello spirito dei desktop di fine anni 2000.
- **Classico**: grigio e blu dei primi anni 90. Si cambia da Opzioni.
- **Amiga**: blu, bianco, nero e arancio, come gli schermi a quattro colori di allora, con un carattere 8x8 disegnato per il progetto. Il suo monitor, *Casa 1985*, scrive in bianco su blu.
- **Mac anni 90**: grigio platino, barre a righe, pulsanti in rilievo, cartelle lavanda. Ha due monitor suoi, *Platino 1999* e *Compatto 1984*, con testo nero su bianco.

### File
- Due pannelli, ognuno su questo computer o su un apparecchio, con **SFTP** o con le **condivisioni Windows** (SMB 2 e 3). Si copia anche **da un apparecchio all'altro**.
- Tasti come nei file manager classici: F2 rinomina, F3 vedi, F4 modifica, F5 copia, F6 sposta, F7 cartella, F8 elimina, F9 terminale, F10 permessi. Funziona anche il trascinamento.
- Coda con due trasferimenti insieme, annullamento, conferma prima di sostituire, date conservate.
- Ogni file si scrive con un nome provvisorio e prende il posto del vecchio solo a copia completa.
- In locale si elimina nel Cestino.
- **Modifica diretta** dei file di testo: conserva la versione di prima e avvisa se nel frattempo il file è stato cambiato da altri.

### Schedario e rete
- Apparecchi divisi per gruppi, con icona, note e pannello web.
- **Cerca in rete** prova le porte più comuni sulla rete privata indicata. Parte solo su richiesta.
- Barra degli indirizzi: `ssh://utente@192.168.1.20`, `telnet://192.168.1.2`, `tcp://host:porta`, `COM3`.

### Quadro e copie
- **Quadro di controllo** per gli apparecchi scelti. Con SSH legge carico, memoria, temperatura e dischi senza installare nulla; per gli altri dice se rispondono.
- **Copie delle configurazioni** a mano, ogni giorno, settimana o mese: file, cartelle o la risposta di un comando. Si confrontano le versioni e si ripristinano. Le copie restano sul PC in `%APPDATA%\Sum Connex\copie`, **non cifrate**.

### Accensione dalla rete
- **Wake on LAN**: *Accendi* dalla scheda dell'apparecchio o dal quadro di controllo. Il programma aspetta che risponda e lo dice.
- L'indirizzo MAC si rileva con un clic mentre l'apparecchio è acceso. Se ne possono scrivere più di uno, per i NAS con più porte.
- Se un collegamento non riesce, dal terminale basta premere **A** per accendere l'apparecchio e collegarsi appena è pronto.
- Va attivato anche nelle impostazioni dell'apparecchio, che deve essere collegato con il cavo e nella stessa rete.

### Assistente
- Usa un'IA che gira in casa: **Strata**, **Basalt**, **Ollama**, LM Studio o un altro servizio compatibile con le API di **OpenAI** o di **Anthropic**. È spento finché non lo accendi da Opzioni.
- Trova da solo l'IA su qualsiasi porta di questo computer e, se glielo chiedi, sugli altri computer di casa. Dice se manca la chiave o se il modello si sta ancora caricando.
- Accetta solo indirizzi di questo computer o della rete privata.
- Legge il testo selezionato, o le ultime righe del terminale, solo quando lo chiedi. Nasconde le password riconoscibili, ma non può riconoscerle tutte.
- Il comando proposto si può scrivere nel terminale: **Invio lo premi tu**. Quelli rischiosi hanno un avviso.

### Cartelle sincronizzate
- *File*, poi **F11**. Tre modi: *Copia ciò che è nuovo*, *Specchio* e *Nei due versi*. Le coppie si possono salvare, ma non partono mai da sole.
- Il confronto legge soltanto. Un file è uguale se coincidono dimensione e data (con 2 secondi di tolleranza): il contenuto non viene letto.
- Ciò che viene tolto o sostituito va nel Cestino, su questo computer, o in `_Sum Connex conservati`, sugli apparecchi. Quella cartella occupa spazio e la svuoti tu.
- Ogni file si ricontrolla un attimo prima di toccarlo: se è cambiato dopo l'anteprima, resta com'è. Se una copia non riesce, non si toglie niente.
- Ciò che non si riesce a leggere, i collegamenti e i nomi che Windows non accetta non vengono toccati da nessuna delle due parti. Con la cartella di partenza vuota lo specchio si rifiuta.
- *Nei due versi* non ha memoria delle volte precedenti: un file eliminato da una parte sola torna indietro.

### Tunnel
Nella scheda di un apparecchio SSH. Portano su `127.0.0.1` di questo PC un servizio che l'apparecchio vede: gli altri computer della rete non possono usarli. Si chiudono con il programma.

### Proxmox
Spunta *È un server Proxmox* nella scheda. Passa da SSH con `pvesh`, `pct` e `qm`: serve root, oppure `sudo` senza password. La console dei container si apre nel terminale, quella delle macchine virtuali nel pannello web. Avvio e arresto chiedono sempre conferma, e solo sul nodo a cui sei collegato.

### Salute
- **Visita**: comandi fissi che **leggono soltanto**, uguali per tutti e visibili in [`salute.rs`](src/engine/salute.rs). Se l'utente può usare `sudo` senza password, o è root, legge anche SMART e registri; altrimenti scrive *non verificato*, senza supporre che vada bene. I dischi a riposo non vengono svegliati.
- I giudizi li danno **regole del programma**, non l'IA, quindi la visita funziona anche senza. I consigli mostrano comando, rischio e come tornare indietro.
- **Referto dell'IA**: spiega i dati e deve citarli. Il programma confronta ogni frase con i dati citati e segnala quelle senza fonte o con numeri che non tornano. È un controllo sui numeri, non sul ragionamento.
- **Scelte volute**: una porta aperta di proposito si segna come *voluta* e non dà più avvisi.
- **Diario**: una misura ogni 15 minuti mentre il programma è aperto, per gli apparecchi SSH del quadro. Dopo almeno una settimana prevede quando un disco si riempie, solo se l'andamento è chiaro.
- **Che cosa è cambiato**: riavvii, porte, servizi, contenitori, programmi e configurazioni in ordine di tempo; l'IA può proporre la causa più probabile.
- **Riepilogo del mattino**, spento finché non lo accendi: una visita al giorno, con un avviso solo se c'è qualcosa di nuovo o grave.
- **Procedure**: ogni passo aspetta la tua approvazione e si esegue identico a come lo vedi. Quelli su dischi, rete, firewall e utenti vengono rifiutati. L'IA che prepara i passi non riceve mai il testo dei registri, dove un estraneo potrebbe aver scritto istruzioni.
- **Non toccare**: un apparecchio segnato così si guarda solo da fuori, senza entrarci. Per gli switch vale sempre.
- Diario e visite restano sul PC in `%APPDATA%\Sum Connex\diario`, non cifrati.

### Sicurezza
- Password e frasi segrete nel **Gestore credenziali di Windows**. Se è pieno, in un file **cifrato da Windows** (DPAPI) che solo il tuo utente su quel computer può leggere. Mai in chiaro.
- Al primo collegamento mostra l'impronta dell'host; se poi cambia, **blocca** prima di inviare la password.
- Le cifrature superate si abilitano **solo per il singolo apparecchio**.
- I nomi di file ricevuti dai server vengono controllati prima di scriverli sul disco.
- Nessuna telemetria e nessun account.

### In arrivo
- Altri protocolli per i file, ripresa dei trasferimenti.
- Tunnel dall'apparecchio verso il PC, host intermedi, agente delle chiavi, registrazione su file.
- Importazione delle sessioni di PuTTY e WinSCP.
- Riconoscimento degli apparecchi.

## Protocolli

| Ambito | Protocolli | Tappa |
|---|---|:---:|
| Terminale | SSH-2, Telnet, seriale, TCP diretto | 1 |
| File | SFTP, SMB 2/3 | 1, 2 |
| File | SCP, FTP, FTPS, WebDAV, S3 | 2 |
| Accensione | Wake on LAN | 3 |
| Scoperta | ARP, mDNS, SSDP/UPnP, WS-Discovery, NetBIOS, SNMP | 3 |
| D'epoca | rlogin, SUPDUP, TFTP, NFS 3, XMODEM, YMODEM, ZMODEM | 4 |
| Schermo remoto | VNC, RDP | 5 |
| Da valutare | SSH-1, Mosh, MQTT, Bluetooth seriale | — |

### Che cosa non può fare
Sum Connex si collega agli apparecchi che offrono almeno un servizio di rete o una porta seriale, con le tue credenziali. Molti dispositivi domestici (lampadine, elettrodomestici, TV) parlano solo con il cloud del produttore: in quel caso il programma li riconosce e li elenca, ma non può aprire un terminale che non esiste.

## Tappe

- [x] **0. Progetto**: studio di PuTTY e WinSCP, scelte tecniche, prototipo dell'interfaccia
- [x] **1. Base**: terminale SSH, Telnet, seriale e TCP; file con SFTP; schedario e credenziali
- [ ] **2. File**: condivisioni Windows, coda e modifica remota sono pronte; mancano altri protocolli
- [ ] **3. Rete**: il Wake on LAN è pronto; mancano scoperta degli apparecchi e riconoscimento dei servizi
- [ ] **4. D'epoca**: protocolli storici e trasferimenti su seriale
- [ ] **5. Schermo remoto e accesso da fuori**: VNC, RDP, host intermedi, VPN già presenti sul PC
- [ ] **6. Versione 1.0**: interfaccia in inglese (installer e aggiornamento sono già pronti)

## Installazione

Scarica `SumConnex-Setup-<versione>.exe` dalle [Release](https://github.com/dravenbrigadier/sum-connex/releases/latest) ed eseguilo. Servono Windows 10 o 11 a 64 bit; non servono i permessi di amministratore.

- Il programma va in `%LOCALAPPDATA%\Programs\Sum Connex`.
- Schedario, chiavi degli host e opzioni stanno in `%APPDATA%\Sum Connex`, le password nel Gestore credenziali o, se è pieno, cifrate in `segreti.dat`.
- Si disinstalla da *Impostazioni › App installate*. I dati restano, a meno che tu scelga di cancellarli.

> L'installer non ha una firma digitale: al primo avvio Windows può mostrare "PC protetto da Windows". Si prosegue con *Ulteriori informazioni › Esegui comunque*.

## Aggiornamenti

A ogni avvio Sum Connex guarda se nelle Release c'è una versione più recente. Se c'è te la propone da solo; se scegli *Più tardi* resta un pulsante in alto. Con un clic scarica l'installer, ne controlla l'impronta SHA-256, si chiude, si aggiorna e si riapre. Il controllo si può spegnere, o fare a mano, da **Opzioni**.

## Compilare dai sorgenti

Requisiti: [Rust](https://rustup.rs) stable.

```powershell
git clone https://github.com/dravenbrigadier/sum-connex.git
cd sum-connex
cargo build --release
```

- `build.bat` compila e copia il programma nella cartella del progetto.
- `build_setup.bat` compila e crea l'installer con [NSIS](https://nsis.sourceforge.io) (`winget install NSIS.NSIS`).

### Pubblicare una nuova versione
1. Aumenta la versione in `Cargo.toml` e `tauri.conf.json`, e aggiungi le novità in `CHANGELOG.md`.
2. Crea l'installer: `SumConnex-Setup-<versione>.exe`.
3. Su GitHub crea una Release con tag `v<versione>` e allega l'installer senza cambiargli nome. I programmi già installati la trovano da soli.

### Collaudo
Le prove usano server veri: OpenSSH (recente, solo chiavi e con cifrature superate), telnetd, una porta seriale virtuale e Samba. Su Ubuntu, come root:

```bash
SUM_TEST=/tmp/sum-test tests/server.sh
SUM_TEST=/tmp/sum-test cargo test
```

## Struttura del progetto

```
src/main.rs           comandi Tauri (ponte tra interfaccia e motore)
src/engine/
  session.rs          sessioni del terminale, Telnet e TCP, freno per le uscite enormi
  ssh.rs              connessione, chiave dell'host, accesso
  telnet.rs           negoziazione Telnet
  serial.rs           porta seriale
  files.rs            file locali, SFTP e SMB con le stesse operazioni
  smb.rs              condivisioni Windows
  copies.rs           versioni dei file modificati e copie delle configurazioni
  monitor.rs          stato degli apparecchi per il quadro
  ai.rs               assistente con IA locale
  salute.rs           visita: comandi che leggono e regole per i giudizi
  diario.rs           misure nel tempo, previsioni e cambiamenti
  medico.rs           referto dell'IA e controllo delle sue frasi, riepilogo del mattino
  procedura.rs        procedure guidate: controllo dei comandi, un passo alla volta
  sincro.rs           cartelle sincronizzate: confronto, anteprima, esecuzione
  tunnel.rs           porte di questo PC che arrivano a un servizio dentro SSH
  proxmox.rs          elenco, avvio e arresto di macchine e container
  transfer.rs         coda dei trasferimenti
  book.rs, secrets.rs schedario e credenziali
  scan.rs             ricerca in rete
  wol.rs              accensione dalla rete
  update.rs           aggiornamento dalle Release di GitHub
ui/                   interfaccia (HTML, CSS e JavaScript senza framework)
  demo.js, demo-salute.js, demo-lab.js  motore simulato per la dimostrazione nel browser
installer/            script e immagini dell'installer (NSIS)
tests/                collaudo con server veri
tools/cornici.py      prepara i caratteri del terminale, con linee e blocchi
tools/bit.py          disegna "Sum Bit", il carattere dell'aspetto Mac anni 90
tools/otto.py         disegna "Sum Otto", il carattere 8x8 dell'aspetto Amiga
tools/rom.py          trasforma i caratteri originali dei terminali, punto per punto
docs/ANALISI.md       studio di PuTTY e WinSCP, architettura e rischi
```

## Riconoscimenti

Grazie a Simon Tatham e agli autori di [PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/), e a Martin Přikryl e agli autori di [WinSCP](https://winscp.net), che sono il punto di riferimento del progetto. Sum Connex è indipendente e non è affiliato a nessuno dei due.

Il programma usa [Tauri](https://tauri.app), [russh](https://github.com/Eugeny/russh), [smb2](https://crates.io/crates/smb2), [xterm.js](https://xtermjs.org) e i caratteri [IBM Plex Mono](https://github.com/IBM/plex) (qui adattato con il nome "Sum Nitido"), [VT323](https://fonts.google.com/specimen/VT323), [Silkscreen](https://fonts.google.com/specimen/Silkscreen) e [Arimo](https://fonts.google.com/specimen/Arimo) (OFL), [3270font](https://github.com/rbanffy/3270font) (BSD), [Glass TTY VT220](https://github.com/svofski/glasstty) (pubblico dominio). I caratteri delle schede IBM vengono dalla [raccolta di VileR](https://github.com/viler-int10h/vga-text-mode-fonts); i dettagli sono in `ui/fonts/LICENSE-ibm.txt`. IBM, DEC, Amiga, Mac e Windows sono marchi dei rispettivi proprietari, estranei al progetto.

Le versioni sono descritte in [CHANGELOG.md](CHANGELOG.md).

## Licenza

Il codice di Sum Connex è distribuito con licenza [MIT](LICENSE). I componenti di terzi restano soggetti alle loro licenze.
