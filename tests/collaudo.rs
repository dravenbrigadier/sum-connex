//! Collaudo con server veri: OpenSSH, telnetd e porte seriali virtuali (socat).
//! Solo Linux. Preparazione: tests/server.sh avvia i server e imposta SUM_TEST.
#![cfg(unix)]
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use sumconnex::engine::{book::Device, files, scan, secrets::Secrets, session, ssh, transfer, Core, Ui};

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
