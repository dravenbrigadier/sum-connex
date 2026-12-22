#!/bin/bash
# Avvia i server del collaudo (Ubuntu, come root): openssh-server, telnetd, socat, putty-tools.
# Uso: SUM_TEST=/tmp/sum-test tests/server.sh && SUM_TEST=/tmp/sum-test cargo test
set -e
T=${SUM_TEST:-/tmp/sum-test}; pkill -f "$T" 2>/dev/null || true; rm -rf "$T"; mkdir -p "$T/chiavi" /run/sshd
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
sleep 1; echo pronto
