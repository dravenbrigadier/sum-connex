//! Telnet (RFC 854) come macchina a stati: byte dal server in ingresso,
//! testo per il terminale e risposte per il server in uscita.
const IAC: u8 = 255;
const DONT: u8 = 254;
const DO: u8 = 253;
const WONT: u8 = 252;
const WILL: u8 = 251;
const SB: u8 = 250;
const SE: u8 = 240;

const BINARY: u8 = 0;
const ECHO: u8 = 1;
const SGA: u8 = 3;
const TTYPE: u8 = 24;
const NAWS: u8 = 31;

#[derive(PartialEq)]
enum St {
    Data,
    Cr,
    Iac,
    Opt(u8),
    Sub,
    SubIac,
}

pub struct Telnet {
    st: St,
    sub: Vec<u8>,
    /// Opzioni attive del server (WILL accettati) e nostre (WILL inviati)
    remote: [bool; 256],
    local: [bool; 256],
    size: (u16, u16),
}

impl Telnet {
    pub fn new(cols: u16, rows: u16) -> Self {
        Telnet { st: St::Data, sub: vec![], remote: [false; 256], local: [false; 256], size: (cols, rows) }
    }

    pub fn remote_echo(&self) -> bool {
        self.remote[ECHO as usize]
    }

    fn naws(&self) -> Vec<u8> {
        let mut v = vec![IAC, SB, NAWS];
        for b in [self.size.0, self.size.1].iter().flat_map(|n| n.to_be_bytes()) {
            v.push(b);
            if b == IAC {
                v.push(IAC)
            }
        }
        v.extend([IAC, SE]);
        v
    }

    pub fn resize(&mut self, cols: u16, rows: u16) -> Vec<u8> {
        self.size = (cols, rows);
        if self.local[NAWS as usize] { self.naws() } else { vec![] }
    }

    fn option(&mut self, cmd: u8, o: u8, reply: &mut Vec<u8>) {
        let i = o as usize;
        match cmd {
            WILL => {
                let ok = matches!(o, ECHO | SGA | BINARY);
                if ok && !self.remote[i] {
                    self.remote[i] = true;
                    reply.extend([IAC, DO, o]);
                } else if !ok {
                    reply.extend([IAC, DONT, o]);
                }
            }
            WONT if self.remote[i] => {
                self.remote[i] = false;
                reply.extend([IAC, DONT, o]);
            }
            DO => {
                let ok = matches!(o, SGA | BINARY | TTYPE | NAWS);
                if ok && !self.local[i] {
                    self.local[i] = true;
                    reply.extend([IAC, WILL, o]);
                    if o == NAWS {
                        reply.extend(self.naws());
                    }
                } else if !ok {
                    reply.extend([IAC, WONT, o]);
                }
            }
            DONT if self.local[i] => {
                self.local[i] = false;
                reply.extend([IAC, WONT, o]);
            }
            _ => {}
        }
    }

    /// Restituisce (testo, risposta).
    pub fn feed(&mut self, data: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let (mut out, mut reply) = (Vec::with_capacity(data.len()), vec![]);
        for &b in data {
            match self.st {
                St::Cr if b == 0 => self.st = St::Data,
                St::Data | St::Cr => match b {
                    IAC => self.st = St::Iac,
                    b'\r' => {
                        out.push(b);
                        // In modalità binaria CR non è seguito da NUL
                        self.st = if self.remote[BINARY as usize] { St::Data } else { St::Cr };
                    }
                    _ => {
                        out.push(b);
                        self.st = St::Data
                    }
                },
                St::Iac => match b {
                    IAC => {
                        out.push(IAC);
                        self.st = St::Data
                    }
                    WILL | WONT | DO | DONT => self.st = St::Opt(b),
                    SB => {
                        self.sub.clear();
                        self.st = St::Sub
                    }
                    _ => self.st = St::Data,
                },
                St::Opt(c) => {
                    self.option(c, b, &mut reply);
                    self.st = St::Data
                }
                St::Sub => {
                    if b == IAC {
                        self.st = St::SubIac
                    } else if self.sub.len() < 1024 {
                        self.sub.push(b)
                    }
                }
                St::SubIac => {
                    if b == SE {
                        // IAC SB TTYPE SEND IAC SE
                        if self.sub == [TTYPE, 1] && self.local[TTYPE as usize] {
                            reply.extend([IAC, SB, TTYPE, 0]);
                            reply.extend(b"xterm-256color");
                            reply.extend([IAC, SE]);
                        }
                        self.st = St::Data
                    } else {
                        if self.sub.len() < 1024 {
                            self.sub.push(b)
                        }
                        self.st = St::Sub
                    }
                }
            }
        }
        (out, reply)
    }

