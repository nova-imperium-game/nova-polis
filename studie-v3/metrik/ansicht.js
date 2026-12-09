// Öffnet eine Ansicht der Studie über den Klickpfad aus screenshots/<gerät>/manifest.json (steps).
// Gemeinsam genutzt von bewertung.js und den Regeltests.
const GERAETE={d:{width:1400,height:900},t:{width:820,height:1180},m:{width:390,height:800}};
const neueSeite=async(browser,dev)=>browser.newPage({viewport:GERAETE[dev],hasTouch:dev!=='d',isMobile:dev!=='d',reducedMotion:'reduce'});
async function oeffne(p,file,steps){await p.goto('file://'+file);await p.waitForTimeout(1200);
 for(const s of steps){
  if(s.do==='stage'){await p.evaluate(a=>window.__d.setStage(a,true),s.a);await p.waitForTimeout(1000)}
  else if(s.do==='tipsOff'){await p.evaluate(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}))}
  else if(s.do==='openWin'){await p.evaluate(a=>window.__d.openWin(a,{}),s.a)}
  else if(s.do==='tab'){await p.evaluate(a=>{const e=document.querySelector('#wins > *:last-child [data-wtab="'+a+'"]');e&&e.click()},s.a)}
  else if(s.do==='dtopen'){await p.evaluate(a=>window.__d.NACT.dtopen(a),s.a)}
  else if(s.do==='range'){await p.evaluate(([i,v])=>{const e=document.querySelectorAll('#wins > *:last-child input[type=range]')[i];e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))},[s.i,s.v])}
  else if(s.do==='click'){await p.evaluate(sel=>{const e=document.querySelector(sel);e&&e.click()},s.sel)}
  else if(s.do==='barButton'){await p.evaluate(i=>[...document.querySelectorAll('header button,#top button,#tabbar button')].filter(e=>e.getBoundingClientRect().width>0)[i].click(),s.i)}
  else if(s.do==='nact'){await p.evaluate(([f,a])=>window.__d.NACT[f]&&window.__d.NACT[f](a),[s.f,s.a])}
  await p.waitForTimeout(350)}
 await p.mouse.move(0,0);await p.waitForTimeout(250)}
module.exports={GERAETE,neueSeite,oeffne};
