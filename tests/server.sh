#!/bin/bash
# Avvia i server del collaudo (Ubuntu, come root): openssh-server, telnetd, socat, putty-tools, samba.
# Uso: SUM_TEST=/tmp/sum-test tests/server.sh && SUM_TEST=/tmp/sum-test cargo test
set -e
T=${SUM_TEST:-/tmp/sum-test}; for k in "^(sshd:|/usr/sbin/sshd|smbd|socat).*$T" "^socat TCP-LISTEN:232[34]"; do pkill -f "$k" || true; done; rm -rf "$T"; mkdir -p "$T/chiavi" /run/sshd
id prova &>/dev/null || useradd -m -s /bin/bash prova; echo prova:segreta1 | chpasswd
K=$T/chiavi
ssh-keygen -qt ed25519 -N '' -f $K/ed; ssh-keygen -qt ed25519 -N frase -f $K/ed_cifrata; ssh-keygen -qt rsa -b 2048 -m PEM -N '' -f $K/rsa
command -v puttygen >/dev/null && { echo frase >$K/f; puttygen $K/rsa -O private --new-passphrase $K/f -o $K/rsa.ppk; }
mkdir -p ~prova/.ssh; cat $K/*.pub > ~prova/.ssh/authorized_keys; chown -R prova ~prova/.ssh; chmod 700 ~prova/.ssh; chmod 600 ~prova/.ssh/authorized_keys
ssh-keygen -qt ed25519 -N '' -f $T/host; ssh-keygen -qt rsa -N '' -f $T/hostrsa
base="PermitRootLogin no
UsePAM yes
MaxStartups 100
Subsystem sftp internal-sftp"
printf "Port 2201\nHostKey $T/host\nHostKey $T/hostrsa\nPasswordAuthentication yes\n$base\n" > $T/a.conf
printf "Port 2202\nHostKey $T/host\nPasswordAuthentication no\nKbdInteractiveAuthentication no\n$base\n" > $T/b.conf
printf "Port 2203\nHostKey $T/hostrsa\nHostKeyAlgorithms ssh-rsa\nKexAlgorithms diffie-hellman-group1-sha1\nCiphers 3des-cbc,aes128-cbc\nMACs hmac-sha1\nPasswordAuthentication no\nKbdInteractiveAuthentication yes\n$base\n" > $T/c.conf
for x in a b c; do /usr/sbin/sshd -f $T/$x.conf -E $T/$x.log; done
D=$(ls /usr/sbin/telnetd /usr/sbin/in.telnetd /usr/libexec/telnetd 2>/dev/null | head -1)
setsid socat TCP-LISTEN:2323,reuseaddr,fork EXEC:"$D",nofork </dev/null &>$T/tn.log &
setsid socat TCP-LISTEN:2324,reuseaddr,fork EXEC:cat </dev/null &>/dev/null &
setsid socat PTY,raw,echo=0,link=$T/ttyA,mode=666 EXEC:cat </dev/null &>/dev/null &
# Samba: una condivisione scrivibile e una in sola lettura
mkdir -p $T/smb/{stato,Film,Sola}; echo ciao > $T/smb/Sola/leggi.txt; chown -R prova $T/smb/Film; chmod 755 $T $T/smb
cat > $T/smb.conf <<F
[global]
smb ports = 4450
bind interfaces only = yes
interfaces = lo
private dir = $T/smb/stato
lock directory = $T/smb/stato
state directory = $T/smb/stato
cache directory = $T/smb/stato
pid directory = $T/smb/stato
ncalrpc dir = $T/smb/stato/rpc
log file = $T/smb.log
map to guest = never
server min protocol = SMB2_10
unix extensions = no
[Film]
path = $T/smb/Film
read only = no
follow symlinks = yes
wide links = yes
[Sola]
path = $T/smb/Sola
read only = yes
F
printf 'segreta1\nsegreta1\n' | smbpasswd -c $T/smb.conf -s -a prova >/dev/null
setsid smbd -s $T/smb.conf -D </dev/null &>$T/smbd.out
sleep 1
# Proxmox finto, solo dove non c'è quello vero
if [ ! -e /usr/sbin/pct ] && [ ! -e /usr/bin/pvesh ]; then
cat > /usr/local/bin/pvesh <<'F'
#!/bin/sh
s=$(cat /tmp/finto-pve 2>/dev/null || echo running); n=$(hostname -s)
echo "[{\"type\":\"node\",\"node\":\"$n\",\"status\":\"online\",\"cpu\":0.1,\"mem\":8000000000,\"maxmem\":32000000000},{\"type\":\"lxc\",\"vmid\":143,\"name\":\"cockpit\",\"node\":\"$n\",\"status\":\"$s\",\"cpu\":0.02,\"maxcpu\":2,\"mem\":300000000,\"maxmem\":2000000000,\"disk\":3000000000,\"maxdisk\":8000000000,\"uptime\":90000},{\"type\":\"qemu\",\"vmid\":100,\"name\":\"altrove\",\"node\":\"altro\",\"status\":\"running\"}]"
F
cat > /usr/local/bin/pct <<'F'
#!/bin/sh
case "$1 $2" in "start 143") echo running >/tmp/finto-pve;; "shutdown 143") echo stopped >/tmp/finto-pve;; "enter 143") exec env PS1='root@cockpit:~# ' sh;; *) echo "CT $2 non esiste" >&2; exit 2;; esac
F
printf '#!/bin/sh\necho "pve-manager/9.1.4/abc (running kernel: 6.17)"\n' > /usr/local/bin/pveversion
chmod 755 /usr/local/bin/{pvesh,pct,pveversion}; rm -f /tmp/finto-pve
[ -d /etc/sudoers.d ] && echo 'prova ALL=(root) NOPASSWD: /usr/local/bin/pvesh, /usr/local/bin/pct' > /etc/sudoers.d/sum-prova && chmod 440 /etc/sudoers.d/sum-prova
fi
echo pronto
