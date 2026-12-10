// Designsystem-Regeln als deterministische Prüfungen. Jede Regel hat eine Kennung (D1 ...), einen Grenzwert und eine Quelle.
// pruefe(rootSelector, mobil) läuft im Browser und gibt je Regel die Fundstellen zurück. Kein Zufall, keine Zeit: gleicher Stand, gleiches Ergebnis.
const REGELN={
 D1:['Zielgröße','Jeder Knopf ist mindestens 24 × 24 CSS-Pixel groß, am Handy 44 hoch','WCAG 2.2, 2.5.8 (AA) und 2.5.5 (AAA)'],
 D2:['Abstand','Benachbarte Knöpfe liegen aneinander (0) oder haben mindestens 8 Pixel Abstand, nie 1 bis 7','WCAG 2.2, 2.5.8 Abstandsregel; eigenes Raster'],
 D3:['Raster','Abstände bis 48 Pixel zwischen Knöpfen einer Reihe sind Vielfache von 4 Pixel; größere Lücken kommen aus der Ausrichtung, nicht aus dem Abstand','eigenes 4er-Raster [V]'],
 D4:['Ein Hauptknopf','Je Ansicht höchstens ein hervorgehobener Hauptknopf','Carbon: Each page should have only one primary button'],
 D5:['Anzahl in der Gruppe','Eine Knopfreihe hat höchstens 3 Knöpfe, darüber ein Menü oder Reiter','Carbon: Gruppen für zwei oder drei Aktionen'],
 D6:['Anzahl der Aktionen','Eine Aktionsliste hat höchstens 7 Zeilen, eine Ansicht höchstens 24 Knöpfe','Hick, eigener Grenzwert [V]'],
 D7:['Platz des Hauptknopfs','In einer Reihe steht der Hauptknopf am Rand, nie in der Mitte','Carbon, NN/g: Konvention schlägt Einzelfall'],
 D8:['Beschriftung','Der Knopf nennt die Handlung: kein bloßes OK, Ja, Weiter. Höchstens 4 Wörter','NN/g: Labels sagen, was die Aktion tut'],
 D9:['Keine doppelte Information','Keine Folge von 4 oder mehr Wörtern steht zweimal in derselben Ansicht','Eigner 2026-12-09'],
 D10:['Gefährliche Aktion','Ein zerstörender Knopf ist nicht der Hauptknopf und hat mindestens 16 Pixel Abstand zum nächsten Knopf','NN/g: gefährliche Aktion nie als Standard'],
 D11:['Gleiche Breite im Stapel','Übereinander stehende Knöpfe einer Gruppe haben dieselbe linke Kante und Breite','Carbon: same width'],
 D26:['Kartenfeld','Ein Feld einer Karte ist an der kürzeren Seite mindestens 24 Pixel groß, auf Touchgeräten 44; Abstand, Anzahl und Raster der Knopfregeln gelten für Kartenfelder nicht','Eigner 2026-12-10; Werte wie D1 [V]'],
 D12:['Schrift','Keine Schrift unter 12 Pixel, höchstens 6 Schriftgrößen je Ansicht','eigene Skala [V]']};
