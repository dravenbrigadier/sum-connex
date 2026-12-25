<p align="center">
  <img src="docs/banner.jpg" alt="Sum Connex" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.9.0-c08000?style=for-the-badge&labelColor=00007b" alt="Version 0.9.0">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0b7a78?style=for-the-badge&labelColor=00007b" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-0b7a78?style=for-the-badge&labelColor=00007b&logo=rust&logoColor=white" alt="Rust + Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-0b7a78?style=for-the-badge&labelColor=00007b" alt="MIT license"></a>
</p>

<p align="center">
  <b>One program to connect to every device in the house</b><br>
  Terminal inside a phosphor monitor · two-pane file manager in vintage Windows style · new and old protocols
</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> ·
  <a href="#features">Features</a> ·
  <a href="#protocols">Protocols</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="docs/ANALISI.md">Technical analysis (Italian)</a> ·
  🇮🇹 <a href="README.md">Italiano</a>
</p>

---

> [!NOTE]
> **Version 0.9.0.** SSH, Telnet, serial and TCP terminals, SFTP files, Windows shares, direct editing, the control panel, configuration backups and a local AI assistant work. The interface is in Italian for now. The rest follows the [roadmap](#roadmap).

## At a glance

- **Terminal**: SSH, Telnet, serial and raw connections inside a 1970s/80s monitor with curved glass, scan lines and green, amber, white or colour phosphors.
- **Files**: two panes side by side, this computer and the device, with glass frames and glossy icons, an early Windows look, a four-colour Amiga look, or a platinum 1990s Mac look. Copy, synchronise, queue.
- **Network**: finds the devices that are on, recognises their services and suggests how to connect.
- **Control panel**: gauges and lamps for load, memory, temperature and disks, with an alert when a device stops answering.
- **Local AI assistant**: explains errors and suggests commands with Strata, Basalt, Ollama, LM Studio or any OpenAI or Anthropic compatible server, found on any local port. It never runs anything, and nothing leaves your network.
- **New and old together**: recent ciphers, post-quantum included, for up-to-date devices. Outdated protocols stay off and are enabled one device at a time.

## Screenshots

Demo images, in Italian: devices, addresses and files are made up.

<table>
<tr>
<td width="50%"><img src="docs/screenshots/02-terminale-verde.jpg" alt="Green phosphor terminal"></td>
<td width="50%"><img src="docs/screenshots/04-file.jpg" alt="Two-pane file manager"></td>
</tr>
<tr>
<td><img src="docs/screenshots/01-rete.jpg" alt="Network devices"></td>
<td><img src="docs/screenshots/03-terminale-ambra.jpg" alt="Amber phosphor terminal"></td>
</tr>
<tr>
<td><img src="docs/screenshots/06-quadro.jpg" alt="Control panel"></td>
<td><img src="docs/screenshots/07-assistente.jpg" alt="Assistant beside the terminal"></td>
</tr>
<tr>
<td><img src="docs/screenshots/12-salute.jpg" alt="Health report"></td>
<td><img src="docs/screenshots/13-procedura.jpg" alt="Guided procedure"></td>
</tr>
<tr>
<td><img src="docs/screenshots/14-monitor.jpg" alt="Four monitors side by side"></td>
<td><img src="docs/screenshots/15-sincronizza.jpg" alt="Sync preview"></td>
</tr>
<tr>
<td><img src="docs/screenshots/08-classico.jpg" alt="Classic look"></td>
<td><img src="docs/screenshots/09-vt220.jpg" alt="DEC VT220 font"></td>
</tr>
<tr>
<td><img src="docs/screenshots/10-mac.jpg" alt="1990s Mac look"></td>
<td><img src="docs/screenshots/11-mac-terminale.jpg" alt="Platinum 1999 monitor, black on white"></td>
</tr>
<tr>
<td><img src="docs/screenshots/17-amiga.jpg" alt="Amiga look"></td>
<td><img src="docs/screenshots/18-amiga-terminale.jpg" alt="Home 1985 monitor, white on blue"></td>
</tr>
</table>

Opening `ui/index.html` in a browser starts a demo with simulated data.

## What it is

Sum Connex takes two classics as its reference: **[PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/)** for the terminal and **[WinSCP](https://github.com/winscp/winscp)** for files. It is written from scratch in **Rust + Tauri** and contains none of their code. It adds device discovery, a single address book, and switching from terminal to files on the same connection.

## Features

- **Terminal**: SSH-2 (password, OpenSSH and `.ppk` keys, two-step verification, post-quantum key exchange), Telnet, serial port and raw TCP; several sessions, 10,000 lines of scrollback, adjustable phosphor monitor in five styles, original IBM MDA, CGA, EGA, VGA and DEC VT220 fonts rebuilt dot by dot, files beside the terminal, ready-made commands per device.
- **Files**: two panes, each on this computer or on a device over SFTP or SMB 2/3, device-to-device copy, two transfers at a time, function keys and drag and drop. A file replaces the old one only once fully copied. Direct editing keeps the previous version.
- **Backups**: files, folders or command output, on a schedule, with comparison and restore. Stored unencrypted on the PC.
- **Address book and network**: grouped devices, web panel shortcut, port search on a private network, only on request.
- **Wake on LAN**: turn a device on from its card, the control panel or a failed terminal connection; the MAC address is detected with one click.
- **Folder sync**: compare first, approve the preview, then run. Nothing is ever deleted for good: removed and replaced files are set aside, and every file is checked again right before it is touched.
- **Side-by-side monitors, tunnels and Proxmox**: up to four terminals, local SSH port forwarding bound to 127.0.0.1, and a list of virtual machines and containers with console, start and stop.
- **Health**: read-only check-ups (disks, RAID, temperature, services, updates, open ports) judged by built-in rules; anything it cannot read is reported as unverified. A diary predicts when a disk fills up. The local AI explains the findings and every sentence is checked against the data it cites. Guided procedures run one approved step at a time; switches are never touched.
- **Security**: secrets in Windows Credential Manager, connection blocked if a host key changes, outdated ciphers enabled one device at a time, no telemetry, no account.
- **Coming next**: more file protocols, resume, folder synchronisation, port forwarding, jump hosts, PuTTY and WinSCP import.

## Protocols

| Area | Protocols | Stage |
|---|---|:---:|
| Terminal | SSH-2, Telnet, serial, raw TCP | 1 |
| Files | SFTP, SMB 2/3 | 1, 2 |
| Files | SCP, FTP, FTPS, WebDAV, S3 | 2 |
| Discovery | ARP, mDNS, SSDP/UPnP, WS-Discovery, NetBIOS, SNMP | 3 |
| Power on | Wake on LAN | 3 |
| Vintage | rlogin, SUPDUP, TFTP, NFS 3, XMODEM, YMODEM, ZMODEM | 4 |
| Remote screen | VNC, RDP | 5 |
| Under evaluation | SSH-1, Mosh, MQTT, Bluetooth serial | — |

**Limits.** Sum Connex connects to devices that offer a network service or a serial port, using your credentials. Many home gadgets only talk to their maker's cloud: the program can list them, but cannot open a terminal that does not exist.

## Roadmap

- [x] **0. Design**: study of PuTTY and WinSCP, technical choices, interface prototype
- [x] **1. Core**: SSH, Telnet, serial and TCP terminal; SFTP files; address book and credentials
- [ ] **2. Files**: Windows shares, queue and remote editing are done; more protocols and synchronisation to come
- [ ] **3. Network**: Wake on LAN is done; device discovery and service recognition to come
- [ ] **4. Vintage**: historical protocols and serial transfers
- [ ] **5. Remote screen and outside access**: VNC, RDP, jump hosts, VPNs already on the PC
- [ ] **6. Version 1.0**: English interface (installer and updates are ready)

## Installing and updating

Download `SumConnex-Setup-<version>.exe` from [Releases](https://github.com/dravenbrigadier/sum-connex/releases/latest). Windows 10 or 11, 64-bit, no administrator rights. The installer is not code-signed, so Windows may show a SmartScreen notice. The program then checks Releases every time it starts, offers the new version, verifies the SHA-256 digest and updates itself; you can turn this off in *Opzioni*.

## Building

With [Rust](https://rustup.rs) stable on Windows 10 or 11: `cargo build --release`, or run `build.bat`.

## Credits

Thanks to Simon Tatham and the [PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/) authors, and to Martin Přikryl and the [WinSCP](https://winscp.net) authors. Sum Connex is independent and affiliated with neither. It uses [xterm.js](https://xtermjs.org) (MIT) and fonts based on IBM Plex Mono, VT323, Silkscreen, Arimo (OFL) 3270font (BSD) and Glass TTY VT220 (public domain). The IBM adapter fonts come from [VileR's collection](https://github.com/viler-int10h/vga-text-mode-fonts); see `ui/fonts/LICENSE-ibm.txt`. IBM, DEC, Amiga, Mac and Windows are trademarks of their owners, unrelated to this project.

## License

Sum Connex code is released under the [MIT](LICENSE) license. Third-party components keep their own licenses.
