const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const m=process.argv[2]==='m';const p=await b.newPage({viewport:m?{width:390,height:800}:{width:1400,height:900},hasTouch:m,isMobile:m});const errs=[];p.on('pageerror',e=>errs.push(e.message));await p.goto('file://'+STUDY_T);await p.waitForTimeout(1800);const ev=(f,a)=>p.evaluate(f,a);const S=m?'m':'';
await ev(()=>window.__d.setStage(8,true));await p.waitForTimeout(2500);await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(2000);
const top=(n)=>ev((n)=>{const w=window.__d.S.wins[window.__d.S.wins.length-1];const el=document.getElementById(w.id);return w.type+' | '+el.querySelector('h2').innerText+' | '+el.innerText.replace(/\n+/g,' / ').slice(0,n||300)},n);
const tags=()=>ev(()=>{const w=window.__d.S.wins[window.__d.S.wins.length-1];const el=document.getElementById(w.id);return [...el.querySelectorAll('.arow')].map(b=>b.querySelector('b').innerText.replace(/\n/g,' ')+' ['+(b.dataset.wz||'')+']').join(' || ')+' LOCK '+[...el.querySelectorAll('.wzlock')].map(x=>x.innerText).join(' | ')});
const yes=async()=>{await p.waitForTimeout(300);await ev(()=>{const y=document.querySelector('#dqyes');if(y)y.click()});await p.waitForTimeout(400)};
await ev(()=>window.__d.NACT.dtopen('wesen'));await p.waitForTimeout(500);console.log(await top(500));await p.screenshot({path:OUT+'/wz_a'+S+'.png'});
await ev(()=>window.__d.NACT.dtopen('haus:veyr'));await p.waitForTimeout(500);console.log('HAUS',await tags());await p.screenshot({path:OUT+'/wz_b'+S+'.png'});
const mids=await ev(()=>Object.keys(window.__d.NV.wz?{}:{}));
for(const k of ['mis:glut','mis:eis','poev']){await ev(k=>window.__d.NACT.dtopen(k),k);await p.waitForTimeout(400);console.log(k,await tags())}
await ev(()=>window.__d.NACT.dtopen('mis:glut'));await p.waitForTimeout(300);await p.screenshot({path:OUT+'/wz_c'+S+'.png'});
// click a conflicting option in house window
await ev(()=>window.__d.NACT.dtopen('haus:veyr'));await p.waitForTimeout(300);
console.log('click',await ev(()=>{const w=window.__d.S.wins.find(w=>w.type==='detail'&&w.d.k==='haus:veyr');const el=document.getElementById(w.id);const b=[...el.querySelectorAll('.arow')].find(b=>+b.dataset.wz>0)||el.querySelector('.arow[data-a*="wz_"]');if(!b)return'none';const t=b.dataset.a;b.click();return t}));await yes();await p.waitForTimeout(400);console.log('stress',await ev(()=>JSON.stringify(window.__d.NV.wz)));
await ev(()=>{window.__d.NACT.wzadd('30');window.__d.NACT.wzadd('30')});await p.waitForTimeout(400);console.log('lv2',await ev(()=>JSON.stringify(window.__d.NV.wz)));
await ev(()=>window.__d.NACT.wzadd('40'));await p.waitForTimeout(600);console.log('BRK',await top(260));await p.screenshot({path:OUT+'/wz_d'+S+'.png'});
await ev(()=>window.__d.NACT.wzrel('fest'));await ev(()=>window.__d.NACT.wzset());await p.waitForTimeout(400);console.log('SET',await ev(()=>JSON.stringify(window.__d.NV.wz)));
await ev(()=>window.__d.NACT.dtopen('haus:veyr'));await p.waitForTimeout(300);console.log('HAUS2',await tags());
await ev(()=>window.__d.openWin('profil',{}));await p.waitForTimeout(400);console.log('PROF',await ev(()=>!!document.querySelector('.win .wzline')));
console.log('errs',errs.slice(0,5));await b.close()})()
