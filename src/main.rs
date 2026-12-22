#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Ponte tra l'interfaccia e il motore.
use serde_json::{json, Value};
use std::sync::Arc;
use sumconnex::engine::{book::Device, files, scan, secrets::Secrets, serial, session, ssh, transfer, Core, Res, Ui};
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
    Ok(json!({ "devices": c.book.devices(), "drives": drives, "home": files::home(), "net": scan::default_net(), "version": env!("CARGO_PKG_VERSION") }))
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
    Ok(c.book.devices())
}
#[tauri::command]
fn forget_secrets(c: C, id: String) {
    c.secrets.delete(&format!("pw:{id}"));
    c.secrets.delete(&format!("key:{id}"));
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

fn main() {
    let r = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().config_dir()?.join("Sum Connex");
            match Core::new(Box::new(Window(app.handle().clone())), dir, Secrets::System) {
                Ok(c) => {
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
            serial_ports, fs_list, fs_mkdir, fs_rename, fs_delete, fs_chmod, fs_peek, fs_close, copy, job_cancel, scan_net, open_web
        ])
        .run(tauri::generate_context!());
    if let Err(e) = r {
        eprintln!("Sum Connex non si avvia: {e}");
    }
}
