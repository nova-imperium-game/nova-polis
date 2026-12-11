// Bewertet jede Ansicht der Bildschirmfotos (screenshots/<gerät>/manifest.json) nach dem Designsystem:
// D1–D13 mit designregeln.js, D14/D15/D23 mit axe-core (WCAG 2.2 A und AA), D16–D19 und D24 mit proben.js.
// Aufruf: [TEIL=k/n] node bewertung.js [d|t|m] [aus.json] [datei]   Ergebnis je Regel: Ansichten, Fundstellen, Beispiele.
const {chromium}=require('playwright');const path=require('path');const fs=require('fs');
const {REGELN,pruefe}=require('./designregeln.js');const {proben}=require('./proben.js');const {neueSeite,oeffne}=require('./ansicht.js');
const dev=process.argv[2]||'d',out=process.argv[3],file=path.resolve(process.argv[4]||path.join(__dirname,'../build/full_t.html'));
const AXE=fs.readFileSync(process.env.AXE||require.resolve('axe-core/axe.min.js'),'utf8');
const MAN=JSON.parse(fs.readFileSync(process.env.MAN||path.join(__dirname,'../screenshots',dev,'manifest.json'),'utf8'));
const AXE_MAP={'color-contrast':'D15','target-size':'D1'};const axeRegel=id=>AXE_MAP[id]||(/aria|name|label|role|button-name|link-name|list|tabindex/.test(id)?'D23':'D14');
(async()=>{let b=await chromium.launch(),p=await neueSeite(b,dev);const R=[];
 /* Stürzt die Seite ab ("Target page ... closed"), startet der Browser neu und die Ansicht wird einmal wiederholt; sonst scheitern alle folgenden Ansichten. */
 const neu=async()=>{try{await b.close()}catch(e){}b=await chromium.launch();p=await neueSeite(b,dev)};
 /* TEIL=k/n bewertet nur jede n-te Ansicht ab k (parallele Läufe, zusammengeführt von regeltest.js). */
 const [tk,tn]=(process.env.TEIL||'0/1').split('/').map(Number);
 for(const [i,s] of MAN.shots.entries()){if(/bauteilkatalog/i.test(s.title)||i%tn!==tk)continue;
  let fehler=null;for(let v=0;v<2;v++){try{if(p.isClosed())await neu();await oeffne(p,file,s.steps);fehler=null;break}catch(e){fehler=e;await neu()}}
  if(fehler){R.push({title:s.title,file:s.file,error:String(fehler).slice(0,200)});continue}
  const root=await p.evaluate(()=>{document.querySelectorAll('[data-bwroot]').forEach(e=>e.removeAttribute('data-bwroot'));const w=[...document.querySelectorAll('#wins > *')].filter(e=>e.getClientRects().length).pop();if(!w)return 'body';w.setAttribute('data-bwroot','');return '[data-bwroot]'}); // letztes sichtbares Fenster; angedockte, am Handy verborgene Fenster liegen auch in #wins
  await p.evaluate(src=>{if(!window.axe){const sc=document.createElement('script');sc.textContent=src;document.head.appendChild(sc)}},AXE);
  if(!(await p.evaluate(()=>!!window.__pruefe)))await p.addScriptTag({content:'window.__pruefe='+pruefe.toString()+';window.__proben='+proben.toString()});
  let d=null,dErr=null;for(let v=0;v<2&&!d;v++)d=await p.evaluate(([r,m])=>window.__pruefe(r,m,true),[root,dev!=='d']).catch(e=>{dErr=String(e).slice(0,200);return null});
  if(!d){R.push({title:s.title,file:s.file,error:'designregeln: '+dErr});continue}
  const pr=await p.evaluate(r=>window.__proben(r),root).catch(e=>({err:String(e)}));
  const ax=await p.evaluate(async r=>{const res=await window.axe.run({include:[[r]]},{runOnly:{type:'tag',values:['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa']},resultTypes:['violations']});const karte=x=>{try{const e=document.querySelector(x.target.join(' '));return e&&e.closest('[data-karte]')}catch(_){return false}};/* D26 ersetzt D1 für Kartenfelder: target-size in [data-karte] zählt dort */for(const v of res.violations)if(v.id==='target-size')v.nodes=v.nodes.filter(x=>!karte(x));return res.violations.filter(v=>v.nodes.length).map(v=>({id:v.id,impact:v.impact,n:v.nodes.length,ex:v.nodes.slice(0,3).map(x=>x.target.join(' '))}))},root).catch(e=>[{id:'axe-error',impact:'?',n:0,ex:[String(e).slice(0,100)]}]);
  const V={};if(d&&d.V)for(const k in d.V)V[k]=d.V[k];for(const k in pr)if(Array.isArray(pr[k])&&pr[k].length)V[k]=(V[k]||[]).concat(pr[k]);
  for(const a of ax){const k=axeRegel(a.id);V[k]=(V[k]||[]).concat(a.ex.map(x=>a.id+' ('+a.impact+') '+x))}
  R.push({title:s.title,file:s.file,V,axe:ax})}
 const sum={};for(const r of R)for(const k in (r.V||{})){const s=sum[k]=sum[k]||{views:0,places:0,unique:new Set(),worst:[]};s.views++;s.places+=r.V[k].length;r.V[k].forEach(x=>s.unique.add(String(x)));s.worst.push([r.V[k].length,r.title])}
 for(const k in sum){sum[k].unique=sum[k].unique.size}for(const k in sum)sum[k].worst=sum[k].worst.sort((a,b)=>b[0]-a[0]).slice(0,5).map(x=>x[1]+' ('+x[0]+')');
 const axeSum={};for(const r of R)for(const a of r.axe||[]){const s=axeSum[a.id]=axeSum[a.id]||{impact:a.impact,views:0,nodes:0};s.views++;s.nodes+=a.n}
 const res={device:dev,views:R.length,errors:R.filter(r=>r.error).length,rules:sum,axe:axeSum,results:R};
 if(out)fs.writeFileSync(out,JSON.stringify(res,null,1));
 console.log(dev,R.length,'Ansichten');Object.keys(sum).sort((a,b)=>parseInt(a.slice(1))-parseInt(b.slice(1))).forEach(k=>console.log(k.padEnd(4),String(sum[k].views).padStart(4),'Ansichten',String(sum[k].places).padStart(5),'Stellen,',String(sum[k].unique).padStart(4),'verschiedene ·',sum[k].worst.slice(0,3).join(' ; ')));
 console.log('axe:',Object.entries(axeSum).map(([k,v])=>k+' '+v.impact+' '+v.views+'/'+v.nodes).join(' | '));await b.close();process.exit(0)})();
