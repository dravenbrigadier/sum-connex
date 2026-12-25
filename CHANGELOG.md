# Novità

## 0.10.1 (25 dicembre 2026)

- **Controllo degli aggiornamenti a ogni avvio**, non più una volta al giorno. Se c'è una versione nuova il programma la propone da solo; con *Più tardi* resta il pulsante in alto. Se la rete non è ancora pronta, riprova.

## 0.10.0 (25 dicembre 2026)

- **Aspetto Amiga**: quattro colori soli, blu, bianco, nero e arancio, finestre a righe e un carattere 8x8 disegnato per il progetto, utilizzabile anche nel terminale. Ha il suo monitor, *Casa 1985*, con testo bianco su blu.
- **Aspetto Mac anni 90**, al posto di quello in bianco e nero: grigio platino, barre a righe, pulsanti in rilievo e cartelle lavanda. Il monitor è *Platino 1999*; il *Compatto 1984* resta tra le scelte.
- Ogni aspetto ricorda il proprio monitor; i monitor Amiga e Mac ricordano anche i fosfori.

## 0.9.0 (24 dicembre 2026)

- **Cartelle sincronizzate** (*File*, F11): copia del nuovo, specchio o nei due versi, tra PC, SFTP e condivisioni Windows. Vedi prima ogni modifica e parte solo dopo la tua conferma. Ciò che viene tolto o sostituito resta recuperabile.
- **Monitor affiancati**: uno, due o quattro terminali vicini, ognuno con i suoi fosfori. All'avvio puoi riaprire le ultime sessioni con un clic.
- **Tunnel**: apri dal PC un pannello o un database che ascolta solo dentro il suo apparecchio. *Trova servizi* li cerca per te.
- **Proxmox**: macchine e container con memoria, disco e tempo di attività, console dei container nel terminale, avvio e arresto sempre con conferma.

## 0.8.0 (23 dicembre 2026)

- **Salute**, una sezione nuova: la visita controlla dischi, RAID, temperature, servizi, errori, aggiornamenti e porte aperte. Legge soltanto e dice chiaramente che cosa non ha potuto verificare.
- **Consigli** con il comando pronto, il rischio e come tornare indietro. Il comando si scrive nel terminale: Invio lo premi tu.
- **Referto con l'IA locale**: ogni frase cita il dato da cui nasce e il programma segnala quelle che non tornano.
- **Diario** con grafici, previsione di quando un disco si riempie e avviso se un apparecchio scalda più del solito.
- **Che cosa è cambiato**: riavvii, porte, servizi, programmi e configurazioni in ordine di tempo, con la causa probabile secondo l'IA.
- **Riepilogo del mattino**, da accendere se lo vuoi: avvisa solo se c'è qualcosa di nuovo o grave.
- **Procedure guidate**: l'IA prepara i passi, il programma rifiuta quelli pericolosi e tu approvi gli altri uno per uno.
- **Scelte volute**, per non ricevere avvisi su ciò che hai deciso tu, e **Non toccare**, per gli apparecchi da guardare solo da fuori. Per gli switch vale sempre.

## 0.7.1 (23 dicembre 2026)

- **Password e chiavi si salvano anche quando il Gestore credenziali di Windows è pieno** ("Windows error code 8"): in quel caso vanno in un file cifrato da Windows, leggibile solo dal tuo utente su quel computer.

## 0.7.0 (23 dicembre 2026)

- **L'assistente trova l'IA su qualsiasi porta**: controlla tutte quelle aperte su questo computer, non più solo tre. Trova così anche il Basalt con interfaccia per Windows, che usa la 7232.
- **Formato OpenAI o Anthropic**, scelto in automatico o a mano.
- *Cerca nella rete di casa*, per un'IA che gira su un altro computer.
- *Prova* controlla un indirizzo prima di salvarlo. Si può incollare anche intero, con `/v1/chat/completions` o `/v1/messages`.
- Un'IA protetta da chiave, o che sta caricando il modello, non viene più ignorata: il programma lo dice.
- Se il modello non è indicato usa quello già caricato, senza farne caricare un altro.
- Corretto `localhost`, che su Windows poteva puntare all'indirizzo sbagliato.
- Annullando una copia verso una condivisione Windows non resta più, in rari casi, un file provvisorio `.part`.

## 0.6.0 (23 dicembre 2026)

- **Aspetto Mac anni 80**: solo bianco, nero e retini, barra dei menu, finestre con la barra a righe, icone a un bit. Si sceglie da Opzioni, accanto a Vetro e Classico.
- **Monitor Compatto 1984**, solo con questo aspetto: tutto in uno, con la fessura del dischetto e il nuovo fosforo *Carta*, nero su bianco.
- **Sum Bit**, un carattere a punti disegnato per questo aspetto, con tutte le lettere accentate.

## 0.5.0 (23 dicembre 2026)

