const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT+'/sz',{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const m=process.argv[2]==='m';const p=await b.newPage({viewport:m?{width:390,height:800}:{width:1400,height:900},hasTouch:m,isMobile:m});const errs=[];let ctx='';p.on('pageerror',e=>errs.push(ctx+': '+e.message+' '+(e.stack||'').split('\n')[1]));p.on('console',x=>{if(x.type()==='error')errs.push(ctx+': console '+x.text().slice(0,150))});await p.goto('file://'+STUDY_T);await p.waitForTimeout(1500);const ev=(f,a)=>p.evaluate(f,a);
const wins=await ev(()=>Object.keys(window.__d.WT));console.log('windows',wins.length,wins.join(' '));
const seen={};
for(let st=0;st<=12;st++){ctx='stage'+st;const ok=await ev(st=>{try{window.__d.setStage(st,true);return window.__d.NV.stage}catch(e){return 'ERR '+e.message}},st);if(ok!==st){console.log('stage',st,'->',ok);if(typeof ok!=='number')continue;if(ok!==st)break}
 await p.waitForTimeout(1800);await ev(()=>{const b=[...document.querySelectorAll('button')].find(x=>/alle tipps aus/i.test(x.innerText));if(b)b.click()});
 // windows
 const wr=[];for(const w of wins){ctx='stage'+st+' win '+w;const r=await ev(w=>{try{window.__d.openWin(w);const e=[...document.querySelectorAll('.win')].pop();const t=e?e.innerText.length:0;return t}catch(e){return 'ERR '+e.message}},w);await p.waitForTimeout(60);if(typeof r!=='number'||r<40)wr.push(w+':'+r);await ev(()=>{document.querySelectorAll('.win .wx, .win [aria-label="Schließen"]').forEach(b=>b.click())})}
 // map hits at zooms
 const types={};ctx='stage'+st+' map';
 const P=await ev(()=>{const d=window.__d,h=d.SYSP['1:27'],w=d.plW(d.WO.aur.pl);return[[w.x,w.y,260],[w.x,w.y,60],[h.x,h.y,22],[h.x,h.y,8],[h.x,h.y,3],[0,0,1.2],[600,-200,.4],[520,-260,.1],[520,-260,.03],[0,0,.0086]]});
 for(const q of P){await ev(q=>window.__d.flyTo(q[0],q[1],q[2],1),q);await p.waitForTimeout(350);const hs=await ev(()=>{const r=document.querySelector('#map').getBoundingClientRect();const o={};window.__z.hits.forEach(h=>{if(h.x>260&&h.x<r.width-220&&h.y>90&&h.y<r.height-130&&!o[h.t])o[h.t]=[h.x+r.left,h.y+r.top]});return o});
  for(const t in hs){types[t]=1;if(seen[st+t])continue;seen[st+t]=1;ctx='stage'+st+' click '+t+' k'+q[2];if(m)await p.touchscreen.tap(hs[t][0],hs[t][1]);else await p.mouse.click(hs[t][0],hs[t][1]);await p.waitForTimeout(120);await ev(()=>{document.querySelectorAll('.win [aria-label="Schließen"]').forEach(b=>b.click());const x=document.querySelector('#sel .x,#sel [aria-label="Schließen"]');if(x)x.click()})}}
 console.log('stage',st,'astro',await ev(()=>window.__d.NV.astro),'bad windows:',wr.join(' ')||'none','| hit types:',Object.keys(types).join(' '))}
console.log('errs',errs.length);[...new Set(errs)].slice(0,40).forEach(e=>console.log(' ',e));await b.close()})();
