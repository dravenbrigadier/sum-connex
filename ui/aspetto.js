// Aspetto rétro: tipo di monitor, suoni sintetizzati, schermo curvo.
const Sfx=(()=>{let ac=null,on=store.get('snd',false);
 const ctx=()=>{if(!on)return null;try{ac??=new AudioContext();if(ac.state==='suspended')ac.resume();return ac}catch{return null}};
 const tone=(f,t0,len,vol,type='sine',to)=>{const a=ctx();if(!a)return;const o=a.createOscillator(),g=a.createGain(),t=a.currentTime+t0;o.type=type;o.frequency.setValueAtTime(f,t);if(to)o.frequency.exponentialRampToValueAtTime(to,t+len);g.gain.setValueAtTime(vol,t);g.gain.exponentialRampToValueAtTime(.0001,t+len);o.connect(g).connect(a.destination);o.start(t);o.stop(t+len)};
 const noise=(t0,len,vol,freq)=>{const a=ctx();if(!a)return;const n=Math.ceil(a.sampleRate*len),b=a.createBuffer(1,n,a.sampleRate),d=b.getChannelData(0);for(let i=0;i<n;i++)d[i]=(Math.random()*2-1)*(1-i/n)**2;const s=a.createBufferSource(),f=a.createBiquadFilter(),g=a.createGain();s.buffer=b;f.type='bandpass';f.frequency.value=freq;f.Q.value=1.2;g.gain.value=vol;s.connect(f).connect(g).connect(a.destination);s.start(a.currentTime+t0)};
 return{get on(){return on},set:v=>{on=v;store.set('snd',v);if(v){noise(0,.05,.5,1400);tone(90,0,.25,.12,'sine',50)}},
  key:()=>{noise(0,.022,.22,2100+Math.random()*700)},switch:()=>{noise(0,.05,.45,1100);noise(.05,.03,.25,2400)},
  link:()=>{tone(2100,0,.13,.03);tone(1300,.14,.09,.03);tone(1700,.24,.07,.025,'square');noise(.32,.22,.09,1800);tone(1200,.55,.12,.03)},
  alarm:()=>{for(let i=0;i<3;i++){tone(880,i*.3,.13,.07,'square');tone(660,i*.3+.14,.13,.07,'square')}}}})();

const Look=(()=>{
 const skin=v=>{document.body.dataset.skin=v;store.set('skin',v);setCase();Term.retheme();$$('svg[data-n]').forEach(s=>s.outerHTML=icon(s.dataset.n))};
 const SKINS={vetro:'Vetro',classico:'Classico',amiga:'Amiga',mac:'Mac anni 90'};
 $('#skin').onclick=()=>{const k=Object.keys(SKINS);skin(k[(k.indexOf(document.body.dataset.skin)+1)%k.length]);status('Aspetto: '+SKINS[document.body.dataset.skin])};
 const ALL=['casa','grafite','compatto','ufficio','avorio','nero','legno','arancio'],NAMES={casa:'Casa 1985',grafite:'Platino 1999',compatto:'Compatto 1984',ufficio:'Ufficio 1981',avorio:'Avorio',nero:'Nero da laboratorio',legno:'Legno anni 70',arancio:'Arancio pop'};
 // Alcuni monitor esistono solo con il loro aspetto, che ricorda la scelta a parte
 const ONLY={casa:'amiga',grafite:'mac',compatto:'mac'},KEY={mac:'monMac9',amiga:'monAmiga'},sk=()=>document.body.dataset.skin,mk=()=>KEY[sk()]||'mon',cases=()=>ALL.filter(k=>!ONLY[k]||ONLY[k]===sk());let c;
 const setCase=()=>{c=store.get(mk(),cases()[0]);if(!cases().includes(c))c=cases()[0];document.body.dataset.case=c};setCase();
 const mon=v=>{store.set(mk(),v);setCase();Term.retheme()};
 // Le manopole girano con il valore
 $$('.knob input').forEach(e=>{const f=()=>e.parentElement.style.setProperty('--v',(e.value-e.min)/(e.max-e.min));e.addEventListener('input',f);setTimeout(f)});
 $('#case').onclick=()=>{{const k=cases();mon(k[(k.indexOf(c)+1)%k.length])}Sfx.switch();status('Monitor: '+NAMES[c])};
 // Schermo curvo: una mappa di spostamento, ricalcolata quando cambia la misura
 let on=store.get('curve',false),t=null;const scr=()=>$('#screens');
 function build(){const E=$$('.scr'),set=v=>E.forEach(e=>e.style.filter=v),e=scr(),w=e.clientWidth,h=e.clientHeight;if(!on||!w||!h){set('');return}
  const n=128,cv=document.createElement('canvas');cv.width=cv.height=n;const x=cv.getContext('2d'),im=x.createImageData(n,n),K=Math.min(w,h)*.05;
  for(let j=0;j<n;j++)for(let i=0;i<n;i++){const u=i/(n-1)*2-1,v=j/(n-1)*2-1,p=(j*n+i)*4;im.data[p]=128+u*v*v*127;im.data[p+1]=128+v*u*u*127;im.data[p+2]=128;im.data[p+3]=255}
  x.putImageData(im,0,0);let s=$('#curvo');if(!s){s=document.createElementNS('http://www.w3.org/2000/svg','svg');s.id='curvo';s.setAttribute('width',0);s.setAttribute('height',0);s.style.position='absolute';document.body.append(s)}
  s.innerHTML=`<filter id="tubo" x="0" y="0" width="${w}" height="${h}" filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB"><feImage href="${cv.toDataURL()}" x="0" y="0" width="${w}" height="${h}" preserveAspectRatio="none" result="m"/><feDisplacementMap in="SourceGraphic" in2="m" scale="${(K*2).toFixed(1)}" xChannelSelector="R" yChannelSelector="G"/></filter>`;
  set('url(#tubo)')}
 new ResizeObserver(()=>{clearTimeout(t);t=setTimeout(build,120)}).observe(scr());
 return{skin,skins:SKINS,mon,get case(){return c},get cases(){return Object.fromEntries(cases().map(k=>[k,NAMES[k]]))},rebuild:build,curve:v=>{on=v;store.set('curve',v);build()}}})();