- **Accensione dalla rete (Wake on LAN)**: pulsante *Accendi* nella scheda dell'apparecchio e nel quadro di controllo. Il programma aspetta che risponda e avvisa quando è pronto.
- L'indirizzo MAC si rileva con un clic; se ne possono indicare più di uno.
- Se un collegamento non riesce perché l'apparecchio è spento, dal terminale basta premere **A** per accenderlo e collegarsi appena risponde.
- Il quadro non avvisa più per gli apparecchi già spenti all'avvio, ma solo per quelli che smettono di rispondere.

## 0.4.1 (23 dicembre 2026)

- Corretto il riquadro *Trasferimenti*, che con molti file copriva l'elenco: ora ogni pannello scorre al suo interno.
- Quando non ci sono trasferimenti il riquadro si riduce e lascia più spazio ai file.
- Le icone non spuntano più sopra l'intestazione dell'elenco durante lo scorrimento.

## 0.4.0 (23 dicembre 2026)

- **Aspetto Vetro**: cornici trasparenti, riflessi, sfondo azzurro e icone ridisegnate. L'aspetto di prima resta e si chiama *Classico*: si cambia da Opzioni.
- **Monitor Ufficio 1981**: scatola squadrata grigio caldo, cornice profonda e manopole che girano. È il nuovo monitor iniziale; gli altri quattro restano.
- **Caratteri originali** dei terminali, punto per punto e con le proporzioni di allora: IBM 5151 (scheda MDA), CGA, EGA, VGA e DEC VT220. Si scelgono dal menu *Carattere* sul monitor.
- Con questi caratteri le righe scure dello schermo seguono i punti delle lettere.

## 0.3.0 (23 dicembre 2026)

- **Condivisioni Windows (SMB 2 e 3)** nei due pannelli, da sole o accanto a SSH sullo stesso apparecchio, come nei NAS.
- **Modifica diretta** dei file con F4. La versione di prima resta tra le copie e il programma avvisa se il file è cambiato nel frattempo. I permessi passano a F10.
- **File accanto al terminale**: stesso apparecchio, e il pannello segue la cartella in cui ti trovi.
- **Comandi pronti** per ogni apparecchio, con conferma per quelli delicati.
- **Quadro di controllo**: spie, lancette per carico, memoria e temperatura, spazio sui dischi e avviso quando un apparecchio non risponde.
- **Copie delle configurazioni**, a mano o periodiche, con confronto tra versioni e ripristino.
- **Assistente con IA locale**: Strata, Basalt, Ollama, LM Studio o servizi compatibili. Spento all'inizio; spiega e propone, non esegue.
- **Quattro monitor** (avorio, nero, legno, arancio): si cambiano con la targhetta sul monitor. Suoni e schermo curvo si accendono da Opzioni.

## 0.2.1 (22 dicembre 2026)

- **Caratteri ad alta definizione** nel terminale. Il nuovo pulsante *Carattere* sul monitor passa da *Nitido* a *Pixel* (quello di prima) e *3270*, ispirato ai terminali dei mainframe.
- **Logo d'avvio**: il monitor si accende e il fascio disegna la sigma. Un clic o un tasto lo saltano; si spegne da Opzioni.
- Corretta la lettera "f", che restava staccata dalle altre.
- Il grassetto non è più sbavato e il testo su fondo chiaro si legge meglio.
- Righe del monitor più leggere all'inizio; il cursore *Righe* le regola come prima.
- Programma e installer più piccoli.

## 0.2.0 (22 dicembre 2026)

- **Installer**: installazione per l'utente, senza permessi di amministratore, con collegamenti nel menu Start e sul desktop e disinstallazione da *App installate*.
- **Aggiornamento automatico**: il programma cerca da solo le nuove versioni nelle Release di GitHub, le scarica, controlla l'impronta SHA-256, si aggiorna e si riapre.
- **Opzioni**: controllo degli aggiornamenti, attivo o spento, e chiave di accesso GitHub per il repository privato.
- La disinstallazione conserva schedario e password, a meno che si chieda di cancellarli.

## 0.1.0 (22 dicembre 2026)

Prima versione con connessioni vere.

- **Terminale**: SSH-2, Telnet, porta seriale e TCP diretto; più sessioni insieme, storico di 10.000 righe, ricollegamento con Invio.
- **Accesso SSH**: password, chiavi OpenSSH e `.ppk`, verifica in due passaggi, controllo della chiave dell'host.
- **File**: SFTP a due pannelli, coda con due trasferimenti insieme, conferma prima di sostituire, copia anche tra due apparecchi, permessi, anteprima dei testi.
- **Schedario**: apparecchi divisi per gruppi, password nel Gestore credenziali di Windows.
- **Rete**: ricerca semplice degli apparecchi accesi.
- **Monitor**: fosfori verdi, ambra, bianchi o a colori; luminosità, righe e dimensione del testo; linee e cornici per i programmi a menu.
