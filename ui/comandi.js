// Comandi pronti per ogni apparecchio.
const Cmds=(()=>{
 const LINUX=[{name:'Spazio su disco',text:'df -h',confirm:false},{name:'Memoria',text:'free -h',confirm:false},{name:'Ultimi errori',text:'journalctl -p err -n 40 --no-pager',confirm:false},{name:'Aggiorna',text:'sudo apt update && sudo apt upgrade',confirm:true},{name:'Riavvia',text:'sudo reboot',confirm:true}];
 const row=c=>`<div class="cr"><input name="n" value="${esc(c.name)}" placeholder="Nome del pulsante" aria-label="Nome"><input name="t" value="${esc(c.text)}" placeholder="comando" aria-label="Comando" spellcheck="false" class="mono"><label class="chk"><input type="checkbox" name="k" ${c.confirm?'checked':''}>Chiedi</label><button type="button" data-rm aria-label="Togli">x</button></div>`;
 async function edit(d){let out=null;
  const r=await Dlg.open({title:'Comandi per '+(d.name||d.host),w:760,html:`<p>Ogni comando diventa un pulsante. Con <b>Chiedi</b> serve una conferma prima di eseguirlo.</p><div id="crs">${(d.commands?.length?d.commands:[{name:'',text:'',confirm:false}]).map(row).join('')}</div><div class="row2"><button type="button" id="c-add">Aggiungi riga</button><button type="button" id="c-lin">Aggiungi i consueti per Linux</button></div>`,buttons:[['ok','Salva'],['','Annulla']],
   init:f=>{const box=f.querySelector('#crs');box.onclick=e=>{if(e.target.matches('[data-rm]'))e.target.closest('.cr').remove()};f.querySelector('#c-add').onclick=()=>{box.insertAdjacentHTML('beforeend',row({name:'',text:'',confirm:false}));box.lastElementChild.querySelector('input').focus()};
    f.querySelector('#c-lin').onclick=()=>{const have=[...box.querySelectorAll('[name=t]')].map(e=>e.value);box.querySelectorAll('.cr').forEach(x=>{if(!x.querySelector('[name=t]').value)x.remove()});box.insertAdjacentHTML('beforeend',LINUX.filter(c=>!have.includes(c.text)).map(row).join(''))}},
   check:async()=>{out=[...$('#crs').children].map(x=>({name:x.querySelector('[name=n]').value.trim(),text:x.querySelector('[name=t]').value.trim(),confirm:x.querySelector('[name=k]').checked})).filter(c=>c.text).map(c=>({...c,name:c.name||c.text}));
    try{devices=await Api.call('book_put',{device:{...d,commands:out}})}catch(e){return String(e)}}});
  if(r){Rete.draw();Dock.session();status('Comandi salvati')}}
 const run=async(d,c)=>{if(c.confirm&&!await sure(c.name,`Eseguire su ${d.name||d.host}?\n\n${c.text}`,'Esegui'))return;Sfx.switch();Term.run(d,c.text)};
 return{edit,run}})();
