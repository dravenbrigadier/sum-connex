//! Aggiornamento contro un finto GitHub locale. Gira anche su Windows.
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use sumconnex::engine::update;

type Log = Arc<Mutex<Vec<String>>>;

/// `digest` e `tag` cambiano per provare i casi sbagliati. L'installer arriva da un secondo server, come su GitHub.
fn github(tag: &str, digest: Option<&str>, file: Vec<u8>, status: u16) -> (String, Log) {
    let (a, b) = (TcpListener::bind("127.0.0.1:0").unwrap(), TcpListener::bind("127.0.0.1:0").unwrap());
    let api = format!("http://{}/repos/x/y", a.local_addr().unwrap());
    let cdn = format!("http://localhost:{}/file", b.local_addr().unwrap().port());
    let log: Log = Default::default();
    let sha: String = Sha256::digest(&file).iter().map(|b| format!("{b:02x}")).collect();
    let v = tag.trim_start_matches('v');
    let json = format!(r#"{{"tag_name":"{tag}","body":"- Novità","published_at":"2026-12-22T10:00:00Z","assets":[{{"name":"SumConnex-Setup-{v}.exe","size":{},"url":"{api}/releases/assets/1","digest":"sha256:{}"}}]}}"#, file.len(), digest.unwrap_or(&sha));
    for (l, is_api) in [(a, true), (b, false)] {
        let (json, file, log, cdn) = (json.clone(), file.clone(), log.clone(), cdn.clone());
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                let mut head = String::new();
                let mut r = BufReader::new(s.try_clone().unwrap());
                loop {
                    let n = head.len();
                    r.read_line(&mut head).unwrap();
                    if head.len() - n <= 2 { break }
                }
                log.lock().unwrap().push(format!("{} {}", if is_api { "api" } else { "cdn" }, head.to_lowercase()));
                let (st, extra, body) = if !is_api { (200, String::new(), file.clone()) }
                    else if head.contains("/assets/1") { (302, format!("Location: {cdn}\r\n"), vec![]) }
                    else { (status, String::new(), json.clone().into_bytes()) };
                let _ = write!(s, "HTTP/1.1 {st} X\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len()).and_then(|_| s.write_all(&body));
            }
        });
    }
    (api, log)
}

#[test]
fn scarica_verifica_e_non_diffonde_la_chiave() {
    let file: Vec<u8> = (0..5_000_000u32).map(|i| (i % 251) as u8).collect();
    let (api, log) = github("v0.10.0", None, file.clone(), 200);
    let u = update::check(&api, "0.9.0", Some("segreto")).unwrap().unwrap();
    assert_eq!((u.version.as_str(), u.size, u.date.as_str()), ("0.10.0", 5_000_000, "2026-12-22"));
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("SumConnex-Setup-0.1.0.exe"), "vecchio").unwrap();
    std::fs::write(d.path().join("mio.txt"), "resta").unwrap();
    let max = Mutex::new(0);
    let p = update::download(&api, &u, Some("segreto"), d.path(), |n| *max.lock().unwrap() = n).unwrap();
    assert!(std::fs::read(&p).unwrap() == file && *max.lock().unwrap() == 5_000_000);
    let mut names: Vec<_> = std::fs::read_dir(d.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    assert_eq!(names, ["SumConnex-Setup-0.10.0.exe", "mio.txt"]);
    let l = log.lock().unwrap();
    assert!(l.iter().filter(|x| x.starts_with("api")).all(|x| x.contains("bearer segreto")));
    assert!(l.iter().any(|x| x.starts_with("cdn")) && !l.iter().any(|x| x.starts_with("cdn") && x.contains("segreto")));
}

#[test]
fn stessa_versione_o_piu_vecchia() {
    let (api, _) = github("v0.2.0", None, vec![1], 200);
    assert_eq!(update::check(&api, "0.2.0", None).unwrap(), None);
    assert_eq!(update::check(&api, "0.3.0", None).unwrap(), None);
}

#[test]
fn file_alterato_o_senza_impronta() {
    let (api, _) = github("v9.0.0", Some(&"0".repeat(64)), vec![1, 2, 3], 200);
    let u = update::check(&api, "0.2.0", None).unwrap().unwrap();
    let d = tempfile::tempdir().unwrap();
    assert!(update::download(&api, &u, None, d.path(), |_| {}).unwrap_err().contains("non corrisponde"));
    assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0);
    let (api, _) = github("v9.0.0", Some(""), vec![1], 200);
    assert!(update::check(&api, "0.2.0", None).unwrap_err().contains("impronta"));
}

#[test]
fn errori_comprensibili() {
    for (c, t) in [(404, "privato"), (401, "scaduta"), (403, "un'ora"), (500, "500")] {
        let (api, _) = github("v9.0.0", None, vec![1], c);
        assert!(update::check(&api, "0.2.0", None).unwrap_err().contains(t));
    }
    assert!(update::check("http://127.0.0.1:1/x", "0.2.0", None).unwrap_err().contains("non raggiungibile"));
}

/// Gestore credenziali vero: solo su Windows.
#[cfg(windows)]
#[test]
fn credenziali_di_windows() {
    let dir = tempfile::tempdir().unwrap();
    let s = sumconnex::engine::secrets::Secrets::system(dir.path());
    s.set("prova:collaudo", "però€").unwrap();
    assert_eq!(s.get("prova:collaudo").as_deref(), Some("però€"));
    s.delete("prova:collaudo");
    assert!(s.get("prova:collaudo").is_none());
}
