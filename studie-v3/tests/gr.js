// Gesetze an einem Ort (Eigner, 2026-12-10): „Das Reich“ hat keinen Reiter „Regeln“ mehr, „Hof und Politik → Gesetze“ zeigt die Gesetze des Reiches und die vier Verwaltungsgesetze, gilt/aus schaltet sie, die Maßnahmen je Welt stehen im Reiter „Welten“.
// Aufruf: node gr.js [d|t|m]. Code 1, wenn eine Prüfung fehlschlägt.
const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT,{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const dev=process.argv[2]||'d',VP=dev==='m'?{width:390,height:800}:dev==='t'?{width:820,height:1180}:{width:1400,height:900};
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:VP,hasTouch:dev!=='d',isMobile:dev==='m'});const errs=[];p.on('pageerror',e=>errs.push(e.message));
await p.goto('file://'+STUDY_T);await p.waitForTimeout(1200);const ev=(f,a)=>p.evaluate(f,a);
await ev(()=>window.__d.setStage(12,true));await p.waitForTimeout(1200);await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(400);
const R=[];const ok=(n,c,v)=>{R.push([n,!!c]);console.log((c?'ok     ':'FEHLER ')+n+(v!==undefined?'  ['+v+']':''))};
await ev(()=>window.__d.openWin('reich',{}));await p.waitForTimeout(400);
const rt=await ev(()=>[...document.querySelectorAll('.win [data-wtab]')].map(b=>b.innerText.trim().toLowerCase()));ok('Das Reich ohne Reiter „Regeln“',rt.length===3&&!rt.some(t=>/regel/.test(t)),rt.join(','));
ok('Das Reich nennt keine „Regeln“ mehr',await ev(()=>!/Regeln/.test([...document.querySelectorAll('.win')].map(w=>w.innerText).join(' '))));
await ev(()=>window.__d.openWin('politik',{}));await p.waitForTimeout(300);await ev(()=>{const w=[...document.querySelectorAll('.win')].find(x=>/Hof und Politik/.test((x.querySelector('h2')||{}).textContent||''));w.querySelector('[data-wtab="gesetz"]').click()});await p.waitForTimeout(400);
const n=await ev(()=>({law:document.querySelectorAll('.win [data-n="polaw"]').length,vgz:document.querySelectorAll('.win .vgz').length}));ok('Gesetze des Reiches und vier Verwaltungsgesetze an einem Ort',n.law>0&&n.vgz===4,JSON.stringify(n));
ok('Gesetze ohne Maßnahmen je Welt',await ev(()=>!document.querySelector('.win [data-n="pogift"]')));
const st=k=>ev(k=>document.querySelector('.win .vgz[data-vgz="'+k+'"] [aria-pressed="true"]').innerText.trim().toLowerCase(),k);
const a=await st('quiet');await ev(()=>document.querySelector('.win [data-n="vgz"][data-a="quiet:1"]').click());await p.waitForTimeout(300);const b1=await st('quiet');
ok('gilt erlässt das Gesetz',a==='aus'&&b1==='gilt',a+' auf '+b1);
await ev(()=>document.querySelector('.win [data-n="vgz"][data-a="quiet:0"]').click());await p.waitForTimeout(300);ok('aus hebt es wieder auf',(await st('quiet'))==='aus');
ok('Jedes Verwaltungsgesetz ist eine Gruppe mit Namen',await ev(()=>[...document.querySelectorAll('.win .vgz .seg')].every(s=>s.getAttribute('role')==='group'&&s.getAttribute('aria-label'))));
const small=await ev(min=>[...document.querySelectorAll('.win .vgz button')].filter(x=>x.getBoundingClientRect().height<min).length,dev==='m'?44:24);ok('Ziele groß genug',small===0,small+' zu klein');
await ev(()=>{const w=[...document.querySelectorAll('.win')].find(x=>/Hof und Politik/.test((x.querySelector('h2')||{}).textContent||''));w.querySelector('[data-wtab="welten"]').click()});await p.waitForTimeout(400);
const wm=await ev(()=>({gift:document.querySelectorAll('.win [data-n="pogift"]').length,form:document.querySelectorAll('.win [data-n="poform"]').length}));ok('Maßnahmen stehen bei jeder Welt im Reiter Welten',wm.gift>0&&wm.form===wm.gift*4,JSON.stringify(wm));
ok('Keine Skriptfehler',errs.length===0,errs.slice(0,3).join(' | '));
await p.screenshot({path:OUT+'/gr_'+dev+'.png'});const k=R.filter(r=>r[1]).length;console.log('gr '+dev+': '+k+' von '+R.length+' Prüfungen gelten');await b.close();process.exit(k===R.length?0:1)})();
