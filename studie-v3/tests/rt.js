// Reichsübersicht (Abschnitt 86): Einstieg im Menü auf Desktop, Tablet und Handy, Reiter, Werte gleich dem Zustand, Sortieren, Filtern, Spalten wählen, Summenzeile, Zeile führt zum Objekt, Handy ohne Querscrollen.
// Aufruf: node rt.js [d|t|m]. Code 1, wenn eine Prüfung fehlschlägt.
const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT,{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const dev=process.argv[2]||'d',VP=dev==='m'?{width:390,height:800}:dev==='t'?{width:820,height:1180}:{width:1400,height:900};
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:VP,hasTouch:dev!=='d',isMobile:dev==='m'});const errs=[];p.on('pageerror',e=>errs.push(e.message));
await p.goto('file://'+STUDY_T);await p.waitForTimeout(1200);const ev=(f,a)=>p.evaluate(f,a);
await ev(()=>window.__d.setStage(12,true));await p.waitForTimeout(1200);await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(400);
const R=[];const ok=(n,c,v)=>{R.push([n,!!c]);console.log((c?'ok     ':'FEHLER ')+n+(v!==undefined?'  ['+v+']':''))};
const tab=async t=>{await ev(t=>document.querySelector('.win [data-wtab="'+t+'"]').click(),t);await p.waitForTimeout(250)};
const col=(h)=>ev(h=>{const t=document.querySelector('.rtab'),i=[...t.tHead.rows[0].cells].findIndex(c=>c.innerText.trim().toUpperCase().startsWith(h.toUpperCase()));return i<0?null:[...t.tBodies[0].rows].filter(r=>!r.hidden).map(r=>r.cells[i].innerText.trim())},h);
const ids=()=>ev(()=>[...document.querySelectorAll('.rtab tbody tr[data-rtrow]')].filter(r=>!r.hidden).map(r=>r.dataset.rtrow));
ok('Menü führt die Reichsübersicht',await ev(()=>window.__d.MENUX().includes('tabellen')));
// Einstieg über das sichtbare Menü: Desktop und Tablet „Menü“, Handy der Reiter „Mehr“
await ev(m=>{const b=[...document.querySelectorAll('button')].find(b=>b.offsetParent&&new RegExp(m?'^MEHR$':'^MENÜ$','i').test(b.innerText.trim()));if(b)b.click()},dev==='m');await p.waitForTimeout(500);
const entry=await ev(()=>{const b=[...document.querySelectorAll('[data-menu="tabellen"]')].find(b=>b.offsetParent);if(!b)return null;const r=b.getBoundingClientRect();b.click();return Math.round(r.height)});await p.waitForTimeout(600);
ok('Menü zeigt den Einstieg und öffnet das Fenster',entry!==null&&await ev(()=>window.__d.S.wins.some(w=>w.type==='tabellen'&&!w.min)),entry===null?'kein sichtbarer Einstieg':entry+' px hoch');
await ev(()=>window.__d.openWin('tabellen',{}));await p.waitForTimeout(500);
ok('Fenster offen mit fünf Reitern',(await ev(()=>document.querySelectorAll('.win [data-wtab]').length))===5);
for(const t of ['welten','rohstoffe','flotten','haeuser','forschung']){await tab(t);const n=(await ids()).length;ok('Reiter '+t+' hat Zeilen',n>0,n)}
await tab('welten');
const mood=await col('Stimmung'),wid=await ids(),src=await ev(ids=>ids.map(i=>String(window.__d.PO.w[i].m)),wid);ok('Stimmung gleich dem Zustand',JSON.stringify(mood)===JSON.stringify(src),mood.join(','));
const cols0=await ev(()=>document.querySelector('.rtab').tHead.rows[0].cells.length);
if(dev==='m')ok('Handy: höchstens vier Spalten',cols0<=4,cols0);else ok('Desktop und Tablet: mehr als vier Spalten',cols0>4,cols0);
ok('Kein Querscrollen im Fenster',await ev(()=>{const w=document.querySelector('.rtab').closest('.wb');const x=document.querySelector('.rt-wrap');return w.scrollWidth<=w.clientWidth+1&&x.scrollWidth<=x.clientWidth+1}));
// Sortieren: aufsteigend, absteigend, aus
const sortBtn=()=>ev(()=>[...document.querySelectorAll('.rtab th button')].find(b=>/^STIMMUNG/i.test(b.innerText.trim())).click());
await sortBtn();await p.waitForTimeout(200);let m=(await col('Stimmung')).map(Number);
ok('Sortieren aufsteigend',m.every((v,i)=>!i||m[i-1]<=v)&&await ev(()=>document.querySelector('.rtab th[aria-sort]').getAttribute('aria-sort')==='ascending'),m.join(','));
await sortBtn();await p.waitForTimeout(200);m=(await col('Stimmung')).map(Number);ok('Sortieren absteigend',m.every((v,i)=>!i||m[i-1]>=v),m.join(','));
await sortBtn();await p.waitForTimeout(200);ok('Dritter Klick hebt die Sortierung auf',await ev(()=>!document.querySelector('.rtab th[aria-sort]')));
// Filtern ohne neu zu zeichnen, Summenzeile über die sichtbaren Zeilen
await tab('rohstoffe');const inp=p.locator('.win [data-rtq]');await inp.click();await inp.fill('Promethium');await p.waitForTimeout(200);
const vis=await ids(),bes=(await col('Bestand')).map(s=>+s.replace(/\./g,''));
ok('Filter zeigt nur Promethium',vis.length===5&&vis.every(i=>/:pr$/.test(i)),vis.join(','));
ok('Feld behält den Fokus',await ev(()=>document.activeElement&&document.activeElement.dataset.rtq==='rohstoffe'));
const foot=await ev(()=>{const t=document.querySelector('.rtab'),i=[...t.tHead.rows[0].cells].findIndex(c=>/^BESTAND/i.test(c.innerText.trim()));return t.tFoot.rows[0].cells[i].innerText.trim()});
const want=await ev(()=>window.__d.WORLDS.reduce((a,w)=>a+Math.round(w.res.pr),0)),drift=await ev(()=>window.__d.WORLDS.reduce((a,w)=>a+w.rate.pr*120,0)+5);
const fv=+foot.replace(/\./g,'');ok('Summe gleich den sichtbaren Zeilen und dem Zustand (Förderung läuft weiter)',fv===bes.reduce((a,b)=>a+b,0)&&Math.abs(fv-want)<=drift,foot+' / '+want+' / Zeilen '+bes.join('+')+' / drift '+Math.round(drift));
await inp.fill('');await p.waitForTimeout(200);ok('Filter leeren zeigt alle Zeilen',(await ids()).length===15);
// Spalten wählen
await tab('welten');const c1=await ev(()=>document.querySelector('.rtab').tHead.rows[0].cells.length);
await ev(()=>document.querySelector('.win [data-n="rtcols"]').click());await p.waitForTimeout(200);
ok('Spaltenwahl öffnet sich',await ev(()=>!document.querySelector('.rt-cols').hidden&&document.querySelector('[data-n="rtcols"]').getAttribute('aria-expanded')==='true'));
await ev(()=>document.querySelector('.rt-cols [data-a="welten:mood"]').click());await p.waitForTimeout(200);
const c2=await ev(()=>document.querySelector('.rtab').tHead.rows[0].cells.length);ok('Spalte Stimmung ausgeblendet',c2===c1-1&&(await col('Stimmung'))===null,c1+' auf '+c2);
await ev(()=>document.querySelector('.rt-cols [data-a="welten:mood"]').click());await p.waitForTimeout(200);ok('Spalte Stimmung wieder da',(await col('Stimmung'))!==null);
await ev(()=>document.querySelector('.win [data-n="rtcols"]').click());await p.waitForTimeout(200);
// Bedienbar per Tastatur, Ziele groß genug
const tg=await ev(min=>[...document.querySelectorAll('.rtab th button,.rtab .rtgo')].filter(b=>b.getBoundingClientRect().height<min).length,dev==='m'?44:24);ok('Ziele groß genug',tg===0,tg+' zu klein');
ok('Sortierknöpfe und Namen sind Knöpfe',await ev(()=>[...document.querySelectorAll('.rtab th button,.rtab .rtgo')].every(b=>b.tagName==='BUTTON'&&b.tabIndex>=0)));
// Zeile führt zum Objekt: Klick in eine Zelle, nicht auf den Namen
await ev(()=>{const tr=document.querySelector('.rtab tr[data-rtrow="nox"]');tr.cells[tr.cells.length-1].click()});await p.waitForTimeout(900);
ok('Zeile zeigt die Welt auf der Karte',await ev(()=>{const s=window.__d.S.sel;return s&&s.t==='planet'&&s.pl&&s.pl.name==='Nox'}));
await ev(()=>window.__d.openWin('tabellen',{}));await p.waitForTimeout(300);await tab('flotten');
await ev(()=>document.querySelector('.rtab .rtgo').click());await p.waitForTimeout(400);ok('Flotte öffnet Flotten und Kommandeure',await ev(()=>window.__d.S.wins.some(w=>w.type==='flotten')));
await p.screenshot({path:OUT+'/rt_'+dev+'.png'});
ok('Keine Skriptfehler',errs.length===0,errs.slice(0,3).join(' | '));
const n=R.filter(r=>r[1]).length;console.log('rt '+dev+': '+n+' von '+R.length+' Prüfungen gelten');await b.close();process.exit(n===R.length?0:1)})();
