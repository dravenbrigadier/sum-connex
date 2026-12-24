//! Cartelle sincronizzate. Prima un confronto che legge soltanto, poi si esegue ciò che l'utente
//! ha approvato. Regole: niente si cancella per sempre, ogni file si ricontrolla un attimo prima,
//! e quello che non si è potuto leggere non viene mai toccato dall'altra parte.
use super::{files::{Entry, Fs}, transfer::{self, Job, STOPPED}, Core, Res};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;

/// Dove finisce, sugli apparecchi, ciò che viene tolto o sostituito.
pub const KEPT: &str = "_Sum Connex conservati";
pub const EXCLUDE: &str = "@eaDir, #recycle, #snapshot, .DS_Store, Thumbs.db, desktop.ini, $RECYCLE.BIN, System Volume Information, lost+found";
const MAX: usize = 200_000;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Action {
    /// new, update, delete
    pub op: String,
    /// Lato che cambia: "a" o "b"
    pub side: String,
    pub rel: String,
    pub dir: bool,
    pub size: u64,
    pub time: u64,
    pub old_size: u64,
    pub old_time: u64,
    pub warn: String,
    /// Proposta iniziale: i casi dubbi partono spenti
    pub on: bool,
    #[serde(skip)]
    from: String,
    #[serde(skip)]
    to: String,
}

#[derive(Serialize, Debug)]
pub struct Preview {
    pub id: u64,
    pub actions: Vec<Action>,
    pub skipped: Vec<(String, String)>,
    /// File già uguali
    pub same: u64,
    /// File presenti solo a destinazione, lasciati dove sono
    pub extra: u64,
    pub files_a: u64,
    pub files_b: u64,
}

pub struct Ready {
    a: Fs,
    b: Fs,
    a_root: String,
    b_root: String,
    keep: bool,
    actions: Vec<Action>,
}

struct Node {
    path: String,
    rel: String,
    e: Entry,
}

#[derive(Default)]
struct Tree {
    nodes: BTreeMap<String, Node>,
    /// Ciò che non si deve toccare da nessuna delle due parti
    blocked: BTreeMap<String, String>,
    files: u64,
}

fn part(n: &str) -> bool {
    n.strip_suffix(".part").and_then(|x| x.rsplit_once(".sum")).is_some_and(|x| !x.1.is_empty() && x.1.bytes().all(|c| c.is_ascii_digit()))
}

fn close(a: u64, b: u64) -> bool {
    a.abs_diff(b) <= 2
}

/// `key` o una delle cartelle che la contengono.
fn under<'a>(set: &'a BTreeMap<String, String>, key: &str) -> Option<&'a String> {
    let mut k = key;
    loop {
        if let Some(w) = set.get(k) { return Some(w) }
        k = &k[..k.rfind('/')?];
    }
}

async fn walk(core: &Core, id: u64, fs: &Fs, root: &str, excl: &BTreeSet<String>, fold: bool, win: bool, side: &str) -> Res<Tree> {
    let mut t = Tree::default();
    let mut todo = vec![(root.to_string(), String::new())];
    let mut last = std::time::Instant::now();
    while let Some((dir, rel)) = todo.pop() {
        if core.sync_stop.load(Relaxed) >= id { return Err(STOPPED.into()) }
        let key = |r: &str| if fold { r.to_lowercase() } else { r.to_string() };
        let list = match fs.list(&dir).await {
            Ok(l) => l.entries,
            Err(e) if rel.is_empty() => return Err(e),
            Err(e) => {
                t.blocked.insert(key(&rel), format!("Cartella non leggibile: {e}"));
                continue;
            }
        };
        for e in list {
            if part(&e.name) || e.name == KEPT || excl.contains(&e.name.to_lowercase()) { continue }
            let r = if rel.is_empty() { e.name.clone() } else { format!("{rel}/{}", e.name) };
            let k = key(&r);
            if e.link {
                t.blocked.insert(k, "È un collegamento: non viene seguito né toccato.".into());
                continue;
            }
            if win && super::files::safe_local_name(&e.name).ok().as_deref() != Some(&e.name) {
                t.blocked.insert(k, "Windows non accetta questo nome.".into());
                continue;
            }
            if t.nodes.contains_key(&k) {
                t.nodes.remove(&k);
                t.blocked.insert(k, "Due nomi che differiscono solo per le maiuscole.".into());
                continue;
            }
            if t.blocked.contains_key(&k) { continue }
            let path = fs.join(&dir, &e.name);
            if e.dir { todo.push((path.clone(), r.clone())) } else { t.files += 1 }
            t.nodes.insert(k, Node { path, rel: r, e });
            if t.nodes.len() > MAX { return Err("Ci sono più di 200.000 elementi: scegli una cartella più piccola.".into()) }
        }
        if last.elapsed().as_millis() > 200 {
            last = std::time::Instant::now();
            core.ui.emit("sync", serde_json::json!({ "id": id, "side": side, "n": t.nodes.len(), "dir": rel }));
        }
    }
    Ok(t)
}

