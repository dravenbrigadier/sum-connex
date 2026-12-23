// Wake on LAN: invia l'accensione e aspetta che l'apparecchio risponda.
const Wol=(()=>{
 const B=new Set();const redraw=()=>{Rete.card();Quadro.draw()};
 async function wake(d,then){const n=d.name||d.host;if(B.has(d.id))return;B.add(d.id);redraw();
  try{if(await Api.call('alive',{device:d})!==null){status(n+' è già acceso');B.delete(d.id);redraw();return then?.()}
   const warn=await Api.call('wake',{device:d});Sfx.switch();status(warn||`Accensione inviata a ${n}, attendo che risponda...`);
   // Un NAS può impiegare diversi minuti; il pacchetto si ripete perché può perdersi
   const end=Date.now()+3e5;let k=0,half=0;
   while(Date.now()<end){await new Promise(r=>setTimeout(r,3000));if(!dev(d.id))return;const r=await Api.call('alive',{device:d});if(r===false&&!half){half=Date.now();status(n+' si sta avviando...')}
    // Risponde ma il servizio non è ancora pronto: aspetta ancora un minuto e mezzo
    if(r||(r===false&&Date.now()-half>9e4)){status(r?n+' è acceso':n+' è acceso, ma il servizio non risponde ancora');Sfx.link();Quadro.refresh();return then?.()}if(++k%10===0)await Api.call('wake',{device:d}).catch(()=>{})}
   say(n+' non risponde',`L'accensione è stata inviata più volte, ma dopo 5 minuti non risponde ancora.\n\nControlla che:\n1. il Wake on LAN sia attivo nelle impostazioni dell'apparecchio (nel BIOS, per un PC);\n2. sia collegato con il cavo, non in Wi-Fi;\n3. l'indirizzo MAC sia quello della porta di rete giusta.`)}
  catch(e){fail(e);say('Accensione di '+n,String(e))}
  finally{B.delete(d.id);redraw()}}
 return{wake,busy:id=>B.has(id)}})();
