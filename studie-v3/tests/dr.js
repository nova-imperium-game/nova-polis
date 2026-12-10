// Drehen in der Bauansicht (#perf, Ruckeln seit den Grafikstufen): Die Planetenleinwand behält beim Drehen und in den Zugpausen ihre Größe, auf jeder Stufe.
// Aufruf: node dr.js [h|m|l|alle]. Code 1, wenn eine Prüfung fehlschlägt.
const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const arg=process.argv[2]||'alle',QS=arg==='alle'?['h','m','l']:[arg];
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();let bad=0;
for(const q of QS){const p=await b.newPage({viewport:{width:1400,height:900},deviceScaleFactor:2});const errs=[];p.on('pageerror',e=>errs.push(e.message));const ev=(f,a)=>p.evaluate(f,a);
 await p.goto('file://'+STUDY_T+'?q='+q);await p.waitForTimeout(1500);await ev(()=>window.__d.setStage(12,true));await p.waitForTimeout(1000);
 await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(800);
 await ev(()=>{const d=window.__d,w=d.plW(d.WO.aur.pl);d.flyTo(w.x,w.y,330)});await p.waitForTimeout(1500);
 for(let i=0;i<25&&!(await ev(()=>document.body.classList.contains('sfon')));i++){await p.click('#z-in').catch(()=>{});await p.waitForTimeout(250)}await p.waitForTimeout(1500);
 const on=await ev(()=>document.body.classList.contains('sfon')&&!!document.querySelector('#sf-3d'));
 /* Vier Züge zu je 20 Schritten im Takt von 16 ms, dazwischen Pausen von 250 ms (länger als die Nachzeichnung nach 160 ms). Die Uhr der Seite läuft dabei im festen Takt, damit das Ergebnis nicht von der Geschwindigkeit des Rechners abhängt. Gezählt wird jede neue Breite der Leinwand. */
 const r=on?await ev(async()=>{const P=performance,real=P.now;let T=real.call(P);P.now=()=>T;try{const d=window.__d,cv=()=>document.querySelector('#sf-3d'),sl=ms=>new Promise(r=>setTimeout(r,ms));let lw=cv().width,n=0;const ws=new Set([lw]);
  for(let k=0;k<4;k++){for(let i=0;i<20;i++){T+=16;d.SFR.rot+=1;d.sf3d();const w=cv().width;ws.add(w);if(w!==lw)n++;lw=w;await sl(16)}T+=250;await sl(250);const w=cv().width;ws.add(w);if(w!==lw)n++;lw=w}
  return {n,ws:[...ws]}}finally{P.now=real}}):null;
 const ok=(t,c,v)=>{if(!c)bad++;console.log((c?'ok     ':'FEHLER ')+t+(v!==undefined?'  ['+v+']':''))};
 ok(q+': Bauansicht offen',on);
 if(r)ok(q+': Leinwand beim Drehen nie neu angelegt',r.n===0,'Wechsel '+r.n+', Breiten '+r.ws.join('/'));
 ok(q+': keine Skriptfehler',!errs.length,errs.slice(0,2).join(' | '));await p.close()}
console.log(bad?'FEHLER '+bad:'ALLES GRÜN');await b.close();process.exit(bad?1:0)})();
