//! Collaudo con server veri: OpenSSH, telnetd e porte seriali virtuali (socat).
//! Solo Linux. Preparazione: tests/server.sh avvia i server e imposta SUM_TEST.
#![cfg(unix)]
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use sumconnex::engine::{ai, book::{Device, Tunnel, Wanted}, copies, diario, medico, procedura, salute, files, monitor, proxmox, scan, sincro, tunnel, secrets::Secrets, session, ssh, transfer, wol, Core, Ui};

type Reply = Box<dyn Fn(&Value) -> Option<Vec<String>> + Send + Sync>;
#[derive(Clone)]
struct Fake {
    log: Arc<Mutex<Vec<(String, Value)>>>,
    core: Arc<OnceLock<Arc<Core>>>,
    reply: Arc<Reply>,
    ack: bool,
}
impl Ui for Fake {
    fn emit(&self, e: &str, v: Value) {
        self.log.lock().unwrap().push((e.into(), v.clone()));
        if e == "ask" {
            let (s, c) = (self.reply.clone(), self.core.get().unwrap().clone());
            tokio::spawn(async move {
                let r = s(&v);
                // "mai": l'utente non risponde
                if r.as_deref() != Some(&["mai".to_string()]) {
                    c.answer(v["id"].as_u64().unwrap(), r)
                }
            });
        } else if e == "out" && self.ack {
            let c = self.core.get().unwrap().clone();
            tokio::spawn(async move { session::ack(&c, v["sid"].as_u64().unwrap() as u32, STANDARD.decode(v["b64"].as_str().unwrap()).unwrap().len()) });
        }
    }
}
impl Fake {
    fn text(&self, sid: u32) -> String {
        let l = self.log.lock().unwrap();
        let b: Vec<u8> = l.iter().filter(|(e, v)| e == "out" && v["sid"] == sid).flat_map(|(_, v)| STANDARD.decode(v["b64"].as_str().unwrap()).unwrap()).collect();
        String::from_utf8_lossy(&b).into_owned()
    }
    fn count(&self, kind: &str) -> usize {
        self.log.lock().unwrap().iter().filter(|(e, v)| e == "ask" && v["kind"] == kind).count()
    }
    async fn until(&self, what: &str, f: impl Fn(&Fake) -> bool) {
        let t = Instant::now();
        while !f(self) {
            if t.elapsed() > Duration::from_secs(20) {
                let l = self.log.lock().unwrap();
                panic!("mai arrivato: {what}\n{:?}", &l[l.len().saturating_sub(12)..]);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
    fn state(&self, sid: u32) -> Option<(String, String)> {
        let l = self.log.lock().unwrap();
        l.iter().rev().find(|(e, v)| e == "session" && v["sid"] == sid).map(|(_, v)| (v["state"].as_str().unwrap().into(), v["text"].as_str().unwrap().into()))
    }
    async fn job(&self, id: u64) -> (String, String) {
        self.until("fine lavoro", |f| f.jobs(id).is_some()).await;
        self.jobs(id).unwrap()
    }
    fn jobs(&self, id: u64) -> Option<(String, String)> {
        let l = self.log.lock().unwrap();
        l.iter().find(|(e, v)| e == "job" && v["id"] == id && ["done", "error", "stopped"].contains(&v["state"].as_str().unwrap())).map(|(_, v)| (v["state"].as_str().unwrap().into(), v["text"].as_str().unwrap().into()))
    }
}

fn setup(ack: bool, reply: impl Fn(&Value) -> Option<Vec<String>> + Send + Sync + 'static) -> (Arc<Core>, Fake, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let f = Fake { log: Default::default(), core: Default::default(), reply: Arc::new(Box::new(reply)), ack };
    let c = Core::new(Box::new(f.clone()), dir.path().join("cfg"), Secrets::Memory(Default::default())).unwrap();
    let _ = f.core.set(c.clone());
    (c, f, dir)
}
fn std_reply(v: &Value) -> Option<Vec<String>> {
    Some(match v["kind"].as_str().unwrap() {
        "hostkey" => vec!["save".into()],
        "password" => vec!["segreta1".into(), "save".into()],
        "passphrase" => vec!["frase".into()],
        "conflict" => vec!["over".into()],
        _ => return None,
    })
}
fn dev(id: &str, proto: &str, port: u16) -> Device {
    Device { id: id.into(), name: id.into(), proto: proto.into(), host: "127.0.0.1".into(), port, user: "prova".into(), ..Default::default() }
}
fn t() -> String {
    std::env::var("SUM_TEST").expect("avvia tests/server.sh")
}

#[tokio::test(flavor = "multi_thread")]
async fn ssh_password_terminale_e_file_sulla_stessa_connessione() {
    let (c, f, _d) = setup(true, std_reply);
    let d = dev("nuovo", "ssh", 2201);
    session::open(&c, 1, d.clone(), 100, 30);
    f.until("aperta", |f| f.state(1).is_some_and(|s| s.0 == "open")).await;
    println!("{:?}", f.state(1));
    assert!(f.state(1).unwrap().1.contains("SSH-2"));
    session::send(&c, 1, session::Cmd::Data(b"stty size; echo $TERM; echo per\xc3\xb2\r".to_vec())).unwrap();
    f.until("dimensioni", |f| f.text(1).contains("30 100") && f.text(1).contains("xterm-256color") && f.text(1).contains("\nperò")).await;
    session::send(&c, 1, session::Cmd::Resize(132, 40)).unwrap();
    session::send(&c, 1, session::Cmd::Data(b"sleep 0.2; stty size\r".to_vec())).unwrap();
    f.until("ridimensiona", |f| f.text(1).contains("40 132")).await;
    let fs = files::get(&c, Some(&d)).await.unwrap();
    assert!(fs.list("").await.unwrap().path.contains("prova"));
    assert_eq!((f.count("password"), f.count("hostkey")), (1, 1), "una sola connessione, una sola domanda");
    session::send(&c, 1, session::Cmd::Data(b"exit\r".to_vec())).unwrap();
    f.until("chiusa", |f| f.state(1).is_some_and(|s| s.0 == "closed")).await;
    // Password e chiave host ora sono note
    c.sftp.lock().await.clear();
    drop(fs);
    tokio::time::sleep(Duration::from_millis(300)).await;
    ssh::connect(&c, &d).await.unwrap();
    assert_eq!((f.count("password"), f.count("hostkey")), (1, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn ssh_uscita_enorme_e_ctrl_c() {
    // Nessuno legge: l'uscita si ferma, ma Ctrl+C deve passare
    let (c, f, _d) = setup(false, std_reply);
    session::open(&c, 1, dev("flusso", "ssh", 2201), 80, 24);
    f.until("aperta", |f| f.state(1).is_some_and(|s| s.0 == "open")).await;
    session::send(&c, 1, session::Cmd::Data(b"yes 0123456789; echo FI''NE\r".to_vec())).unwrap();
    f.until("dati", |f| f.text(1).len() > 400_000).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let n = f.text(1).len();
    assert!(n < 900_000, "freno assente: {n}");
    session::send(&c, 1, session::Cmd::Data(vec![3])).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    for _ in 0..400 {
        session::ack(&c, 1, 1 << 20);
        tokio::time::sleep(Duration::from_millis(10)).await;
        if f.text(1).contains("FINE") || f.text(1).contains("^C") {
            return;
        }
    }
    panic!("Ctrl+C non arrivato");
}

#[tokio::test(flavor = "multi_thread")]
async fn ssh_chiavi() {
    for k in ["ed", "ed_cifrata", "rsa.ppk", "rsa"] {
        let (c, f, _d) = setup(true, std_reply);
        let mut d = dev("chiave", "ssh", 2202);
        d.key_path = format!("{}/chiavi/{k}", t());
        ssh::connect(&c, &d).await.unwrap_or_else(|e| panic!("{k}: {e}"));
        assert_eq!(f.count("password"), 0);
    }
    let (c, _, _d) = setup(true, std_reply);
    let mut d = dev("chiave", "ssh", 2202);
    let e = ssh::connect(&c, &d).await.err().unwrap();
    assert!(e.contains("serve una chiave"), "{e}");
    d.key_path = format!("{}/chiavi/ed.pub", t());
    assert!(ssh::connect(&c, &d).await.err().unwrap().contains("pubblica"));
}

#[tokio::test(flavor = "multi_thread")]
async fn ssh_vecchio_solo_se_permesso() {
    let (c, f, _d) = setup(true, std_reply);
    let mut d = dev("vecchio", "ssh", 2203);
    let e = ssh::connect(&c, &d).await.err().unwrap();
    assert!(e.contains("superate"), "{e}");
    assert_eq!(f.count("password"), 0);
    d.legacy = true;
    let k = ssh::connect(&c, &d).await.unwrap();
    println!("{}", k.info.lock().unwrap());
    assert!(k.info.lock().unwrap().contains("group1-sha1"));
}

#[tokio::test(flavor = "multi_thread")]
async fn ssh_chiave_host_cambiata() {
    let (c, f, _d) = setup(true, std_reply);
    let d = dev("x", "ssh", 2201);
    c.book.set_host_key("127.0.0.1:2201", Some(sumconnex::engine::book::HostKey { algo: "ssh-ed25519".into(), fingerprint: "SHA256:falsa".into() })).unwrap();
    let e = ssh::connect(&c, &d).await.err().unwrap();
    assert!(e.contains("è cambiata"), "{e}");
    assert_eq!(f.count("password") + f.count("hostkey"), 0, "la password non deve partire");
}

#[tokio::test(flavor = "multi_thread")]
async fn ssh_password_sbagliata_e_annulla() {
    let (c, f, _d) = setup(true, |v| match v["kind"].as_str().unwrap() {
        "hostkey" => Some(vec!["once".into()]),
        _ if v["retry"] == true => None,
        _ => Some(vec!["errata".into(), "save".into()]),
    });
    let e = ssh::connect(&c, &dev("p", "ssh", 2201)).await.err().unwrap();
    assert!(e.contains("annullato"), "{e}");
    assert_eq!(f.count("password"), 2);
    assert!(c.secrets.get("pw:p").is_none(), "una password errata non va salvata");
    assert!(c.book.host_key("127.0.0.1:2201").is_none());
    let e = ssh::connect(&c, &dev("q", "ssh", 2299)).await.err().unwrap();
    assert!(e.contains("rifiutato"), "{e}");
}

#[tokio::test(flavor = "multi_thread")]
async fn sftp_trasferimenti() {
    let (c, f, dir) = setup(true, std_reply);
    let d = dev("nas", "ssh", 2201);
    let r = files::get(&c, Some(&d)).await.unwrap();
    let l = files::Fs::Local;
    let home = r.list("").await.unwrap().path;
    let base = r.join(&home, &format!("prova-{}", std::process::id()));
    r.mkdir(&base).await.unwrap();

    let src = dir.path().join("Cartella però");
    std::fs::create_dir_all(src.join("dentro/vuota")).unwrap();
    let big: Vec<u8> = (0..60_000_000u32).map(|i| (i.wrapping_mul(2654435761) >> 24) as u8).collect();
    std::fs::write(src.join("grande.bin"), &big).unwrap();
    std::fs::write(src.join("dentro/nota.txt"), "ciao\n").unwrap();
    std::fs::write(src.join("vuoto"), "").unwrap();
    let s = src.to_string_lossy().to_string();

    let t0 = Instant::now();
    let j = transfer::start(&c, l.clone(), vec![s.clone()], r.clone(), base.clone(), "".into(), false);
    assert_eq!(f.job(j).await, ("done".into(), "Fatto".into()));
    println!("invio 60 MB: {:?}", t0.elapsed());
    let back = dir.path().join("ritorno");
    std::fs::create_dir(&back).unwrap();
    let t0 = Instant::now();
    let rp = r.join(&base, "Cartella però");
    let j = transfer::start(&c, r.clone(), vec![rp.clone()], l.clone(), back.to_string_lossy().into(), "".into(), false);
    assert_eq!(f.job(j).await.0, "done");
    println!("ricezione 60 MB: {:?}", t0.elapsed());
    let b = back.join("Cartella però");
    assert!(std::fs::read(b.join("grande.bin")).unwrap() == big);
    assert!(b.join("dentro/vuota").is_dir());
    assert_eq!(std::fs::metadata(b.join("vuoto")).unwrap().len(), 0);
    let secs = |p: std::path::PathBuf| std::fs::metadata(p).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    assert_eq!(secs(b.join("dentro/nota.txt")), secs(src.join("dentro/nota.txt")));

    // Sostituzione con conferma
    std::fs::write(src.join("dentro/nota.txt"), "nuovo testo\n").unwrap();
    let j = transfer::start(&c, l.clone(), vec![src.join("dentro/nota.txt").to_string_lossy().into()], r.clone(), r.join(&rp, "dentro"), "".into(), false);
    assert_eq!(f.job(j).await.0, "done");
    assert_eq!(f.count("conflict"), 1);
    assert_eq!(r.peek(&r.join(&rp, "dentro/nota.txt")).await.unwrap().0, "nuovo testo\n");
    assert!(r.peek(&r.join(&rp, "grande.bin")).await.is_err());

    // Annullamento: nessun resto
    let j = transfer::start(&c, l.clone(), vec![src.join("grande.bin").to_string_lossy().into()], r.clone(), base.clone(), "".into(), false);
    tokio::time::sleep(Duration::from_millis(40)).await;
    transfer::cancel(&c, j);
    assert_eq!(f.job(j).await.0, "stopped");
    assert_eq!(r.list(&base).await.unwrap().entries.len(), 1);

    // Copia dentro sé stessa
    let j = transfer::start(&c, r.clone(), vec![rp.clone()], r.clone(), rp.clone(), "".into(), false);
    assert_eq!(f.job(j).await.0, "error");

    // Permessi, rinomina, spostamento
    let n = r.join(&rp, "dentro/nota.txt");
    r.chmod(&n, 0o640).await.unwrap();
    assert_eq!(r.stat(&n).await.unwrap().unwrap().mode, "rw-r-----");
    assert!(r.rename(&n, &r.join(&rp, "vuoto")).await.is_err(), "non deve coprire un file");
    r.rename(&n, &r.join(&rp, "dentro/altro.txt")).await.unwrap();
    let j = transfer::start(&c, r.clone(), vec![r.join(&rp, "dentro/altro.txt")], l.clone(), dir.path().to_string_lossy().into(), "".into(), true);
    assert_eq!(f.job(j).await.0, "done");
    assert!(r.stat(&r.join(&rp, "dentro/altro.txt")).await.unwrap().is_none());

    // L'eliminazione non segue i collegamenti
    let safe = dir.path().join("intoccabile");
    std::fs::create_dir(&safe).unwrap();
    std::fs::write(safe.join("f"), "x").unwrap();
    if let files::Fs::Sftp(x) = &r {
        x.s.symlink(r.join(&rp, "legame"), safe.to_string_lossy().to_string()).await.ok();
        x.s.symlink(safe.to_string_lossy().to_string(), r.join(&rp, "legame2")).await.ok();
    }
    r.delete(&base).await.unwrap();
    assert!(r.stat(&base).await.unwrap().is_none());
    assert!(safe.join("f").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn telnet_vero() {
    let (c, f, _d) = setup(true, std_reply);
    session::open(&c, 5, dev("tn", "telnet", 2323), 90, 28);
    f.until("login", |f| f.text(5).contains("login:")).await;
    session::send(&c, 5, session::Cmd::Data(b"prova\r".to_vec())).unwrap();
    f.until("password", |f| f.text(5).contains("Password:")).await;
    session::send(&c, 5, session::Cmd::Data(b"segreta1\r".to_vec())).unwrap();
    f.until("prompt", |f| f.text(5).contains("$ ")).await;
    assert!(!f.text(5).contains("segreta1"));
    session::send(&c, 5, session::Cmd::Data(b"stty size; echo T=$TERM\r".to_vec())).unwrap();
    f.until("dimensioni", |f| f.text(5).contains("28 90") && f.text(5).contains("T=xterm-256color")).await;
    session::send(&c, 5, session::Cmd::Data(b"exit\r".to_vec())).unwrap();
    f.until("chiusa", |f| f.state(5).is_some_and(|s| s.0 == "closed")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn tcp_diretto() {
    let (c, f, _d) = setup(true, std_reply);
    session::open(&c, 6, dev("eco", "tcp", 2324), 80, 24);
    f.until("aperta", |f| f.state(6).is_some_and(|s| s.0 == "open")).await;
    session::send(&c, 6, session::Cmd::Data(b"cias\x7fo\r".to_vec())).unwrap();
    f.until("eco", |f| f.text(6).ends_with("\r\nciao\r\n")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn seriale() {
    let (c, f, _d) = setup(true, std_reply);
    let mut d = dev("com", "serial", 0);
    d.host = format!("{}/ttyA", t());
    d.baud = 9600;
    session::open(&c, 7, d.clone(), 80, 24);
    f.until("aperta", |f| f.state(7).is_some_and(|s| s.0 == "open" || s.0 == "error")).await;
    println!("{:?}", f.state(7));
    session::send(&c, 7, session::Cmd::Data(b"ciao\r".to_vec())).unwrap();
    f.until("eco", |f| f.text(7).contains("ciao")).await;
    session::close(&c, 7);
    d.host = "/dev/nonesiste".into();
    session::open(&c, 8, d, 80, 24);
    f.until("errore", |f| f.state(8).is_some_and(|s| s.0 == "error" && s.1.contains("non esiste"))).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn chiudere_mentre_si_attende_la_password() {
    let (c, f, _d) = setup(true, |v| if v["kind"] == "hostkey" { Some(vec!["once".into()]) } else { Some(vec!["mai".into()]) });
    session::open(&c, 9, dev("z", "ssh", 2201), 80, 24);
    f.until("domanda", |f| f.count("password") == 1).await;
    session::close(&c, 9);
    f.until("dialogo tolto", |f| f.log.lock().unwrap().iter().any(|e| e.0 == "ask-end")).await;
}

#[test]
fn schedario_su_disco() {
    let d = tempfile::tempdir().unwrap();
    let b = sumconnex::engine::book::Book::open(d.path().into()).unwrap();
    b.put(dev("a", "ssh", 1)).unwrap();
    b.put(dev("a", "ssh", 2)).unwrap();
    b.put(dev("b", "telnet", 3)).unwrap();
    b.delete("b").unwrap();
    let b = sumconnex::engine::book::Book::open(d.path().into()).unwrap();
    assert_eq!(b.devices(), [dev("a", "ssh", 2)]);
    assert!(scan::parse("10.0.0.0/24").is_ok());
}

fn smb() -> Device {
    Device { proto: "smb".into(), ..dev("nas", "smb", 4450) }
}

#[tokio::test(flavor = "multi_thread")]
async fn smb_condivisioni() {
    let (c, f, dir) = setup(true, std_reply);
    let d = smb();
    let r = files::get(&c, Some(&d)).await.unwrap();
    let root = r.list("").await.unwrap();
    assert_eq!((root.path.as_str(), root.parent.is_none()), ("/", true));
    assert_eq!(root.entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Film", "Sola"]);
    assert!(r.mkdir("/nuova").await.is_err() && r.delete("/Film").await.is_err());
    // La password salvata vale per la volta dopo
    c.smb.lock().await.clear();
    files::get(&c, Some(&d)).await.unwrap();
    assert_eq!(f.count("password"), 1);

    let base = format!("/Film/prova-{}", std::process::id());
    r.mkdir(&base).await.unwrap();
    assert_eq!(r.list(&base).await.unwrap().parent.as_deref(), Some("/Film"));
    let src = dir.path().join("Però è");
    std::fs::create_dir_all(src.join("vuota")).unwrap();
    let big: Vec<u8> = (0..60_000_000u32).map(|i| (i.wrapping_mul(2654435761) >> 24) as u8).collect();
    std::fs::write(src.join("grande.bin"), &big).unwrap();
    std::fs::write(src.join("nota.txt"), "ciao\n").unwrap();
    std::fs::write(src.join("zero"), "").unwrap();
    let t0 = Instant::now();
    let j = transfer::start(&c, files::Fs::Local, vec![src.to_string_lossy().into()], r.clone(), base.clone(), "".into(), false);
    assert_eq!(f.job(j).await, ("done".into(), "Fatto".into()));
    println!("SMB invio 60 MB: {:?}", t0.elapsed());
    let back = dir.path().join("ritorno");
    std::fs::create_dir(&back).unwrap();
    let rp = r.join(&base, "Però è");
    let t0 = Instant::now();
    let j = transfer::start(&c, r.clone(), vec![rp.clone()], files::Fs::Local, back.to_string_lossy().into(), "".into(), false);
    assert_eq!(f.job(j).await.0, "done");
    println!("SMB ricezione 60 MB: {:?}", t0.elapsed());
    let b = back.join("Però è");
    assert!(std::fs::read(b.join("grande.bin")).unwrap() == big && b.join("vuota").is_dir());
    assert_eq!(std::fs::metadata(b.join("zero")).unwrap().len(), 0);
    let secs = |p: std::path::PathBuf| std::fs::metadata(p).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    assert_eq!(secs(b.join("nota.txt")), secs(src.join("nota.txt")));

    // Sostituzione, da SSH a SMB, annullamento senza resti
    std::fs::write(src.join("nota.txt"), "nuova\n").unwrap();
    let j = transfer::start(&c, files::Fs::Local, vec![src.join("nota.txt").to_string_lossy().into()], r.clone(), rp.clone(), "".into(), false);
    assert_eq!(f.job(j).await.0, "done");
    assert_eq!(r.peek(&r.join(&rp, "nota.txt")).await.unwrap().0, "nuova\n");
    let s = files::get(&c, Some(&dev("ssh", "ssh", 2201))).await.unwrap();
    let j = transfer::start(&c, s, vec!["/etc/passwd".into()], r.clone(), base.clone(), "".into(), false);
    assert_eq!(f.job(j).await.0, "done");
    assert_eq!(r.read(&r.join(&base, "passwd"), 1 << 20).await.unwrap().0, std::fs::read("/etc/passwd").unwrap());
    let n = r.list(&base).await.unwrap().entries.len();
    let j = transfer::start(&c, files::Fs::Local, vec![src.join("grande.bin").to_string_lossy().into()], r.clone(), base.clone(), "".into(), false);
    tokio::time::sleep(Duration::from_millis(40)).await;
    transfer::cancel(&c, j);
    assert_eq!(f.job(j).await.0, "stopped");
    assert_eq!(r.list(&base).await.unwrap().entries.len(), n);

    // Rinomina che non copre, sola lettura, collegamenti rispettati
    assert!(r.rename(&r.join(&rp, "nota.txt"), &r.join(&rp, "zero")).await.is_err());
    let e = r.mkdir("/Sola/x").await.unwrap_err();
    assert!(e.contains("Permesso"), "{e}");
    let safe = dir.path().join("intoccabile");
    std::fs::create_dir(&safe).unwrap();
    std::fs::write(safe.join("f"), "x").unwrap();
    r.delete(&base).await.unwrap();
    assert!(r.stat(&base).await.unwrap().is_none() && safe.join("f").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn smb_password_sbagliata() {
    let (c, f, _d) = setup(true, |v| if v["retry"] == true { None } else { Some(vec!["errata".into(), "save".into()]) });
    let e = files::get(&c, Some(&smb())).await.err().unwrap();
    assert!(e.contains("annullato"), "{e}");
    assert_eq!(f.count("password"), 2);
    assert!(c.secrets.get("smb:nas").is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn modifica_diretta_e_copie() {
    let (c, _f, _d) = setup(true, std_reply);
    let mut d = dev("rasp", "ssh", 2201);
    let r = files::get(&c, Some(&d)).await.unwrap();
    let home = r.list("").await.unwrap().path;
    let p = r.join(&home, &format!("conf-{}.txt", std::process::id()));
    let mut w = r.writer(&p).await.unwrap();
    w.write(b"uno\r\ndue\r\n").await.unwrap();
    w.finish().await.unwrap();
    r.chmod(&p, 0o600).await.unwrap();
    let old = r.read(&p, 1 << 20).await.unwrap().0;
    let t = copies::to_text(&old).unwrap();
    let new = copies::from_text(&(t.text + "tre\n"), t.crlf, t.bom);
    let s = copies::save(&c, Some(&d), &p, &new, Some(&copies::sha(&old))).await.unwrap();
    assert_eq!(r.read(&p, 100).await.unwrap().0, b"uno\r\ndue\r\ntre\r\n");
    assert_eq!(r.stat(&p).await.unwrap().unwrap().mode, "rw-------", "i permessi non cambiano");
    // Qualcun altro lo cambia nel frattempo
    let mut w = r.writer(&p).await.unwrap();
    w.write(b"altro").await.unwrap();
    w.finish().await.unwrap();
    assert_eq!(copies::save(&c, Some(&d), &p, b"mio", Some(&s)).await.unwrap_err(), "CAMBIATO");
    assert_eq!(r.read(&p, 100).await.unwrap().0, b"altro");
    // La versione di prima è conservata
    let v = copies::list(&c, "rasp");
    assert_eq!(copies::read(&c, "rasp", &p, &v[0].versions[0].sha).unwrap(), old);

    d.backup = vec![p.clone(), "!echo configurazione".into(), "/non/esiste".into(), "/etc/ssh".into()];
    d.backup_days = 1;
    c.book.put(d.clone()).unwrap();
    assert_eq!(copies::due(&c).len(), 1);
    let (n, seen, bad) = copies::run(&c, &d, true).await.unwrap();
    assert!(n >= 3 && seen == n && bad.iter().any(|b| b.starts_with("/non/esiste")), "{n} {seen} {bad:?}");
    assert_eq!(copies::run(&c, &d, true).await.unwrap().0, 0, "nulla di nuovo, nessuna versione in più");
    assert!(copies::due(&c).is_empty());
    assert!(copies::read(&c, "rasp", &p, "../../schedario.json").is_err());
    r.delete(&p).await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn quadro_senza_disturbare() {
    let (c, f, _d) = setup(true, std_reply);
    let d = dev("q", "ssh", 2201);
    // Mai collegato prima: niente domande, niente tentativi ripetuti
    let p = monitor::probe(&c, &d).await;
    assert!(p.up && p.load.is_none() && p.note.contains("primo collegamento"), "{p:?}");
    assert_eq!(f.count("hostkey") + f.count("password"), 0);
    // Dopo un collegamento a mano con password ricordata funziona da solo
    drop(ssh::connect(&c, &d).await.unwrap());
    let p = monitor::probe(&c, &d).await;
    println!("{p:?}");
    assert!(p.up && p.load.is_some() && p.mem.is_some() && p.cores.unwrap() > 0 && p.note.is_empty());
    // Password salvata sbagliata: un solo tentativo, poi si ferma e non la cancella
    let (c, f, _d) = setup(true, std_reply);
    drop(ssh::connect(&c, &d).await.unwrap());
    c.secrets.set("pw:q", "sbagliata").unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let t = Instant::now();
    assert!(!monitor::probe(&c, &d).await.note.is_empty());
    let first = t.elapsed();
    let t = Instant::now();
    assert!(!monitor::probe(&c, &d).await.note.is_empty());
    assert!(t.elapsed() < first / 4, "non deve riprovare l'accesso");
    assert_eq!(c.secrets.get("pw:q").as_deref(), Some("sbagliata"));
    assert_eq!(f.count("password"), 1);
    assert!(!monitor::probe(&c, &dev("spento", "ssh", 2299)).await.note.is_empty());
}

/// Un'IA finta che parla come Strata, Basalt e Ollama.
fn fake_ai(kind: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let log: Arc<Mutex<Vec<String>>> = Default::default();
    let g = log.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            let mut b = vec![0; 65536];
            let mut n = s.read(&mut b).unwrap_or(0);
            let head = String::from_utf8_lossy(&b[..n]).into_owned();
            let len: usize = head.to_lowercase().split("content-length: ").nth(1).and_then(|x| x.split("\r\n").next()?.parse().ok()).unwrap_or(0);
            let start = head.find("\r\n\r\n").unwrap() + 4;
            while n < start + len {
                n += s.read(&mut b[n..]).unwrap();
            }
            let q = String::from_utf8_lossy(&b[..n]).into_owned();
            g.lock().unwrap().push(q.clone());
            let (code, body) = if q.starts_with("GET /api/tags") {
                if kind == "ollama" { (200, r#"{"models":[{"name":"qwen:8b"}]}"#.to_string()) } else { (404, String::new()) }
            } else if q.starts_with("GET /v1/models") {
                (200, r#"{"data":[{"id":"qwen4"}]}"#.into())
            } else if q.starts_with("GET /health") {
                (200, format!(r#"{{"engine":"{kind}","loaded":true}}"#))
            } else if q.contains("reasoning_effort") && kind == "ollama" {
                (400, r#"{"error":"non supportato"}"#.into())
            } else {
                let c = |t: &str| format!("data: {}\n\n", serde_json::json!({"choices":[{"delta":{"content":t}}]}));
                (200, format!(": attesa\n\n{}{}{}data: [DONE]\n\n", c("<think>mh"), c("m</think>Prova "), c("```\ndf -h\n```")))
            };
            let _ = write!(s, "HTTP/1.1 {code} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    (url, log)
}

#[test]
fn assistente_locale() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let _g = rt.enter();
    for (kind, name) in [("strata", "Strata"), ("basalt", "Basalt"), ("ollama", "Ollama")] {
        let (c, f, _d) = setup(true, std_reply);
        let (url, log) = fake_ai(kind);
        c.book.set_options(|o| o.ai_url = url.clone()).unwrap();
        c.secrets.set(ai::KEY, "chiave1").unwrap();
        let s = ai::discover(&c).0;
        assert_eq!(s[0].name, name);
        ai::ask(&c, 7, &s[0], &s[0].models[0], "Che vuol dire?", "errore\npassword=abc123", "NAS").unwrap();
        let t: String = f.log.lock().unwrap().iter().filter(|e| e.0 == "ai").map(|e| e.1["delta"].as_str().unwrap().to_string()).collect();
        assert_eq!(t, "Prova ```\ndf -h\n```");
        let q = log.lock().unwrap().join("");
        assert!(!q.contains("abc123") && q.contains("chiave1"));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn accensione_dalla_rete() {
    // La porta 9 richiede root, come il resto di server.sh
    let s = tokio::net::UdpSocket::bind("0.0.0.0:9").await.unwrap();
    assert_eq!(wol::wake("02:01:02:03:04:05, 02-01-02-03-04-06", "127.0.0.1").await.unwrap(), "");
    let (mut b, mut got, mut from) = ([0; 200], std::collections::HashSet::new(), std::collections::HashSet::new());
    while let Ok(Ok((n, a))) = tokio::time::timeout(Duration::from_millis(500), s.recv_from(&mut b)).await {
        assert_eq!(n, 102);
        got.insert(b[6..12].to_vec());
        from.insert(a.ip());
    }
    assert_eq!(got.len(), 2, "un pacchetto per ogni indirizzo");
    eprintln!("ricevuto da {from:?}");
    assert!(wol::wake("", "127.0.0.1").await.unwrap_err().contains("MAC"));
    assert!(wol::wake("02:01:02:03:04:05", "203.0.113.9").await.unwrap().contains("rete diversa"));
    assert!(wol::find("127.0.0.1").await.is_err());
    let d = |port| Device { proto: "ssh".into(), host: "127.0.0.1".into(), port, ..Default::default() };
    assert_eq!(monitor::alive(&d(2201)).await, Some(true));
    assert_eq!(monitor::alive(&d(1)).await, Some(false));
}

/// Un servizio finto che ricalca le risposte di Basalt: elenco, stato, chiave e i due formati.
fn finta_ia(chiave: &'static str, solo_anthropic: bool, carica: bool) -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use std::io::{BufRead, BufReader, Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let (port, log) = (l.local_addr().unwrap().port(), std::sync::Arc::new(std::sync::Mutex::new(vec![])));
    let seen = log.clone();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let seen = seen.clone();
            std::thread::spawn(move || {
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut first, mut len, mut ok) = (String::new(), 0, chiave.is_empty());
                r.read_line(&mut first).unwrap();
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).unwrap_or(0) < 3 { break }
                    let low = h.to_lowercase();
                    if let Some(v) = low.strip_prefix("content-length:") { len = v.trim().parse().unwrap() }
                    ok |= !chiave.is_empty() && h.contains(chiave);
                }
                let mut b = vec![0; len];
                r.read_exact(&mut b).unwrap();
                let path = first.split(' ').take(2).collect::<Vec<_>>().join(" ");
                seen.lock().unwrap().push(format!("{path} {}", String::from_utf8_lossy(&b)));
                let sse = |v: &[&str]| v.iter().map(|x| format!("data: {x}\n\n")).collect::<String>();
                let (code, kind, out) = match path.as_str() {
                    "GET /health" => (200, "application/json", format!(r#"{{"status":"ok","service":"basalt","loaded":{},"loading":{carica}}}"#, !carica)),
                    _ if !ok => (401, "application/json", r#"{"error":{"type":"authentication_error","message":"missing or wrong API key"}}"#.into()),
                    "GET /v1/models" => (200, "application/json", r#"{"object":"list","data":[{"id":"altro","status":{"value":"unloaded"}},{"id":"qwen4","status":{"value":"loaded"}}]}"#.into()),
                    "POST /v1/chat/completions" if !solo_anthropic => (200, "text/event-stream", sse(&[r#"{"choices":[{"delta":{"reasoning_content":"penso"}}]}"#, r#"{"choices":[{"delta":{"content":"Ciao "}}]}"#, r#"{"choices":[{"delta":{"content":"OpenAI"}}]}"#, "[DONE]"])),
                    "POST /v1/messages" => (200, "text/event-stream", sse(&[r#"{"type":"message_start"}"#, r#"{"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"penso"}}"#, r#"{"type":"content_block_delta","delta":{"type":"text_delta","text":"Ciao Anthropic"}}"#, r#"{"type":"message_stop"}"#])),
                    _ => (404, "application/json", r#"{"error":{"message":"not found"}}"#.into()),
                };
                let mut s = s;
                let _ = write!(s, "HTTP/1.1 {code} X\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{out}", out.len());
            });
        }
    });
    (port, log)
}

#[tokio::test(flavor = "multi_thread")]
async fn ia_su_qualsiasi_porta_e_formato() {
    tokio::task::spawn_blocking(|| {
        let (a, _) = finta_ia("", false, false);
        let (b, log) = finta_ia("", true, false);
        let (c, _) = finta_ia("segreta-9", false, false);
        let (d, _) = finta_ia("", false, true);
        let (core, ui, _dir) = setup(false, |_| None);
        let url = |p: u16| format!("http://127.0.0.1:{p}");
        // Porte mai viste prima: le trova dall'elenco di quelle aperte
        let (v, _, why) = ai::discover(&core);
        let find = |p| v.iter().find(|s| s.url == url(p)).unwrap_or_else(|| panic!("{p} non trovata: {v:?}"));
        assert_eq!((find(a).name.as_str(), find(a).state.as_str(), why.as_str()), ("Basalt", "", ""));
        assert_eq!(find(a).models, ["qwen4", "altro"], "il modello già caricato va per primo");
        assert_eq!((find(c).state.as_str(), find(d).state.as_str()), ("chiave", "carica"));
        // La chiave giusta apre, quella sbagliata no
        assert_eq!(ai::probe(&url(c), Some("segreta-9")).unwrap().state, "");
        assert_eq!(ai::probe(&url(c), Some("no")).unwrap().state, "chiave");
        assert_eq!(ai::probe(&format!("localhost:{a}/v1/chat/completions"), None).unwrap().name, "Basalt");
        let testo = || ui.log.lock().unwrap().iter().filter(|(e, _)| e == "ai").filter_map(|(_, e)| e["delta"].as_str().map(String::from)).collect::<String>();
        ai::ask(&core, 1, find(a), "qwen4", "ciao", "", "prova").unwrap();
        assert_eq!(testo(), "Ciao OpenAI");
        ai::ask(&core, 2, find(b), "qwen4", "ciao", "", "prova").unwrap();
        assert_eq!(testo(), "Ciao OpenAICiao Anthropic");
        let l = log.lock().unwrap();
        assert!(l.iter().any(|x| x.starts_with("POST /v1/messages") && x.contains("\"system\"") && !x.contains("\"role\":\"system\"")), "{l:?}");
    })
    .await
    .unwrap();
}

/// Un'IA che risponde sempre la stessa cosa e ricorda le domande.
fn ia_che_dice(cosa: String) -> (String, Arc<Mutex<Vec<String>>>) {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let log: Arc<Mutex<Vec<String>>> = Default::default();
    let g = log.clone();
    std::thread::spawn(move || for s in l.incoming() {
        let mut s = s.unwrap();
        let mut q = vec![];
        let mut b = vec![0; 65536];
        loop {
            let n = s.read(&mut b).unwrap_or(0);
            q.extend_from_slice(&b[..n]);
            let t = String::from_utf8_lossy(&q).into_owned();
            let Some(h) = t.find("\r\n\r\n") else { if n == 0 { break } else { continue } };
            let len: usize = t.to_lowercase().split("content-length: ").nth(1).and_then(|x| x.split("\r\n").next()?.parse().ok()).unwrap_or(0);
            if n == 0 || q.len() >= h + 4 + len { break }
        }
        let t = String::from_utf8_lossy(&q).into_owned();
        let (ct, body) = if t.starts_with("GET /v1/models") { ("application/json", r#"{"data":[{"id":"m"}]}"#.to_string()) } else if t.starts_with("GET") { ("application/json", "{}".into()) } else {
            g.lock().unwrap().push(t);
            ("text/event-stream", format!("data: {}\n\ndata: [DONE]\n\n", serde_json::json!({"choices":[{"delta":{"content":cosa}}]})))
        };
        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    });
    (url, log)
}

#[tokio::test(flavor = "multi_thread")]
async fn visita_e_referto() {
    let (c, _f, _d) = setup(true, std_reply);
    let mut d = dev("a", "ssh", 2201);
    d.watch = true;
    d.wanted = vec![Wanted { id: "accessi".into(), why: "prova".into() }];
    c.book.put(d.clone()).unwrap();
    let v = salute::visit(&c, &d, false).await.unwrap();
    for i in &v.items { println!("{:5} {:28} {} | {}", i.state, i.id, i.title, i.data.replace('\n', " / ")) }
    let st = |id: &str| v.items.iter().find(|i| i.id == id).map(|i| i.state.clone()).unwrap_or_default();
    assert_eq!(st("sistema"), "ok");
    assert!(v.items.iter().any(|i| i.id.starts_with("spazio:")));
    assert_eq!(st("accessi"), "unk");
    assert!(v.items.last().unwrap().wanted.is_some());
    assert!(v.facts.ports.contains_key(&2201));
    // Seconda visita: la porta nuova è un cambiamento
    let _l = std::net::TcpListener::bind("0.0.0.0:23999").unwrap();
    salute::visit(&c, &d, true).await.unwrap();
    let ch = diario::changes(&c, &d, 7, 0);
    assert!(ch.iter().any(|x| x.text.contains("23999")), "{ch:?}");
    // Il referto cita i fatti; quello che non torna viene segnato
    let (url, log) = ia_che_dice("# In breve\nTutto bene [1].\nIl disco ha 99999 errori [1].".into());
    c.book.set_options(|o| { o.ai = true; o.ai_url = url.clone(); o.ai_api = "openai".into() }).unwrap();
    let k = c.clone();
    let r = tokio::task::spawn_blocking(move || medico::report(&k, 1, "a", "")).await.unwrap().unwrap();
    assert_eq!(r.lines.iter().map(|l| l.state.as_str()).collect::<Vec<_>>(), ["titolo", "ok", "inventato"]);
    assert!(log.lock().unwrap()[0].contains("voluto dal proprietario: prova"));
    // Riepilogo del mattino: una volta al giorno, e solo se acceso
    assert!(medico::morning(&c, "2026-12-23", false).await.unwrap().is_none());
    c.book.set_options(|o| o.morning = true).unwrap();
    assert_eq!(medico::morning(&c, "2026-12-23", false).await.unwrap().unwrap().rows[0].name, d.label());
    assert!(medico::morning(&c, "2026-12-23", false).await.unwrap().is_none());
    // Misure nel diario
    monitor::probe(&c, &d).await;
    assert_eq!(diario::rows(&c, "a").len(), 1);
    // Non toccare: nessun accesso, nessun comando proposto
    d.locked = true;
    let v = salute::visit(&c, &d, false).await.unwrap();
    assert!(v.hands_off && v.items.iter().all(|i| i.advice.is_none()) && v.facts.system == "Visto da fuori");
}

#[tokio::test(flavor = "multi_thread")]
async fn procedura_un_passo_alla_volta() {
    let (c, _f, _d) = setup(true, std_reply);
    let d = dev("a", "ssh", 2201);
    c.book.put(d.clone()).unwrap();
    let mut sw = dev("s", "ssh", 2201);
    sw.icon = "sw".into();
    c.book.put(sw.clone()).unwrap();
    let steps = r#"[{"titolo":"Prova","dove":1,"comando":"rm -f /tmp/proc-prova; echo fatto > /tmp/proc-prova"},{"titolo":"Errore","comando":"ls /non-esiste"},{"titolo":"Lento","comando":"sleep 30"},{"titolo":"Male","comando":"rm -rf /"}]"#;
    let (url, log) = ia_che_dice(steps.into());
    c.book.set_options(|o| { o.ai = true; o.ai_url = url; o.ai_api = "openai".into() }).unwrap();
    let k = c.clone();
    let (a, b) = tokio::task::spawn_blocking(move || (procedura::plan(&k, 1, "fai", &[d]), procedura::plan(&k, 2, "fai", &[sw]))).await.unwrap();
    assert!(b.unwrap_err().contains("Non toccare"));
    assert_eq!(log.lock().unwrap().len(), 1);
    let p = a.unwrap();
    let cmd = |i: usize| p.steps[i].cmd.clone();
    // Fuori ordine o diverso da quello mostrato: rifiutato
    assert!(procedura::run(&c, p.id, 1, &cmd(1)).await.is_err());
    assert!(procedura::run(&c, p.id, 0, "echo altro").await.is_err());
    assert_eq!(procedura::run(&c, p.id, 0, &cmd(0)).await.unwrap().next, 1);
    assert_eq!(std::fs::read_to_string("/tmp/proc-prova").unwrap(), "fatto\n");
    let r = procedura::run(&c, p.id, 1, &cmd(1)).await.unwrap();
    assert!(!r.ok && r.next == 1 && r.text.contains("non-esiste"));
    assert_eq!(procedura::skip(&c, p.id, 1).unwrap(), 2);
    let (k, id) = (c.clone(), p.id);
    tokio::spawn(async move { tokio::time::sleep(Duration::from_secs(1)).await; procedura::halt(&k, id) });
    let t = Instant::now();
    assert!(procedura::run(&c, p.id, 2, "sleep 30").await.unwrap_err().starts_with("Fermato"));
    assert!(t.elapsed() < Duration::from_secs(5));
    procedura::skip(&c, p.id, 2).unwrap();
    assert!(procedura::run(&c, p.id, 3, "rm -rf /").await.unwrap_err().contains("non si esegue"));
    assert!(diario::changes(&c, &c.book.devices()[0], 7, 0).iter().any(|x| x.kind == "procedura"));
}

fn put(p: &std::path::Path, t: &str, age: u64) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, t).unwrap();
    std::fs::File::options().write(true).open(p).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(age)).unwrap();
}
fn open_all(p: &std::path::Path) {
    assert!(std::process::Command::new("chmod").args(["-R", "a+rwX"]).arg(p).status().unwrap().success());
}
fn acts(p: &sincro::Preview) -> Vec<String> {
    p.actions.iter().map(|a| format!("{}{} {} {}", if a.on { "" } else { "?" }, a.op, a.side, a.rel)).collect()
}
async fn vai(c: &Arc<Core>, f: &Fake, p: &sincro::Preview) -> (String, Vec<Value>) {
    let on = p.actions.iter().enumerate().filter(|a| a.1.on).map(|a| a.0).collect();
    let id = sincro::run(c, p.id, on, "2026-12-24 14.30.00", "prova".into(), "là".into()).unwrap();
    let r = f.job(id).await;
    let l = f.log.lock().unwrap();
    let rep = l.iter().rev().find(|(e, v)| e == "job" && v["id"] == id && v["report"].is_array()).map(|x| x.1["report"].as_array().unwrap().clone()).unwrap_or_default();
    (format!("{} {}", r.0, r.1), rep)
}

/// Stesse prove verso SFTP e verso una condivisione Windows.
async fn specchio(d: Device, base: std::path::PathBuf, remote: &str) {
    let (c, f, dir) = setup(true, std_reply);
    let (a, b) = (dir.path().join("a"), base);
    let _ = std::fs::remove_dir_all(&b);
    put(&a.join("uguale.txt"), "x", 5000);
    put(&b.join("uguale.txt"), "x", 5000);
    put(&a.join("nuovo/dentro/file è.txt"), "nuovo", 4000);
    std::fs::create_dir_all(a.join("vuota")).unwrap();
    put(&a.join("cambiato.txt"), "versione due", 100);
    put(&b.join("cambiato.txt"), "versione uno, più lunga", 9000);
    put(&a.join("indietro.txt"), "vecchio", 9000);
    put(&b.join("indietro.txt"), "più recente", 100);
    put(&b.join("solo-b.txt"), "da togliere", 100);
    put(&b.join("vecchia/x/y.txt"), "da togliere", 100);
    put(&b.join("mista/via.txt"), "via", 100);
    put(&b.join("mista/@eaDir/indice"), "escluso", 100);
    put(&a.join("illeggibile/f.txt"), "1", 100);
    put(&b.join("illeggibile/f.txt"), "2 non toccare", 100);
    std::os::unix::fs::symlink("/etc", a.join("illeggibile2")).unwrap();
    put(&b.join("illeggibile2/dentro.txt"), "non toccare", 100);
    open_all(&b);
    let (l, r) = (files::Fs::Local, files::get(&c, Some(&d)).await.unwrap());
    let (ad, x) = (a.to_string_lossy().into_owned(), sincro::EXCLUDE);
    // Copia semplice: non toglie niente
    let p = sincro::compare(&c, 1, l.clone(), &ad, r.clone(), remote, "copia", x, true).await.unwrap();
    assert!(acts(&p).iter().all(|a| !a.contains("delete")) && p.extra == 3, "{:?} {}", acts(&p), p.extra);
    let p = sincro::compare(&c, 1, l.clone(), &ad, r.clone(), remote, "specchio", x, true).await.unwrap();
    let got = acts(&p);
    for w in ["new b nuovo", "new b nuovo/dentro/file è.txt", "new b vuota", "update b cambiato.txt", "?update b indietro.txt", "delete b solo-b.txt", "delete b vecchia/x/y.txt", "delete b vecchia", "delete b mista/via.txt", "delete b mista"] {
        assert!(got.iter().any(|g| g == w), "manca {w}: {got:?}");
    }
    assert!(!got.iter().any(|g| g.contains("eaDir") || g.contains("illeggibile2") || g.contains("uguale")), "{got:?}");
    assert!(p.skipped.iter().any(|s| s.0 == "illeggibile2"));
    // Un file cambia dopo l'anteprima, e uno ricompare nell'origine: nessuno dei due si tocca
    put(&b.join("solo-b.txt"), "riscritto adesso, più lungo", 1);
    put(&a.join("vecchia/x/y.txt"), "è tornato", 1);
    let (st, rep) = vai(&c, &f, &p).await;
    println!("{st} {rep:?}");
    assert!(st.starts_with("done"), "{st}");
    assert_eq!(rep.len(), 2, "{rep:?}");
    let rd = |p: &str| std::fs::read_to_string(b.join(p)).unwrap_or_else(|_| "assente".into());
    assert_eq!((rd("nuovo/dentro/file è.txt").as_str(), rd("cambiato.txt").as_str(), rd("indietro.txt").as_str()), ("nuovo", "versione due", "più recente"));
    assert_eq!((rd("solo-b.txt").as_str(), rd("vecchia/x/y.txt").as_str()), ("riscritto adesso, più lungo", "da togliere"));
    assert_eq!((rd("mista/@eaDir/indice").as_str(), rd("mista/via.txt").as_str(), rd("illeggibile2/dentro.txt").as_str()), ("escluso", "assente", "non toccare"));
    assert!(b.join("vuota").is_dir());
    // Niente è perso: il tolto e il sostituito sono tra i conservati
    let k = format!("{}/2026-12-24 14.30.00", sincro::KEPT);
    assert_eq!((rd(&format!("{k}/cambiato.txt")).as_str(), rd(&format!("{k}/mista/via.txt")).as_str()), ("versione uno, più lunga", "via"));
    // Un'anteprima vale una volta sola
    assert!(sincro::run(&c, p.id, vec![0], "x", "".into(), "".into()).is_err());
    // Ripetendo restano solo i casi lasciati in sospeso
    let p = sincro::compare(&c, 1, l.clone(), &ad, r.clone(), remote, "copia", x, true).await.unwrap();
    assert_eq!(acts(&p), ["?update b indietro.txt", "update b vecchia/x/y.txt"]);
    // Origine vuota: lo specchio si rifiuta
    let e = dir.path().join("vuotissima");
    std::fs::create_dir(&e).unwrap();
    assert!(sincro::compare(&c, 1, l.clone(), &e.to_string_lossy(), r.clone(), remote, "specchio", x, true).await.unwrap_err().contains("vuota"));
    assert!(sincro::compare(&c, 1, l, "/non/esiste", r, remote, "specchio", x, true).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn sincronizza_sftp() {
    specchio(dev("a", "ssh", 2201), "/tmp/sincro-sftp".into(), "/tmp/sincro-sftp").await;
}
#[tokio::test(flavor = "multi_thread")]
async fn sincronizza_smb() {
    specchio(smb(), format!("{}/smb/Film/sincro", t()).into(), "/Film/sincro").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn sincronizza_nei_due_versi() {
    let (c, f, dir) = setup(true, std_reply);
    let (a, b) = (dir.path().join("a"), dir.path().join("b"));
    put(&a.join("nuovo-a"), "a", 50);
    put(&b.join("cart/nuovo-b"), "b", 50);
    put(&a.join("x"), "recente", 10);
    put(&b.join("x"), "vecchio", 900);
    put(&a.join("y"), "vecchio", 900);
    put(&b.join("y"), "recentissimo", 10);
    let (sa, sb) = (a.to_string_lossy().into_owned(), b.to_string_lossy().into_owned());
    let l = files::Fs::Local;
    let p = sincro::compare(&c, 1, l.clone(), &sa, l.clone(), &sb, "due", "", false).await.unwrap();
    assert_eq!(acts(&p), ["new a cart", "new a cart/nuovo-b", "new b nuovo-a", "update b x", "update a y"]);
    assert!(vai(&c, &f, &p).await.0.starts_with("done"));
    let p = sincro::compare(&c, 1, l.clone(), &sa, l.clone(), &sb, "due", "", false).await.unwrap();
    assert!(p.actions.is_empty() && p.same == 4, "{:?}", acts(&p));
    assert_eq!(std::fs::read_to_string(a.join("y")).unwrap(), "recentissimo");
    // La stessa cartella, o una dentro l'altra
    assert!(sincro::compare(&c, 1, l.clone(), &sa, l.clone(), &format!("{sa}/"), "due", "", false).await.is_err());
    assert!(sincro::compare(&c, 1, l.clone(), &sa, l, &format!("{sa}/cart"), "due", "", false).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn sincronizza_cartella_non_leggibile() {
    // L'apparecchio nasconde una cartella: dall'altra parte non si toglie niente
    let (c, _f, dir) = setup(true, std_reply);
    let (a, b) = (std::path::PathBuf::from("/tmp/sincro-chiusa"), dir.path().join("b"));
    let _ = std::fs::remove_dir_all(&a);
    put(&a.join("chiusa/f"), "x", 10);
    put(&a.join("g"), "x", 10);
    put(&b.join("chiusa/f"), "copia preziosa", 10);
    std::process::Command::new("chmod").arg("700").arg(a.join("chiusa")).status().unwrap();
    let r = files::get(&c, Some(&dev("a", "ssh", 2201))).await.unwrap();
    let p = sincro::compare(&c, 1, r, "/tmp/sincro-chiusa", files::Fs::Local, &b.to_string_lossy(), "specchio", "", true).await.unwrap();
    assert_eq!(acts(&p), ["new b g"]);
    assert_eq!(p.skipped[0].0, "chiusa");
}

#[tokio::test(flavor = "multi_thread")]
async fn tunnel_e_servizi_nascosti() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (c, f, _d) = setup(true, std_reply);
    let d = dev("a", "ssh", 2201);
    let srv = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = srv.local_addr().unwrap().port();
    tokio::spawn(async move { loop { let (mut s, _) = srv.accept().await.unwrap(); tokio::spawn(async move { let (mut r, mut w) = s.split(); let _ = tokio::io::copy(&mut r, &mut w).await; }); } });
    assert!(tunnel::find(&c, &d).await.unwrap().iter().any(|x| x.0 == port));
    let t = Tunnel { id: "t".into(), name: "eco".into(), host: "127.0.0.1".into(), port, ..Default::default() };
    let lp = tunnel::open(&c, &d, &t).await.unwrap();
    assert_eq!(tunnel::open(&c, &d, &t).await.unwrap(), lp);
    let big = vec![7u8; 3 << 20];
    let mut s = tokio::net::TcpStream::connect(("127.0.0.1", lp)).await.unwrap();
    let (mut r, mut w) = s.split();
    let (b2, mut got) = (big.clone(), vec![0; big.len()]);
    let (x, y) = tokio::join!(async { w.write_all(&b2).await }, async { r.read_exact(&mut got).await });
    x.unwrap();
    y.unwrap();
    assert!(got == big);
    assert_eq!(tunnel::list(&c)[0]["uses"], 1);
    // Porta già presa
    let e = tunnel::open(&c, &d, &Tunnel { id: "z".into(), local: lp, ..t.clone() }).await.unwrap_err();
    assert!(e.contains("occupata"), "{e}");
    // Chiuso il tunnel cade anche ciò che ci passava dentro
    tunnel::close(&c, "t");
    let mut b = [0; 8];
    assert!(matches!(tokio::time::timeout(Duration::from_secs(3), s.read(&mut b)).await, Ok(Ok(0) | Err(_))));
    assert!(tokio::net::TcpStream::connect(("127.0.0.1", lp)).await.is_err());
    // Servizio inesistente: un avviso chiaro, non un blocco
    let lp = tunnel::open(&c, &d, &Tunnel { id: "n".into(), port: 1, ..t.clone() }).await.unwrap();
    let _s = tokio::net::TcpStream::connect(("127.0.0.1", lp)).await.unwrap();
    f.until("avviso", |f| f.log.lock().unwrap().iter().any(|(e, v)| e == "notice" && v["text"].as_str().unwrap().contains("non raggiunge"))).await;
    assert!(tunnel::open(&c, &Device { icon: "sw".into(), ..d }, &Tunnel { id: "s".into(), ..t }).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn proxmox_elenco_e_comandi() {
    let (c, _f, _d) = setup(true, std_reply);
    let d = dev("a", "ssh", 2201);
    c.book.put(d.clone()).unwrap();
    let v = proxmox::view(&c, &d).await.unwrap();
    assert_eq!((v.guests[0].name.as_str(), v.guests[0].here, v.guests[1].here, v.version.as_str()), ("cockpit", true, false, "Proxmox VE 9.1.4"));
    proxmox::act(&c, &d, 143, "cockpit", "shutdown").await.unwrap();
    assert_eq!(proxmox::view(&c, &d).await.unwrap().guests[0].status, "stopped");
    proxmox::act(&c, &d, 143, "cockpit", "start").await.unwrap();
    assert!(proxmox::act(&c, &d, 143, "altro nome", "stop").await.unwrap_err().contains("si chiama"));
    assert!(proxmox::act(&c, &d, 100, "altrove", "stop").await.unwrap_err().contains("nodo"));
    assert!(proxmox::act(&c, &d, 143, "cockpit", "destroy").await.is_err());
    assert!(proxmox::view(&c, &Device { locked: true, ..d }).await.is_err());
}