fn build(mut a: Tree, mut b: Tree, fa: &Fs, fb: &Fs, ra: &str, rb: &str, mode: &str) -> Preview {
    let mut bad = std::mem::take(&mut a.blocked);
    for (k, w) in std::mem::take(&mut b.blocked) { bad.entry(k).or_insert(w); }
    let keys: BTreeSet<String> = a.nodes.keys().chain(b.nodes.keys()).cloned().collect();
    let mut p = Preview { id: 0, actions: vec![], skipped: vec![], same: 0, extra: 0, files_a: a.files, files_b: b.files };
    // Percorso di arrivo di un elemento nuovo: segue il nome vero delle cartelle già presenti
    let dest = |t: &Tree, fs: &Fs, root: &str, made: &BTreeMap<String, String>, key: &str, name: &str| -> String {
        match key.rfind('/') {
            None => fs.join(root, name),
            Some(i) => {
                let par = &key[..i];
                let base = t.nodes.get(par).map(|n| n.path.clone()).or_else(|| made.get(par).cloned()).unwrap_or_else(|| root.into());
                fs.join(&base, name)
            }
        }
    };
    let (mut made_a, mut made_b) = (BTreeMap::new(), BTreeMap::new());
    for k in &keys {
        if under(&bad, k).is_some() { continue }
        let act = |op: &str, side: &str, n: &Node, old: Option<&Node>, to: String, warn: &str| Action {
            op: op.into(), side: side.into(), rel: n.rel.clone(), dir: n.e.dir, size: n.e.size, time: n.e.time,
            old_size: old.map_or(0, |x| x.e.size), old_time: old.map_or(0, |x| x.e.time), warn: warn.into(), on: warn.is_empty(), from: n.path.clone(), to,
        };
        match (a.nodes.get(k), b.nodes.get(k)) {
            (Some(x), Some(y)) if x.e.dir != y.e.dir => {
                bad.insert(k.clone(), "Da una parte è un file, dall'altra una cartella.".into());
            }
            (Some(x), Some(_)) if x.e.dir => {}
            (Some(x), Some(y)) => {
                let (tx, ty) = (x.e.time, y.e.time);
                let known = tx > 0 && ty > 0;
                if x.e.size == y.e.size && (!known || close(tx, ty)) {
                    p.same += 1;
                } else if mode == "due" {
                    if !known || close(tx, ty) {
                        p.actions.push(act("update", "b", x, Some(y), y.path.clone(), "Stessa data ma contenuto diverso: decidi tu quale tenere."));
                    } else if tx > ty {
                        p.actions.push(act("update", "b", x, Some(y), y.path.clone(), ""));
                    } else {
                        p.actions.push(act("update", "a", y, Some(x), x.path.clone(), ""));
                    }
                } else {
                    p.actions.push(act("update", "b", x, Some(y), y.path.clone(), if known && ty > tx + 2 { "A destinazione c'è una versione più recente." } else { "" }));
                }
            }
            (Some(x), None) => {
                let to = dest(&b, fb, rb, &made_b, k, &x.e.name);
                if x.e.dir { made_b.insert(k.clone(), to.clone()); }
                p.actions.push(act("new", "b", x, None, to, ""));
            }
            (None, Some(y)) if mode == "due" => {
                let to = dest(&a, fa, ra, &made_a, k, &y.e.name);
                if y.e.dir { made_a.insert(k.clone(), to.clone()); }
                p.actions.push(act("new", "a", y, None, to, ""));
            }
            (None, Some(y)) if mode == "specchio" => {
                // `from` è dove il file dovrebbe trovarsi: si ricontrolla che manchi davvero
                let from = dest(&a, fa, ra, &made_a, k, &y.e.name);
                made_a.insert(k.clone(), from.clone());
                p.actions.push(Action { from, ..act("delete", "b", y, Some(y), y.path.clone(), "") });
            }
            (None, Some(y)) => p.extra += u64::from(!y.e.dir),
            _ => {}
        }
    }
    p.skipped = bad.into_iter().collect();
    p
}

