// Copie delle configurazioni: percorsi, versioni, confronto, ripristino.
const Copie=(()=>{
 // Confronto per righe (Myers), con un limite per i file enormi
 function diff(a,b){a=a.split('\n');b=b.split('\n');let s=0;while(s<a.length&&s<b.length&&a[s]===b[s])s++;let ea=a.length,eb=b.length;while(ea>s&&eb>s&&a[ea-1]===b[eb-1]){ea--;eb--}
  const A=a.slice(s,ea),B=b.slice(s,eb),N=A.length,M=B.length,out=[];
  if(N*M>4e6)return[...A.map((t,i)=>['-',t,s+i+1]),...B.map((t,i)=>['+',t,s+i+1])];
  const L=Array.from({length:N+1},()=>new Uint32Array(M+1));for(let i=N-1;i>=0;i--)for(let j=M-1;j>=0;j--)L[i][j]=A[i]===B[j]?L[i+1][j+1]+1:Math.max(L[i+1][j],L[i][j+1]);
  let i=0,j=0;while(i<N||j<M){if(i<N&&j<M&&A[i]===B[j]){out.push([' ',B[j],s+j+1]);i++;j++}else if(j>=M||(i<N&&L[i+1][j]>=L[i][j+1])){out.push(['-',A[i],s+i+1]);i++}else{out.push(['+',B[j],s+j+1]);j++}}
  const ctx=(l,o)=>l.map((t,k)=>[' ',t,o+k+1]);return[...ctx(a.slice(Math.max(0,s-2),s),Math.max(0,s-2)),...out,...ctx(b.slice(eb,eb+2),eb)]}
 const why={copia:'copia',modifica:'prima di una modifica'};
 async function open(d){
  const items=await Api.call('copies_list',{id:d.id}).catch(e=>{fail(e);return[]});
  const r=await Dlg.open({title:'Copie di '+(d.name||d.host),w:760,html:`<div class="f"><label for="b-p">Da copiare</label><textarea id="b-p" name="paths" class="mono" spellcheck="false" placeholder="/etc/fstab&#10;/home/pi/.config&#10;!crontab -l">${esc((d.backup||[]).join('\n'))}</textarea><label for="b-d">Quando</label><select id="b-d" name="days">${[[0,'Solo a mano'],[1,'Ogni giorno'],[7,'Ogni settimana'],[30,'Ogni mese']].map(([v,t])=>`<option value="${v}" ${v===d.backup_days?'selected':''}>${t}</option>`).join('')}</select></div>
   <p>Un file o una cartella per riga (di una cartella si copiano i file diretti). Una riga che inizia con <b>!</b> è un comando di cui si salva la risposta. Le copie restano su questo computer, non cifrate: possono contenere password.${d.proto==='smb'?' Con SMB funzionano a mano, non in automatico.':''}</p>
   <div class="vers">${items.length?items.map((it,i)=>`<details ${items.length<3?'open':''}><summary><b>${esc(it.path)}</b> ${it.versions.length} ${it.versions.length===1?'versione':'versioni'}</summary>${it.versions.map((v,j)=>`<div class="vr"><span>${date(v.time)}</span><span>${bytes(v.size)}, ${why[v.why]||esc(v.why)}</span><button type="button" data-see="${i},${j}">Vedi</button><button type="button" data-cmp="${i},${j}" ${j?'':'disabled'}>Cosa è cambiato</button><button type="button" data-res="${i},${j}" ${it.path.startsWith('!')?'disabled':''}>Ripristina</button></div>`).reverse().join('')}</details>`).join(''):'<p>Nessuna copia finora.</p>'}</div>`,
   buttons:[['run','Salva e copia ora'],['ok','Salva'],['','Chiudi']],
   init:f=>{f.onclick=async e=>{const b=e.target.closest('[data-see],[data-cmp],[data-res]');if(!b)return;const k=b.dataset.see?'see':b.dataset.cmp?'cmp':'res',[i,j]=b.dataset[k].split(',').map(Number),it=items[i],v=it.versions[j],rd=x=>Api.call('copies_read',{id:d.id,path:it.path,sha:x.sha});
     try{if(k==='see'){const t=await rd(v);await Dlg.over(it.path,`<pre tabindex="0">${esc(t.text)}</pre>`)}
      else if(k==='cmp'){const[o,n]=await Promise.all([rd(it.versions[j-1]),rd(v)]),L=diff(o.text,n.text);await Dlg.over('Cosa è cambiato in '+it.path,`<p>Rispetto al ${date(it.versions[j-1].time)}</p><pre tabindex="0" class="diff">${L.map(([s,t,n])=>`<span class="${s==='+'?'pi':s==='-'?'me':''}">${String(n).padStart(5)} ${s} ${esc(t)}</span>`).join('\n')}</pre>`)}
      else if(await Dlg.over('Ripristina',`<p>Rimettere ${esc(it.path)} com'era il ${date(v.time)}?\nLa versione attuale viene prima conservata tra le copie.</p>`,'Ripristina')){await Api.call('copies_restore',{device:d,path:it.path,sha:v.sha});status(it.path+' ripristinato');Dlg.close()}}
     catch(x){await Dlg.over('Copie',`<p>${esc(x)}</p>`)}}},
   check:async(v,x)=>{const n={...d,backup:x.paths.split('\n').map(p=>p.trim()).filter(Boolean),backup_days:+x.days};if(v==='run'&&!n.backup.length)return'Scrivi almeno un percorso.';try{devices=await Api.call('book_put',{device:n});d=n}catch(e){return String(e)}}});
  if(r?.v==='run'){status('Copia in corso...');try{const[n,seen,bad]=await Api.call('copies_run',{device:d});status(`${seen} file controllati, ${n} cambiati`);if(bad.length)await say('Copia incompleta',bad.join('\n'))}catch(e){fail(e);return say('Copia non riuscita',String(e))}open(d)}}
 const due=()=>Api.call('copies_due').then(l=>{for(const[n,t]of l||[])status(`${n}: ${t}`)},()=>{});
 return{open,diff,start:()=>{setTimeout(due,20000);setInterval(due,36e5)}}})();
