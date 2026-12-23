//! Connessione SSH-2: verifica dell'host, accesso, condivisione tra terminale e file.
use super::{book::{Device, HostKey}, tcp, Core, Res};
use russh::client::{self, AuthResult, KeyboardInteractiveAuthResponse as Kbd};
use russh::keys::{Algorithm, EcdsaCurve, HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh::{cipher, kex, mac, Names, MethodKind, MethodSet, Preferred};
use serde_json::json;
use std::borrow::Cow;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

pub struct Conn {
    pub handle: client::Handle<Client>,
    pub info: Arc<Mutex<String>>,
    pub banner: Arc<Mutex<Option<String>>>,
    why: Arc<Mutex<Option<String>>>,
}

impl Conn {
    pub fn why(&self) -> String {
        self.why.lock().unwrap().clone().unwrap_or_else(|| "La connessione è caduta.".into())
    }
}

/// Una connessione per apparecchio, tenuta viva da chi la usa.
#[derive(Default)]
pub struct Slot(pub tokio::sync::Mutex<Weak<Conn>>);

/// Apparecchi con cui l'accesso automatico è fallito: non si riprova finché l'utente non si
/// collega a mano. Molti NAS bloccano l'indirizzo dopo pochi tentativi sbagliati.
#[derive(Default)]
pub struct Quiet(Mutex<std::collections::HashSet<String>>);

tokio::task_local! {
    /// Presente quando il collegamento parte da solo: nessuna domanda all'utente.
    static QUIET: ();
}
pub const NEEDS_USER: &str = "Serve un primo collegamento a mano: apri il terminale o i file e ricorda la password.";

fn quiet() -> bool {
    QUIET.try_with(|_| ()).is_ok()
}

async fn ask(core: &Core, kind: &str, data: serde_json::Value) -> Res<Vec<String>> {
    if quiet() {
        return Err(NEEDS_USER.into());
    }
    core.ask(kind, data).await.ok_or_else(|| "Collegamento annullato.".into())
}

/// Come [`connect`], ma senza mai disturbare l'utente.
pub async fn connect_quiet(core: &Arc<Core>, d: &Device) -> Res<Arc<Conn>> {
    if core.quiet.0.lock().unwrap().contains(&d.id) {
        return Err(NEEDS_USER.into());
    }
    let r = QUIET.scope((), connect(core, d)).await;
    if matches!(&r, Err(e) if e == NEEDS_USER || e.contains("password") || e.contains("chiave")) {
        core.quiet.0.lock().unwrap().insert(d.id.clone());
    }
    r
}

/// Esegue un comando senza terminale e ne raccoglie la risposta.
pub async fn exec(conn: &Conn, cmd: &str, limit: usize, secs: u64) -> Res<(Vec<u8>, Option<u32>)> {
    let run = async {
        let mut ch = conn.handle.channel_open_session().await.map_err(err)?;
        ch.exec(true, cmd).await.map_err(err)?;
        let (mut out, mut code) = (vec![], None);
        while let Some(m) = ch.wait().await {
            match m {
                russh::ChannelMsg::Data { data } => {
                    out.extend_from_slice(&data);
                    if out.len() > limit {
                        return Err("La risposta è troppo lunga.".to_string());
                    }
                }
                russh::ChannelMsg::ExitStatus { exit_status } => code = Some(exit_status),
                russh::ChannelMsg::Failure => return Err("L'apparecchio non accetta comandi singoli.".into()),
                _ => {}
            }
        }
        Ok((out, code))
    };
    tokio::time::timeout(Duration::from_secs(secs), run).await.map_err(|_| "L'apparecchio non ha risposto in tempo.".to_string())?
}

/// Comando lungo: tiene solo l'ultima parte della risposta, errori compresi. Non può fare domande.
pub async fn exec_tail(conn: &Conn, cmd: &str, keep: usize, max: Duration) -> Res<(Vec<u8>, Option<u32>)> {
    let run = async {
        let mut ch = conn.handle.channel_open_session().await.map_err(err)?;
        ch.exec(true, cmd).await.map_err(err)?;
        let _ = ch.eof().await;
        let (mut out, mut code) = (vec![], None);
        while let Some(m) = ch.wait().await {
            match m {
                russh::ChannelMsg::Data { data } | russh::ChannelMsg::ExtendedData { data, .. } => {
                    out.extend_from_slice(&data);
                    if out.len() > keep * 2 {
                        out.drain(..out.len() - keep);
                    }
                }
                russh::ChannelMsg::ExitStatus { exit_status } => code = Some(exit_status),
                russh::ChannelMsg::Failure => return Err("L'apparecchio non accetta comandi singoli.".to_string()),
                _ => {}
            }
        }
        let n = out.len().saturating_sub(keep);
        out.drain(..n);
        Ok((out, code))
    };
    tokio::time::timeout(max, run).await.map_err(|_| "Il comando dura da troppo: controllalo dal terminale.".to_string())?
}

pub struct Client {
    core: Arc<Core>,
    quiet: bool,
    addr: String,
    label: String,
    info: Arc<Mutex<String>>,
    banner: Arc<Mutex<Option<String>>>,
    why: Arc<Mutex<Option<String>>>,
}

pub fn addr_key(d: &Device) -> String {
    format!("{}:{}", d.host.trim().to_lowercase(), d.port_or(22))
}

pub fn err(e: russh::Error) -> String {
    use russh::Error::*;
    match e {
        NoCommonAlgo { .. } => "L'apparecchio usa solo cifrature superate. Se è un modello vecchio di cui ti fidi, attiva \"Compatibilità con apparecchi vecchi\" nella sua scheda.".into(),
        Disconnect | HUP | RecvError | SendError => "L'apparecchio ha chiuso la connessione.".into(),
        ChannelOpenFailure(_) => "L'apparecchio non consente di aprire un'altra sessione.".into(),
        KeepaliveTimeout | InactivityTimeout | ConnectionTimeout => "L'apparecchio non risponde più.".into(),
        IO(e) => format!("Errore di rete: {e}"),
        e => format!("Errore SSH: {e}"),
    }
}

impl client::Handler for Client {
    type Error = russh::Error;

    async fn check_server_key(&mut self, k: &PublicKeyOrCertificate) -> Result<bool, russh::Error> {
        let key = k.public_key();
        let now = HostKey { algo: key.algorithm().to_string(), fingerprint: key.fingerprint(HashAlg::Sha256).to_string() };
        let deny = |t: String| {
            *self.why.lock().unwrap() = Some(t);
            Ok(false)
        };
        match self.core.book.host_key(&self.addr) {
            Some(old) if old.fingerprint == now.fingerprint => Ok(true),
            Some(old) => deny(format!(
                "ATTENZIONE: la chiave di {} è cambiata. Può succedere dopo una reinstallazione o un ripristino, ma anche se qualcuno si è messo in mezzo. Connessione bloccata.\nPrima: {}\nOra: {}\nSe sai il motivo, usa \"Dimentica chiave host\" nella scheda dell'apparecchio e ricollegati.",
                self.addr, old.fingerprint, now.fingerprint
            )),
            None if self.quiet => deny(NEEDS_USER.into()),
            None => {
                let a = self.core.ask("hostkey", json!({ "device": self.label, "addr": self.addr, "algo": now.algo, "fingerprint": now.fingerprint })).await;
                match a.as_deref().and_then(|v| v.first()).map(String::as_str) {
                    Some("save") => match self.core.book.set_host_key(&self.addr, Some(now)) {
                        Ok(()) => Ok(true),
                        Err(e) => deny(e),
                    },
                    Some("once") => Ok(true),
                    _ => deny("Collegamento annullato.".into()),
                }
            }
        }
    }

    async fn auth_banner(&mut self, banner: &str, _: &mut client::Session) -> Result<(), russh::Error> {
        *self.banner.lock().unwrap() = Some(banner.chars().take(8192).collect());
        Ok(())
    }

    async fn kex_done(&mut self, _: Option<&[u8]>, n: &Names, _: &mut client::Session) -> Result<(), russh::Error> {
        *self.info.lock().unwrap() = format!("SSH-2, {}, {}", n.kex.as_ref(), n.client_cipher.as_ref());
        Ok(())
    }

    async fn disconnected(&mut self, r: client::DisconnectReason<russh::Error>) -> Result<(), russh::Error> {
        let mut w = self.why.lock().unwrap();
        match r {
            client::DisconnectReason::ReceivedDisconnect(i) => {
                w.get_or_insert(format!("L'apparecchio ha chiuso la connessione: {}", i.message));
                Ok(())
            }
            client::DisconnectReason::Error(e) => {
                let t = err_ref(&e);
                w.get_or_insert(t);
                Err(e)
            }
        }
    }
}

fn err_ref(e: &russh::Error) -> String {
    match e {
        russh::Error::IO(_) | russh::Error::HUP | russh::Error::Disconnect => "La connessione con l'apparecchio è caduta.".into(),
        russh::Error::KeepaliveTimeout => "L'apparecchio non risponde più.".into(),
        e => format!("Connessione chiusa: {e}"),
    }
}

fn preferred(legacy: bool, known: Option<&HostKey>) -> Preferred {
    let mut p = Preferred::DEFAULT;
    let mut k = p.kex.to_vec();
    k.extend([kex::ECDH_SHA2_NISTP256, kex::ECDH_SHA2_NISTP384, kex::ECDH_SHA2_NISTP521]);
    let mut key = p.key.to_vec();
    let mut c = p.cipher.to_vec();
    if !c.contains(&cipher::AES_128_GCM) {
        c.push(cipher::AES_128_GCM);
    }
    let mut m = p.mac.to_vec();
    if legacy {
        k.extend([kex::DH_G14_SHA1, kex::DH_GEX_SHA1, kex::DH_G1_SHA1]);
        key.push(Algorithm::Dsa);
        c.extend([cipher::AES_256_CBC, cipher::AES_192_CBC, cipher::AES_128_CBC, cipher::TRIPLE_DES_CBC]);
        m.extend([mac::HMAC_SHA1_ETM, mac::HMAC_SHA1]);
    } else {
        // "ssh-rsa" con SHA-1 è superato
        key.retain(|a| *a != Algorithm::Rsa { hash: None });
    }
    // La chiave già nota va chiesta per prima, altrimenti sembrerebbe cambiata
    if let Some(h) = known {
        key.sort_by_key(|a| !same_family(a, &h.algo));
    }
    p.kex = Cow::Owned(k);
    p.key = Cow::Owned(key);
    p.cipher = Cow::Owned(c);
    p.mac = Cow::Owned(m);
    p
}

fn same_family(a: &Algorithm, name: &str) -> bool {
    match a {
        Algorithm::Rsa { .. } => name.contains("rsa"),
        Algorithm::Ecdsa { curve: EcdsaCurve::NistP256 } => name.ends_with("nistp256"),
        Algorithm::Ecdsa { curve: EcdsaCurve::NistP384 } => name.ends_with("nistp384"),
        Algorithm::Ecdsa { curve: EcdsaCurve::NistP521 } => name.ends_with("nistp521"),
        a => a.to_string() == name,
    }
}

/// Riusa la connessione aperta oppure ne crea una.
pub async fn connect(core: &Arc<Core>, d: &Device) -> Res<Arc<Conn>> {
    let slot = core.ssh.lock().unwrap().entry(d.id.clone()).or_default().clone();
    let mut g = slot.0.lock().await;
    if let Some(c) = g.upgrade().filter(|c| !c.handle.is_closed()) {
        return Ok(c);
    }
    let c = Arc::new(login(core, d).await?);
    *g = Arc::downgrade(&c);
    core.quiet.0.lock().unwrap().remove(&d.id);
    Ok(c)
}

async fn login(core: &Arc<Core>, d: &Device) -> Res<Conn> {
    let addr = addr_key(d);
    let config = Arc::new(client::Config {
        preferred: preferred(d.legacy, core.book.host_key(&addr).as_ref()),
        keepalive_interval: Some(Duration::from_secs(30)),
        keepalive_max: 3,
        nodelay: true,
        ..Default::default()
    });
    let (info, banner, why) = (Arc::default(), Arc::default(), Arc::<Mutex<Option<String>>>::default());
    let h = Client { core: core.clone(), quiet: quiet(), addr, label: d.label().into(), info: Arc::clone(&info), banner: Arc::clone(&banner), why: why.clone() };
    let sock = tcp(&d.host, d.port_or(22)).await?;
    let explain = |e: russh::Error| why.lock().unwrap().clone().filter(|_| !matches!(e, russh::Error::NoCommonAlgo { .. })).unwrap_or_else(|| err(e));
    let mut handle = client::connect_stream(config, sock, h).await.map_err(&explain)?;
    auth(core, d, &mut handle, &explain).await?;
    Ok(Conn { handle, info, banner, why })
}

async fn auth(core: &Arc<Core>, d: &Device, h: &mut client::Handle<Client>, explain: &impl Fn(russh::Error) -> String) -> Res<()> {
    let user = if d.user.trim().is_empty() {
        ask(core, "user", json!({ "device": d.label() })).await?.into_iter().next().filter(|u| !u.is_empty()).ok_or("Collegamento annullato.")?
    } else {
        d.user.trim().to_string()
    };
    let mut methods: MethodSet = match h.authenticate_none(&user).await.map_err(explain)? {
        AuthResult::Success => return Ok(()),
        AuthResult::Failure { remaining_methods, .. } => remaining_methods,
    };

    if !d.key_path.trim().is_empty() && methods.contains(&MethodKind::PublicKey) {
        let key = load_key(core, d).await?;
        let hash = h.best_supported_rsa_hash().await.map_err(explain)?.flatten();
        // Senza indicazioni dal server: SHA-512, o SHA-1 per quelli vecchi
        let hash = hash.or(if d.legacy { None } else { Some(HashAlg::Sha512) });
        match h.authenticate_publickey(&user, PrivateKeyWithHashAlg::new(Arc::new(key), hash)).await.map_err(explain)? {
            AuthResult::Success => return Ok(()),
            AuthResult::Failure { remaining_methods, partial_success } => {
                methods = remaining_methods;
                if !partial_success && !quiet() {
                    core.ui.emit("notice", json!({ "text": format!("{} non ha accettato la chiave: provo con la password.", d.label()) }));
                }
            }
        }
    }

    let sk = format!("pw:{}", d.id);
    let mut stored = core.secrets.get(&sk);
    let mut failed = false;
    for _ in 0..4 {
        let by_pw = methods.contains(&MethodKind::Password);
        if !by_pw && !methods.contains(&MethodKind::KeyboardInteractive) {
            return Err(format!("{} non accetta la password: serve una chiave SSH.", d.label()));
        }
        let from_store = stored.is_some();
        let (pw, keep) = match stored.take() {
            Some(p) => (p, false),
            None => {
                let v = ask(core, "password", json!({ "device": d.label(), "user": user, "retry": failed, "can_save": !d.id.starts_with("tmp:") })).await?;
                (v.first().cloned().unwrap_or_default(), v.get(1).is_some_and(|s| s == "save"))
            }
        };
        let r = if by_pw {
            h.authenticate_password(&user, &pw).await.map_err(explain)?
        } else {
            interactive(core, d, h, &user, Some(&pw), explain).await?
        };
        match r {
            AuthResult::Success => {
                if keep {
                    if let Err(e) = core.secrets.set(&sk, &pw) {
                        core.ui.emit("notice", json!({ "text": e }));
                    }
                }
                return Ok(());
            }
            // Password giusta ma serve anche il codice (verifica in due passaggi)
            AuthResult::Failure { remaining_methods, partial_success: true } => {
                methods = remaining_methods;
                if methods.contains(&MethodKind::KeyboardInteractive) {
                    return match interactive(core, d, h, &user, None, explain).await? {
                        AuthResult::Success => Ok(()),
                        _ => Err("Il codice di verifica non è stato accettato.".into()),
                    };
                }
            }
            AuthResult::Failure { remaining_methods, .. } => {
                methods = remaining_methods;
                failed = true;
                if from_store && !quiet() {
                    core.secrets.delete(&sk);
                }
            }
        }
    }
    Err(format!("{} non ha accettato utente e password.", d.label()))
}

async fn interactive(core: &Arc<Core>, d: &Device, h: &mut client::Handle<Client>, user: &str, mut pw: Option<&str>, explain: &impl Fn(russh::Error) -> String) -> Res<AuthResult> {
    let mut r = h.authenticate_keyboard_interactive_start(user, None).await.map_err(explain)?;
    // Un server non può tenerci qui per sempre
    for _ in 0..12 {
        r = match r {
            Kbd::Success => return Ok(AuthResult::Success),
            Kbd::Failure { remaining_methods, partial_success } => return Ok(AuthResult::Failure { remaining_methods, partial_success }),
            Kbd::InfoRequest { name, instructions, prompts } => {
                let ans = if prompts.is_empty() {
                    vec![]
                } else if prompts.len() == 1 && !prompts[0].echo && pw.is_some() {
                    vec![pw.take().unwrap().to_string()]
                } else {
                    let p: Vec<_> = prompts.iter().map(|p| json!({ "text": p.prompt, "echo": p.echo })).collect();
                    ask(core, "prompts", json!({ "device": d.label(), "name": name, "text": instructions, "prompts": p })).await?
                };
                h.authenticate_keyboard_interactive_respond(ans).await.map_err(explain)?
            }
        };
    }
    Err("L'apparecchio continua a chiedere dati: accesso interrotto.".into())
}

async fn load_key(core: &Arc<Core>, d: &Device) -> Res<russh::keys::PrivateKey> {
    let path = d.key_path.trim().to_string();
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Impossibile leggere la chiave {path}: {e}"))?;
    if text.trim_start().starts_with("ssh-") || text.contains("BEGIN SSH2 PUBLIC") {
        return Err("Il file scelto è la chiave pubblica. Serve quella privata (.ppk, oppure senza .pub).".into());
    }
    let encrypted = |t: &str| t.contains("ENCRYPTED") || (t.contains("PuTTY-User-Key-File") && !t.contains("Encryption: none"));
    if !encrypted(&text) {
        if let Ok(k) = russh::keys::decode_secret_key(&text, None) {
            return if k.is_encrypted() { unlock(core, d, &text).await } else { Ok(k) };
        }
    }
    unlock(core, d, &text).await
}

async fn unlock(core: &Arc<Core>, d: &Device, text: &str) -> Res<russh::keys::PrivateKey> {
    let sk = format!("key:{}", d.id);
    let mut stored = core.secrets.get(&sk);
    let mut failed = false;
    for _ in 0..4 {
        let (p, keep) = match stored.take() {
            Some(p) => (p, false),
            None => {
                let v = ask(core, "passphrase", json!({ "device": d.label(), "retry": failed, "can_save": !d.id.starts_with("tmp:") })).await?;
                (v.first().cloned().unwrap_or_default(), v.get(1).is_some_and(|s| s == "save"))
            }
        };
        // Il calcolo della frase segreta è volutamente lento: fuori dal ciclo degli eventi
        let (t, q) = (text.to_string(), p.clone());
        let k = tokio::task::spawn_blocking(move || russh::keys::decode_secret_key(&t, Some(&q))).await.map_err(|e| e.to_string())?;
        match k {
            Ok(k) if !k.is_encrypted() => {
                if keep {
                    let _ = core.secrets.set(&sk, &p);
                }
                return Ok(k);
            }
            _ => {
                failed = true;
                if !quiet() {
                    core.secrets.delete(&sk);
                }
            }
        }
    }
    Err("Frase segreta della chiave non corretta, oppure formato della chiave non riconosciuto.".into())
}