function pruefe(sel,mobil,ohneKopf){
 const root=[...document.querySelectorAll(sel)].filter(e=>e.getClientRects().length).pop();if(!root)return null;
 const vis=e=>{const r=e.getBoundingClientRect();if(r.width<1||r.height<1)return false;const s=getComputedStyle(e);return s.visibility!=='hidden'&&+s.opacity>.05};
 const rr=root.getBoundingClientRect(),inView=e=>{const r=e.getBoundingClientRect();return r.bottom>rr.top&&r.top<rr.bottom&&r.right>rr.left&&r.left<rr.right};
 const B=[...root.querySelectorAll('button,[role=button],a[href],select,input:not([type=hidden])')].filter(vis).filter(e=>!e.closest('[data-karte]')).filter(e=>ohneKopf?!e.closest('.ph')&&!/^(Vollbild|Anheften|Minimieren|Schließen|Wiederherstellen|Lösen)$/.test(e.getAttribute('aria-label')||''):true).filter(e=>{if(!e.matches('.lnk,.pln,.gc,a'))return true;const d=getComputedStyle(e).display;return!(d==='inline'||d==='inline-block')}),lab=e=>(e.innerText||e.getAttribute('aria-label')||e.title||'').replace(/\s+/g,' ').trim().slice(0,40),R=e=>e.getBoundingClientRect(),V={};const add=(k,t)=>{(V[k]=V[k]||[]).push(t)};
 // D26: Felder einer Karte ([data-karte]) stehen nach der Geometrie der Karte, nicht als Knöpfe; für sie gelten D1 bis D7 und D11 nicht, sondern eine Mindestgröße (kürzere Seite des Felds).
 for(const e of [...root.querySelectorAll('[data-karte] [role=button],[data-karte] button')].filter(vis)){const r=e.getBoundingClientRect(),m=Math.min(r.width,r.height),lim=mobil?44:24;if(m<lim-.5)add('D26',lab(e)+' '+Math.round(r.width)+'×'+Math.round(r.height))}
 const prim=e=>e.matches('.btn.primary,.arow.pri');
 B.forEach(e=>{const r=e.matches('input[type=checkbox],input[type=radio]')&&e.closest('label')?R(e.closest('label')):R(e),minH=mobil?44:24;if(r.width<24-.5||r.height<minH-.5)add('D1',lab(e)+' '+Math.round(r.width)+'×'+Math.round(r.height))});
 // Reihen: gleiche Eltern, senkrechte Überlappung
 const groups=new Map();B.forEach(e=>{const p=e.parentElement;if(!groups.has(p))groups.set(p,[]);groups.get(p).push(e)});
 groups.forEach(G=>{if(G.length<2)return;const rows=[];G.slice().sort((a,b)=>R(a).top-R(b).top||R(a).left-R(b).left).forEach(e=>{const r=R(e),row=rows.find(w=>Math.abs(R(w[0]).top-r.top)<Math.min(r.height,R(w[0]).height)*.5);row?row.push(e):rows.push([e])});
  rows.forEach(w=>{w.sort((a,b)=>R(a).left-R(b).left);for(let i=1;i<w.length;i++){const g=R(w[i]).left-R(w[i-1]).right;if(g>.5&&g<7.5)add('D2',lab(w[i-1])+' | '+lab(w[i])+' '+g.toFixed(1)+' px');else if(g>=7.5&&g<=48&&Math.abs(g/4-Math.round(g/4))>.13)add('D3',lab(w[i-1])+' | '+lab(w[i])+' '+g.toFixed(1)+' px')}
   const tabs=w[0].closest('[role=tablist],.tabsw,.ltabs,.ubq,.pre')||w.every(e=>e.matches('[data-wtab],[data-tab],[data-ltab],.chip2,[aria-pressed]'));if(w.length>3&&!tabs)add('D5',w.length+' Knöpfe: '+w.slice(0,4).map(lab).join(' | '));
   const pi=w.findIndex(prim);if(w.length>2&&pi>0&&pi<w.length-1)add('D7','Hauptknopf in der Mitte: '+w.map(lab).join(' | '))});
  if(rows.length>1&&rows.every(w=>w.length===1)){const L=rows.map(w=>R(w[0]));if(L.some(r=>Math.abs(r.left-L[0].left)>1.5||Math.abs(r.width-L[0].width)>1.5))add('D11',rows.slice(0,3).map(w=>lab(w[0])+' '+Math.round(R(w[0]).width)).join(' | '))}
  for(let i=1;i<rows.length;i++){const g=R(rows[i][0]).top-R(rows[i-1][0]).bottom;if(g>.5&&g<7.5&&g<40)add('D2','übereinander: '+lab(rows[i-1][0])+' | '+lab(rows[i][0])+' '+g.toFixed(1)+' px')}});
 const P=B.filter(prim).filter(inView);if(P.length>1)add('D4',P.length+' Hauptknöpfe: '+P.slice(0,4).map(lab).join(' | '));
 const lists=new Map();B.filter(e=>e.matches('.arow')).forEach(e=>{const p=e.parentElement;lists.set(p,(lists.get(p)||0)+1)});lists.forEach(n=>{if(n>7)add('D6','Aktionsliste mit '+n+' Zeilen')});const nb=B.filter(inView).length;if(nb>24)add('D6',nb+' Knöpfe sichtbar');
 B.forEach(e=>{const t=(e.innerText||'').replace(/\s+/g,' ').trim(),own=e.matches('.arow')?(e.querySelector('b')||e).innerText.trim():t;if(/^(ok|ja|nein|weiter|los|senden)$/i.test(own))add('D8','nichtssagend: '+own);else if(e.matches('.btn')&&own.split(' ').length>4&&!e.querySelector('small,span.note'))add('D8','zu lang: '+own.slice(0,50))});
 // D9 doppelte Wortfolgen außerhalb von Knöpfen, Tabellenzellen und Listenzeilen gleicher Art
 {const tw=document.createTreeWalker(root,NodeFilter.SHOW_TEXT),seen=new Map(),hit=new Set();let n;while(n=tw.nextNode()){const pe=n.parentElement;if(!pe||!vis(pe)||pe.closest('button,[role=button],th,select,option,.tabsw,.ltabs,[aria-hidden=true]'))continue;const w=n.nodeValue.replace(/\s+/g,' ').trim().toLowerCase().split(' ').filter(Boolean);for(let i=0;i+4<=w.length;i++){const g=w.slice(i,i+4).join(' ');if(g.length<16||/^\d|\d$/.test(g)&&g.replace(/[^a-zäöüß]/g,'').length<10)continue;const RK='.drow,.ndlg,.te,.card,tr,li,.arow,.wzlock,.grr,.vws,.socrow,.pc,.carr',kind=e=>e&&RK.split(',').find(k=>e.matches(k)),blk=pe.closest(RK)||pe;if(seen.has(g)&&seen.get(g)!==n&&!hit.has(g)){const b0=seen.get(g).parentElement.closest(RK);if(!(b0&&pe.closest(RK)&&b0!==blk&&kind(b0)===kind(blk))){hit.add(g)}}if(!seen.has(g))seen.set(g,n)}}
  const H=[...hit];const merged=[];H.forEach(g=>{if(!merged.some(m=>m.includes(g.split(' ').slice(0,3).join(' '))))merged.push(g)});merged.slice(0,6).forEach(g=>add('D9','„'+g+'“'))}
 B.forEach(e=>{const t=lab(e);if(/auflösen|löschen|abreißen|austreten|entlassen|verstoßen|hinrichten|aufgeben|zerlegen|kündigen/i.test(t)){if(prim(e))add('D10','Hauptknopf zerstört: '+t);const r=R(e),near=B.find(o=>o!==e&&!/auflösen|löschen|abreißen|austreten|entlassen|zerlegen/i.test(lab(o))&&Math.abs(R(o).top-r.top)<r.height*.5&&Math.min(Math.abs(R(o).right-r.left),Math.abs(R(o).left-r.right))<15.5);if(near)add('D10',t+' direkt neben '+lab(near))}});
 {const fs=new Map();const tw=document.createTreeWalker(root,NodeFilter.SHOW_TEXT);let n;while(n=tw.nextNode()){const pe=n.parentElement;if(!pe||!n.nodeValue.trim()||!vis(pe)||pe.closest('svg,[aria-hidden=true]'))continue;const s=Math.round(parseFloat(getComputedStyle(pe).fontSize)*2)/2;if(!fs.has(s))fs.set(s,n.nodeValue.trim().slice(0,24))}
  [...fs.keys()].filter(s=>s<12).forEach(s=>add('D12',s+' px: „'+fs.get(s)+'“'));if(fs.size>6)add('D12',fs.size+' Schriftgrößen: '+[...fs.keys()].sort((a,b)=>a-b).join(', '))}
 return{n:B.length,V}}
module.exports={REGELN,pruefe};
