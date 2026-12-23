//! Diario degli apparecchi: misure, accensioni e visite nel tempo, solo su questo computer.
//! Le previsioni le calcola il programma; l'IA al massimo le spiega.
use super::{book::Device, copies, monitor::Probe, salute::{size, Advice, Item, Visit}, Core, Res};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

const EVERY: u64 = 15 * 60;
const DAY: u64 = 86_400;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Row {
    pub t: u64,
    /// Vuoto per una misura; altrimenti acceso, spento, riavvio, comando
    #[serde(skip_serializing_if = "String::is_empty")]
    pub k: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub x: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temp: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<u64>,
    /// nome, byte totali, byte usati
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub disks: Vec<(String, u64, u64)>,
}

#[derive(Default)]
pub struct Live {
    fails: u32,
    up: Option<bool>,
    last: Option<Row>,
    lines: usize,
}

fn file(core: &Core, id: &str, end: &str) -> PathBuf {
    core.book.dir.join("diario").join(format!("{}{end}", &copies::hex(id.as_bytes())[..16]))
}

pub fn rows(core: &Core, id: &str) -> Vec<Row> {
    // Una riga rovinata, per esempio da uno spegnimento, non fa perdere le altre
    std::fs::read_to_string(file(core, id, ".jsonl")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

fn append(core: &Core, id: &str, r: &Row) {
    let p = file(core, id, ".jsonl");
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    if let (Ok(mut f), Ok(s)) = (std::fs::OpenOptions::new().create(true).append(true).open(p), serde_json::to_string(r)) {
        let _ = f.write_all((s + "\n").as_bytes());
    }
}

/// Oltre il mese basta una misura ogni sei ore; oltre 400 giorni si dimentica.
fn thin(v: Vec<Row>, now: u64) -> Vec<Row> {
    let mut last = 0;
    v.into_iter().filter(|r| {
        let age = now.saturating_sub(r.t);
        if age > 400 * DAY { return false }
        if !r.k.is_empty() || age < 30 * DAY { return true }
        let keep = r.t / (6 * 3600) != last;
        last = r.t / (6 * 3600);
        keep
    }).collect()
}

fn open<'a>(core: &Core, m: &'a mut std::collections::HashMap<String, Live>, id: &str) -> &'a mut Live {
    m.entry(id.into()).or_insert_with(|| {
        let v = rows(core, id);
        Live { lines: v.len(), last: v.iter().rev().find(|r| r.k.is_empty()).cloned(), ..Default::default() }
    })
}

/// Chiamata a ogni controllo del quadro: scrive solo quando c'è qualcosa da ricordare.
pub fn record(core: &Core, d: &Device, p: &Probe) {
    if !d.watch || d.proto == "serial" || core.book.devices().iter().all(|x| x.id != d.id) {
        return;
    }
    let mut g = core.diary.lock().unwrap();
    let l = open(core, &mut g, &d.id);
    let ev = |k: &str| Row { t: p.time, k: k.into(), ..Default::default() };
    if !p.up {
        l.fails += 1;
        // Due mancate risposte di fila: una sola può essere un pacchetto perso
        if l.fails == 2 && l.up == Some(true) {
            append(core, &d.id, &ev("spento"));
            l.up = Some(false);
        }
        return;
    }
    if l.up == Some(false) {
        append(core, &d.id, &ev("acceso"));
    }
    l.up = Some(true);
    l.fails = 0;
    if p.load.is_none() {
        return;
    }
    // Riavviato dall'ultima misura, anche mentre il programma era chiuso
    if let (Some(o), Some(u)) = (&l.last, p.uptime) {
        let boot = p.time.saturating_sub(u);
        if o.up.is_some() && boot > o.t + 5 {
            append(core, &d.id, &Row { t: boot, k: "riavvio".into(), ..Default::default() });
            l.last.as_mut().unwrap().t = p.time;
            l.last.as_mut().unwrap().up = None;
        }
    }
    if l.last.as_ref().is_some_and(|o| o.up.is_some() && p.time < o.t + EVERY) {
        return;
    }
    let r = Row { t: p.time, load: p.load, mem: p.mem, temp: p.temp, up: p.uptime, disks: p.disks.iter().map(|k| (k.name.clone(), k.total, k.used)).collect(), ..Default::default() };
    append(core, &d.id, &r);
    l.last = Some(r);
    l.lines += 1;
    if l.lines > 6000 {
        let v = thin(rows(core, &d.id), p.time);
        l.lines = v.len();
        let f = file(core, &d.id, ".jsonl");
        let tmp = f.with_extension("tmp");
        let s: String = v.iter().filter_map(|r| serde_json::to_string(r).ok()).map(|x| x + "\n").collect();
        let _ = std::fs::write(&tmp, s).and_then(|_| std::fs::rename(&tmp, &f));
    }
}

