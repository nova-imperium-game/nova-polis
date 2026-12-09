const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:{width:1400,height:900}});const errs=[];p.on('pageerror',e=>errs.push(e.message));await p.goto('file://'+STUDY_T);await p.waitForTimeout(1800);const ev=(f,a)=>p.evaluate(f,a);
await ev(()=>window.__d.setStage(8,true));await p.waitForTimeout(2500);await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(2500);
const st=()=>ev(()=>window.__d.S.wins.map(w=>w.type+(w.type==='detail'?'['+w.d.k+']':'')+(w.min?'(min)':'')+(w.pin?'(pin)':'')).join(', '));
await ev(()=>{const N=window.__d.NACT;N.dtopen('gut:nahr');N.dtopen('volk:aur');N.dtopen('haus:veyr')});await p.waitForTimeout(400);console.log(await st());
console.log('back',await ev(()=>{const b=document.querySelector('.win [data-n="dtback"]');if(!b)return 'none';b.click();return 'ok'}));await p.waitForTimeout(300);console.log(await st());
await ev(()=>{const d=window.__d;['politik','waren','rat','missionen','research'].forEach(t=>d.openWin(t,{}))});await p.waitForTimeout(500);console.log(await st());await p.screenshot({path:OUT+'/wn_a.png'});
console.log('minrow',await ev(()=>document.querySelector('#minrow').innerText.replace(/\n+/g,' | ')));
await ev(()=>window.__d.NACT.wtidy());await p.waitForTimeout(300);console.log('tidy',await st());
console.log('errs',errs);await b.close()})()
