const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:{width:1400,height:900}});const errs=[];p.on('pageerror',e=>errs.push(e.message+' '+(e.stack||'').split('\n')[1]));await p.goto('file://'+STUDY_T);await p.waitForTimeout(1500);const ev=(f,a)=>p.evaluate(f,a);
await ev(()=>window.__d.setStage(11,true));await p.waitForTimeout(2500);
const seen={},miss={};
for(const w of await ev(()=>Object.keys(window.__d.WT))){try{await ev(w=>{try{window.__d.openWin(w,w==='world'?{id:'aur'}:{})}catch(e){}},w);await p.waitForTimeout(120);
 const tabs=await ev(()=>{const W=[...document.querySelectorAll('.win')].pop();return W?[...W.querySelectorAll('[data-wtab]')].map(b=>b.dataset.wtab):[]});
 for(const t of [null,...tabs]){if(t)await ev(t=>{const W=[...document.querySelectorAll('.win')].pop();const b=W&&W.querySelector('[data-wtab="'+t+'"]');if(b)b.click()},t);await p.waitForTimeout(40);
  const r=await ev(()=>{const z=window.__z.NTIP,o=[[],[]];document.querySelectorAll('[data-n]').forEach(b=>{if(b.hasAttribute('data-tip')||b.closest('[data-tip]'))return;const n=b.dataset.n;(z[n]?o[0]:o[1]).push(n+'|'+b.textContent.trim().slice(0,30))});return o});
  r[0].forEach(x=>seen[x.split('|')[0]]=1);r[1].forEach(x=>miss[x.split('|')[0]]=x)}
 await ev(()=>document.querySelectorAll('[data-wx]').forEach(b=>b.click()))}catch(e){console.log('ERR',w,e.message.slice(0,80))}}
console.log('covered kinds seen',Object.keys(seen).length,'still missing',Object.values(miss));
// hover test
await ev(()=>window.__d.openWin('handel',{}));await p.waitForTimeout(400);
const bb=await ev(()=>{const b=document.querySelector('[data-n="trchart"],[data-n="trtoll"],[data-n="tresc"]');if(!b)return null;const r=b.getBoundingClientRect();return [r.left+r.width/2,r.top+r.height/2,b.dataset.n]});console.log(bb);
if(bb){await p.mouse.move(bb[0],bb[1]);await p.waitForTimeout(400);console.log('tip:',await ev(()=>{const b=document.querySelector('[data-n="tresc"]');return b.getAttribute('data-tip')}));await p.screenshot({path:OUT+'/x3.png'})}
console.log('errs',errs.slice(0,5));await b.close()})()
