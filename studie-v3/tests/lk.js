const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');const mob=process.argv[2]==='m';(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:mob?{width:390,height:800}:{width:1400,height:900}});const errs=[];p.on('pageerror',e=>errs.push(String(e)));p.on('console',m=>{if(m.type()==='error'&&!/Failed to load|ERR_/.test(m.text()))errs.push(m.text())});await p.route(/fonts\./,r=>r.abort());await p.goto('file://'+STUDY_T);await p.waitForTimeout(1500);await p.evaluate(()=>{const b=[...document.querySelectorAll('button')].find(x=>/Alle Tipps aus/.test(x.textContent));b&&b.click()});
const act=(n,a)=>p.evaluate(([n,a])=>window.__d.NACT[n](a),[n,a]);const shot=n=>p.screenshot({path:OUT+'/lk_'+(mob?'m':'d')+'_'+n+'.png'});
await p.evaluate(()=>{window.__d.openWin('landkrieg',{})});await p.waitForTimeout(600);await shot('1map');
await act('lksel','a2');await p.waitForTimeout(200);
let r=await p.evaluate(()=>{const L=window.__d.NV.lk;return JSON.stringify([...window.__lk.lkReach(window.__lk.lkArm('a2')).keys()])});console.log('reach',r);
await act('lkhex','30');await act('lkend');await p.waitForTimeout(300);
console.log('after turn',await p.evaluate(()=>JSON.stringify(window.__d.NV.lk.arm.map(a=>[a.id,a.pos,a.mv]))),await p.evaluate(()=>window.__d.NV.lk.bt&&window.__d.NV.lk.bt.ph));
// move toward and attack
for(let t=0;t<6;t++){const st=await p.evaluate(()=>{const L=window.__d.NV.lk;if(L.bt)return 'bt';L.sel='a2';const A=window.__lk.lkArm('a2');const tg=window.__lk.lkTargets(A);if(tg.length){window.__d.NACT.lkatk(tg[0]);return 'atk '+tg[0]}const r=[...window.__lk.lkReach(A).entries()].sort((x,y)=>(y[0]%9)-(x[0]%9));if(r.length)window.__d.NACT.lkhex(String(r[0][0]));window.__d.NACT.lkend();return 'move '+A.pos});console.log(st);if(/bt|atk/.test(st))break}
await p.waitForTimeout(500);await shot('2vor');
await act('lktac','flank');await p.waitForTimeout(200);await act('lkfight','watch');await p.waitForTimeout(3000);await shot('3lauf');
await p.evaluate(()=>{window.__d.NV.lk.bt.spd=3});await p.waitForTimeout(9000);await shot('4lauf');await p.waitForTimeout(9000);await shot('5lauf');
console.log('t',await p.evaluate(()=>{const b=window.__d.NV.lk.bt;return b&&JSON.stringify([b.ph,Math.round(b.sim.t),b.sim.over,b.sim.log.slice(-6)])}));
await act('lkfight','skip');await p.waitForTimeout(400);await shot('6ende');
console.log('res',await p.evaluate(()=>{const b=window.__d.NV.lk.bt;return JSON.stringify([b.res.my,b.res.loss,Math.round(b.sim.t)])}));
await act('lkfight','zurueck');await p.waitForTimeout(400);await shot('7map');
await p.evaluate(()=>{const w=window.__d.S.wins.find(w=>w.type==='landkrieg');w.tab='truppen';window.__d.NACT.lkdsel('d4')});await p.waitForTimeout(300);
const tabs=await p.evaluate(()=>[...document.querySelectorAll('.win [role=tab],.win .tabs button')].map(e=>e.textContent+':'+Object.keys(e.dataset).map(k=>k+'='+e.dataset[k]).join(',')).join(' | '));console.log(tabs);
console.log('errs',errs);await b.close()})()
