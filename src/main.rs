#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Ponte tra l'interfaccia e il motore.
use serde_json::{json, Value};
use std::sync::Arc;
use sumconnex::engine::{ai, diario, medico, procedura, proxmox, salute, sincro, tunnel, book::{Device, Pair, Tunnel}, copies, files, monitor, scan, secrets::Secrets, serial, session, ssh, transfer, update, wol, Core, Res, Ui};
use tauri::{AppHandle, Emitter, Manager, State};

struct Window(AppHandle);
impl Ui for Window {
    fn emit(&self, event: &str, payload: Value) {
        let _ = self.0.emit(event, payload);
    }
}
type C<'a> = State<'a, Arc<Core>>;

#[tauri::command]
async fn init(c: C<'_>) -> Res<Value> {
    let drives = tokio::task::spawn_blocking(files::drives).await.map_err(|e| e.to_string())?;
    let old = c.book.options().last_version;
    let now = env!("CARGO_PKG_VERSION");
    if old != now {
        let _ = c.book.set_options(|o| o.last_version = now.into());
    }
    Ok(json!({ "updated": !old.is_empty() && update::version(now) > update::version(&old), "devices": c.book.devices(), "drives": drives, "home": files::home(), "net": scan::default_net(), "version": env!("CARGO_PKG_VERSION") }))
}
#[tauri::command]
fn book_put(c: C, device: Device) -> Res<Vec<Device>> {
    c.book.put(device)?;
    Ok(c.book.devices())
}
#[tauri::command]
fn book_delete(c: C, id: String) -> Res<Vec<Device>> {
    c.book.delete(&id)?;
    c.secrets.delete(&format!("pw:{id}"));
    c.secrets.delete(&format!("key:{id}"));
    c.secrets.delete(&format!("smb:{id}"));
    diario::forget(&c, &id);
    tunnel::close_device(&c, &id);
    Ok(c.book.devices())
}
#[tauri::command]
fn forget_secrets(c: C, id: String) {
    c.secrets.delete(&format!("pw:{id}"));
    c.secrets.delete(&format!("key:{id}"));
    c.secrets.delete(&format!("smb:{id}"));
}
#[tauri::command]
fn host_key(c: C, device: Device) -> Option<String> {
    c.book.host_key(&ssh::addr_key(&device)).map(|k| k.fingerprint)
}
#[tauri::command]
fn forget_host_key(c: C, device: Device) -> Res<()> {
    c.book.set_host_key(&ssh::addr_key(&device), None)
}
#[tauri::command]
fn answer(c: C, id: u64, values: Option<Vec<String>>) {
    c.answer(id, values)
}