/// Confronto: legge soltanto.
#[allow(clippy::too_many_arguments)]
pub async fn compare(core: &Arc<Core>, id: u64, a: Fs, a_dir: &str, b: Fs, b_dir: &str, mode: &str, exclude: &str, keep: bool) -> Res<Preview> {
    if !["copia", "specchio", "due"].contains(&mode) { return Err("Tipo di sincronizzazione sconosciuto.".into()) }
    if a_dir.trim().is_empty() || b_dir.trim().is_empty() { return Err("Scegli tutte e due le cartelle.".into()) }
    // Il percorso vero, così due modi di scrivere la stessa cartella si riconoscono
    let ra = a.list(a_dir).await.map_err(|e| format!("Prima cartella: {e}"))?.path;
    let rb = b.list(b_dir).await.map_err(|e| format!("Seconda cartella: {e}"))?.path;
    if transfer::same_place(&a, &b) {
        let n = |p: &str| { let p = p.replace('\\', "/").trim_end_matches('/').to_string() + "/"; if a.windows() { p.to_lowercase() } else { p } };
        if n(&ra).starts_with(&n(&rb)) || n(&rb).starts_with(&n(&ra)) {
            return Err("Le due cartelle sono la stessa, o una sta dentro l'altra.".into());
        }
    }
    let excl: BTreeSet<String> = exclude.split([',', '\n']).map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
    let win = a.windows() || b.windows();
    let (ta, tb) = tokio::join!(walk(core, id, &a, &ra, &excl, win, win, "a"), walk(core, id, &b, &rb, &excl, win, win, "b"));
    let (ta, tb) = (ta.map_err(|e| if e == STOPPED { e } else { format!("Prima cartella: {e}") })?, tb.map_err(|e| if e == STOPPED { e } else { format!("Seconda cartella: {e}") })?);
    if mode == "specchio" && ta.files == 0 && tb.files > 0 {
        return Err("La cartella di partenza è vuota: con lo specchio si svuoterebbe anche l'altra. Forse un disco non è collegato.".into());
    }
    let mut p = build(ta, tb, &a, &b, &ra, &rb, mode);
    p.id = core.id();
    let mut g = core.syncs.lock().unwrap();
    // Si tiene solo l'ultima anteprima: quella che l'utente sta guardando
    g.clear();
    g.insert(p.id, Ready { a, b, a_root: ra, b_root: rb, keep, actions: p.actions.clone() });
    Ok(p)
}

/// Esegue le azioni scelte di un'anteprima. Ogni anteprima vale una volta sola.
pub fn run(core: &Arc<Core>, id: u64, chosen: Vec<usize>, stamp: &str, title: String, dest: String) -> Res<u64> {
    let r = core.syncs.lock().unwrap().remove(&id).ok_or("Questa anteprima non vale più: ripeti il confronto.")?;
    let mut v: Vec<Action> = vec![];
    let mut seen = BTreeSet::new();
    for i in chosen {
        if seen.insert(i) { v.push(r.actions.get(i).cloned().ok_or("Anteprima non valida.")?) }
    }
    if v.is_empty() { return Err("Non hai scelto niente.".into()) }
    let stamp: String = stamp.chars().filter(|c| c.is_ascii_digit() || "-. ".contains(*c)).take(24).collect();
    Ok(transfer::spawn(core, title, dest, move |j| async move { work(&j, &r, v, stamp.trim()).await }))
}

async fn mkdirs(fs: &Fs, dir: &str) -> Res<()> {
    let mut miss = vec![];
    let mut p = dir.to_string();
    loop {
        match fs.stat(&p).await? {
            Some(e) if e.dir => break,
            Some(_) => return Err(format!("{} non è una cartella.", Fs::base(&p))),
            None => miss.push(p.clone()),
        }
        p = fs.parent(&p).ok_or("Percorso non valido.")?;
    }
    for d in miss.iter().rev() { fs.mkdir(d).await? }
    Ok(())
}

/// Mette da parte un file: nel Cestino su questo computer, tra i conservati sugli apparecchi.
async fn aside(fs: &Fs, root: &str, path: &str, rel: &str, stamp: &str) -> Res<Option<String>> {
    if matches!(fs, Fs::Local) {
        return fs.delete(path).await.map(|_| None);
    }
    let to = fs.join(&fs.join(&fs.join(root, KEPT), stamp), rel);
    mkdirs(fs, &fs.parent(&to).ok_or("Percorso non valido.")?).await?;
    fs.rename(path, &to).await?;
    Ok(Some(to))
}

const CHANGED: &str = "è cambiato dopo l'anteprima, non toccato";

fn is(e: &Option<Entry>, size: u64, time: u64) -> bool {
    e.as_ref().is_some_and(|e| !e.link && !e.dir && e.size == size && (time == 0 || e.time == 0 || close(e.time, time)))
}

