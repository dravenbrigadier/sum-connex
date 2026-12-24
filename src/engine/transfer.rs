//! Coda dei trasferimenti: due alla volta, con conflitti, annullamento e verifica.
use super::{files::{safe_local_name, Fs}, Core, Res};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::Semaphore;

pub struct Jobs {
    slots: Semaphore,
    cancel: Mutex<HashMap<u64, Arc<AtomicBool>>>,
}

impl Default for Jobs {
    fn default() -> Self {
        Jobs { slots: Semaphore::new(2), cancel: Default::default() }
    }
}

pub(super) struct Job {
    pub(super) id: u64,
    pub(super) core: Arc<Core>,
    stop: Arc<AtomicBool>,
    done: AtomicU64,
    pub(super) total: AtomicU64,
    skipped: AtomicU64,
    started: Instant,
    last: Mutex<Instant>,
    /// Risposta valida per tutti i conflitti del lavoro
    all: Mutex<Option<bool>>,
}

pub(super) const STOPPED: &str = "Annullato";

/// Copia (o sposta) gli elementi nella cartella `to_dir`. Restituisce subito il numero del lavoro.
pub fn start(core: &Arc<Core>, from: Fs, paths: Vec<String>, to: Fs, to_dir: String, dest: String, mv: bool) -> u64 {
    let first = Fs::base(&paths[0]);
    let title = if paths.len() > 1 { format!("{first} e altri {}", paths.len() - 1) } else { first };
    spawn(core, title, dest, move |j| async move {
        j.run(&from, &paths, &to, &to_dir, mv).await?;
        let n = j.skipped.load(Relaxed);
        Ok((if n > 0 { format!("Fatto, {n} saltati") } else { "Fatto".into() }, vec![]))
    })
}

/// Mette in coda un lavoro. Alla fine il lavoro dà un testo e l'elenco di ciò che non ha fatto.
pub(super) fn spawn<F, T>(core: &Arc<Core>, title: String, dest: String, f: F) -> u64
where
    F: FnOnce(Arc<Job>) -> T + Send + 'static,
    T: std::future::Future<Output = Res<(String, Vec<String>)>> + Send,
{
    let id = core.id();
    let stop = Arc::new(AtomicBool::new(false));
    core.jobs.cancel.lock().unwrap().insert(id, stop.clone());
    core.ui.emit("job", json!({ "id": id, "title": title, "dest": dest, "state": "wait" }));
    let j = Arc::new(Job { id, core: core.clone(), stop, done: 0.into(), total: 0.into(), skipped: 0.into(), started: Instant::now(), last: Mutex::new(Instant::now()), all: Default::default() });
    tokio::spawn(async move {
        let _slot = j.core.jobs.slots.acquire().await;
        let r = f(j.clone()).await;
        j.core.jobs.cancel.lock().unwrap().remove(&id);
        let (state, text, report) = match r {
            Ok((t, r)) => ("done", t, r),
            Err(e) if e == STOPPED => ("stopped", e, vec![]),
            Err(e) => ("error", e, vec![]),
        };
        j.core.ui.emit("job", json!({ "id": id, "state": state, "text": text, "report": report, "done": j.done.load(Relaxed), "total": j.total.load(Relaxed) }));
    });
    id
}

pub fn cancel(core: &Core, id: u64) {
    if let Some(s) = core.jobs.cancel.lock().unwrap().get(&id) {
        s.store(true, Relaxed)
    }
}

struct Item {
    from: String,
    to: String,
    size: u64,
    time: u64,
    name: String,
}

impl Job {
    pub(super) fn check(&self) -> Res<()> {
        if self.stop.load(Relaxed) { Err(STOPPED.into()) } else { Ok(()) }
    }

