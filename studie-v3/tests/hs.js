const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const m=process.argv[2]==='m';const p=await b.newPage({viewport:m?{width:390,height:800}:{width:1400,height:900},hasTouch:m,isMobile:m});const errs=[];p.on('pageerror',e=>errs.push(e.message));await p.goto('file://'+STUDY_T);await p.waitForTimeout(1800);const ev=(f,a)=>p.evaluate(f,a);const S=m?'m':'';
await ev(()=>window.__d.setStage(8,true));await p.waitForTimeout(2500);await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(2500);
const top=()=>ev(()=>{const w=window.__d.S.wins[window.__d.S.wins.length-1];const el=document.getElementById(w.id);return w.type+' | '+el.querySelector('h2').innerText+' | '+el.innerText.replace(/\n+/g,' / ').slice(0,200)});
const clk=s=>ev(s=>{const w=window.__d.S.wins[window.__d.S.wins.length-1];const el=document.getElementById(w.id);const b=el.querySelector(s);if(!b)return 'NO '+s;b.click();return 'ok'},s);
const yes=async()=>{await p.waitForTimeout(300);await ev(()=>{const y=document.querySelector('#dqyes');if(y)y.click()});await p.waitForTimeout(400)};
const w=await ev(()=>{const w=window.__d.openWin('politik',{});w.tab='haeuser';return 1});await ev(()=>document.querySelector('.win [data-wtab="haeuser"]').click());await p.waitForTimeout(500);console.log('TAB',await ev(()=>[...document.querySelectorAll('.win .drow')].map(r=>r.innerText.replace(/\n+/g,' / ').slice(0,90)).join(' || ')));await p.screenshot({path:OUT+'/hs_a'+S+'.png'});
console.log(await clk('[data-n="dtopen"][data-a="haus:skarr"]'));await p.waitForTimeout(500);console.log(await top());await p.screenshot({path:OUT+'/hs_b'+S+'.png'});
console.log(await clk('[data-n="hsdo"][data-a="skarr:gruss"]'));await yes();console.log(await top());await p.screenshot({path:OUT+'/hs_c'+S+'.png'});
for(const id of []){await ev(id=>window.__d.NACT.hsdo(id+':kuehl'),id)}await p.waitForTimeout(300);
await ev(()=>window.__d.NACT.dtopen('erb'));await p.waitForTimeout(500);console.log('ERB',await top());await p.screenshot({path:OUT+'/hs_d'+S+'.png'});
await ev(()=>window.__d.NACT.podie());await yes();await p.waitForTimeout(800);console.log('DIE',await top());console.log('strip',await ev(()=>[...document.querySelectorAll('#strip .wc.sleep small')].map(s=>s.textContent).join(' | ')));await p.screenshot({path:OUT+'/hs_e'+S+'.png'});
console.log('needs',await ev(()=>window.__d.NACT&&[...document.querySelectorAll('#lage *')].length));
await ev(()=>window.__d.NACT.hsback('vertrag'));await p.waitForTimeout(500);console.log('BACK',await top());
await ev(()=>{window.__d.S.wins.slice().forEach(w=>{const el=document.getElementById(w.id);const x=el&&el.querySelector('[data-wx]');if(x)x.click()});window.__d.NACT.dtgo('hsfly:veyr')});await p.waitForTimeout(2500);await p.screenshot({path:OUT+'/hs_f'+S+'.png'});
console.log('errs',errs.slice(0,5));await b.close()})()
