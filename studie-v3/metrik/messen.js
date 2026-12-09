// Kennzahl "Entscheidungsreife" (0 bis 100) je Szenario und im Mittel.
// 40 Punkte: Anteil der nötigen Tatsachen, die an der Stelle der Entscheidung stehen.
// 20 Punkte: Die Wahl lässt sich dort ausführen (10, wenn der Knopf erst nach Scrollen sichtbar ist).
// 20 Punkte: Klicks bis dorthin (bis 2 Klicks voll, ab 6 null).
// 20 Punkte: Ruhe der Stelle (Wörter: bis 120 voll, ab 420 null; Höhe: passt ohne Scrollen voll, ab dreifacher Höhe null).
// Aufruf: node messen.js [datei.html] [nur-id,...]
const {chromium}=require('playwright');const path=require('path');const fs=require('fs');
const SZ=require('./szenarien.js');const file=path.resolve(process.argv[2]||path.join(__dirname,'../build/full_t.html'));const only=(process.argv[3]||'').split(',').filter(Boolean);
let AXE='';try{AXE=fs.readFileSync(process.env.AXE||require.resolve('axe-core/axe.min.js'),'utf8')}catch(e){}
const lin=(v,a,b)=>Math.max(0,Math.min(1,(b-v)/(b-a)));
(async()=>{const b=await chromium.launch();const out=[];
for(const s of SZ){if(only.length&&!only.includes(s.id))continue;
 const p=await b.newPage({viewport:s.m?{width:390,height:800}:{width:1400,height:900},hasTouch:!!s.m,isMobile:!!s.m});const errs=[];p.on('pageerror',e=>errs.push(e.message));
 await p.addInitScript(()=>{window.__pm={cls:0,lcp:0,inp:0};try{new PerformanceObserver(l=>l.getEntries().forEach(e=>{if(!e.hadRecentInput)window.__pm.cls+=e.value})).observe({type:'layout-shift',buffered:true})}catch(e){}try{new PerformanceObserver(l=>l.getEntries().forEach(e=>{window.__pm.lcp=e.startTime})).observe({type:'largest-contentful-paint',buffered:true})}catch(e){}try{new PerformanceObserver(l=>l.getEntries().forEach(e=>{if(e.interactionId&&e.duration>window.__pm.inp)window.__pm.inp=e.duration})).observe({type:'event',durationThreshold:16,buffered:true})}catch(e){}});
 await p.goto('file://'+file);await p.waitForTimeout(1300);await p.evaluate(n=>window.__d.setStage(n,true),s.st);await p.waitForTimeout(1500);
 await p.evaluate(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(400);
 let clicks=0,fail='';
 const clickEl=async(arg)=>{const pos=await p.evaluate(({t,inn,nth,row,q})=>{const vis=e=>e.getClientRects().length>0&&getComputedStyle(e).visibility!=='hidden';
   if(q){const e=[...document.querySelectorAll(q)].filter(vis)[nth||0];if(!e)return 'kein '+q;e.scrollIntoView({block:'nearest'});const r=e.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}}
   const root=inn?[...document.querySelectorAll(inn)].filter(vis).pop():document;if(!root)return 'kein Bereich '+inn;
   if(row){const re=new RegExp(row,'i');const btn=[...root.querySelectorAll('button')].filter(vis).filter(b=>/^(öffnen|ansehen)$/i.test(b.innerText.trim())).find(b=>{const e=b.closest('.drow,.ndlg,.te,.card')||b.parentElement;return e&&e!==root&&re.test(e.innerText)});if(!btn){const sm=[...root.querySelectorAll('details:not([open]) > summary')].filter(vis)[0];if(sm){sm.scrollIntoView({block:'nearest'});const r=sm.getBoundingClientRect();return{x:r.left+20,y:r.top+r.height/2,again:1}}return 'keine Zeile '+row}btn.scrollIntoView({block:'nearest'});const r=btn.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}}
   const re=new RegExp(t,'i');let c=[...root.querySelectorAll('button,[data-n],[data-tab],summary,a,.wc,[data-selact],[data-sc],label')].filter(vis).filter(e=>re.test((e.innerText||'').trim())||re.test(e.title||'')||re.test(e.getAttribute('aria-label')||''));c.sort((a,b)=>a.innerText.length-b.innerText.length);const e=c[nth||0];if(!e)return 'kein Knopf '+t;e.scrollIntoView({block:'nearest'});const r=e.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}},arg);
  if(typeof pos==='string'){fail=fail||pos;return}await p.mouse.click(pos.x,pos.y);clicks++;if(pos.again&&!arg.z){await p.waitForTimeout(400);await clickEl({...arg,z:1})}};
 for(const st of s.steps){if(fail)break;
  if(st.c)await clickEl({t:st.c,inn:st.in,nth:st.n});else if(st.q)await clickEl({q:st.q,nth:st.n});else if(st.row)await clickEl({row:st.row,inn:st.in});
  else if(st.xy){await p.mouse.click(st.xy[0],st.xy[1]);clicks++}
  else if(st.win){await p.evaluate(t=>{window.__d.openWin(t,{})},st.win);clicks+=2}
  else if(st.sys){await p.evaluate(k=>{const d=window.__d,q=d.SYSP[k];d.flyTo(q.x,q.y,14,1)},st.sys);clicks+=2;await p.waitForTimeout(1500)}
  else if(st.pt){await p.evaluate(q=>{window.__d.flyTo(q[0],q[1],q[2],1)},st.pt);await p.waitForTimeout(1800);const pos=await p.evaluate(()=>{const c=document.querySelector('#map canvas,canvas#map,canvas');const r=c.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}});await p.mouse.click(pos.x,pos.y);clicks++}
   else if(st.ring){await p.evaluate(k=>{const d=window.__d,q=d.SYSP[k];d.flyTo(q.x,q.y,3.2,1)},st.ring);clicks++;await p.waitForTimeout(1800);const pos=await p.evaluate(k=>{const[g,s0]=k.split(':').map(Number),x=(window.__d.hits||[]).find(e=>e.t==='sys'&&e.g===g&&e.s===s0);return x?{x:x.x,y:x.y}:null},st.ring);if(pos){await p.mouse.click(pos.x+13,pos.y);clicks++}else fail='kein System '+st.ring}
  else if(st.hit){const pos=await p.evaluate(h=>{const x=(window.__d.hits||[]).find(e=>e.t===h.t&&(!h.id||e.id===h.id));return x?{x:x.x,y:x.y}:null},st.hit);if(pos){await p.mouse.click(pos.x,pos.y);clicks++}else fail='kein Kartenobjekt '+st.hit.t}
  await p.waitForTimeout(st.w||500)}
 const m=await p.evaluate(({surf,fx,act})=>{const vis=e=>e.getClientRects().length>0&&getComputedStyle(e).visibility!=='hidden';const el=[...document.querySelectorAll(surf)].filter(vis).pop();if(!el)return null;
   const txt=el.innerText||'';const words=txt.split(/\s+/).filter(Boolean).length;const sc=[el,...el.querySelectorAll('*')].filter(e=>e.scrollHeight>e.clientHeight+20&&/auto|scroll/.test(getComputedStyle(e).overflowY)).sort((a,b)=>b.scrollHeight-a.scrollHeight)[0];const ratio=sc?sc.scrollHeight/sc.clientHeight:1;
   const found=fx.map(f=>new RegExp(f[1],f[2]).test(txt));const re=new RegExp(act[0],act[1]);const btn=[...el.querySelectorAll('button,[data-n],summary,a')].filter(vis).filter(e=>re.test((e.innerText||'').trim()));let a=0;if(btn.length){const box=(sc||el).getBoundingClientRect();a=btn.some(e=>{const r=e.getBoundingClientRect();return r.top>=box.top-4&&r.bottom<=Math.min(box.bottom,innerHeight)+4})?1:.5}
   return{words,ratio,found,a,title:(el.querySelector('h2,h3')||{}).innerText||''}},{surf:s.surf,fx:s.fx.map(f=>[f[0],f[1].source,f[1].flags]).map(f=>[f[0],f[1],f[2]]),act:[s.act.source,s.act.flags]});
 const pm=await p.evaluate(()=>window.__pm||{});const surfN=await p.evaluate(()=>document.querySelectorAll('#wins > *').length+(document.querySelector('#sel.on')?1:0)+(document.querySelector('#lage.up')?1:0));
 let ax=null;if(AXE){try{await p.evaluate(AXE);ax=await p.evaluate(async()=>{const r=await axe.run(document,{runOnly:{type:'tag',values:['wcag2a','wcag2aa','wcag21aa','wcag22aa']}});const c={};r.violations.forEach(v=>{c[v.impact]=(c[v.impact]||0)+v.nodes.length;(c.ids=c.ids||[]).push(v.id+':'+v.impact+':'+v.nodes.length)});return c})}catch(e){ax={err:e.message.slice(0,80)}}}
 let dz=null;try{await p.addScriptTag({content:'window.__pruefe='+require('./designregeln.js').pruefe.toString()});dz=await p.evaluate(([q,mm])=>{const r=window.__pruefe(q,mm,true);return r?r.V:null},[s.surf,!!s.m])}catch(e){}
 const ideal=s.ideal||1,N=Math.max(1,surfN),S_=Math.max(clicks,1),lost=clicks?Math.sqrt(Math.pow(Math.min(N,S_)/S_-1,2)+Math.pow(Math.min(ideal,N)/N-1,2)):0;
 const X={ideal,eff:clicks?Math.min(1,ideal/clicks):1,lost:+lost.toFixed(2),klm:+(clicks*2.65).toFixed(1),inp:Math.round(pm.inp||0),cls:+(pm.cls||0).toFixed(3),lcp:Math.round(pm.lcp||0),ax,dz,perr:errs.length};
 let r;if(!m||fail){r={id:s.id,t:s.t,score:0,fail:fail||'Stelle nicht gefunden',clicks,X}}
 else{const F=m.found.filter(Boolean).length/m.found.length,C=lin(clicks,2,6),D=(lin(m.words,120,420)+lin(m.ratio,1,3))/2;const score=Math.round(40*F+20*m.a+20*C+20*D);
  r={id:s.id,t:s.t,score,F:Math.round(F*100),A:m.a,clicks,words:m.words,ratio:+m.ratio.toFixed(2),miss:s.fx.filter((f,i)=>!m.found[i]).map(f=>f[0]),errs:errs.slice(0,2),X}}
 out.push(r);await p.close()}