pub fn note(core: &Core, id: &str, kind: &str, text: &str) {
    let _g = core.diary.lock().unwrap();
    append(core, id, &Row { t: copies::now(), k: kind.into(), x: text.chars().take(300).collect(), ..Default::default() });
}

pub fn visits(core: &Core, id: &str) -> Vec<Visit> {
    std::fs::read(file(core, id, ".visite.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn keep_visit(core: &Core, v: &Visit) -> Res<()> {
    let _g = core.diary.lock().unwrap();
    let mut all = visits(core, &v.device);
    all.push(v.clone());
    let n = all.len();
    if n > 40 { all.drain(..n - 40); }
    let p = file(core, &v.device, ".visite.json");
    let tmp = p.with_extension("tmp");
    std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&tmp, serde_json::to_vec(&all).unwrap_or_default())).and_then(|_| std::fs::rename(&tmp, &p)).map_err(|e| format!("Visita non salvata: {e}"))
}

pub fn forget(core: &Core, id: &str) {
    core.diary.lock().unwrap().remove(id);
    for e in [".jsonl", ".visite.json"] {
        let _ = std::fs::remove_file(file(core, id, e));
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Pendenza al giorno (Theil-Sen: un giorno anomalo non la sposta). `None` se i dati non bastano
/// o se non c'è un andamento chiaro.
pub fn slope(days: &[(u64, f64)]) -> Option<f64> {
    if days.len() < 5 || days.last()?.0 - days[0].0 < 7 {
        return None;
    }
    let mut s = vec![];
    for (i, a) in days.iter().enumerate() {
        for b in &days[i + 1..] {
            s.push((b.1 - a.1) / (b.0 - a.0) as f64);
        }
    }
    let up = s.iter().filter(|x| **x > 0.0).count() as f64 / s.len() as f64;
    (up > 0.75).then(|| median(s)).filter(|x| *x > 0.0)
}

fn daily(v: &[Row], f: impl Fn(&Row) -> Option<f64>) -> Vec<(u64, f64)> {
    let mut m: BTreeMap<u64, Vec<f64>> = BTreeMap::new();
    for r in v.iter().filter(|r| r.k.is_empty()) {
        if let Some(x) = f(r) { m.entry(r.t / DAY).or_default().push(x) }
    }
    m.into_iter().map(|(d, v)| (d, median(v))).collect()
}

pub fn outlook(core: &Core, id: &str) -> Vec<Item> {
    trend(&rows(core, id), copies::now())
}

pub fn trend(v: &[Row], now: u64) -> Vec<Item> {
    let mut out = vec![];
    let it = |id: String, state: &str, title: String, data: String| Item { id, area: "andamento".into(), state: state.into(), title, data, ..Default::default() };
    let recent: Vec<Row> = v.iter().filter(|r| r.t + 45 * DAY > now).cloned().collect();
    if let Some(last) = recent.iter().rev().find(|r| !r.disks.is_empty()) {
        for (n, tot, used) in &last.disks {
            // Un disco sostituito cambia misura: contano solo i giorni con quella attuale
            let days = daily(&recent, |r| r.disks.iter().find(|x| x.0 == *n && x.1 == *tot).map(|x| x.2 as f64));
            let Some(s) = slope(&days) else { continue };
            let left = tot.saturating_sub(*used) as f64 / s;
            if left <= 365.0 {
                let mut i = it(format!("previsione:{n}"), if left < 30.0 { "warn" } else { "info" }, format!("{n} si riempie tra circa {} giorni", left.round() as u64), format!("Cresce di {} al giorno, calcolato su {} giorni di misure. Liberi {}", size(s as u64), days.len(), size(tot - used)));
                i.advice = Some(Advice { why: "È una stima: vale finché si continua a scrivere allo stesso ritmo.".into(), ..Default::default() });
                out.push(i);
            }
        }
    }
    let t = daily(&recent, |r| r.temp.map(f64::from));
    let today = now / DAY;
    let (new, old): (Vec<_>, Vec<_>) = t.into_iter().partition(|x| x.0 + 7 > today);
    if new.len() >= 3 && old.len() >= 5 {
        let (a, b) = (median(new.iter().map(|x| x.1).collect()), median(old.iter().map(|x| x.1).collect()));
        if a - b >= 5.0 {
            out.push(it("piu-caldo".into(), "warn", "Scalda più del solito".into(), format!("Ultimi 7 giorni: {a:.0} gradi. Settimane prima: {b:.0} gradi. Controlla polvere, ventola e posizione")));
        }
    }
    out
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Change {
    pub t: u64,
    pub kind: String,
    pub text: String,
    pub detail: String,
}

/// "2026-12-20 10:00:00" in secondi, con lo scarto dall'ora universale di questo computer.
pub fn epoch(s: &str, tz: i64) -> Option<u64> {
    let n: Vec<i64> = s.split(['-', ' ', ':']).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [y, m, d, h, mi, se] = n[..] else { return None };
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    u64::try_from(days * 86_400 + h * 3600 + mi * 60 + se - tz).ok()
}

/// Righe tolte e aggiunte, senza segreti.
fn delta(a: &str, b: &str) -> String {
    let (x, y): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let mut o: Vec<String> = x.iter().filter(|l| !l.trim().is_empty() && !y.contains(l)).map(|l| format!("- {l}")).collect();
    o.extend(y.iter().filter(|l| !l.trim().is_empty() && !x.contains(l)).map(|l| format!("+ {l}")));
    let more = o.len().saturating_sub(24);
    o.truncate(24);
    let mut s = super::ai::tidy(&o.iter().map(|l| l.chars().take(200).collect::<String>()).collect::<Vec<_>>().join("\n"));
    if more > 0 { s += &format!("\n(altre {more} righe)") }
    s
}

/// Tutto ciò che è cambiato negli ultimi giorni, dal più recente.
pub fn changes(core: &Core, d: &Device, days: u64, tz: i64) -> Vec<Change> {
    let from = copies::now().saturating_sub(days * DAY);
    let mut out: Vec<Change> = vec![];
    let mut add = |t: u64, kind: &str, text: String, detail: String| if t >= from { out.push(Change { t, kind: kind.into(), text, detail }) };
    for r in rows(core, &d.id).into_iter().filter(|r| !r.k.is_empty()) {
        match r.k.as_str() {
            "spento" => add(r.t, "stato", "Ha smesso di rispondere".into(), String::new()),
            "acceso" => add(r.t, "stato", "È tornato a rispondere".into(), String::new()),
            "riavvio" => add(r.t, "stato", "Si è riavviato".into(), String::new()),
            _ => add(r.t, "procedura", "Comando eseguito da una procedura".into(), r.x),
        }
    }
    let v = visits(core, &d.id);
    for w in v.windows(2) {
        let (a, b, t) = (&w[0].facts, &w[1].facts, w[1].time);
        // Una visita da fuori e una da dentro non si confrontano
        if (a.system == "Visto da fuori") != (b.system == "Visto da fuori") { continue }
        let both = |k: &str| a.seen.contains(k) && b.seen.contains(k);
        if both("porte") {
        for (p, who) in &b.ports {
            if !a.ports.contains_key(p) { add(t, "rete", format!("Nuova porta aperta: {p}{}", if who.is_empty() { String::new() } else { format!(" ({who})") }), String::new()) }
        }
        for p in a.ports.keys().filter(|p| !b.ports.contains_key(p)) { add(t, "rete", format!("Porta chiusa: {p}"), String::new()) }
        }
        if both("servizi") {
        for s in b.failed.difference(&a.failed) { add(t, "servizi", format!("Servizio bloccato: {s}"), String::new()) }
        for s in a.failed.difference(&b.failed) { add(t, "servizi", format!("Servizio di nuovo a posto: {s}"), String::new()) }
        }
        if !a.enabled.is_empty() && !b.enabled.is_empty() {
            for s in b.enabled.difference(&a.enabled) { add(t, "servizi", format!("Parte da solo un servizio nuovo: {s}"), String::new()) }
            for s in a.enabled.difference(&b.enabled) { add(t, "servizi", format!("Non parte più da solo: {s}"), String::new()) }
        }
        for (n, s) in b.containers.iter().filter(|_| both("contenitori")) {
            match a.containers.get(n) {
                None => add(t, "servizi", format!("Contenitore nuovo: {n} ({s})"), String::new()),
                Some(o) if o != s => add(t, "servizi", format!("Contenitore {n}: da {o} a {s}"), String::new()),
                _ => {}
            }
        }
        for n in a.containers.keys().filter(|n| both("contenitori") && !b.containers.contains_key(*n)) { add(t, "servizi", format!("Contenitore tolto: {n}"), String::new()) }
        for (n, s) in &b.raid {
            if a.raid.get(n).is_some_and(|o| o != s) { add(t, "dischi", format!("RAID {n}: da {} a {s}", a.raid[n]), String::new()) }
        }
        if !a.kernel.is_empty() && a.kernel != b.kernel { add(t, "sistema", format!("Nuovo nucleo di sistema: {}", b.kernel), String::new()) }
        if !a.system.is_empty() && a.system != b.system { add(t, "sistema", format!("Sistema cambiato: da {} a {}", a.system, b.system), String::new()) }
    }
    // Pacchetti: quelli della stessa ora insieme
    let mut packs: BTreeMap<u64, Vec<&String>> = BTreeMap::new();
    if let Some(l) = v.last() {
        for (when, x) in &l.facts.packages {
            if let Some(t) = epoch(when, tz) { packs.entry(t / 3600).or_default().push(x) }
        }
    }
    for (h, l) in packs { add(h * 3600, "programmi", if l.len() == 1 { format!("Programma {}", l[0]) } else { format!("{} programmi cambiati", l.len()) }, if l.len() == 1 { String::new() } else { l.iter().take(20).map(|x| x.as_str()).collect::<Vec<_>>().join("\n") }) }
    for i in copies::list(core, &d.id) {
        for w in i.versions.windows(2).filter(|w| w[1].time >= from) {
            let rd = |s: &str| copies::read(core, &d.id, &i.path, s).map(|b| String::from_utf8_lossy(&b).into_owned());
            if let (Ok(a), Ok(b)) = (rd(&w[0].sha), rd(&w[1].sha)) {
                if a != b { add(w[1].time, "configurazione", format!("Cambiato {}", i.path), delta(&a, &b)) }
            }
        }
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.t));
    out.truncate(120);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(day: u64, used: u64, temp: f32) -> Row {
        Row { t: day * DAY + 40_000, temp: Some(temp), disks: vec![("/volume1".into(), 1_000_000, used)], ..Default::default() }
    }
    #[test]
    fn previsioni() {
        let v: Vec<Row> = (0..20).map(|i| row(i, 500_000 + i * 10_000 + if i == 7 { 90_000 } else { 0 }, if i > 14 { 52.0 } else { 44.0 })).collect();
        let r = trend(&v, 20 * DAY);
        assert_eq!(r[0].title, "/volume1 si riempie tra circa 31 giorni");
        assert_eq!(r[1].id, "piu-caldo");
        // Fermo, altalenante o con pochi giorni: nessuna previsione inventata
        let flat: Vec<Row> = (0..20).map(|i| row(i, 500_000 + (i % 2) * 5_000, 44.0)).collect();
        assert!(trend(&flat, 20 * DAY).is_empty());
        assert!(trend(&v[..4], 4 * DAY).is_empty());
    }
    #[test]
    fn date_e_sfoltimento() {
        assert_eq!(epoch("1970-01-02 00:00:00", 0), Some(86_400));
        assert_eq!(epoch("2026-12-23 13:55:00", 3600), Some(1_798_030_500));
        assert_eq!(epoch("ieri", 0), None);
        let v: Vec<Row> = (0..60 * 96).map(|i| Row { t: i * 900, ..Default::default() }).collect();
        assert!(thin(v, 60 * DAY).len() < 3100);
    }
    #[test]
    fn differenze_senza_segreti() {
        assert_eq!(delta("a\nb\n", "a\npassword=ciao\n"), "- b\n+ password= [nascosto]");
    }
}
