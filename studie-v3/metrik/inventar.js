// Bauteil-Inventar der Studie: öffnet jedes Fenster des Menüs, den Schieber und die Kopfleiste und Der Bauteilkatalog zeigt Beispiele und ist ausgenommen.
// sammelt je sichtbarem Bedienelement Klasse, Rolle und berechnete Werte (Farbe, Schrift, Größe, Radius).
// Aufruf: node inventar.js [datei] [aus.json] [m|t]   m = Handy 390×800, t = Tablet 820×1180, sonst Desktop 1400×900.
const {chromium}=require('playwright');const path=require('path');const fs=require('fs');
const file=path.resolve(process.argv[2]||path.join(__dirname,'../build/full_t.html')),out=process.argv[3],dev=process.argv[4]||'d';
const VP={d:{width:1400,height:900},m:{width:390,height:800},t:{width:820,height:1180}}[dev];
(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:VP,hasTouch:dev!=='d',isMobile:dev!=='d'});await p.goto('file://'+file);await p.waitForTimeout(1500);await p.evaluate(()=>window.__d.setStage(12,true));await p.waitForTimeout(1500);
 await p.evaluate(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));
 const grab=(root,view)=>p.evaluate(([root,view])=>{const R=[];const sel='button,a[href],input,select,textarea,[role],[data-n],[data-wtab],[data-ltab],h1,h2,h3,h4,.btn,.chip,.badge,.seg,.meter,.pbar,.card,.row,.kv,.note';
  document.querySelectorAll(root).forEach(r=>r.querySelectorAll(sel).forEach(e=>{const bb=e.getBoundingClientRect();if(bb.width<1||bb.height<1)return;const cs=getComputedStyle(e);if(cs.visibility==='hidden'||cs.display==='none')return;
   R.push({view,tag:e.tagName.toLowerCase(),cls:[...e.classList].sort().join('.'),role:e.getAttribute('role')||'',type:e.getAttribute('type')||'',n:e.dataset.n||'',w:Math.round(bb.width),h:Math.round(bb.height),fs:cs.fontSize,ff:cs.fontFamily.split(',')[0].replace(/["']/g,''),fw:cs.fontWeight,col:cs.color,bg:cs.backgroundColor,bc:cs.borderTopColor,bw:cs.borderTopWidth,rad:cs.borderTopLeftRadius,pad:cs.paddingTop+' '+cs.paddingLeft})}));return R},[root,view]);
 const ALL=[];const wins=await p.evaluate(()=>window.__d.MENU.map(m=>[m[0],m[2]]).filter(m=>window.__d.WT[m[0]]&&m[0]!=='katalog'));
 for(const [id,title] of wins){await p.evaluate(id=>{document.querySelectorAll('#wins > * [data-wc],#wins > * [aria-label="Schließen"]').forEach(b=>b.click());window.__d.openWin(id,{})},id);await p.waitForTimeout(450);
  const tabs=await p.evaluate(()=>[...document.querySelectorAll('#wins > *:last-child [data-wtab]')].map(t=>t.dataset.wtab));
  ALL.push(...await grab('#wins > *:last-child','Fenster: '+title));
  for(const t of tabs){await p.evaluate(t=>{const e=document.querySelector('#wins > *:last-child [data-wtab="'+t+'"]');e&&e.click()},t);await p.waitForTimeout(300);ALL.push(...await grab('#wins > *:last-child','Fenster: '+title+' / '+t))}}
 await p.evaluate(()=>document.querySelectorAll('#wins > * [aria-label="Schließen"],#wins > * [data-wc]').forEach(b=>b.click()));await p.waitForTimeout(300);
 ALL.push(...await grab('#lage','Schieber, zu'));await p.evaluate(()=>{const e=document.querySelector('#lage .lline .lmain');e&&e.click()});await p.waitForTimeout(500);
 for(const t of ['need','zeit','funk','uni']){await p.evaluate(t=>{const e=document.querySelector('#lage [data-ltab="'+t+'"]');e&&e.click()},t);await p.waitForTimeout(350);ALL.push(...await grab('#lage','Schieber: '+t))}
 ALL.push(...await grab('#top,header','Kopfleiste'));ALL.push(...await grab('#tl','Kartenleiste'));
 const by={};for(const r of ALL){const k=r.tag+(r.cls?'.'+r.cls:'')+(r.role?'['+r.role+']':'');(by[k]=by[k]||{n:0,views:new Set(),fs:new Set(),h:new Set(),bg:new Set(),col:new Set(),rad:new Set()});const o=by[k];o.n++;o.views.add(r.view.split(' / ')[0]);o.fs.add(r.fs);o.h.add(r.h);o.bg.add(r.bg);o.col.add(r.col);o.rad.add(r.rad)}
 const list=Object.entries(by).map(([k,o])=>({k,n:o.n,views:o.views.size,fs:[...o.fs],h:[...o.h].sort((a,b)=>a-b),bg:[...o.bg],col:[...o.col],rad:[...o.rad]})).sort((a,b)=>b.views-a.views||b.n-a.n);
 const U=f=>[...new Set(ALL.map(f))];const sum={device:dev,viewport:VP,views:U(r=>r.view).length,elements:ALL.length,kinds:list.length,fontSizes:U(r=>r.fs).sort((a,b)=>parseFloat(a)-parseFloat(b)),colors:U(r=>r.col).length,backgrounds:U(r=>r.bg).length,borders:U(r=>r.bc).length,radii:U(r=>r.rad).sort((a,b)=>parseFloat(a)-parseFloat(b)),fontFamilies:U(r=>r.ff)};
 console.log(JSON.stringify(sum,null,1));list.slice(0,60).forEach(o=>console.log(String(o.views).padStart(3),String(o.n).padStart(5),o.k.slice(0,60).padEnd(60),'fs',o.fs.join('/'),'h',o.h.length>6?o.h[0]+'…'+o.h[o.h.length-1]:o.h.join('/')));
 if(out)fs.writeFileSync(out,JSON.stringify({sum,list},null,1));await b.close()})();