await b.close();const mean=Math.round(out.reduce((a,r)=>a+r.score,0)/out.length*10)/10;
out.sort((a,b)=>a.score-b.score).forEach(r=>console.log(String(r.score).padStart(3)+'  '+r.id.padEnd(20)+(r.fail?' FEHLER '+r.fail:` T${r.F}% A${r.A} K${r.clicks} W${r.words} H${r.ratio}`+(r.miss.length?'  fehlt: '+r.miss.join(', '):'')+(r.errs&&r.errs.length?' ERR '+r.errs[0]:''))));
console.log('ENTSCHEIDUNGSREIFE '+mean+' von 100 über '+out.length+' Szenarien · unter 60: '+out.filter(r=>r.score<60).length);
{const ok=out.filter(r=>!r.fail&&r.A>0),n=out.length,avg=f=>out.reduce((a,r)=>a+f(r),0)/n,p95=a=>a.sort((x,y)=>x-y)[Math.min(a.length-1,Math.floor(a.length*.95))];const sev={};out.forEach(r=>{const a=r.X.ax||{};['critical','serious','moderate','minor'].forEach(k=>sev[k]=Math.max(sev[k]||0,a[k]||0))});
 console.log('ABLAUF  Erfolg '+Math.round(ok.length/n*100)+' % · Schritt-Effizienz '+avg(r=>r.X.eff).toFixed(2)+' · Lostness '+avg(r=>r.X.lost).toFixed(2)+' (über 0,4: '+out.filter(r=>r.X.lost>.4).length+') · Sackgassen '+out.filter(r=>!r.fail&&r.A===0).length+' · Skriptfehler '+out.reduce((a,r)=>a+r.X.perr,0)+' · KLM im Mittel '+avg(r=>r.X.klm).toFixed(1)+' s');
 console.log('TECHNIK LCP p95 '+p95(out.map(r=>r.X.lcp))+' ms · INP p95 '+p95(out.map(r=>r.X.inp))+' ms (über 200: '+out.filter(r=>r.X.inp>200).length+') · CLS max '+Math.max(...out.map(r=>r.X.cls)));
 {const D={};out.forEach(r=>Object.keys(r.X.dz||{}).forEach(k=>{(D[k]=D[k]||[]).push(r.id)}));const R=require('./designregeln.js').REGELN;console.log('DESIGN  Regeln mit Fundstellen am Ort der Entscheidung: '+(Object.keys(D).length?'':'keine'));Object.keys(R).forEach(k=>{if(D[k])console.log('        '+k+' '+R[k][0]+': '+D[k].length+' Szenarien ('+D[k].slice(0,6).join(', ')+(D[k].length>6?' …':'')+')')})}
 console.log('AXE     je Ansicht höchstens: critical '+sev.critical+' · serious '+sev.serious+' · moderate '+sev.moderate+' · minor '+sev.minor);const ids={};out.forEach(r=>((r.X.ax||{}).ids||[]).forEach(x=>{const[i,im]=x.split(':');ids[i+' ('+im+')']=(ids[i+' ('+im+')']||0)+1}));console.log('        Regeln: '+Object.entries(ids).map(([k,v])=>k+' in '+v+' Ansichten').join(', '))}
if(!only.length)fs.writeFileSync(process.argv[4]||'stand.json',JSON.stringify({mean,out},null,1))})()