    /// Prepara il testo digitato per il server.
    pub fn encode(&self, data: &[u8]) -> Vec<u8> {
        let mut v = Vec::with_capacity(data.len() + 4);
        for &b in data {
            match b {
                IAC => v.extend([IAC, IAC]),
                b'\r' if !self.local[BINARY as usize] => v.extend(b"\r\n"),
                _ => v.push(b),
            }
        }
        v
    }
}

/// Riga scritta in locale quando l'altro capo non fa eco (TCP diretto, Telnet a righe).
#[derive(Default)]
pub struct LineEdit(String, Vec<u8>);

impl LineEdit {
    /// Restituisce (eco, dati da inviare).
    pub fn feed(&mut self, data: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let (mut echo, mut send) = (vec![], vec![]);
        self.1.extend_from_slice(data);
        // Un carattere UTF-8 può arrivare spezzato
        let n = match std::str::from_utf8(&self.1) {
            Ok(s) => s.len(),
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            Err(_) => self.1.len(),
        };
        let text = String::from_utf8_lossy(&self.1[..n]).into_owned();
        self.1.drain(..n);
        // Le sequenze dei tasti freccia non hanno senso in una riga semplice
        if text.starts_with('\x1b') {
            return (echo, send);
        }
        for c in text.chars() {
            match c {
                '\r' | '\n' => {
                    echo.extend(b"\r\n");
                    send.extend(self.0.as_bytes());
                    send.push(b'\r');
                    self.0.clear();
                }
                '\x7f' | '\x08' => {
                    if self.0.pop().is_some() {
                        echo.extend(b"\x08 \x08")
                    }
                }
                c if (c as u32) < 32 => send.push(c as u8),
                c => {
                    self.0.push(c);
                    let mut b = [0; 4];
                    echo.extend(c.encode_utf8(&mut b).as_bytes());
                }
            }
        }
        (echo, send)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negozia_e_non_va_in_ciclo() {
        let mut t = Telnet::new(80, 255);
        let (o, r) = t.feed(&[b'a', IAC, WILL, ECHO, IAC, DO, NAWS, IAC, DO, 39, b'b']);
        assert_eq!(o, b"ab");
        assert_eq!(r, [IAC, DO, ECHO, IAC, WILL, NAWS, IAC, SB, NAWS, 0, 80, 0, 255, 255, IAC, SE, IAC, WONT, 39]);
        assert!(t.remote_echo());
        assert!(t.feed(&[IAC, WILL, ECHO, IAC, DO, NAWS]).1.is_empty());
    }

    #[test]
    fn spezzato_in_un_byte_alla_volta() {
        let mut t = Telnet::new(80, 24);
        let (mut o, mut r) = (vec![], vec![]);
        for b in [b'x', IAC, IAC, b'\r', 0, b'y', IAC, DO, TTYPE, IAC, SB, TTYPE, 1, IAC, SE] {
            let (a, c) = t.feed(&[b]);
            o.extend(a);
            r.extend(c);
        }
        assert_eq!(o, [b'x', 255, b'\r', b'y']);
        assert!(r.windows(14).any(|w| w == b"xterm-256color"));
    }

    #[test]
    fn invio_e_iac() {
        assert_eq!(Telnet::new(1, 1).encode(&[b'l', 255, b'\r']), [b'l', 255, 255, b'\r', b'\n']);
    }

    #[test]
    fn riga_locale() {
        let mut l = LineEdit::default();
        l.feed("perà".as_bytes());
        let (e, _) = l.feed(b"\x7f");
        assert_eq!(e, b"\x08 \x08");
        assert_eq!(l.feed("ò\r".as_bytes()).1, "però\r".as_bytes());
    }
}