    async fn run(&self, from: &Fs, paths: &[String], to: &Fs, to_dir: &str, mv: bool) -> Res<()> {
        self.check()?;
        let name_for = |n: &str| match to {
            Fs::Local => safe_local_name(n),
            _ => Ok(n.to_string()),
        };
        // Prima l'elenco completo, così la percentuale è vera
        let (mut files, mut dirs, mut stack) = (vec![], vec![], vec![]);
        for p in paths {
            let e = from.stat(p).await?.ok_or_else(|| format!("{} non esiste più.", Fs::base(p)))?;
            let t = to.join(to_dir, &name_for(&Fs::base(p))?);
            if same_place(from, to) && (t == *p || (e.dir && t.starts_with(&from.join(p, "")))) {
                return Err("Origine e destinazione coincidono.".into());
            }
            stack.push((p.clone(), t, e));
        }
        while let Some((f, t, e)) = stack.pop() {
            self.check()?;
            if e.dir {
                // Un collegamento a una cartella può formare un cerchio
                if e.link {
                    self.skipped.fetch_add(1, Relaxed);
                    continue;
                }
                for c in from.list(&f).await?.entries {
                    let n = name_for(&c.name)?;
                    stack.push((from.join(&f, &c.name), to.join(&t, &n), c));
                }
                dirs.push(t);
            } else {
                self.total.fetch_add(e.size, Relaxed);
                files.push(Item { name: e.name, from: f, to: t, size: e.size, time: e.time });
            }
        }
        for d in &dirs {
            match to.stat(d).await? {
                Some(e) if e.dir => {}
                Some(_) => return Err(format!("{} esiste già ma non è una cartella.", Fs::base(d))),
                None => to.mkdir(d).await?,
            }
        }
        for f in &files {
            self.check()?;
            self.one(from, to, f).await.map_err(|e| if e == STOPPED { e } else { format!("{}: {e}", f.name) })?;
        }
        if mv && self.skipped.load(Relaxed) == 0 {
            for p in paths {
                self.check()?;
                from.delete(p).await?;
            }
        }
        Ok(())
    }

    async fn one(&self, from: &Fs, to: &Fs, f: &Item) -> Res<()> {
        if let Some(old) = to.stat(&f.to).await? {
            if old.dir {
                return Err("nella destinazione c'è una cartella con lo stesso nome.".into());
            }
            let known = *self.all.lock().unwrap();
            let over = match known {
                Some(b) => b,
                None => {
                    let a = self.core.ask("conflict", json!({ "name": f.name, "old_size": old.size, "old_time": old.time, "new_size": f.size, "new_time": f.time })).await.ok_or(STOPPED)?;
                    let yes = a.first().is_some_and(|s| s == "over");
                    if a.get(1).is_some_and(|s| s == "all") {
                        *self.all.lock().unwrap() = Some(yes);
                    }
                    yes
                }
            };
            if !over {
                self.skipped.fetch_add(1, Relaxed);
                self.total.fetch_sub(f.size, Relaxed);
                return Ok(());
            }
        }
        // Si scrive su un nome provvisorio: un'interruzione non rovina il file esistente
        let tmp = format!("{}.sum{}.part", f.to, self.id);
        let r = async {
            let n = self.pump(from, to, &f.from, &tmp).await?;
            let got = to.stat(&tmp).await?.map(|e| e.size);
            if got != Some(n) {
                return Err(format!("copia incompleta ({} byte su {n}).", got.unwrap_or(0)));
            }
            to.set_time(&tmp, f.time).await;
            to.replace(&tmp, &f.to).await
        }
        .await;
        if r.is_err() {
            to.remove_quiet(&tmp).await;
        }
        r
    }

    pub(super) async fn pump(&self, from: &Fs, to: &Fs, a: &str, b: &str) -> Res<u64> {
        let mut rd = from.reader(a).await?;
        let mut wr = to.writer(b).await?;
        let mut n = 0u64;
        let r: Res<()> = async {
            loop {
                self.check()?;
                let Some(c) = rd.next().await? else { return Ok(()) };
                wr.write(&c).await?;
                n += c.len() as u64;
                self.done.fetch_add(c.len() as u64, Relaxed);
                self.progress();
            }
        }
        .await;
        if let Err(e) = r {
            // Va chiuso prima di cancellarlo: finché è aperto un server SMB rifiuta
            wr.abandon().await;
            return Err(e);
        }
        wr.finish().await?;
        Ok(n)
    }

    fn progress(&self) {
        let mut l = self.last.lock().unwrap();
        if l.elapsed().as_millis() < 120 {
            return;
        }
        *l = Instant::now();
        let d = self.done.load(Relaxed);
        let speed = d as f64 / self.started.elapsed().as_secs_f64().max(0.001);
        self.core.ui.emit("job", json!({ "id": self.id, "state": "run", "done": d, "total": self.total.load(Relaxed), "speed": speed as u64 }));
    }
}

pub(super) fn same_place(a: &Fs, b: &Fs) -> bool {
    match (a, b) {
        (Fs::Local, Fs::Local) => true,
        (Fs::Sftp(x), Fs::Sftp(y)) => Arc::ptr_eq(x, y),
        (Fs::Smb(x), Fs::Smb(y)) => Arc::ptr_eq(x, y),
        _ => false,
    }
}
