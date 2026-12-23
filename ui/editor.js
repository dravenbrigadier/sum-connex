// Modifica diretta di un file, locale o remoto.
const Editor=(()=>{
 async function open(a,done){const el=$('#ed');if(el.open)return;let path,doc;status('Apertura di '+a.name+'...');
  try{[path,doc]=await Api.call('edit_open',{device:a.device,dir:a.dir,name:a.name})}catch(e){fail(e);return say(a.name,String(e))}
  let msg='',mt=0,base=doc.text,sha=doc.sha,saved=false,busy=false;status(a.name+' aperto');
  el.innerHTML=`<div class="win dlgw edw"><header class="title"><h2></h2></header><div class="path"><span></span></div><div class="edt"><pre aria-hidden="true"></pre><textarea spellcheck="false" wrap="off" aria-label="Testo del file"></textarea></div><div class="edf"><span></span><button data-e="s">Salva (Ctrl+S)</button><button data-e="r">Rileggi</button><button data-e="c">Chiudi</button></div></div>`;
  const q=s=>el.querySelector(s),T=q('textarea'),G=q('pre'),info=q('.edf span');q('h2').textContent=a.name;q('.path span').textContent=`${a.where}: ${path}`;
  const dirty=()=>T.value!==base,paint=()=>{const n=T.value.split('\n').length;if(G.dataset.n!=n){G.dataset.n=n;G.textContent=Array.from({length:n},(_,i)=>i+1).join('\n')}G.scrollTop=T.scrollTop;const u=T.value.slice(0,T.selectionStart).split('\n');info.textContent=!dirty()&&Date.now()<mt?msg:`Riga ${u.length}, colonna ${u.at(-1).length+1}${doc.crlf?', fine riga Windows':''}${dirty()?', modificato':''}`;q('h2').textContent=(dirty()?'* ':'')+a.name};
  const set=()=>{T.value=base;paint()};
  async function save(force){if(busy)return;if(!dirty()&&!force){info.textContent='Nessuna modifica da salvare';return}busy=true;info.textContent='Salvataggio...';const t=T.value;
   try{sha=await Api.call('edit_save',{device:a.device,path,text:t,crlf:doc.crlf,bom:doc.bom,sha:force?null:sha});base=t;saved=true;paint();msg='Salvato. La versione di prima è tra le copie.';mt=Date.now()+4000;paint();status(a.name+' salvato')}
   catch(e){busy=false;if(String(e)==='CAMBIATO'){if(await sure('Il file è cambiato',`Mentre lo modificavi, ${a.name} è stato cambiato da qualcun altro.\nSovrascriverlo con il tuo testo? L'altra versione viene conservata tra le copie.`,'Sovrascrivi','Torna al testo'))return save(true);return paint()}paint();await say('Salvataggio non riuscito',String(e))}busy=false}
  async function reload(){if(dirty()&&!await sure('Rileggi','Le modifiche non salvate andranno perse.','Rileggi'))return;try{[path,doc]=await Api.call('edit_open',{device:a.device,dir:a.dir,name:a.name});base=doc.text;sha=doc.sha;set()}catch(e){say(a.name,String(e))}}
  async function close(){if(dirty()&&!await sure('Chiudi',`Chiudere ${a.name} senza salvare le modifiche?`,'Chiudi senza salvare','Torna al testo'))return;el.close();el.innerHTML='';if(saved)done?.()}
  T.oninput=paint;T.onscroll=()=>G.scrollTop=T.scrollTop;T.onclick=T.onkeyup=paint;
  T.onkeydown=e=>{if(e.key==='Tab'&&!e.shiftKey){e.preventDefault();document.execCommand('insertText',false,'\t')}};
  el.onkeydown=e=>{if(e.ctrlKey&&e.key.toLowerCase()==='s'){e.preventDefault();save()}e.stopPropagation()};
  el.oncancel=e=>{e.preventDefault();close()};
  q('[data-e=s]').onclick=()=>save();q('[data-e=r]').onclick=reload;q('[data-e=c]').onclick=close;
  el.showModal();set();T.setSelectionRange(0,0);T.focus()}
 return{open}})();