#[tauri::command]
async fn term_open(c: C<'_>, sid: u32, device: Device, cols: u16, rows: u16) -> Res<()> {
    session::open(&c, sid, device, cols, rows);
    Ok(())
}
#[tauri::command]
fn term_write(c: C, sid: u32, data: String) -> Res<()> {
    session::send(&c, sid, session::Cmd::Data(data.into_bytes()))
}
#[tauri::command]
fn term_resize(c: C, sid: u32, cols: u16, rows: u16) {
    let _ = session::send(&c, sid, session::Cmd::Resize(cols, rows));
}
#[tauri::command]
fn term_ack(c: C, sid: u32, n: usize) {
    session::ack(&c, sid, n)
}
#[tauri::command]
fn term_close(c: C, sid: u32) {
    session::close(&c, sid)
}
#[tauri::command]
async fn serial_ports() -> Res<Vec<(String, String)>> {
    tokio::task::spawn_blocking(serial::ports).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn fs_list(c: C<'_>, device: Option<Device>, path: String) -> Res<files::Listing> {
    files::get(&c, device.as_ref()).await?.list(&path).await
}
#[tauri::command]
async fn fs_mkdir(c: C<'_>, device: Option<Device>, dir: String, name: String) -> Res<()> {
    files::check_new_name(&name)?;
    let f = files::get(&c, device.as_ref()).await?;
    f.mkdir(&f.join(&dir, &name)).await
}
#[tauri::command]
async fn fs_rename(c: C<'_>, device: Option<Device>, dir: String, from: String, to: String) -> Res<()> {
    files::check_new_name(&to)?;
    let f = files::get(&c, device.as_ref()).await?;
    f.rename(&f.join(&dir, &from), &f.join(&dir, &to)).await
}
#[tauri::command]
async fn fs_delete(c: C<'_>, device: Option<Device>, dir: String, names: Vec<String>) -> Res<()> {
    let f = files::get(&c, device.as_ref()).await?;
    for n in names {
        files::check_new_name(&n)?;
        f.delete(&f.join(&dir, &n)).await.map_err(|e| format!("{n}: {e}"))?;
    }
    Ok(())
}
#[tauri::command]
async fn fs_chmod(c: C<'_>, device: Option<Device>, dir: String, name: String, mode: u32) -> Res<()> {
    let f = files::get(&c, device.as_ref()).await?;
    f.chmod(&f.join(&dir, &name), mode).await
}
#[tauri::command]
async fn fs_peek(c: C<'_>, device: Option<Device>, dir: String, name: String) -> Res<(String, bool)> {
    let f = files::get(&c, device.as_ref()).await?;
    f.peek(&f.join(&dir, &name)).await
}
#[tauri::command]
async fn fs_close(c: C<'_>, id: String) -> Res<()> {
    c.sftp.lock().await.remove(&id);
    c.smb.lock().await.remove(&id);
    Ok(())
}
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn copy(c: C<'_>, from: Option<Device>, dir: String, names: Vec<String>, to: Option<Device>, to_dir: String, dest: String, mv: bool) -> Res<u64> {
    if names.is_empty() {
        return Err("Scegli almeno un elemento.".into());
    }
    let a = files::get(&c, from.as_ref()).await?;
    let b = files::get(&c, to.as_ref()).await?;
    let paths = names.iter().map(|n| a.join(&dir, n)).collect();
    Ok(transfer::start(&c, a, paths, b, to_dir, dest, mv))
}
#[tauri::command]
fn job_cancel(c: C, id: u64) {
    transfer::cancel(&c, id)
}

#[tauri::command]
async fn scan_net(c: C<'_>, net: String) -> Res<usize> {
    scan::run(&c, &net).await
}
#[tauri::command]
fn open_web(url: String) -> Res<()> {
    let ok = (url.starts_with("http://") || url.starts_with("https://")) && !url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '"');
    if !ok {
        return Err("L'indirizzo del pannello deve iniziare con http:// o https://".into());
    }
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn options(c: C) -> Value {
    json!({ "auto_update": c.book.options().auto_update, "token": c.secrets.get(update::TOKEN).is_some() })
}
/// `token`: assente = non cambia, vuoto = si cancella.
#[tauri::command]
fn set_options(c: C, auto_update: bool, token: Option<String>) -> Res<()> {
    match token.as_deref().map(str::trim) {
        Some("") => c.secrets.delete(update::TOKEN),
        Some(t) => c.secrets.set(update::TOKEN, t)?,
        None => {}
    }
    c.book.set_options(|o| o.auto_update = auto_update)
}
/// `auto`: controllo silenzioso all'avvio, al massimo una volta al giorno.
#[tauri::command]
async fn update_check(c: C<'_>, auto: bool) -> Res<Option<update::Update>> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let o = c.book.options();
    if auto && (!o.auto_update || now.saturating_sub(o.last_check) < 86_400) {
        return Ok(None);
    }
    let r = find_update(&c).await;
    if r.is_ok() {
        // Se c'è una versione nuova lo si ripete anche al prossimo avvio
        let _ = c.book.set_options(|o| o.last_check = if matches!(r, Ok(None)) { now } else { 0 });
    }
    r
}
async fn find_update(c: &Arc<Core>) -> Res<Option<update::Update>> {
    let c = c.clone();
    tokio::task::spawn_blocking(move || update::check(update::API, env!("CARGO_PKG_VERSION"), c.secrets.get(update::TOKEN).as_deref())).await.map_err(|e| e.to_string())?
}
/// Scarica, verifica, avvia l'installer e chiude il programma.
#[tauri::command]
async fn update_install(app: AppHandle, c: C<'_>) -> Res<()> {
    if !cfg!(windows) {
        return Err("L'installer è disponibile solo per Windows.".into());
    }
    let u = find_update(&c).await?.ok_or("Il programma è già aggiornato.")?;
    let k = c.inner().clone();
    let exe = tokio::task::spawn_blocking(move || {
        let last = std::cell::Cell::new(0);
        update::download(update::API, &u, k.secrets.get(update::TOKEN).as_deref(), &k.book.dir.join("aggiornamento"), |n| {
            if n - last.get() > 200_000 || n == u.size {
                last.set(n);
                k.ui.emit("update", json!({ "done": n, "total": u.size }));
            }
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    update::launch(&exe)?;
    app.exit(0);
    Ok(())
}

#[derive(serde::Serialize)]
struct Doc {
    text: String,
    crlf: bool,
    bom: bool,
    sha: String,
}
fn doc(v: &[u8]) -> Res<Doc> {
    let t = copies::to_text(v)?;
    Ok(Doc { text: t.text, crlf: t.crlf, bom: t.bom, sha: copies::sha(v) })
}
#[tauri::command]
async fn edit_open(c: C<'_>, device: Option<Device>, dir: String, name: String) -> Res<(String, Doc)> {
    let f = files::get(&c, device.as_ref()).await?;
    let p = f.join(&dir, &name);
    let (v, cut) = f.read(&p, 2 << 20).await?;
    if cut {
        return Err("Il file supera i 2 MB: copialo con F5 e modificalo con il suo programma.".into());
    }
    Ok((p, doc(&v)?))
}
/// `sha` assente: sovrascrive anche se nel frattempo è cambiato.
#[tauri::command]
async fn edit_save(c: C<'_>, device: Option<Device>, path: String, text: String, crlf: bool, bom: bool, sha: Option<String>) -> Res<String> {
    copies::save(&c, device.as_ref(), &path, &copies::from_text(&text, crlf, bom), sha.as_deref()).await
}
#[tauri::command]
fn copies_list(c: C, id: String) -> Vec<copies::Item> {
    copies::list(&c, &id)
}
#[tauri::command]
fn copies_read(c: C, id: String, path: String, sha: String) -> Res<Doc> {
    doc(&copies::read(&c, &id, &path, &sha)?)
}
#[tauri::command]
async fn copies_run(c: C<'_>, device: Device) -> Res<(usize, usize, Vec<String>)> {
    copies::run(&c, &device, false).await
}
/// Copie periodiche scadute: in silenzio. Restituisce (nome, esito).
#[tauri::command]
async fn copies_due(c: C<'_>) -> Res<Vec<(String, String)>> {
    let mut out = vec![];
    for d in copies::due(&c) {
        let r = match copies::run(&c, &d, true).await {
            Ok((n, _, bad)) if bad.is_empty() => format!("copia fatta, {n} file cambiati"),
            Ok((_, _, bad)) => format!("copia incompleta: {}", bad.join("; ")),
            Err(e) => format!("copia non fatta: {e}"),
        };
        out.push((d.label().to_string(), r));
    }
    Ok(out)
}
#[tauri::command]
async fn copies_restore(c: C<'_>, device: Device, path: String, sha: String) -> Res<()> {
    if path.starts_with('!') {
        return Err("È la risposta di un comando: si può leggere e confrontare, non ripristinare.".into());
    }
    let v = copies::read(&c, &device.id, &path, &sha)?;
    copies::save(&c, Some(&device), &path, &v, None).await.map(|_| ())
}

#[tauri::command]
async fn probe(c: C<'_>, device: Device) -> Res<monitor::Probe> {
    Ok(monitor::probe(&c, &device).await)
}
#[tauri::command]
async fn alive(device: Device) -> Option<bool> {
    monitor::alive(&device).await
}
#[tauri::command]
async fn wake(device: Device) -> Res<String> {
    wol::wake(&device.mac, &device.host).await
}
#[tauri::command]
async fn mac_find(host: String) -> Res<String> {
    wol::find(&host).await
}
#[tauri::command]
fn mac_check(macs: String) -> Res<String> {
    Ok(wol::parse(&macs)?.iter().map(wol::show).collect::<Vec<_>>().join(", "))
}
#[tauri::command]
fn probe_stop(c: C) {
    c.watched.lock().unwrap().clear()
}

/// Apparecchio dello schedario: visite e procedure non valgono per indirizzi di passaggio.
fn known(c: &Core, id: &str) -> Res<Device> {
    c.book.devices().into_iter().find(|d| d.id == id).ok_or_else(|| "Aggiungi prima l'apparecchio allo schedario.".into())
}
#[tauri::command]
async fn visit(c: C<'_>, id: String) -> Res<salute::Visit> {
    let d = known(&c, &id)?;
    salute::visit(&c, &d, false).await
}
/// Ultima visita, andamento e misure per i grafici.
#[tauri::command]
fn health(c: C, id: String) -> Value {
    let v = diario::visits(&c, &id);
    let prev = v.len().checked_sub(2).map(|i| v[i].time);
    json!({ "visit": v.last(), "previous": prev, "rows": diario::rows(&c, &id).into_iter().filter(|r| r.k.is_empty()).collect::<Vec<_>>() })
}
#[tauri::command]
fn health_all(c: C) -> Value {
    let l: Vec<Value> = c.book.devices().iter().map(|d| {
        let v = diario::visits(&c, &d.id).pop();
        let n = |s: &str| v.as_ref().map_or(0, |v| v.items.iter().filter(|i| i.state == s && !d.wanted.iter().any(|w| w.id == i.id)).count());
        json!({ "id": d.id, "time": v.as_ref().map(|v| v.time), "bad": n("bad"), "warn": n("warn") })
    }).collect();
    let o = c.book.options();
    json!({ "devices": l, "morning": o.morning, "last": medico::last_morning(&c) })
}
#[tauri::command]
fn changes(c: C, id: String, days: u64, tz: i64) -> Res<Vec<diario::Change>> {
    Ok(diario::changes(&c, &known(&c, &id)?, days.clamp(1, 90), tz.clamp(-50_400, 50_400)))
}
#[tauri::command]
async fn report(c: C<'_>, id: u64, device: String, area: String) -> Res<medico::Report> {
    let k = c.inner().clone();
    tokio::task::spawn_blocking(move || medico::report(&k, id, &device, &area)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn cause(c: C<'_>, id: u64, device: String, what: String, days: u64, tz: i64) -> Res<medico::Report> {
    let k = c.inner().clone();
    tokio::task::spawn_blocking(move || { let d = known(&k, &device)?; medico::cause(&k, id, &d, &what, days.clamp(1, 90), tz.clamp(-50_400, 50_400)) }).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn morning(c: C<'_>, day: String, force: bool) -> Res<Option<medico::Morning>> {
    medico::morning(&c, &day, force).await
}
#[tauri::command]
fn morning_set(c: C, on: bool) -> Res<()> {
    c.book.set_options(|o| o.morning = on)
}
#[tauri::command]
async fn plan(c: C<'_>, id: u64, goal: String, devices: Vec<String>) -> Res<procedura::Plan> {
    let k = c.inner().clone();
    tokio::task::spawn_blocking(move || {
        let d = devices.iter().map(|x| known(&k, x)).collect::<Res<Vec<_>>>()?;
        procedura::plan(&k, id, &goal, &d)
    }).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn plan_run(c: C<'_>, id: u64, step: usize, cmd: String) -> Res<procedura::Outcome> {
    procedura::run(&c, id, step, &cmd).await
}
#[tauri::command]
fn plan_stop(c: C, id: u64) {
    procedura::halt(&c, id)
}
#[tauri::command]
fn plan_skip(c: C, id: u64, step: usize) -> Res<usize> {
    procedura::skip(&c, id, step)
}

/// "" = questo computer, id dell'apparecchio, oppure "smb:id".
async fn place(c: &Arc<Core>, src: &str) -> Res<files::Fs> {
    if src.is_empty() {
        return Ok(files::Fs::Local);
    }
    let (id, via) = src.strip_prefix("smb:").map_or((src, ""), |x| (x, "smb"));
    let mut d = known(c, id)?;
    d.via = via.into();
    files::get(c, Some(&d)).await
}
#[tauri::command]
async fn sync_compare(c: C<'_>, id: u64, pair: Pair) -> Res<sincro::Preview> {
    let (a, b) = (place(&c, &pair.a).await?, place(&c, &pair.b).await?);
    sincro::compare(&c, id, a, &pair.a_dir, b, &pair.b_dir, &pair.mode, &pair.exclude, pair.keep).await
}
#[tauri::command]
fn sync_stop(c: C, id: u64) {
    c.sync_stop.fetch_max(id, std::sync::atomic::Ordering::Relaxed);
}
#[tauri::command]
async fn sync_run(c: C<'_>, id: u64, chosen: Vec<usize>, stamp: String, pair: Pair, title: String, dest: String) -> Res<u64> {
    let j = sincro::run(&c, id, chosen, &stamp, title, dest)?;
    let _ = c.book.set_options(|o| if let Some(p) = o.pairs.iter_mut().find(|p| p.id == pair.id) { p.last = copies::now() });
    Ok(j)
}
#[tauri::command]
fn pairs(c: C) -> Value {
    json!({ "pairs": c.book.options().pairs, "exclude": sincro::EXCLUDE, "kept": sincro::KEPT })
}
#[tauri::command]
fn pair_put(c: C, pair: Pair) -> Res<()> {
    c.book.set_options(|o| match o.pairs.iter_mut().find(|p| p.id == pair.id) {
        Some(p) => *p = pair,
        None => o.pairs.push(pair),
    })
}
#[tauri::command]
fn pair_delete(c: C, id: String) -> Res<()> {
    c.book.set_options(|o| o.pairs.retain(|p| p.id != id))
}
#[tauri::command]
fn tunnels(c: C) -> Vec<Value> {
    tunnel::list(&c)
}
#[tauri::command]
async fn tunnel_open(c: C<'_>, device: String, tunnel: Tunnel) -> Res<u16> {
    let d = known(&c, &device)?;
    tunnel::open(&c, &d, &tunnel).await
}
#[tauri::command]
fn tunnel_close(c: C, id: String) {
    tunnel::close(&c, &id)
}
#[tauri::command]
async fn tunnel_find(c: C<'_>, device: String) -> Res<Vec<(u16, String)>> {
    let d = known(&c, &device)?;
    tunnel::find(&c, &d).await
}
#[tauri::command]
async fn pve_view(c: C<'_>, device: String) -> Res<proxmox::View> {
    let d = known(&c, &device)?;
    proxmox::view(&c, &d).await
}
#[tauri::command]
async fn pve_act(c: C<'_>, device: String, id: u32, name: String, act: String) -> Res<()> {
    let d = known(&c, &device)?;
    proxmox::act(&c, &d, id, &name, &act).await
}
#[tauri::command]
fn pve_leave(c: C) {
    proxmox::leave(&c)
}

#[tauri::command]
async fn ai_find(c: C<'_>) -> Res<Value> {
    let k = c.inner().clone();
    let (found, ports, why) = tokio::task::spawn_blocking(move || ai::discover(&k)).await.map_err(|e| e.to_string())?;
    let o = c.book.options();
    Ok(json!({ "on": o.ai, "url": o.ai_url, "model": o.ai_model, "api": o.ai_api, "ports": ports, "why": why, "key": c.secrets.get(ai::KEY).is_some(), "found": found }))
}
/// Prova un indirizzo prima di salvarlo. Senza una chiave nuova usa quella salvata, ma solo se l'indirizzo è lo stesso.
#[tauri::command]
async fn ai_check(c: C<'_>, url: String, key: Option<String>) -> Res<ai::Service> {
    let same = ai::local(&url)? == ai::local(&c.book.options().ai_url).unwrap_or_default();
    let key = key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).or_else(|| if same { c.secrets.get(ai::KEY) } else { None });
    tokio::task::spawn_blocking(move || ai::probe(&url, key.as_deref())).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn ai_lan() -> Vec<ai::Service> {
    ai::lan(wol::mine()).await
}
#[tauri::command]
fn ai_set(c: C, on: bool, url: String, model: String, api: String, key: Option<String>) -> Res<()> {
    if !url.trim().is_empty() {
        ai::local(&url)?;
    } else if key.as_deref().is_some_and(|k| !k.trim().is_empty()) {
        return Err("Per usare una chiave scegli anche l'indirizzo dell'IA: la chiave viene inviata solo lì.".into());
    }
    *c.ai_last.lock().unwrap() = None;
    match key.as_deref().map(str::trim) {
        Some("") => c.secrets.delete(ai::KEY),
        Some(k) => c.secrets.set(ai::KEY, k)?,
        None => {}
    }
    c.book.set_options(|o| {
        o.ai = on;
        o.ai_url = url.trim().into();
        o.ai_model = model.trim().into();
        o.ai_api = if matches!(api.as_str(), "openai" | "anthropic") { api } else { String::new() };
    })
}
#[tauri::command]
async fn ai_ask(c: C<'_>, id: u64, question: String, context: String, device: String) -> Res<()> {
    let k = c.inner().clone();
    tokio::task::spawn_blocking(move || {
        let (s, m) = ai::current(&k)?;
        k.ui.emit("ai", json!({ "id": id, "from": format!("{}{}", s.name, if m.is_empty() { String::new() } else { format!(", {m}") }) }));
        ai::ask(&k, id, &s, &m, &question, &context, &device)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn ai_stop(c: C, id: u64) {
    c.ai_stop.fetch_max(id, std::sync::atomic::Ordering::Relaxed);
}

/// Usato dalla disinstallazione, se l'utente chiede di cancellare anche i suoi dati.
fn erase(dir: &std::path::Path) {
    let sec = Secrets::system(dir);
    if let Ok(b) = sumconnex::engine::book::Book::open(dir.into()) {
        for d in b.devices() {
            sec.delete(&format!("pw:{}", d.id));
            sec.delete(&format!("key:{}", d.id));
            sec.delete(&format!("smb:{}", d.id));
        }
    }
    sec.delete(update::TOKEN);
    sec.delete(ai::KEY);
    // Cartella creata e usata solo dal programma
    let _ = std::fs::remove_dir_all(dir.join("copie"));
    let _ = std::fs::remove_dir_all(dir.join("diario"));
    update::clean(&dir.join("aggiornamento"));
    for f in ["schedario.json", "chiavi-host.json", "opzioni.json", "segreti.dat", "segreti.tmp"] {
        let _ = std::fs::remove_file(dir.join(f));
    }
    // Solo se vuote: eventuali file dell'utente restano
    let _ = std::fs::remove_dir(dir.join("aggiornamento"));
    let _ = std::fs::remove_dir(dir);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--cancella-dati") {
        if let Some(d) = std::env::var_os("APPDATA") {
            erase(&std::path::Path::new(&d).join("Sum Connex"));
        }
        return;
    }
    let r = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().config_dir()?.join("Sum Connex");
            match { let sec = Secrets::system(&dir); Core::new(Box::new(Window(app.handle().clone())), dir, sec) } {
                Ok(c) => {
                    update::clean(&c.book.dir.join("aggiornamento"));
                    app.manage(c);
                    Ok(())
                }
                Err(e) => {
                    use tauri_plugin_dialog::DialogExt;
                    app.dialog().message(e).title("Sum Connex").show(|_| std::process::exit(1));
                    Ok(())
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            init, book_put, book_delete, forget_secrets, host_key, forget_host_key, answer, term_open, term_write, term_resize, term_ack, term_close,
            serial_ports, fs_list, fs_mkdir, fs_rename, fs_delete, fs_chmod, fs_peek, fs_close, copy, job_cancel, scan_net, open_web, options, set_options, update_check, update_install,
            edit_open, edit_save, copies_list, copies_read, copies_run, copies_due, copies_restore, probe, probe_stop, alive, wake, mac_find, mac_check, ai_find, ai_check, ai_lan, ai_set, ai_ask, ai_stop,
            visit, health, health_all, changes, report, cause, morning, morning_set, plan, plan_run, plan_stop, plan_skip,
            sync_compare, sync_stop, sync_run, pairs, pair_put, pair_delete, tunnels, tunnel_open, tunnel_close, tunnel_find, pve_view, pve_act, pve_leave
        ])
        .run(tauri::generate_context!());
    if let Err(e) = r {
        eprintln!("Sum Connex non si avvia: {e}");
    }
}
