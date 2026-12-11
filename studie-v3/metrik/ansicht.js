// Öffnet eine Ansicht der Studie über den Klickpfad aus screenshots/<gerät>/manifest.json (steps).
// Gemeinsam genutzt von bewertung.js und den Regeltests.
const GERAETE={d:{width:1400,height:900},t:{width:820,height:1180},m:{width:390,height:800}};
/* Gleiche Zeit und gleicher Zufall wie screenshots.js, damit jeder Lauf dieselben Fundstellen liefert. */
const neueSeite=async(browser,dev)=>{const p=await browser.newPage({viewport:GERAETE[dev],hasTouch:dev!=='d',isMobile:dev!=='d',reducedMotion:'reduce'});
 await p.clock.install({time:new Date('2026-12-09T12:00:00Z')});await p.addInitScript(()=>{let x=20261209;Math.random=()=>{x=(x*1664525+1013904223)>>>0;return x/4294967296}});return p};
const warte=(p,ms)=>p.clock.runFor(ms);
async function oeffne(p,file,steps){await p.goto('file://'+file);await warte(p,1200);
 for(const s of steps){
  if(s.do==='stage'){await p.evaluate(a=>window.__d.setStage(a,true),s.a);await warte(p,1000)}
  else if(s.do==='tipsOff'){await p.evaluate(()=>{document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()});document.querySelectorAll('#toasts .toast').forEach(e=>e.remove())})}
  else if(s.do==='openWin'){await p.evaluate(([a,d])=>window.__d.openWin(a,d||{}),[s.a,s.d])}
  else if(s.do==='surf'){await p.evaluate(a=>{const b=document.createElement('button');b.dataset.showsurf=a;document.body.appendChild(b);b.click();b.remove()},s.a);await warte(p,2500)}
  else if(s.do==='tab'){await p.evaluate(a=>{const e=document.querySelector('#wins > *:last-child [data-wtab="'+a+'"]');e&&e.click()},s.a)}
  else if(s.do==='dtopen'){await p.evaluate(a=>window.__d.NACT.dtopen(a),s.a)}
  else if(s.do==='range'){await p.evaluate(([i,v])=>{const e=document.querySelectorAll('#wins > *:last-child input[type=range]')[i];e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))},[s.i,s.v])}
  else if(s.do==='click'){await p.evaluate(sel=>{const e=document.querySelector(sel);e&&e.click()},s.sel)}
  else if(s.do==='barButton'){await p.evaluate(i=>[...document.querySelectorAll('header button,#top button,#tabbar button')].filter(e=>e.getBoundingClientRect().width>0)[i].click(),s.i)}
  else if(s.do==='nact'){await p.evaluate(([f,a])=>window.__d.NACT[f]&&window.__d.NACT[f](a),[s.f,s.a])}
  await warte(p,350)}
 await p.mouse.move(0,0);await warte(p,250)}
module.exports={GERAETE,neueSeite,oeffne};
