//! Visita medica. I dati li raccoglie il programma, con comandi fissi che leggono soltanto;
//! i giudizi li danno regole scritte qui. L'IA, se c'è, li riceve già pronti e li spiega.
use super::{book::Device, copies, diario, monitor, ssh, Core, Res};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Advice {
    pub why: String,
    pub cmd: String,
    pub risk: String,
    pub undo: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Item {
    /// Stabile da una visita all'altra: serve per le scelte volute
    pub id: String,
    pub area: String,
    /// ok, info, warn, bad oppure unk (non verificato)
    pub state: String,
    pub title: String,
    /// Il dato da cui nasce il giudizio
    pub data: String,
    pub advice: Option<Advice>,
    /// Perché l'utente lo vuole così
    pub wanted: Option<String>,
}

/// Ciò che si confronta tra una visita e la successiva.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Facts {
    pub system: String,
    pub kernel: String,
    pub ports: BTreeMap<u16, String>,
    pub failed: BTreeSet<String>,
    pub containers: BTreeMap<String, String>,
    pub enabled: BTreeSet<String>,
    pub raid: BTreeMap<String, String>,
    /// Pacchetti installati o aggiornati: (ora scritta dall'apparecchio, testo)
    pub packages: Vec<(String, String)>,
    /// Controlli riusciti: solo questi si confrontano
    pub seen: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Visit {
    pub device: String,
    pub name: String,
    pub time: u64,
    pub items: Vec<Item>,
    pub facts: Facts,
    /// Vero se su questo apparecchio non si propongono mai comandi
    pub hands_off: bool,
}

const SCRIPT: &str = r##"export LC_ALL=C PATH="$PATH:/sbin:/usr/sbin:/usr/local/sbin:/usr/syno/bin"
if timeout 1 true 2>/dev/null; then T(){ timeout 15 "$@"; }; else T(){ "$@"; }; fi
G=" $(id -nG 2>/dev/null) "; R=no
if [ "$(id -u)" = 0 ]; then R=root; else case "$G" in *" sudo "*|*" wheel "*|*" admin "*|*" administrators "*) sudo -n true </dev/null >/dev/null 2>&1 && R=sudo;; esac; fi
S(){ case $R in root) T "$@";; sudo) T sudo -n "$@" </dev/null;; *) return 1;; esac; }
J(){ case "$R$G" in root*|sudo*|*" adm "*|*" systemd-journal "*) if [ $R = no ]; then T journalctl --no-pager -q "$@"; else S journalctl --no-pager -q "$@"; fi;; *) return 1;; esac; }
H(){ command -v "$1" >/dev/null 2>&1; }
p(){ echo "NONCE$1"; }
p chi; echo $R; date +%s
p os; cat /etc/os-release 2>/dev/null; uname -srm
p syno; cat /etc/VERSION 2>/dev/null; cat /proc/sys/kernel/syno_hw_version 2>/dev/null
p modello; tr -d '\0' </proc/device-tree/model 2>/dev/null; echo
p misure; MISURE
p inode; df -Pi 2>/dev/null
p mount; cat /proc/mounts
p swap; cat /proc/swaps
p md; cat /proc/mdstat 2>/dev/null
p zfs; H zpool && T zpool status -x
p smart; if ! H smartctl; then echo '#manca'; elif [ $R = no ]; then echo '#permessi'; else for d in $(ls /sys/block 2>/dev/null | grep -E '^(sd[a-z]+|sata[0-9]+|hd[a-z]|nvme[0-9]+n[0-9]+)$' | head -16); do echo "#disco $d"; S smartctl -n standby -H -A /dev/$d 2>/dev/null; done; fi
p failed; if H systemctl; then T systemctl list-units --state=failed --plain --no-legend --no-pager 2>/dev/null && echo '#ok' || echo '#manca'; else echo '#manca'; fi
p enabled; H systemctl && T systemctl list-unit-files --type=service --state=enabled --no-legend --no-pager 2>/dev/null
p log; if H journalctl && [ -n "$(J -n 1 2>/dev/null)" ]; then echo '#ok'; J -p 3 --since -24h -o short-iso | sed 's/^[^ ]* [^ ]* //;s/\[[0-9]*\]:/:/' | cut -c1-170 | sort | uniq -c | sort -rn | head -12; else echo '#permessi'; fi
p kernel; if H journalctl; then J -k --since -7d -o cat | grep -iE 'out of memory|i/o error|ext4-fs error|btrfs.*error|under-?voltage|mmc[0-9].*error' | cut -c1-150 | sort | uniq -c | sort -rn | head -8; fi
p accessi; if H journalctl && [ -n "$(J -n 1 2>/dev/null)" ]; then echo '#ok'; J --since -24h -o cat _COMM=sshd _COMM=sshd-session | grep -E '^(Failed|Invalid user)' | sed -nE 's/.* from ([0-9a-fA-F:.]+).*/\1/p' | sort | uniq -c | sort -rn | head -6; else echo '#permessi'; fi
p giornale; H journalctl && T journalctl --disk-usage 2>/dev/null
p power; H vcgencmd && T vcgencmd get_throttled 2>/dev/null
p agg; if H apt; then echo '#apt'; stat -c %Y /var/lib/apt/lists 2>/dev/null || echo 0; T apt list --upgradable 2>/dev/null | grep upgradable | cut -d' ' -f1 | head -300; elif H opkg; then echo '#opkg'; T opkg list-upgradable 2>/dev/null; elif H dnf; then echo '#dnf'; echo 0; T dnf -C -q check-update 2>/dev/null | awk 'NF==3{print $1}'; else echo '#manca'; fi
p riavvio; [ -e /var/run/reboot-required ] && echo si
p sshd; if [ $R != no ] && S sshd -T 2>/dev/null; then :; else cat /etc/ssh/sshd_config.d/*.conf /etc/ssh/sshd_config 2>/dev/null | grep -iE '^[[:space:]]*(permitrootlogin|passwordauthentication|permitemptypasswords)[[:space:]]'; fi
p porte; if H ss; then { [ $R != no ] && S ss -ltnp; } || T ss -ltn; elif H netstat; then netstat -ltn 2>/dev/null; else echo '#manca'; fi
p utenti; awk -F: '$3==0{print $1}' /etc/passwd
p ora; H timedatectl && T timedatectl show -p NTPSynchronized 2>/dev/null
p docker; if H docker; then { T docker ps -a --format '{{.Names}}|{{.Status}}|{{.Image}}' 2>/dev/null || S docker ps -a --format '{{.Names}}|{{.Status}}|{{.Image}}' 2>/dev/null || echo '#permessi'; }; fi
p pacchetti; cat /var/log/dpkg.log.1 /var/log/dpkg.log 2>/dev/null | grep -E '^[^ ]+ [^ ]+ (install|upgrade|remove) ' | tail -60
p fine"##;

/// Il separatore è diverso ogni volta: una riga di log non può fingersi una sezione.
fn script(nonce: &str) -> String {
    let s = SCRIPT.replace("MISURE", monitor::SCRIPT).replace("NONCE", nonce);
    format!("sh -c '{}'", s.replace('\'', "'\\''"))
}

/// Testo di un apparecchio, reso innocuo da mostrare e da passare all'IA.
pub fn clean(s: &str, max: usize) -> String {
    let t: String = s.chars().map(|c| if c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}') { ' ' } else { c }).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > max { t.chars().take(max).collect::<String>() + "..." } else { t }
}

pub fn size(b: u64) -> String {
    let (mut x, mut i) = (b as f64, 0);
    while x >= 1000.0 && i < 4 {
        x /= 1000.0;
        i += 1;
    }
    format!("{} {}", if x < 10.0 && i > 0 { format!("{x:.1}").replace('.', ",") } else { format!("{x:.0}") }, ["B", "kB", "MB", "GB", "TB"][i])
}

struct Out(Vec<Item>);
impl Out {
    fn add(&mut self, id: &str, area: &str, state: &str, title: String, data: impl Into<String>) -> &mut Item {
        self.0.push(Item { id: id.into(), area: area.into(), state: state.into(), title, data: data.into(), ..Default::default() });
        self.0.last_mut().unwrap()
    }
}
impl Item {
    fn advise(&mut self, why: &str, cmd: &str, risk: &str, undo: &str) {
        self.advice = Some(Advice { why: why.into(), cmd: cmd.into(), risk: risk.into(), undo: undo.into() });
    }
}

const WHAT: &[(u16, &str, &str, &str)] = &[
    (21, "FTP", "warn", "Le password viaggiano in chiaro: meglio SFTP."),
    (23, "Telnet", "warn", "Tutto viaggia in chiaro, password compresa: meglio SSH."),
    (1883, "MQTT", "info", "Non è cifrato: va bene in casa, purché chieda utente e password."),
    (2375, "Docker senza protezione", "bad", "Chi lo raggiunge comanda tutto l'apparecchio."),
    (3306, "Database MySQL", "warn", "Di solito serve solo all'apparecchio stesso."),
    (3389, "Desktop remoto", "info", "Va bene in casa, non aperto verso Internet."),
    (5432, "Database PostgreSQL", "warn", "Di solito serve solo all'apparecchio stesso."),
    (5900, "Schermo remoto VNC", "info", "Spesso non è cifrato."),
    (6379, "Database Redis", "warn", "Spesso non chiede password."),
    (9200, "Elasticsearch", "warn", "Spesso non chiede password."),
    (11211, "Memcached", "warn", "Non chiede password."),
    (27017, "Database MongoDB", "warn", "A volte non chiede password."),
];

fn ports(o: &mut Out, open: &BTreeMap<u16, String>, from_outside: bool) {
    let mut rest = vec![];
    for (p, who) in open {
        let by = if who.is_empty() { String::new() } else { format!(", programma {who}") };
        match WHAT.iter().find(|w| w.0 == *p) {
            Some((_, n, st, why)) => {
                o.add(&format!("porta:{p}"), "sicurezza", st, format!("{n}: porta {p} aperta alla rete"), format!("Porta {p} in ascolto{by}. {why}"));
            }
            None => rest.push(if who.is_empty() { p.to_string() } else { format!("{p} ({who})") }),
        }
    }
    if open.is_empty() {
        o.add("porte", "sicurezza", if from_outside { "info" } else { "ok" }, "Nessuna porta aperta trovata".into(), if from_outside { "Provate da questo computer solo le porte più comuni." } else { "Nessun programma in ascolto sulla rete." });
    } else if !rest.is_empty() {
        let n = rest.len();
        rest.truncate(24);
        o.add("porte", "sicurezza", "ok", format!("{n} {} senza segnali particolari", if n == 1 { "porta aperta" } else { "porte aperte" }), rest.join(", "));
    }
}

/// Da dati grezzi a giudizi. `t` è l'uscita dello script.
pub fn judge(t: &str, nonce: &str, now: u64) -> (Vec<Item>, Facts) {
    let mut map: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut cur = "";
    for l in t.lines() {
        match l.strip_prefix(nonce) {
            Some(k) => cur = k.trim(),
            None => map.entry(cur).or_default().push(l),
        }
    }
    let none = vec![];
    let sec = |k: &str| map.get(k).unwrap_or(&none);
    let counted = |l: &str| -> Option<(u64, String)> {
        let (n, r) = l.trim_start().split_once(' ')?;
        Some((n.parse().ok()?, r.trim().to_string()))
    };
    let mut o = Out(vec![]);
    let mut f = Facts::default();
    let kv = |k: &str, n: &str| sec(k).iter().find_map(|l| l.strip_prefix(n)?.strip_prefix('=')).map(|v| v.trim_matches('"').to_string());
    let syno = kv("syno", "productversion");
    f.kernel = clean(sec("os").last().unwrap_or(&""), 80);
    f.system = match &syno {
        Some(v) => format!("Synology DSM {v}{}", kv("syno", "smallfixnumber").filter(|x| x != "0").map(|x| format!(" Update {x}")).unwrap_or_default()),
        None => clean(&kv("os", "PRETTY_NAME").unwrap_or_else(|| "Linux".into()), 80),
    };
    let model = clean(&sec("modello").join(" "), 80);
    let pi = model.contains("Raspberry");
    o.add("sistema", "sistema", "ok", f.system.clone(), format!("{}{}", f.kernel, if model.is_empty() { String::new() } else { format!(", {model}") }));

    // Misure del momento
    let mut m = monitor::Probe::default();
    monitor::parse(&(sec("misure").join("\n") + "\n"), &mut m);
    if let Some(x) = m.temp {
        let s = if x >= 80.0 { "bad" } else if x >= 70.0 { "warn" } else { "ok" };
        o.add("temperatura", "stato", s, if s == "ok" { "Temperatura normale".into() } else { "Temperatura alta".into() }, format!("{x:.0} gradi, il sensore più caldo"));
    }
    if let Some(x) = m.mem {
        let s = if x >= 95.0 { "bad" } else if x >= 88.0 { "warn" } else { "ok" };
        o.add("memoria", "stato", s, if s == "ok" { "Memoria sufficiente".into() } else { "Memoria quasi esaurita".into() }, format!("Usata al {x:.0}%"));
    }
    if let (Some(l), Some(c)) = (m.load, m.cores) {
        let r = l / c as f32;
        let s = if r > 1.5 { "warn" } else { "ok" };
        o.add("carico", "stato", s, if s == "ok" { "Processore tranquillo".into() } else { "Processore sotto sforzo".into() }, format!("Carico {l:.2} su {c} processori"));
    }
    if let Some(u) = m.uptime {
        o.add("acceso", "stato", "ok", "Tempo di attività".into(), format!("Acceso da {}", if u >= 172_800 { format!("{} giorni", u / 86_400) } else { format!("{} ore", u / 3600) }));
    }
    for k in &m.disks {
        let v = k.used as f64 / k.total as f64 * 100.0;
        let s = if v >= 95.0 { "bad" } else if v >= 88.0 { "warn" } else { "ok" };
        let name = clean(&k.name, 60);
        o.add(&format!("spazio:{name}"), "dischi", s, format!("Spazio su {name}{}", if s == "ok" { "" } else { " quasi finito" }), format!("Usato al {v:.0}%, liberi {} su {}", size(k.total.saturating_sub(k.used)), size(k.total)));
    }
    for l in sec("inode").iter().skip(1) {
        let c: Vec<&str> = l.split_whitespace().collect();
        if let (true, Some(v)) = (c.len() >= 6 && c[0].starts_with('/'), c.get(4).and_then(|x| x.trim_end_matches('%').parse::<u32>().ok())) {
            if v >= 90 {
                o.add(&format!("inode:{}", c[5]), "dischi", "warn", format!("Troppi file piccoli su {}", clean(c[5], 60)), format!("Usato il {v}% dei posti per i file: finiti quelli non si scrive più, anche con spazio libero"));
            }
        }
    }

    // Dischi e RAID
    let md = sec("md");
    for (i, l) in md.iter().enumerate() {
        let Some((name, rest)) = l.split_once(" : ").filter(|x| x.0.starts_with("md")) else { continue };
        let body: String = md[i + 1..].iter().take_while(|x| x.starts_with(' ')).copied().collect::<Vec<_>>().join(" ");
        let Some(sh) = body.split_whitespace().rfind(|w| w.starts_with('[') && w.len() > 2 && w[1..w.len() - 1].chars().all(|c| c == 'U' || c == '_')) else { continue };
        let kind = rest.split_whitespace().find(|w| w.starts_with("raid") || *w == "linear").unwrap_or("raid");
        let work = ["recovery", "resync", "reshape", "check"].iter().find(|w| body.contains(&format!("{w} =")));
        let data = format!("{name}, {kind}, dischi {sh}{}", work.map(|w| format!(", in corso: {w}")).unwrap_or_default());
        f.raid.insert(name.into(), sh.into());
        // Nei Synology md0 e md1 si estendono su tutti gli alloggiamenti, anche vuoti
        if sh.contains('_') && syno.is_some() && matches!(name, "md0" | "md1") {
            o.add(&format!("raid:{name}"), "dischi", "info", format!("{name}: una copia di sistema in meno"), format!("{data}. Su un Synology è normale se un alloggiamento è vuoto"));
        } else if sh.contains('_') {
            o.add(&format!("raid:{name}"), "dischi", "bad", format!("RAID {name} degradato"), format!("{data}. Manca un disco: la protezione è ridotta o assente"));
        } else {
            o.add(&format!("raid:{name}"), "dischi", if work.is_some() { "info" } else { "ok" }, format!("RAID {name} integro"), data);
        }
    }
    let z = sec("zfs").join(" ");
    if !z.trim().is_empty() && !z.contains("no pools") {
        let good = z.contains("healthy");
        o.add("zfs", "dischi", if good { "ok" } else { "bad" }, if good { "ZFS integro".into() } else { "ZFS segnala un problema".into() }, clean(&z, 240));
    }
    let sm = sec("smart");
    match sm.first().copied() {
        Some("#manca") if pi => {}
        Some("#manca") => {
            o.add("smart", "dischi", "unk", "Salute dei dischi non verificata".into(), "Manca il programma smartctl").advise("Senza SMART un disco che si sta guastando non avvisa.", "sudo apt install smartmontools", "Installa un programma e il suo servizio.", "sudo apt remove smartmontools");
        }
        Some("#permessi") => {
            o.add("smart", "dischi", "unk", "Salute dei dischi non verificata".into(), if syno.is_some() { "Servono i permessi di amministratore. Guarda in Gestione archiviazione di DSM" } else { "Servono i permessi di amministratore" });
        }
        _ => {
            for part in sm.join("\n").split("#disco ").skip(1) {
                let (d, b) = part.split_once('\n').unwrap_or((part, ""));
                let id = format!("disco:{d}");
                if b.contains("STANDBY") || b.contains("SLEEP") {
                    o.add(&id, "dischi", "unk", format!("Disco {d} a riposo"), "Dormiva e non è stato svegliato");
                    continue;
                }
                let health = b.lines().find_map(|l| l.split_once("test result:").or(l.split_once("Health Status:"))).map(|x| x.1.trim().to_string());
                let raw = |n: &str| b.lines().find(|l| l.split_whitespace().next() == Some(n) && l.split_whitespace().count() >= 10).and_then(|l| l.split_whitespace().nth(9)?.split(|c: char| !c.is_ascii_digit()).next()?.parse::<u64>().ok());
                let nv = |n: &str| b.lines().find_map(|l| l.strip_prefix(n)).and_then(|v| v.trim_start_matches(':').trim().trim_end_matches('%').replace([',', '.'], "").parse::<u64>().ok());
                let (re, pe, un) = (raw("5").unwrap_or(0), raw("197").unwrap_or(0), raw("198").unwrap_or(0));
                let (wear, media) = (nv("Percentage Used"), nv("Media and Data Integrity Errors").unwrap_or(0));
                let mut x = vec![];
                if re > 0 { x.push(format!("settori sostituiti {re}")) }
                if pe > 0 { x.push(format!("settori in attesa {pe}")) }
                if un > 0 { x.push(format!("settori illeggibili {un}")) }
                if media > 0 { x.push(format!("errori sui dati {media}")) }
                if let Some(w) = wear { x.push(format!("usura {w}%")) }
                if let Some(h) = raw("9").or(nv("Power On Hours")) { x.push(format!("ore di lavoro {h}")) }
                let Some(h) = health else {
                    o.add(&id, "dischi", "unk", format!("Disco {d} non leggibile con SMART"), "Alcune chiavette e alcuni adattatori USB non lo permettono");
                    continue;
                };
                let good = h.starts_with("PASSED") || h.starts_with("OK");
                let s = if !good || media > 0 { "bad" } else if re + pe + un > 0 || wear.is_some_and(|w| w >= 90) { "warn" } else { "ok" };
                let title = match s { "ok" => format!("Disco {d} in buona salute"), "warn" => format!("Disco {d} da tenere d'occhio"), _ => format!("Disco {d} a rischio di guasto") };
                o.add(&id, "dischi", s, title, format!("SMART: {}{}{}", clean(&h, 30), if x.is_empty() { "" } else { ", " }, x.join(", ")));
            }
        }
    }

    // Partizione di sistema su scheda SD
    let root: Vec<&str> = sec("mount").iter().map(|l| l.split(' ').collect::<Vec<_>>()).find(|c| c.len() > 3 && c[1] == "/" && c[0].starts_with('/')).unwrap_or_default();
    for l in sec("mount") {
        let c: Vec<&str> = l.split(' ').collect();
        if c.len() > 3 && c[0].starts_with("/dev/") && !c[0].starts_with("/dev/loop") && matches!(c[2], "ext4" | "btrfs" | "xfs") && c[3].split(',').any(|x| x == "ro") {
            o.add(&format!("sololettura:{}", c[1]), "dischi", "warn", format!("{} è in sola lettura", clean(c[1], 60)), "Linux lo fa da solo quando trova errori sul disco, a meno che non sia stato impostato così");
        }
    }
    if root.first().is_some_and(|d| d.contains("mmcblk")) {
        let opt: Vec<&str> = root[3].split(',').collect();
        let slow = !opt.contains(&"noatime");
        let sw = sec("swap").iter().skip(1).filter(|l| !l.contains("zram")).filter_map(|l| l.split_whitespace().nth(3)?.parse::<u64>().ok()).sum::<u64>();
        o.add("sd", "ottimizza", if sw > 100_000 { "warn" } else { "info" }, "Il sistema è su una scheda SD".into(), format!("Le schede SD si consumano scrivendo. Memoria di scambio usata sulla scheda: {}. Ora dell'ultimo accesso ai file: {}", size(sw * 1024), if slow { "registrata" } else { "non registrata" }))
            .advise("Meno scritture allungano la vita della scheda. Il rimedio migliore resta passare a un disco SSD USB e tenere una copia della scheda.", "", "", "");
    }

    // Servizi, contenitori, registri
    if sec("failed").contains(&"#ok") {
        f.seen.insert("servizi".into());
        for l in sec("failed").iter().filter(|l| **l != "#ok") {
            let Some(u) = l.trim_start_matches(['●', '*', ' ']).split_whitespace().next() else { continue };
            let u = clean(u, 80);
            let safe = !u.is_empty() && u.chars().all(|c| c.is_ascii_alphanumeric() || "@._:-".contains(c));
            f.failed.insert(u.clone());
            let it = o.add(&format!("servizio:{u}"), "servizi", "warn", format!("Servizio {u} bloccato"), "systemd lo segna come fallito");
            if safe {
                it.advise("Prima si guarda perché si è fermato, poi si decide se riavviarlo.", &format!("systemctl status -l --no-pager {u}"), "Nessuno: legge soltanto.", "Non serve.");
            }
        }
        if f.failed.is_empty() {
            o.add("servizi", "servizi", "ok", "Nessun servizio bloccato".into(), "systemd non segnala errori");
        }
    } else {
        o.add("servizi", "servizi", "unk", "Servizi non verificati".into(), "systemd non c'è o non risponde");
    }
    f.enabled = sec("enabled").iter().filter_map(|l| l.split_whitespace().next()).map(|x| clean(x, 80)).collect();
    for l in sec("docker") {
        if *l == "#permessi" {
            o.add("docker", "servizi", "unk", "Contenitori non verificati".into(), "Docker c'è, ma questo utente non può interrogarlo");
            continue;
        }
        let c: Vec<&str> = l.split('|').collect();
        if c.len() < 2 { continue }
        let (n, st) = (clean(c[0], 60), clean(c[1], 60));
        let short = if st.starts_with("Up") { if st.contains("unhealthy") { "malato" } else { "attivo" } } else if st.starts_with("Restarting") { "si riavvia di continuo" } else if st.starts_with("Exited (0)") || st.starts_with("Created") { "fermo" } else if st.starts_with("Exited") { "fermo per errore" } else { "altro" };
        f.seen.insert("contenitori".into());
        f.containers.insert(n.clone(), short.into());
        if matches!(short, "malato" | "si riavvia di continuo" | "fermo per errore") {
            o.add(&format!("contenitore:{n}"), "servizi", "warn", format!("Contenitore {n}: {short}"), format!("Docker dice: {st}"));
        }
    }
    let up = f.containers.values().filter(|x| *x == "attivo").count();
    if up > 0 {
        o.add("contenitori", "servizi", "ok", format!("{up} contenitori attivi"), clean(&f.containers.iter().filter(|x| x.1 == "attivo").map(|x| x.0.as_str()).collect::<Vec<_>>().join(", "), 400));
    }
    for l in sec("kernel").iter().filter_map(|l| counted(l)) {
        let low = l.1.to_lowercase();
        let (id, st, title) = if low.contains("out of memory") { ("oom", "warn", "Programmi chiusi per memoria esaurita") } else if low.contains("voltage") { continue } else { ("io", "bad", "Errori di lettura o scrittura sui dischi") };
        if !o.0.iter().any(|x| x.id == id) {
            o.add(id, if id == "io" { "dischi" } else { "stato" }, st, title.into(), format!("{} volte in 7 giorni: {}", l.0, clean(&l.1, 150)));
        }
    }
    if sec("log").first() == Some(&"#ok") {
        let v: Vec<(u64, String)> = sec("log").iter().filter_map(|l| counted(l)).collect();
        let tot: u64 = v.iter().map(|x| x.0).sum();
        if v.is_empty() {
            o.add("errori", "servizi", "ok", "Nessun errore grave nei registri".into(), "Ultime 24 ore");
        } else {
            o.add("errori", "servizi", if tot > 200 { "warn" } else { "info" }, "Errori nei registri nelle ultime 24 ore".into(), v.iter().take(6).map(|x| format!("{} volte: {}", x.0, clean(&x.1, 150))).collect::<Vec<_>>().join("\n"));
        }
    } else if syno.is_none() {
        o.add("errori", "servizi", "unk", "Registri non verificati".into(), "Questo utente non può leggere i registri di sistema");
    }
    if let Some(x) = sec("power").first().and_then(|l| u32::from_str_radix(l.split("0x").nth(1)?.trim(), 16).ok()) {
        let s = if x & 0b101 != 0 { "bad" } else if x & 0x5_0000 != 0 { "warn" } else { "ok" };
        let mut w = vec![];
        if x & 1 != 0 { w.push("tensione bassa adesso") }
        if x & 4 != 0 { w.push("processore rallentato adesso") }
        if x & 0x1_0000 != 0 { w.push("tensione bassa dopo l'accensione") }
        if x & 0x4_0000 != 0 { w.push("processore rallentato dopo l'accensione") }
        o.add("alimentazione", "stato", s, if s == "ok" { "Alimentazione sufficiente".into() } else { "Alimentazione o raffreddamento insufficiente".into() }, if w.is_empty() { "Il Raspberry non segnala cali".into() } else { w.join(", ") });
    }

    // Aggiornamenti
    let ag = sec("agg");
    match ag.first().copied() {
        Some(k @ ("#apt" | "#dnf" | "#opkg")) => {
            let list: Vec<&str> = ag.iter().skip(if k == "#opkg" { 1 } else { 2 }).filter(|l| !l.trim().is_empty()).copied().collect();
            let secu = list.iter().filter(|l| l.contains("-security")).count();
            let old = ag.get(1).and_then(|x| x.trim().parse::<u64>().ok()).filter(|x| *x > 0).map(|x| now.saturating_sub(x) / 86_400);
            let when = old.map(|d| format!(". Elenco aggiornato {}", if d == 0 { "oggi".into() } else if d == 1 { "ieri".to_string() } else { format!("{d} giorni fa") })).unwrap_or_default();
            let names = clean(&list.iter().take(8).map(|x| x.split('/').next().unwrap_or(x)).collect::<Vec<_>>().join(", "), 200);
            if list.is_empty() {
                let stale = old.is_some_and(|d| d > 14);
                o.add("aggiornamenti", "sicurezza", if stale { "unk" } else { "ok" }, if stale { "Aggiornamenti non verificati".into() } else { "Programmi aggiornati".into() }, format!("Nessuno in attesa{when}"));
            } else {
                let it = o.add("aggiornamenti", "sicurezza", if secu > 0 { "warn" } else { "info" }, format!("{} aggiornamenti in attesa", list.len()), format!("Di sicurezza: {secu}{when}. {names}"));
                if k == "#apt" {
                    it.advise("Gli aggiornamenti chiudono falle note.", "sudo apt update && sudo apt upgrade", "Qualche servizio si riavvia. Fai prima una copia, soprattutto se c'è Home Assistant.", "Non si torna indietro in modo semplice: serve la copia fatta prima.");
                }
            }
        }
        _ if syno.is_some() => {
            o.add("aggiornamenti", "sicurezza", "unk", "Aggiornamenti di DSM non verificati".into(), format!("Installato: {}. Le novità si vedono solo nel Pannello di controllo di DSM", f.system));
        }
        _ => {
            o.add("aggiornamenti", "sicurezza", "unk", "Aggiornamenti non verificati".into(), "Gestore dei pacchetti non riconosciuto");
        }
    }
    if sec("riavvio").contains(&"si") {
        o.add("riavvio", "sistema", "info", "Riavvio richiesto".into(), "Un aggiornamento installato avrà effetto solo dopo il riavvio");
    }

    // Accessi
    let sd = |n: &str| sec("sshd").iter().find_map(|l| { let l = l.trim().to_lowercase(); let (k, v) = l.split_once(char::is_whitespace)?; (k == n).then(|| v.trim().to_string()) });
    if !sec("sshd").is_empty() {
        let (r, pw) = (sd("permitrootlogin"), sd("passwordauthentication"));
        let rooty = r.as_deref() == Some("yes") && pw.as_deref() != Some("no");
        if rooty {
            o.add("ssh-root", "sicurezza", "warn", "SSH accetta root con la password".into(), "PermitRootLogin yes, PasswordAuthentication non disattivata")
                .advise("root è il primo nome che chi attacca prova.", "", "Se togli l'accesso a root controlla prima di poter entrare con un altro utente che ha sudo, tenendo aperta questa sessione.", "Rimetti PermitRootLogin com'era e ricarica SSH.");
        }
        if sd("permitemptypasswords").as_deref() == Some("yes") {
            o.add("ssh-vuote", "sicurezza", "bad", "SSH accetta password vuote".into(), "PermitEmptyPasswords yes");
        }
        if !rooty {
            o.add("ssh", "sicurezza", "ok", "SSH impostato con prudenza".into(), format!("root: {}, password: {}", clean(r.as_deref().unwrap_or("valore di fabbrica"), 30), match pw.as_deref() { Some("no") => "disattivate", Some(_) => "ammesse", None => "valore di fabbrica" }));
        }
    }
    if sec("sshd").is_empty() {
        o.add("ssh", "sicurezza", "unk", "Impostazioni di SSH non verificate".into(), "Non leggibili con questo utente, oppure lasciate ai valori di fabbrica");
    }
    if sec("accessi").first() == Some(&"#ok") {
        let v: Vec<(u64, String)> = sec("accessi").iter().filter_map(|l| counted(l)).collect();
        let n: u64 = v.iter().map(|x| x.0).sum();
        o.add("accessi", "sicurezza", if n >= 50 { "warn" } else if n > 0 { "info" } else { "ok" }, if n == 0 { "Nessun accesso SSH fallito".into() } else { format!("{n} accessi SSH falliti nelle ultime 24 ore") }, if v.is_empty() { "Ultime 24 ore".into() } else { v.iter().map(|x| format!("{} da {}", x.0, clean(&x.1, 45))).collect::<Vec<_>>().join(", ") });
    } else {
        o.add("accessi", "sicurezza", "unk", "Accessi falliti non verificati".into(), "Questo utente non può leggere i registri degli accessi");
    }
    let extra: Vec<String> = sec("utenti").iter().filter(|u| !matches!(**u, "root" | "")).map(|u| clean(u, 30)).collect();
    if !extra.is_empty() {
        o.add("uid0", "sicurezza", "bad", "Altri utenti con tutti i poteri di root".into(), extra.join(", "));
    }
    for l in sec("porte") {
        let Some((addr, p)) = l.split_whitespace().find_map(|w| { let (a, p) = w.rsplit_once(':')?; Some((a, p.parse::<u16>().ok()?)) }) else { continue };
        let a = addr.trim_matches(['[', ']']);
        if a.starts_with("127.") || a == "::1" || a.starts_with("::ffff:127.") { continue }
        let who = l.split("((\"").nth(1).and_then(|x| x.split('"').next()).map(|x| clean(x, 30)).unwrap_or_default();
        let e = f.ports.entry(p).or_default();
        if e.is_empty() { *e = who }
    }
    if sec("porte").len() > 1 {
        f.seen.insert("porte".into());
        ports(&mut o, &f.ports, false)
    } else {
        o.add("porte", "sicurezza", "unk", "Porte aperte non verificate".into(), "Mancano i programmi ss e netstat");
    }

    // Ottimizzazioni
    if let Some(mb) = sec("giornale").iter().find_map(|l| l.split_whitespace().find_map(|w| { let (n, u) = w.split_at(w.len().checked_sub(1)?); let n: f64 = n.parse().ok()?; match u { "G" => Some(n * 1024.0), "M" => Some(n), _ => None } })) {
        if mb > 500.0 {
            o.add("giornale", "ottimizza", "info", "I registri di sistema occupano molto".into(), format!("{mb:.0} MB")).advise("Di solito bastano le ultime settimane.", "sudo journalctl --vacuum-size=200M", "Cancella le righe più vecchie dei registri.", "Non si torna indietro: le righe tolte sono perse.");
        }
    }
    for (u, what, risk) in [("ModemManager.service", "gestisce le chiavette Internet", "Se usi una chiavetta 4G smette di funzionare. Alcuni adattatori Zigbee invece vanno meglio senza."), ("cups.service", "gestisce le stampanti", "Se stampi da questo apparecchio smette."), ("cups-browsed.service", "cerca stampanti in rete", "Se stampi da questo apparecchio potrebbe non vedere più le stampanti."), ("triggerhappy.service", "gestisce tasti speciali di tastiere collegate", "Nessuno, se non hai una tastiera con tasti speciali.")] {
        if f.enabled.contains(u) {
            let n = u.trim_end_matches(".service");
            o.add(&format!("superfluo:{n}"), "ottimizza", "info", format!("{n} forse non serve"), format!("Parte da solo: {what}")).advise("Un servizio in meno libera memoria e riduce ciò che può rompersi.", &format!("sudo systemctl disable --now {n}"), risk, &format!("sudo systemctl enable --now {n}"));
        }
    }
    if let Some(t) = sec("chi").get(1).and_then(|x| x.parse::<u64>().ok()) {
        let d = t.abs_diff(now);
        if d > 120 {
            o.add("ora", "sistema", "warn", "L'orologio non è giusto".into(), format!("Differenza di {d} secondi da questo computer"));
        } else if sec("ora").iter().any(|l| l.ends_with("=no")) {
            o.add("ora", "sistema", "info", "L'orologio non si regola da solo".into(), "Al momento è giusto, ma la sincronizzazione non risulta attiva");
        }
    }
    f.packages = sec("pacchetti").iter().filter_map(|l| {
        let c: Vec<&str> = l.split_whitespace().collect();
        let v = match *c.get(2)? { "install" => "installato", "upgrade" => "aggiornato", _ => "tolto" };
        Some((clean(&format!("{} {}", c[0], c[1]), 19), clean(&format!("{v} {}{}", c.get(3)?.split(':').next()?, c.get(5).filter(|x| **x != "<none>").map(|x| format!(" alla {x}")).unwrap_or_default()), 120)))
    }).collect();
    (o.0, f)
}

/// Da questo computer, per gli apparecchi dove non si entra con SSH.
async fn outside(d: &Device) -> (Vec<Item>, Facts) {
    let mut o = Out(vec![]);
    let host = d.address();
    const P: [u16; 22] = [21, 22, 23, 53, 80, 443, 445, 554, 1883, 2375, 3306, 3389, 5000, 5001, 5432, 5900, 6379, 8080, 8123, 9200, 27017, 32400];
    let mut set = tokio::task::JoinSet::new();
    for p in P {
        let h = host.clone();
        set.spawn(async move { matches!(tokio::time::timeout(Duration::from_secs(2), tokio::net::TcpStream::connect((h.as_str(), p))).await, Ok(Ok(_))).then_some(p) });
    }
    let mut f = Facts { system: "Visto da fuori".into(), seen: ["porte".to_string()].into(), ..Default::default() };
    while let Some(r) = set.join_next().await {
        if let Ok(Some(p)) = r { f.ports.insert(p, String::new()); }
    }
    o.add("sistema", "sistema", "unk", "Interno non verificato".into(), "Senza SSH si vede solo quello che l'apparecchio mostra alla rete");
    ports(&mut o, &f.ports, true);
    (o.0, f)
}

pub async fn visit(core: &Arc<Core>, d: &Device, quiet: bool) -> Res<Visit> {
    let now = copies::now();
    let mut v = Visit { device: d.id.clone(), name: d.label().into(), time: now, hands_off: d.hands_off(), ..Default::default() };
    if d.proto == "serial" {
        return Err("Una porta seriale non si può visitare a distanza.".into());
    }
    if monitor::alive(d).await.is_none() {
        return Err("Non risponde: è spento o fuori dalla rete.".into());
    }
    if d.proto == "ssh" && !d.hands_off() {
        let c = if quiet { ssh::connect_quiet(core, d).await? } else { ssh::connect(core, d).await? };
        use std::hash::{BuildHasher, Hasher, RandomState};
        let nonce = format!("@@{:016x}@", RandomState::new().build_hasher().finish());
        let (out, _) = ssh::exec(&c, &script(&nonce), 1 << 20, 150).await?;
        let t = String::from_utf8_lossy(&out);
        if !t.contains(&format!("{nonce}fine")) || !t.contains("MemTotal") {
            // Un router o uno switch con una riga di comando propria
            (v.items, v.facts) = outside(d).await;
        } else {
            (v.items, v.facts) = judge(&t, &nonce, now);
        }
    } else {
        (v.items, v.facts) = outside(d).await;
    }
    // Copie delle configurazioni fatte da Sum Connex
    if d.proto == "ssh" || d.proto == "smb" {
        let mut o = Out(std::mem::take(&mut v.items));
        let last = copies::list(core, &d.id).iter().filter(|i| i.versions.iter().any(|x| x.why == "copia")).map(|i| i.checked).max();
        match last {
            Some(t) => { let n = now.saturating_sub(t) / 86_400; o.add("copie", "copie", if n > 45 { "warn" } else { "ok" }, "Copia delle configurazioni".into(), if n == 0 { "Fatta oggi".into() } else { format!("Fatta {n} giorni fa") }); }
            None => { o.add("copie", "copie", "info", "Nessuna copia delle configurazioni".into(), "Sum Connex può conservarle: Rete, poi Copie. Altre copie, come Hyper Backup, da qui non si vedono"); }
        }
        v.items = o.0;
    }
    for x in diario::outlook(core, &d.id) {
        v.items.push(x);
    }
    for i in &mut v.items {
        i.wanted = d.wanted.iter().find(|w| w.id == i.id).map(|w| w.why.clone());
        if v.hands_off { i.advice = None }
    }
    let rank = |s: &str| ["bad", "warn", "unk", "info", "ok"].iter().position(|x| *x == s).unwrap_or(9);
    v.items.sort_by_key(|i| (i.wanted.is_some(), rank(&i.state)));
    diario::keep_visit(core, &v)?;
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn st<'a>(v: &'a [Item], id: &str) -> &'a str { v.iter().find(|i| i.id == id).map_or("assente", |i| &i.state) }

    #[test]
    fn raspberry_con_problemi() {
        let t = "@@xchi\nsudo\n1000000\n@@xos\nPRETTY_NAME=\"Debian GNU/Linux 13\"\nLinux 6.12 aarch64\n@@xmodello\nRaspberry Pi 5\n@@xmisure\n@l\n0.5 0 0\n@c\n4\n@m\nMemTotal: 8000 kB\nMemAvailable: 400 kB\n@u\n864000 1\n@t\n46000\n@d\nF\n/dev/mmcblk0p2 1000 960 40 96% /\n@e\n@@xmount\n/dev/mmcblk0p2 / ext4 rw,noatime 0 0\n@@xswap\nFilename Type Size Used Priority\n/var/swap file 2000000 300000 -2\n@@xsmart\n#manca\n@@xfailed\nfoo.service loaded failed failed Foo\n#ok\n@@xlog\n#ok\n      3 pippo: errore strano\n@@xaccessi\n#ok\n     70 203.0.113.9\n@@xpower\nthrottled=0x50000\n@@xagg\n#apt\n999000\nopenssl/stable-security\ncurl/stable\n@@xsshd\npermitrootlogin yes\npasswordauthentication yes\n@@xporte\nState Recv-Q Send-Q Local Address:Port Peer Address:Port Process\nLISTEN 0 128 0.0.0.0:22 0.0.0.0:* users:((\"sshd\",pid=1,fd=3))\nLISTEN 0 128 127.0.0.1:631 0.0.0.0:*\nLISTEN 0 128 [::]:1883 [::]:*\n@@xutenti\nroot\n@@xdocker\nesca|Up 3 days (healthy)|x\nrotto|Restarting (1) 5 seconds ago|y\n@@xpacchetti\n2026-12-20 10:00:00 upgrade openssl:arm64 1 2\n@@xfine\n";
        let (v, f) = judge(t, "@@x", 1_000_010);
        for (id, s) in [("spazio:/", "bad"), ("memoria", "bad"), ("sd", "warn"), ("servizio:foo.service", "warn"), ("accessi", "warn"), ("alimentazione", "warn"), ("aggiornamenti", "warn"), ("ssh-root", "warn"), ("porta:1883", "info"), ("contenitore:rotto", "warn"), ("contenitore:esca", "assente"), ("smart", "assente"), ("temperatura", "ok"), ("ora", "assente")] {
            assert_eq!(st(&v, id), s, "{id}");
        }
        assert_eq!(f.ports.keys().copied().collect::<Vec<_>>(), [22, 1883]);
        assert_eq!(f.packages, [("2026-12-20 10:00:00".to_string(), "aggiornato openssl alla 2".to_string())]);
    }
    #[test]
    fn synology_raid_e_smart() {
        let t = "@@xchi\nroot\n5\n@@xos\nLinux 3.10 x86_64\n@@xsyno\nproductversion=\"7.1.1\"\nsmallfixnumber=\"4\"\n@@xmd\nPersonalities : [raid1] [raid5]\nmd2 : active raid5 sda5[0] sdb5[1] sdc5[2](F)\n      100 blocks super 1.2 level 5 [3/2] [UU_]\n      \nmd0 : active raid1 sda1[0]\n      100 blocks [5/4] [UUUU_]\n@@xsmart\n#disco sda\nSMART overall-health self-assessment test result: PASSED\n  5 Reallocated_Sector_Ct 0x0033 100 100 010 Pre-fail Always - 8\n  9 Power_On_Hours 0x0032 050 050 000 Old_age Always - 43000\n#disco sdb\nDevice is in STANDBY mode, exit(2)\n#disco nvme0n1\nSMART overall-health self-assessment test result: PASSED\nPercentage Used:                    3%\nMedia and Data Integrity Errors:    0\n@@xfine\n";
        let (v, f) = judge(t, "@@x", 5);
        for (id, s) in [("raid:md2", "bad"), ("raid:md0", "info"), ("disco:sda", "warn"), ("disco:sdb", "unk"), ("disco:nvme0n1", "ok"), ("aggiornamenti", "unk"), ("accessi", "unk"), ("servizi", "unk"), ("porte", "unk"), ("ssh", "unk")] {
            assert_eq!(st(&v, id), s, "{id}");
        }
        assert_eq!(f.system, "Synology DSM 7.1.1 Update 4");
        assert!(v.iter().find(|i| i.id == "disco:sda").unwrap().data.contains("sostituiti 8"));
    }
    #[test]
    fn un_log_non_finge_una_sezione() {
        let t = "@@xchi\nno\n5\n@@xlog\n#ok\n 1 a: @@md\n@@yutenti\ncattivo\n@@xutenti\nroot\n@@xfine\n";
        let (v, _) = judge(t, "@@x", 5);
        assert_eq!(st(&v, "uid0"), "assente");
        assert_eq!(clean("a\u{1b}[31m\u{202e}b\nc", 50), "a [31m b c");
    }
}
