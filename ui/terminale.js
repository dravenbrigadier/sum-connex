// Terminale: una sessione per etichetta, tutte nello stesso monitor.
const Term=(()=>{
 const PH={carta:['#000','255,255,255'],verde:['#4dff88','77,255,136'],ambra:['#ffb52e','255,170,40'],bianco:['#e6f0ff','205,222,255'],colore:['#d8e2dc','120,200,190']};
 const S=new Map();let cur=null,n=0,fontReady=Promise.all(['24px VT323','24px F3270','28px MDA','28px VT220','28px CGA','28px EGA','28px VGA','400 24px Nitido','700 24px Nitido'].flatMap(f=>[document.fonts.load(f),document.fonts.load(f,'─')])).catch(()=>{});
 // [famiglia, scala per avere la stessa altezza, spessore del grassetto]
 // Per i caratteri originali il quarto valore è il numero di righe di punti: la misura scatta
 // su passi interi, così ogni punto cade sui pixel dello schermo come sul fascio di allora
 const CAR={'IBM 5151 (1981)':['MDA',1,'400',14],'DEC VT220 (1983)':['VT220',1,'400',10],'IBM CGA (1981)':['CGA',1,'400',8],'IBM EGA (1984)':['EGA',1,'400',14],'IBM VGA (1987)':['VGA',1,'400',16],'IBM 3270':['F3270',.92,'400'],'Pixel':['VT323',1,'400'],'Nitido':['Nitido',.77,'700']};let car=CAR[store.get('car')]?store.get('car'):'IBM 5151 (1981)';
 const look=()=>{const[f,k,b,rows]=CAR[car],q=devicePixelRatio||1;let px=Math.round(size*k*2)/2,pitch=4;
  if(rows){const st=rows>12?.5:1,n=Math.max(1,Math.round(size*1.12*q/rows/st)*st);px=rows*n/q;pitch=n/q}
  // Le righe scure del monitor cadono tra una riga di punti e l'altra
  const r=document.documentElement.style;r.setProperty('--pitch',(rows&&pitch>=2?pitch:4)+'px');
  return{fontFamily:f+', monospace',fontSize:px,fontWeight:'400',fontWeightBold:b}};
 let deflt=store.get('ph','verde'),size=store.get('size',innerWidth<900?18:24);
 const led=(id,ms=90)=>{const e=$(id);e.classList.add('on');clearTimeout(e.t);e.t=setTimeout(()=>e.classList.remove('on'),ms)};
 // Il monitor compatto nasce a inchiostro nero su carta bianca, e ricorda la sua scelta a parte
 const comp=()=>document.body.dataset.case==='compatto';
 const ph=()=>comp()?store.get('phMac','carta'):S.get(cur)?.ph||(deflt==='carta'?'verde':deflt);
 function theme(){const p=ph(),[c,g]=PH[p]||PH.verde,r=document.documentElement.style;r.setProperty('--ph',c);r.setProperty('--glow',g);$$('[data-ph]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.ph===p));
  document.body.dataset.ph=p;const W=p==='carta',s=S.get(cur);if(!s)return;const t={background:W?'#ffffff00':'#00000000',foreground:c,cursor:c,cursorAccent:W?'#fff':'#000',selectionBackground:W?'#0003':`rgba(${g},.35)`};
  // A fosfori un solo colore: i 256 colori diventano sfumature dello stesso
  if(p!=='colore'){const dim=W?'#666':`rgb(${g.split(',').map(x=>Math.round(x*.55))})`;for(const k of['red','green','yellow','blue','magenta','cyan','white','brightRed','brightGreen','brightYellow','brightBlue','brightMagenta','brightCyan','brightWhite'])t[k]=c;t.black=W?'#fff':'#000';t.brightBlack=dim;
   t.extendedAnsi=Array.from({length:240},(_,i)=>{const v=i<216?[Math.floor(i/36),Math.floor(i/6)%6,i%6].reduce((a,x,j)=>a+x/5*[.3,.55,.15][j],0):(i-216)/23;return W?`rgb(${Array(3).fill(Math.round(255*(1-v)*.45))})`:`rgb(${g.split(',').map(x=>Math.round(x*(.45+.55*v)))})`})}
  s.t.options.theme=t;s.t.options.minimumContrastRatio=p==='colore'?1:7}
 function tapes(){$('#tapes').innerHTML=[...S].map(([i,s])=>`<span><button role="tab" data-t="${i}" aria-selected="${i===cur}">${esc(s.d.name||s.d.host)}</button><button class="x" data-x="${i}" aria-label="Chiudi ${esc(s.d.name||s.d.host)}" title="Chiudi">x</button></span>`).join('');
  $$('[data-t]').forEach(b=>b.onclick=()=>show(+b.dataset.t));$$('[data-x]').forEach(b=>b.onclick=()=>close(+b.dataset.x));$('#noterm').hidden=S.size>0;$('#noterm').style.display=S.size?'none':''}
 function show(i){cur=i;for(const[k,s]of S)s.el.classList.toggle('on',k===i);theme();tapes();const s=S.get(i);if(!s){$('#l-on').classList.remove('on');status('Nessuna sessione aperta','');Dock.session();return}
  $('#l-on').classList.toggle('on',s.state==='open');status(s.text,s.d.name||s.d.host);if(document.body.dataset.view==='terminale'){s.fit.fit();s.t.focus()}Dock.session()}
 const send=(i,x)=>{const s=S.get(i);if(s?.state==='open')Api.call('term_write',{sid:i,data:x.replace(/\r?\n/g,'\r')}).catch(fail)};
 async function open(d,after){await fontReady;const i=++n,el=document.createElement('div');$('#screens').append(el);
  const t=new Terminal({...look(),cursorBlink:!matchMedia('(prefers-reduced-motion:reduce)').matches,allowTransparency:true,scrollback:10000}),fit=new FitAddon.FitAddon();
  const s={after,cwd:'',d,t,fit,el,ph:d.phosphor||'',state:'',text:''};S.set(i,s);t.loadAddon(fit);t.open(el);cur=i;App.go('terminale');
  t.onData(k=>{if(s.state==='open'){led('#l-tx');Sfx.key();Api.call('term_write',{sid:i,data:k}).catch(()=>{})}else if(k==='\r'&&s.state!=='wait')connect(i);else if(/^a$/i.test(k)&&s.state!=='wait'&&dev(s.d.id)?.wake){s.t.write('Accensione inviata, attendo che risponda...\r\n');Wol.wake(dev(s.d.id),()=>S.has(i)&&s.state!=='open'&&s.state!=='wait'&&connect(i))}});
  // Molte shell scrivono nel titolo "utente@host: cartella"
  t.onTitleChange(x=>{const m=x.match(/:\s*(~|\/)([^\x00-\x1f]*)$/);if(m){s.cwd=m[1]+m[2];if(i===cur)Dock.cwd()}});
  t.onResize(({cols,rows})=>{if(s.state==='open'||s.state==='wait')Api.call('term_resize',{sid:i,cols,rows})});
  t.attachCustomKeyEventHandler(e=>{if(e.type!=='keydown')return true;const k=e.key.toLowerCase(),sel=t.hasSelection();
   if(e.ctrlKey&&k==='c'&&(e.shiftKey||sel)){if(sel)navigator.clipboard.writeText(t.getSelection()).then(()=>t.clearSelection(),fail);e.preventDefault();return false}
   if(e.ctrlKey&&k==='v')return false;
   if(/^F\d/.test(e.key))e.preventDefault();return true});
  connect(i)}
 function connect(i){const s=S.get(i);s.state='wait';s.text='Collegamento a '+(s.d.host)+'...';s.t.write(`\x1b[2m${s.text}\x1b[0m\r\n`);show(i);Api.call('term_open',{sid:i,device:s.d,cols:s.t.cols,rows:s.t.rows}).catch(e=>onSession({sid:i,state:'error',text:String(e)}))}
 async function close(i){const s=S.get(i);if(!s)return;if(s.state==='open'&&!Api.demo&&!await sure('Chiudi sessione',`Chiudere il collegamento con ${s.d.name||s.d.host}?`,'Chiudi','Resta'))return;
  Api.call('term_close',{sid:i});s.t.dispose();s.el.remove();S.delete(i);show([...S.keys()].pop()??null)}
 // I messaggi del motore non devono poter contenere comandi per il terminale
 const plain=t=>String(t).replace(/[\x00-\x09\x0b-\x1f\x7f-\x9f]/g,'').replace(/\n/g,'\r\n');
 function onSession({sid,state,text}){const s=S.get(sid);if(!s)return;const was=s.state;s.state=state;s.text=text;
  if(state==='open'){s.t.write(`\x1b[2m${plain(text)}\x1b[0m\r\n\r\n`);Sfx.link();if(s.after)setTimeout(()=>{send(sid,s.after);s.after=null},900);Api.call('term_resize',{sid,cols:s.t.cols,rows:s.t.rows})}
  else{s.t.write(`\x1b[0m\x1b[?1049l\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?25h\r\n${was==='open'||state==='closed'?'':''}${plain(text)}\r\n\x1b[2mPremi Invio per ricollegarti${dev(s.d.id)?.wake?', oppure A per accenderlo dalla rete':''}.\x1b[0m\r\n`)}
  if(sid===cur){$('#l-on').classList.toggle('on',state==='open');status(text)}}
 function onOut({sid,b64}){const s=S.get(sid);if(!s)return;const b=Uint8Array.from(atob(b64),c=>c.charCodeAt(0));if(sid===cur)led('#l-rx');s.t.write(b,()=>Api.call('term_ack',{sid,n:b.length}))}
 $$('[data-ph]').forEach(b=>b.onclick=()=>{const s=S.get(cur),p=b.dataset.ph;if(comp())store.set('phMac',p);else if(s){s.ph=p;const d=dev(s.d.id);if(d){d.phosphor=p;Api.call('book_put',{device:d}).catch(fail)}}else{deflt=p;store.set('ph',p)}theme();s?.t.focus()});
 const knob=(id,k,f)=>{const e=$(id),v=store.get(k);if(v!=null)e.value=v;f(e.value);e.oninput=()=>{store.set(k,+e.value);f(e.value)}};
 knob('#lum','lum',v=>document.documentElement.style.setProperty('--lum',v/100));knob('#scan','scan',v=>document.documentElement.style.setProperty('--scan',v/100));
 const restyle=()=>{for(const s of S.values())s.t.options=look();S.get(cur)?.fit.fit()};
 $('#size').value=size;$('#size').oninput=e=>{size=+e.target.value;store.set('size',size);restyle()};
 $('#car').innerHTML=Object.keys(CAR).map(k=>`<option ${k===car?'selected':''}>${k}</option>`).join('');$('#car').onchange=e=>{car=e.target.value;store.set('car',car);restyle();S.get(cur)?.t.focus()};
 new ResizeObserver(()=>{if(document.body.dataset.view==='terminale')S.get(cur)?.fit.fit()}).observe($('#screens'));
 theme();tapes();
 return{open,retheme:()=>{theme();S.get(cur)?.fit.fit()},show:()=>show(cur),current:()=>{const s=S.get(cur);return s?{d:s.d,cwd:s.cwd,open:s.state==='open'}:null},
  // Esegue nella sessione aperta su quell'apparecchio, o ne apre una
  run:(d,x)=>{const e=[...S].find(([i,s])=>s.d.id===d.id&&s.state==='open'&&(i===cur||S.get(cur)?.d.id!==d.id));if(e){App.go('terminale');show(e[0]);send(e[0],x+'\r')}else open(d,x+'\r')},
  // Scrive senza premere Invio: decide l'utente
  put:x=>{send(cur,x);S.get(cur)?.t.focus()},
  text:()=>{const s=S.get(cur);if(!s)return'';if(s.t.hasSelection())return s.t.getSelection();const b=s.t.buffer.active,o=[];for(let y=Math.max(0,b.baseY+b.cursorY-60);y<=b.baseY+b.cursorY;y++){const l=b.getLine(y);if(l)l.isWrapped&&o.length?o[o.length-1]+=l.translateToString(true):o.push(l.translateToString(true))}return o.join('\n')},hasSel:()=>!!S.get(cur)?.t.hasSelection(),refit:()=>S.get(cur)?.fit.fit(),onSession,onOut,onBanner:({sid,text})=>S.get(sid)?.t.write(text.split('\r\n').map(plain).join('\r\n')+'\r\n'),active:()=>[...S.values()].filter(s=>s.state==='open').length};
})();
