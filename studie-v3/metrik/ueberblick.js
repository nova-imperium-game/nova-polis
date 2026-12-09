// Kennzahl "Überblicksreife" (0 bis 100) für Fragen ohne klares Ziel.
// 50 Punkte: Bündelung = größter Anteil der Antwort, der an EINEM Ort steht.
// 30 Punkte: Abdeckung = Anteil der Antwort, der überhaupt an den naheliegenden Orten steht.
// 20 Punkte: Orte bis zur Antwort (1 Ort voll, ab 5 Orten null), gerechnet als kleinste Auswahl von Orten, die alles Gefundene abdeckt.
const {chromium}=require('playwright');const path=require('path');const fs=require('fs');const FR=require('./fragen.js');const file=path.resolve(process.argv[2]||path.join(__dirname,'../build/full_t.html'));
const lin=(v,a,b)=>Math.max(0,Math.min(1,(b-v)/(b-a)));
(async()=>{const b=await chromium.launch();const out=[];
for(const f of FR){const places=[];
 for(const [name,steps,surf] of f.orte){const p=await b.newPage({viewport:{width:1400,height:900}});await p.goto('file://'+file);await p.waitForTimeout(1200);await p.evaluate(()=>window.__d.setStage(12,true));await p.waitForTimeout(1400);await p.evaluate(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));
  let clicks=0,fail='';
  for(const st of steps){if(fail)break;
   if(st.win){const ok=await p.evaluate(t=>{if(!window.__d.WT[t])return false;window.__d.openWin(t,{});return true},st.win);if(!ok)fail='kein Fenster';clicks+=2}
   else if(st.pt){await p.evaluate(q=>{window.__d.flyTo(q[0],q[1],q[2],1)},st.pt);await p.waitForTimeout(1800);const pos=await p.evaluate(()=>{const c=document.querySelector('#map canvas,canvas#map,canvas');const r=c.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}});await p.mouse.click(pos.x,pos.y);clicks++}
   else if(st.ring){await p.evaluate(k=>{const d=window.__d,q=d.SYSP[k];d.flyTo(q.x,q.y,3.2,1)},st.ring);clicks++;await p.waitForTimeout(1800);const pos=await p.evaluate(k=>{const[g,s0]=k.split(':').map(Number),x=(window.__d.hits||[]).find(e=>e.t==='sys'&&e.g===g&&e.s===s0);return x?{x:x.x,y:x.y}:null},st.ring);if(pos){await p.mouse.click(pos.x+13,pos.y);clicks++}else fail='kein System'}
   else{const pos=await p.evaluate(({t,inn,q,row})=>{const vis=e=>e.getClientRects().length>0&&getComputedStyle(e).visibility!=='hidden';if(q){const e=[...document.querySelectorAll(q)].filter(vis)[0];if(!e)return null;const r=e.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}}const root=inn?[...document.querySelectorAll(inn)].filter(vis).pop():document;if(!root)return null;
     if(row){const re=new RegExp(row,'i');const btn=[...root.querySelectorAll('button')].filter(vis).filter(b=>/^(öffnen|ansehen)$/i.test(b.innerText.trim())).find(b=>{const e=b.closest('.drow,.ndlg,.te,.card')||b.parentElement;return e&&re.test(e.innerText)});if(!btn)return null;btn.scrollIntoView({block:'nearest'});const r=btn.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}}
     const re=new RegExp(t,'i');const c=[...root.querySelectorAll('button,[data-n],[data-tab],summary,a,.wc')].filter(vis).filter(e=>re.test((e.innerText||'').trim()));c.sort((a,b)=>a.innerText.length-b.innerText.length);const e=c[0];if(!e)return null;e.scrollIntoView({block:'nearest'});const r=e.getBoundingClientRect();return{x:r.left+r.width/2,y:r.top+r.height/2}},{t:st.c,inn:st.in,q:st.q,row:st.row});
    if(!pos)fail='Schritt fehlt';else{await p.mouse.click(pos.x,pos.y);clicks++}}
   await p.waitForTimeout(st.w||600)}
  const r=fail?null:await p.evaluate(({surf,fx})=>{const vis=e=>e.getClientRects().length>0;const el=[...document.querySelectorAll(surf)].filter(vis).pop();if(!el)return null;const t=el.innerText||'';return{found:fx.map(x=>new RegExp(x[0],x[1]).test(t)),words:t.split(/\s+/).filter(Boolean).length}},{surf,fx:f.fx.map(x=>[x[1].source,x[1].flags])});
  places.push({name,clicks,found:r?r.found:f.fx.map(()=>false),words:r?r.words:0,fail:fail||(r?'':'Stelle fehlt')});await p.close()}
 const n=f.fx.length,cov=f.fx.map((_,i)=>places.some(pl=>pl.found[i])),covN=cov.filter(Boolean).length;const best=places.slice().sort((a,b)=>b.found.filter(Boolean).length-a.found.filter(Boolean).length)[0];
 // kleinste Auswahl (gierig)
 const need=new Set(cov.map((c,i)=>c?i:-1).filter(i=>i>=0)),chosen=[];while(need.size){let bp=null,bn=0;places.forEach(pl=>{const k=[...need].filter(i=>pl.found[i]).length;if(k>bn){bn=k;bp=pl}});if(!bp)break;chosen.push(bp);[...need].forEach(i=>{if(bp.found[i])need.delete(i)})}
 const B=best.found.filter(Boolean).length/n,C=covN/n,O=chosen.length||5,score=Math.round(50*B+30*C+20*lin(O,1,5));
 out.push({id:f.id,q:f.q,score,buendel:Math.round(B*100),abdeckung:Math.round(C*100),orte:chosen.length,klicks:chosen.reduce((a,p)=>a+p.clicks,0),woerter:chosen.reduce((a,p)=>a+p.words,0),bester:best.name,weg:chosen.map(p=>p.name),fehlt:f.fx.filter((_,i)=>!cov[i]).map(x=>x[0])})}
await b.close();out.sort((a,b)=>a.score-b.score).forEach(r=>console.log(String(r.score).padStart(3)+'  '+r.id.padEnd(17)+` Bündelung ${r.buendel}% · Abdeckung ${r.abdeckung}% · Orte ${r.orte} · Klicks ${r.klicks} · Wörter ${r.woerter} · bester Ort: ${r.bester}`+(r.fehlt.length?' · nirgends: '+r.fehlt.join(', '):'')));
const mean=Math.round(out.reduce((a,r)=>a+r.score,0)/out.length*10)/10;console.log('ÜBERBLICKSREIFE '+mean+' von 100 über '+out.length+' Fragen · Orte im Mittel '+(out.reduce((a,r)=>a+r.orte,0)/out.length).toFixed(1));fs.writeFileSync(process.argv[3]||'ueberblick.json',JSON.stringify({mean,out},null,1))})()
