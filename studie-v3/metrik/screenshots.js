// Bildschirmfotos aller Ansichten der Studie: Karte, jeder Knopf der Kopf- und Tableiste (Menüs, Aufklapplisten), jedes Fenster des Menüs mit jedem weiteren Reiter,
// jedes Detailfenster, das ein Fenster über „dtopen“ öffnet, Schieberegler auf Minimum und Maximum,
// der Schieber (zu, offen, jeder Reiter), die Auswahlkarten. Stufe 12 (alles freigeschaltet), Tipps aus.
// Aufruf: node screenshots.js [d|t|m] [datei]   d = Desktop 1400×900, t = Tablet 820×1180, m = Handy 390×800.
// Schreibt PNGs und manifest.json nach $OUT (Standard ../build/shots/<gerät>); screenshots_webp.py macht WebP daraus.
// Jeder Eintrag des Manifests nennt seinen Klickpfad (steps), damit Tests dieselbe Ansicht erreichen,
// und einen Hash über DOM (ohne Canvas) und CSS; screenshots_webp.py ersetzt ein Bild nur, wenn er sich ändert.
const {chromium}=require('playwright');const path=require('path');const fs=require('fs');
const dev=process.argv[2]||'d',file=path.resolve(process.argv[3]||path.join(__dirname,'../build/full_t.html'));
const VP={d:{width:1400,height:900},m:{width:390,height:800},t:{width:820,height:1180}}[dev];
const OUT=path.resolve(process.env.OUT||path.join(__dirname,'../build/shots',dev));fs.mkdirSync(OUT,{recursive:true});
const slug=s=>s.toLowerCase().replace(/ä/g,'ae').replace(/ö/g,'oe').replace(/ü/g,'ue').replace(/ß/g,'ss').replace(/[^a-z0-9]+/g,'-').replace(/^-|-$/g,'').slice(0,60);
(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:VP,hasTouch:dev!=='d',isMobile:dev!=='d',reducedMotion:'reduce'});const errs=[];p.on('pageerror',e=>errs.push(e.message));
 // Gefälschte Uhr (Timer und Animationsbilder laufen nur über runFor) und fester Zufall, damit ein neuer Lauf nur dort andere Bilder ergibt, wo sich die Studie geändert hat.
 await p.clock.install({time:new Date('2026-12-09T12:00:00Z')});await p.addInitScript(()=>{let x=20261209;Math.random=()=>{x=(x*1664525+1013904223)>>>0;return x/4294967296}});
 const M=[];let n=0;
 const shot=async(title,steps)=>{await p.mouse.move(0,0);await p.clock.runFor(350);n++;const f=String(n).padStart(3,'0')+'-'+slug(title)+'.png';await p.screenshot({path:path.join(OUT,f)});const hash=await p.evaluate(async()=>{const t=document.documentElement.outerHTML.replace(/<canvas[^>]*>/g,'')+[...document.styleSheets].map(x=>{try{return [...x.cssRules].map(r=>r.cssText).join('')}catch(e){return ''}}).join('');const h=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(t));return [...new Uint8Array(h)].map(b=>b.toString(16).padStart(2,'0')).join('').slice(0,16)});M.push({n,title,file:f.replace(/\.png$/,'.webp'),hash,steps})};
 const reset=async()=>{await p.evaluate(()=>{document.querySelectorAll('#wins > * [data-wx],#wins > * [aria-label="Schließen"]').forEach(b=>b.click());document.querySelectorAll('dialog[open]').forEach(d=>d.close());const m=document.getElementById('menu-d');if(m&&!m.hidden&&document.getElementById('menu-b').getAttribute('aria-expanded')==='true')document.getElementById('menu-b').click()});await p.clock.runFor(250)};
 // Vor jedem Fenster wird neu geladen: Vollbildseiten wie der Herold und Zustandsänderungen bleiben sonst stehen.
 const load=async()=>{await p.goto('file://'+file);await p.clock.runFor(1200);await p.evaluate(()=>window.__d.setStage(12,true));await p.clock.runFor(1200);await p.evaluate(()=>{document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()});document.querySelectorAll('#toasts .toast').forEach(e=>e.remove())});await p.clock.runFor(300);/* Die Meldung „Tipps sind aus“ verdeckte sonst jede Aufnahme. */await reset()};
 await load();
 const base=[{do:'stage',a:12},{do:'tipsOff'}];
 await shot('Karte',base);
 // Jeder sichtbare Knopf der Kopfleiste und der Tableiste (Handy): Menüs, Aufklapplisten, Ansichten.
 const bar=await p.evaluate(()=>[...document.querySelectorAll('header button,#top button,#tabbar button')].filter(e=>e.getBoundingClientRect().width>0).map((e,i)=>[i,(e.getAttribute('aria-label')||e.innerText||'').trim().split('\n')[0]]));
 for(const [i,lab] of bar){await load();await p.evaluate(i=>[...document.querySelectorAll('header button,#top button,#tabbar button')].filter(e=>e.getBoundingClientRect().width>0)[i].click(),i);await p.clock.runFor(500);await shot('Leiste '+lab,[...base,{do:'barButton',i,label:lab}])}
 const wins=await p.evaluate(()=>window.__d.MENU.map(m=>[m[0],m[2]]).filter(m=>window.__d.WT[m[0]]));const seenDt=new Set();const dts=[];
 const ranges=async(title,steps)=>{const R=await p.evaluate(()=>[...document.querySelectorAll('#wins > *:last-child input[type=range]')].map((e,i)=>({i,min:e.min||'0',max:e.max||'100',lab:e.getAttribute('aria-label')||('Regler '+(i+1))})));
  for(const r of R)for(const [lab,v] of [['Minimum',r.min],['Maximum',r.max]]){await p.evaluate(([i,v])=>{const e=document.querySelectorAll('#wins > *:last-child input[type=range]')[i];e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))},[r.i,v]);await p.clock.runFor(300);await shot(title+' - '+r.lab+' '+lab,[...steps,{do:'range',i:r.i,v}])}};
 const collect=async()=>{for(const a of await p.evaluate(()=>[...document.querySelectorAll('#wins > *:last-child [data-n="dtopen"]')].map(e=>e.dataset.a)))if(!seenDt.has(a)){seenDt.add(a);dts.push(a)}};
 for(const [id,title] of wins){await load();await p.evaluate(id=>window.__d.openWin(id,{}),id);await p.clock.runFor(500);const st=[...base,{do:'openWin',a:id}];
  const tabs=await p.evaluate(()=>[...document.querySelectorAll('#wins > *:last-child [data-wtab]')].filter(t=>t.getAttribute('aria-current')!=='true'&&t.getAttribute('aria-pressed')!=='true'&&t.getAttribute('aria-selected')!=='true').map(t=>[t.dataset.wtab,t.innerText.trim().split('\n')[0]||t.dataset.wtab]));
  await shot('Fenster '+title,st);await collect();await ranges('Fenster '+title,st);
  for(const [t,tl] of tabs){await p.evaluate(t=>{const e=document.querySelector('#wins > *:last-child [data-wtab="'+t+'"]');e&&e.click()},t);await p.clock.runFor(400);const s2=[...st,{do:'tab',a:t}];await shot('Fenster '+title+' - '+tl,s2);await collect();await ranges('Fenster '+title+' - '+tl,s2)}}
 for(const a of dts){await load();const ok=await p.evaluate(a=>{try{window.__d.NACT.dtopen(a);return true}catch(e){return String(e)}},a);await p.clock.runFor(500);if(ok!==true)continue;
  const t=await p.evaluate(()=>{const h=document.querySelector('#wins > *:last-child .ph h2');return h?h.innerText.trim():''});await shot('Detail '+(t||a),[...base,{do:'dtopen',a}])}
 await load();await shot('Schieber zu',base);await p.evaluate(()=>{const e=document.querySelector('#lage .lline .lmain');e&&e.click()});await p.clock.runFor(500);await shot('Schieber offen',[...base,{do:'click',sel:'#lage .lline .lmain'}]);
 for(const t of await p.evaluate(()=>[...document.querySelectorAll('#lage [data-ltab]')].map(e=>[e.dataset.ltab,e.innerText.trim().split('\n')[0]]))){await p.evaluate(t=>document.querySelector('#lage [data-ltab="'+t+'"]').click(),t[0]);await p.clock.runFor(400);await shot('Schieber - '+t[1],[...base,{do:'click',sel:'#lage .lline .lmain'},{do:'click',sel:'#lage [data-ltab="'+t[0]+'"]'}])}
 await p.evaluate(()=>{const e=document.querySelector('#lage .lline .lmain');e&&e.click()});await p.clock.runFor(300);
 await p.evaluate(()=>window.__d.NACT.efsel&&window.__d.NACT.efsel('1:39'));await p.clock.runFor(600);await shot('Auswahl Einfluss',[...base,{do:'nact',f:'efsel',a:'1:39'}]);
 // Bauansicht (Oberfläche einer Welt) allein und mit offenem Fenster der Welt: hier liegen Leisten der Ansicht über der Karte (D31).
 {const sf=[...base,{do:'surf',a:'aur'}];await load();await p.evaluate(a=>{const b=document.createElement('button');b.dataset.showsurf=a;document.body.appendChild(b);b.click();b.remove()},'aur');await p.clock.runFor(2500);await shot('Bauansicht Aurelia',sf);
  await p.evaluate(()=>window.__d.openWin('world',{id:'aur'}));await p.clock.runFor(500);await shot('Bauansicht Fenster Aurelia',[...sf,{do:'openWin',a:'world',d:{id:'aur'}}]);
  await p.evaluate(()=>window.__d.openWin('cmd',{}));await p.clock.runFor(500);await shot('Bauansicht Kommandozentrale',[...sf,{do:'openWin',a:'world',d:{id:'aur'}},{do:'openWin',a:'cmd'}])}
 fs.writeFileSync(path.join(OUT,'manifest.json'),JSON.stringify({device:dev,viewport:VP,stage:12,reducedMotion:true,count:M.length,errors:errs.slice(0,20),shots:M},null,1));
 console.log(dev,M.length,'Bilder,',dts.length,'Detailfenster, Fehler',errs.length);await b.close()})();