async fn one(j: &Job, r: &Ready, x: &Action, stamp: &str) -> Res<bool> {
    let (src, dst, root) = if x.side == "b" { (&r.a, &r.b, &r.b_root) } else { (&r.b, &r.a, &r.a_root) };
    if x.op == "delete" {
        if src.stat(&x.from).await?.is_some() { return Ok(false) }
        let now = dst.stat(&x.to).await?;
        if x.dir {
            // Solo se è rimasta vuota: può contenere cose escluse o non lette
            if now.is_some_and(|e| e.dir && !e.link) && dst.list(&x.to).await?.entries.is_empty() { dst.rmdir(&x.to).await? }
            return Ok(true);
        }
        if !is(&now, x.old_size, x.old_time) { return Ok(false) }
        aside(dst, root, &x.to, &x.rel, stamp).await?;
        return Ok(true);
    }
    if x.dir { return mkdirs(dst, &x.to).await.map(|_| true) }
    if !is(&src.stat(&x.from).await?, x.size, x.time) { return Ok(false) }
    let old = dst.stat(&x.to).await?;
    if x.op == "new" && old.is_some() || x.op == "update" && !is(&old, x.old_size, x.old_time) { return Ok(false) }
    mkdirs(dst, &dst.parent(&x.to).ok_or("Percorso non valido.")?).await?;
    let tmp = format!("{}.sum{}.part", x.to, j.id);
    let res = async {
        let n = j.pump(src, dst, &x.from, &tmp).await?;
        // Un file cambiato mentre si copiava non è una copia buona
        if n != x.size { return Err("è cambiato durante la copia".to_string()) }
        if dst.stat(&tmp).await?.map(|e| e.size) != Some(n) { return Err("copia incompleta".into()) }
        dst.set_time(&tmp, x.time).await;
        if x.op == "update" && r.keep {
            let kept = aside(dst, root, &x.to, &x.rel, stamp).await?;
            if let Err(e) = dst.rename(&tmp, &x.to).await {
                if let Some(k) = kept { let _ = dst.rename(&k, &x.to).await; }
                return Err(e);
            }
            return Ok(());
        }
        if x.op == "new" { dst.rename(&tmp, &x.to).await } else { dst.replace(&tmp, &x.to).await }
    }
    .await;
    if let Err(e) = res {
        dst.remove_quiet(&tmp).await;
        return Err(e);
    }
    Ok(true)
}

async fn work(j: &Job, r: &Ready, mut v: Vec<Action>, stamp: &str) -> Res<(String, Vec<String>)> {
    // Prima si copia, poi si toglie; le cartelle si tolgono dalla più interna
    let (mut del, copy): (Vec<_>, Vec<_>) = v.drain(..).partition(|x| x.op == "delete");
    del.sort_by(|a, b| a.dir.cmp(&b.dir).then(b.rel.cmp(&a.rel)));
    j.total.store(copy.iter().map(|x| x.size).sum(), Relaxed);
    let (mut done, mut gone, mut errs, mut row, mut report) = (0u64, 0u64, 0u64, 0, vec![]);
    for x in &copy {
        j.check()?;
        match one(j, r, x, stamp).await {
            Ok(true) => { row = 0; done += u64::from(!x.dir) }
            Ok(false) => report.push(format!("{}: {CHANGED}", x.rel)),
            Err(e) if e == STOPPED => return Err(e),
            Err(e) => {
                errs += 1;
                row += 1;
                report.push(format!("{}: {e}", x.rel));
                if row >= 5 { return Err(format!("Fermata dopo 5 errori di fila. Ultimo: {}: {e}", x.rel)) }
            }
        }
    }
    if errs > 0 && !del.is_empty() {
        report.push(format!("{} elementi non sono stati tolti, perché alcune copie non sono riuscite.", del.len()));
    } else {
        for x in &del {
            j.check()?;
            match one(j, r, x, stamp).await {
                Ok(true) => gone += u64::from(!x.dir),
                // Una cartella ricomparsa si vede già dai suoi file
                Ok(false) if x.dir => {}
                Ok(false) => report.push(format!("{}: {CHANGED}", x.rel)),
                Err(e) => report.push(format!("{}: {e}", x.rel)),
            }
        }
    }
    let mut t = format!("{done} copiati");
    if gone > 0 { t += &format!(", {gone} tolti") }
    if !report.is_empty() { t += &format!(", {} da vedere", report.len()) }
    report.truncate(300);
    Ok((t, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nomi_provvisori_e_blocchi() {
        assert!(part("a.txt.sum12.part") && !part("a.part") && !part("a.sum.part"));
        let m: BTreeMap<String, String> = [("a/b".to_string(), "x".to_string())].into();
        assert!(under(&m, "a/b/c/d").is_some() && under(&m, "a/b").is_some());
        assert!(under(&m, "a/bc").is_none() && under(&m, "a").is_none());
    }
}
