// Proben für die Regeln D15 bis D25, die im Browser laufen (window.__proben(wurzelSelektor)).
// Jede Probe liefert eine Liste von Fundstellen „Text des Elements · Wert“.
function proben(rootSel){
 const roots=[...document.querySelectorAll(rootSel)];const vis=e=>{const r=e.getBoundingClientRect();const cs=getComputedStyle(e);return r.width>0&&r.height>0&&cs.visibility!=='hidden'&&cs.display!=='none'&&r.bottom>0&&r.top<innerHeight};
 const lab=e=>((e.getAttribute('aria-label')||e.innerText||e.value||e.tagName).trim().replace(/\s+/g,' ').slice(0,40));
 const rgb=s=>{const m=s.match(/rgba?\(([^)]+)\)/);if(!m)return null;const v=m[1].split(/[ ,/]+/).filter(Boolean).map(Number);return {r:v[0],g:v[1],b:v[2],a:v.length>3?v[3]:1}};
 const lum=c=>[c.r,c.g,c.b].map(v=>v/255).map(v=>v<=.03928?v/12.92:Math.pow((v+.055)/1.055,2.4)).reduce((s,v,i)=>s+v*[.2126,.7152,.0722][i],0);
 const cr=(a,b)=>{const x=lum(a),y=lum(b);return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)};
 const bgOf=e=>{for(let n=e;n&&n.nodeType===1;n=n.parentElement){const cs=getComputedStyle(n);if(cs.backgroundImage&&cs.backgroundImage!=='none')return null;const c=rgb(cs.backgroundColor);if(c&&c.a>0.95)return c}return {r:13,g:10,b:8,a:1}};
 const ctrlSel='button,a[href],input,select,textarea,[role=button],[role=tab],[tabindex]:not([tabindex="-1"])';
 const ctrls=roots.flatMap(r=>[...r.querySelectorAll(ctrlSel)]).filter(vis);
 const V={D16:[],D17:[],D18:[],D19:[],D24:[]};
 // D16: Hat ein Bedienelement einen Rahmen oder eine eigene Fläche, hebt sich eins davon mit mindestens 3:1 ab.
 // Elemente mit Verlauf als Fläche oder auf einem Verlauf werden noch nicht geprüft [U].
 for(const e of ctrls){if(e.matches('.pln,.lnk,a,:disabled,[aria-disabled=true]'))continue; // gesperrte Elemente nimmt WCAG 1.4.11 aus
  const cs=getComputedStyle(e);const around=bgOf(e.parentElement);if(!around)continue;const own=(cs.backgroundImage==='none')?rgb(cs.backgroundColor):null;
  const bw=parseFloat(cs.borderTopWidth)||0,bc=rgb(cs.borderTopColor);if(bw===0&&(!own||own.a<0.05))continue; // nur Text: WCAG 1.4.11 verlangt keine Grenze
  const okBorder=bw>0&&bc&&bc.a>0.5&&cr(bc,around)>=3;const okFill=own&&own.a>0.95&&cr(own,around)>=3;
  if(!okBorder&&!okFill&&cs.backgroundImage==='none')V.D16.push(lab(e)+' · Rahmen '+(bw&&bc?cr(bc,around).toFixed(1):'–')+':1')}
 // D17: Fokus sichtbar (Umriss oder Schatten ändert sich beim Fokus mit der Tastatur).
 for(const e of ctrls.slice(0,60)){const a=getComputedStyle(e);const before=a.outlineStyle+a.outlineWidth+a.boxShadow+a.borderTopColor;e.focus({preventScroll:true});const b=getComputedStyle(e);const after=b.outlineStyle+b.outlineWidth+b.boxShadow+b.borderTopColor;if(document.activeElement===e&&before===after)V.D17.push(lab(e));e.blur()}
 // D18: Elemente mit Aktion (data-n, onclick), die nicht mit der Tastatur erreichbar sind.
 for(const e of roots.flatMap(r=>[...r.querySelectorAll('[data-n],[onclick]')]).filter(vis)){if(e.matches('button,a[href],input,select,textarea,summary')||e.tabIndex>=0)continue;/* Roving tabindex (APG): ein Glied einer Gruppe gleicher Aktionen mit tabindex -1 ist erreichbar, wenn ein Nachbar in der Tab-Reihenfolge steht und die Pfeiltasten weiterführen. */if(e.hasAttribute('role')&&e.getAttribute('tabindex')==='-1'&&[...e.parentNode.children].some(x=>x!==e&&x.dataset&&x.dataset.n===e.dataset.n&&x.tabIndex>=0))continue;V.D18.push(e.tagName.toLowerCase()+' '+lab(e))}
 // D19: Animationen, die bei reduzierter Bewegung länger als 0,2 s oder endlos laufen.
 for(const an of document.getAnimations()){const t=an.effect&&an.effect.getTiming&&an.effect.getTiming();const el=an.effect&&an.effect.target;if(!t||!el||!vis(el))continue;if(!roots.some(r=>r.contains(el)))continue;if(t.iterations===Infinity||(t.duration||0)>200)V.D19.push((an.animationName||'Animation')+' an '+lab(el))}
 // D24: abgeschnittener Text (Auslassungspunkte oder versteckter Überlauf).
 for(const e of roots.flatMap(r=>[...r.querySelectorAll('*')]).filter(vis)){const cs=getComputedStyle(e);if(e.children.length||!e.textContent.trim())continue;if(e.closest('.sr,.sr-only,.visually-hidden'))continue;if(e.closest('[data-ausnahme~="D24"]'))continue; // begründete Ausnahme, okf/design/exceptions.md
   // nur für Vorleseprogramme, absichtlich unsichtbar
  if((cs.textOverflow==='ellipsis'||cs.overflow==='hidden'||cs.overflowX==='hidden')&&e.scrollWidth>e.clientWidth+1)V.D24.push(lab(e))}
 for(const k in V)V[k]=[...new Set(V[k])];return V}
module.exports={proben};
