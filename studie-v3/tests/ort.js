const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:{width:1400,height:900}});const errs=[];p.on('pageerror',e=>errs.push(e.message));await p.goto('file://'+STUDY_T);await p.waitForTimeout(1800);const ev=(f,a)=>p.evaluate(f,a);
await ev(()=>window.__d.setStage(8,true));await p.waitForTimeout(2500);await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(2000);
await p.screenshot({path:OUT+'/ort_map.png'});
await ev(()=>window.__d.openWin('world',{id:'nox'}));await p.waitForTimeout(600);console.log(await ev(()=>[...document.querySelectorAll('.win .ortb')].map(x=>x.innerText.replace(/\n+/g,' / ')).join(' || ')));await p.screenshot({path:OUT+'/ort_w.png'});
await ev(()=>{window.__d.S.wins.slice().forEach(w=>{const el=document.getElementById(w.id);const x=el&&el.querySelector('[data-wx]');if(x)x.click()});const pl=window.__d.PLID['1:29:7'];window.__d.S.sel={t:'planet',pl};});
await ev(()=>{const h=window.__d.hits;});
console.log('errs',errs.slice(0,5));await b.close()})()
