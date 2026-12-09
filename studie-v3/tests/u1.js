const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const m=process.argv[2]==='m';const p=await b.newPage({viewport:m?{width:390,height:800}:{width:1400,height:900},hasTouch:m,isMobile:m});const errs=[];p.on('pageerror',e=>errs.push(e.message+' '+(e.stack||'').split('\n')[1]));await p.goto('file://'+STUDY_T);await p.waitForTimeout(1500);const ev=(f,a)=>p.evaluate(f,a);
const clk=(sel,i)=>ev(([sel,i])=>{const e=[...document.querySelectorAll(sel)].filter(e=>e.offsetParent)[i||0];if(!e)return false;e.click();return true},[sel,i]);
const wins=()=>ev(()=>window.__d.S.wins.map(w=>w.type).join(','));
for(const st of [2,5,11]){await ev(s=>window.__d.setStage(s,true),st);await p.waitForTimeout(st===2?1200:2500);await ev(()=>{const b=[...document.querySelectorAll('button')].find(x=>/alle tipps aus/i.test(x.innerText));if(b)b.click()});
 if(!(await ev(()=>window.__d.S.sheetUp)))await clk('[data-lage-toggle]');await p.waitForTimeout(300);
 console.log('stage',st,'tabs:',await ev(()=>[...document.querySelectorAll('#lage .ltabs button')].map(b=>b.innerText).join(',')));
 await clk('#lage [data-ltab="uni"]');await p.waitForTimeout(300);console.log('  uni rows:',await ev(()=>[...document.querySelectorAll('#lage .te')].map(b=>b.querySelector('b').innerText).join(' # ').slice(0,500)||document.querySelector('#lage .lbody').innerText.slice(0,120)));
 if(st>=5){await clk('#lage [data-n="uev"][data-a="angriff"]');await p.waitForTimeout(300);console.log('  detail:',await ev(()=>{const d=document.querySelector('#lage .uevd');return d?d.innerText.replace(/\n+/g,' | ').slice(0,700):null}),'| wins:',await wins());
  if(st===5)await p.screenshot({path:OUT+'/uev'+(m?'m':'')+'.png'});
  await clk('#lage [data-ltab="zeit"]');await p.waitForTimeout(300);await clk('#lage .te[data-ev]');await p.waitForTimeout(300);console.log('  zeit click -> detail:',await ev(()=>{const d=document.querySelector('#lage .uevd');return d?d.innerText.replace(/\n+/g,' | ').slice(0,200):null}),'| wins:',await wins());
  await clk('#lage .uevd [data-n="uevgo"]');await p.waitForTimeout(400);console.log('  after explicit button wins:',await wins())}}
console.log('errs',errs);await b.close()})()
