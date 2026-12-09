// Deterministischer Test: Keine Kartenebene springt in der Deckkraft, wenn man einen Zoomschritt macht.
// Regel: Über den ganzen Zoombereich ändert ein Schritt (Faktor 1,1, ein Mausrad-Raster) die Deckkraft einer Ebene um höchstens 0,2, und an den Rändern des Bereichs ist sie 0 oder ihr Sockelwert.
// Aufruf: node zoomtest.js [datei]   Ende mit Code 1, wenn eine Ebene springt.
const {chromium}=require('playwright');const path=require('path');const file=path.resolve(process.argv[2]||path.join(__dirname,'../build/full_t.html'));
(async()=>{const b=await chromium.launch();const p=await b.newPage();await p.goto('file://'+file);await p.waitForTimeout(1200);
const R=await p.evaluate(()=>{const {ZFADE,zFade}=window.__zf;const out=[];for(const n of Object.keys(ZFADE)){let prev=zFade(n,.2),worst=0,at=0,max=0;for(let k=.2;k<400;k*=1.1){const v=zFade(n,k);if(Math.abs(v-prev)>worst){worst=Math.abs(v-prev);at=k}max=Math.max(max,v);prev=v}out.push({n,worst:+worst.toFixed(3),at:+at.toFixed(2),start:zFade(n,.2),max,end:zFade(n,399),floor:ZFADE[n][4]})}return out});
let bad=0;R.forEach(r=>{const ok=r.worst<=.2&&r.start===0&&r.max===1&&r.end===r.floor;if(!ok)bad++;console.log((ok?'ok   ':'FEHLT')+' '+r.n.padEnd(7)+' größter Sprung '+r.worst+' bei Zoom '+r.at+' · Anfang '+r.start+' · Maximum '+r.max+' · Ende '+r.end)});
console.log(bad?bad+' Ebenen springen':'Alle '+R.length+' Ebenen blenden weich');await b.close();process.exit(bad?1:0)})()
