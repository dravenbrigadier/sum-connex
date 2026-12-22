<p align="center">
  <img src="docs/banner.jpg" alt="Sum Connex" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-design%20stage-c08000?style=for-the-badge&labelColor=00007b" alt="Status: design stage">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0b7a78?style=for-the-badge&labelColor=00007b" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-0b7a78?style=for-the-badge&labelColor=00007b&logo=rust&logoColor=white" alt="Rust + Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-0b7a78?style=for-the-badge&labelColor=00007b" alt="MIT license"></a>
</p>

<p align="center">
  <b>One program to connect to every device in the house</b><br>
  Terminal inside a phosphor monitor · two-pane file manager in early Windows style · new and old protocols
</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> ·
  <a href="#planned-features">Features</a> ·
  <a href="#protocols">Protocols</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="docs/ANALISI.md">Technical analysis (Italian)</a> ·
  🇮🇹 <a href="README.md">Italiano</a>
</p>

---

> [!IMPORTANT]
> **The program is not usable yet.** The repository currently holds the design and an interface prototype with simulated data, which opens no real connections. The features below are planned: see the [roadmap](#roadmap) for what is done.

## At a glance

- **Terminal**: SSH, Telnet, serial and raw connections inside a 1970s/80s monitor with curved glass, scan lines and green, amber, white or colour phosphors.
- **Files**: two panes side by side, this computer and the device, with early Windows style frames and icons. Copy, synchronise, queue.
- **Network**: finds the devices that are on, recognises their services and suggests how to connect.
- **New and old together**: recent ciphers, post-quantum included, for up-to-date devices. Outdated protocols stay off and are enabled one device at a time.

## Screenshots

Prototype images, in Italian: devices, addresses and files are made up.

<table>
<tr>
<td width="50%"><img src="docs/screenshots/02-terminale-verde.jpg" alt="Green phosphor terminal"></td>
<td width="50%"><img src="docs/screenshots/04-file.jpg" alt="Two-pane file manager"></td>
</tr>
<tr>
<td><img src="docs/screenshots/01-rete.jpg" alt="Network devices"></td>
<td><img src="docs/screenshots/03-terminale-ambra.jpg" alt="Amber phosphor terminal"></td>
</tr>
</table>

To try the prototype, download the repository and open `ui/index.html` in a browser.

## What it is

Sum Connex takes two classics as its reference: **[PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/)** for the terminal and **[WinSCP](https://github.com/winscp/winscp)** for files. It is written from scratch in **Rust + Tauri** and contains none of their code. It adds device discovery, a single address book, and switching from terminal to files on the same connection.

## Planned features

- **Terminal**: xterm emulation with 256 and true colour, UTF-8, multiple sessions, logging, port forwarding, jump hosts, agent and X11 forwarding, serial ports with XMODEM/YMODEM/ZMODEM, adjustable monitor effects that can be turned off.
- **Files**: keyboard commands, parallel queue, resume, checksum verification, folder comparison and synchronisation with preview, remote editing, permissions, device-to-device copy.
- **Network**: discovery through ARP, mDNS, SSDP/UPnP, WS-Discovery and NetBIOS, a card for each device, Wake on LAN, web panel shortcut. Scans start only on request and stay in the local network.
- **Address book and security**: secrets kept in Windows Credential Manager, host key checks, import of PuTTY and WinSCP sessions, `.ppk` keys and `~/.ssh/config`. No telemetry, no account.

## Protocols

| Area | Protocols | Stage |
|---|---|:---:|
| Terminal | SSH-2, Telnet, serial, raw TCP | 1 |
| Files | SFTP | 1 |
| Files | SCP, FTP, FTPS, SMB 2/3, WebDAV, S3 | 2 |
| Discovery | ARP, mDNS, SSDP/UPnP, WS-Discovery, NetBIOS, SNMP, Wake on LAN | 3 |
| Vintage | rlogin, SUPDUP, TFTP, NFS 3, XMODEM, YMODEM, ZMODEM | 4 |
| Remote screen | VNC, RDP | 5 |
| Under evaluation | SSH-1, Mosh, MQTT, Bluetooth serial | — |

**Limits.** Sum Connex connects to devices that offer a network service or a serial port, using your credentials. Many home gadgets only talk to their maker's cloud: the program can list them, but cannot open a terminal that does not exist.

## Roadmap

- [x] **0. Design**: study of PuTTY and WinSCP, technical choices, interface prototype
- [ ] **1. Core**: SSH, Telnet, serial and TCP terminal; SFTP files; address book and credentials
- [ ] **2. Files**: more protocols, queue, synchronisation, remote editing
- [ ] **3. Network**: device discovery, service recognition, Wake on LAN
- [ ] **4. Vintage**: historical protocols and serial transfers
- [ ] **5. Remote screen and outside access**: VNC, RDP, jump hosts, VPNs already on the PC
- [ ] **6. First release**: installer, updates from Releases, English interface

## Credits

Thanks to Simon Tatham and the [PuTTY](https://www.chiark.greenend.org.uk/~sgtatham/putty/) authors, and to Martin Přikryl and the [WinSCP](https://winscp.net) authors. Sum Connex is independent and affiliated with neither. The prototype uses [xterm.js](https://xtermjs.org) (MIT) and the VT323, Silkscreen and Arimo fonts (OFL).

## License

Sum Connex code is released under the [MIT](LICENSE) license. Third-party components keep their own licenses.
