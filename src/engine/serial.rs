//! Porta seriale. La libreria è bloccante: lettura e scrittura hanno un thread ciascuna.
use super::{book::Device, session::*, Res};
use serialport::{DataBits, FlowControl, Parity, StopBits};
use std::io::{ErrorKind, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

pub fn ports() -> Vec<(String, String)> {
    let mut v: Vec<_> = serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|p| {
            let d = match p.port_type {
                serialport::SerialPortType::UsbPort(u) => u.product.unwrap_or_else(|| "USB".into()),
                serialport::SerialPortType::BluetoothPort => "Bluetooth".into(),
                _ => String::new(),
            };
            (p.port_name, d)
        })
        .collect();
    v.sort();
    v
}

/// Chiude i thread anche quando la sessione viene interrotta.
struct Stop(Arc<AtomicBool>);
impl Drop for Stop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed)
    }
}

pub async fn run(out: &Out, dev: &Device, mut rx: mpsc::UnboundedReceiver<Cmd>) -> Res<String> {
    let name = dev.host.trim().to_string();
    if name.is_empty() {
        return Err("Scegli la porta seriale, per esempio COM3.".into());
    }
    let baud = if dev.baud == 0 { 115200 } else { dev.baud };
    let b = serialport::new(&name, baud)
        .data_bits(match dev.bits { 5 => DataBits::Five, 6 => DataBits::Six, 7 => DataBits::Seven, _ => DataBits::Eight })
        .parity(match dev.parity.as_str() { "odd" => Parity::Odd, "even" => Parity::Even, _ => Parity::None })
        .stop_bits(if dev.stop == 2 { StopBits::Two } else { StopBits::One })
        .flow_control(match dev.flow.as_str() { "xonxoff" => FlowControl::Software, "rtscts" => FlowControl::Hardware, _ => FlowControl::None })
        .timeout(Duration::from_millis(50));
    let port = tokio::task::spawn_blocking(move || b.open()).await.map_err(|e| e.to_string())?;
    let mut port = port.map_err(|e| match e.kind() {
        serialport::ErrorKind::NoDevice | serialport::ErrorKind::Io(ErrorKind::NotFound) => format!("La porta {name} non esiste. Il cavo è collegato?"),
        serialport::ErrorKind::Io(ErrorKind::PermissionDenied) => format!("La porta {name} è già usata da un altro programma."),
        _ => format!("Impossibile aprire {name}: {e}"),
    })?;
    // Diversi apparecchi parlano solo se il computer risulta "pronto"
    let _ = port.write_data_terminal_ready(true);
    if dev.flow != "rtscts" {
        let _ = port.write_request_to_send(true);
    }
    let mut wport = port.try_clone().map_err(|e| format!("Impossibile usare {name}: {e}"))?;
    connected(out, &format!("Seriale {name}, {baud} baud"));

    let stop = Arc::new(AtomicBool::new(false));
    let _guard = Stop(stop.clone());
    let (dtx, mut drx) = mpsc::channel::<Vec<u8>>(64);
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while !stop.load(Ordering::Relaxed) {
            match port.read(&mut buf) {
                Ok(0) => {}
                Ok(n) => {
                    if dtx.blocking_send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
                Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::Interrupted | ErrorKind::WouldBlock) => {}
                Err(_) => break,
            }
        }
    });
    let (wtx, wrx) = std::sync::mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        while let Ok(mut d) = wrx.recv() {
            // Se il controllo di flusso blocca la scrittura, si scarta il resto invece di restare appesi
            while !d.is_empty() {
                match wport.write(&d) {
                    Ok(n) => {
                        d.drain(..n);
                    }
                    Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::Interrupted | ErrorKind::WouldBlock) => break,
                    Err(_) => return,
                }
            }
        }
    });
    let writer = async {
        while let Some(c) = rx.recv().await {
            if let Cmd::Data(d) = c {
                if wtx.send(d).is_err() {
                    break;
                }
            }
        }
        std::future::pending::<()>().await
    };
    let reader = async {
        while let Some(mut d) = drx.recv().await {
            tokio::time::sleep(COALESCE).await;
            while let Ok(m) = drx.try_recv() {
                d.extend(m);
                if d.len() > 65536 {
                    break;
                }
            }
            out.write(&d).await;
        }
    };
    tokio::select! { _ = reader => {}, _ = writer => {} }
    Err(format!("La porta {name} è stata scollegata."))
}
