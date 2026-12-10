// Gesetzesflut (Abschnitt 87): Reiter Gesetze zeigt Zahl und Preis des nächsten Gesetzes, jedes Gesetz öffnet ein eigenes Fenster, die Rückfrage nennt Rat und Berater, ab dem dritten Gesetz murren sie und das Gesetz gilt trotzdem, Handy ohne Querscrollen.
// Aufruf: node gz.js [d|m]. Code 1, wenn eine Prüfung fehlschlägt.
const OUT=process.env.OUT||require('path').resolve(__dirname,'../build/out');require('fs').mkdirSync(OUT,{recursive:true});const STUDY_T=require('path').resolve(__dirname,'../build/full_t.html');
const dev=process.argv[2]||'d',VP=dev==='m'?{width:390,height:800}:{width:1400,height:900};
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage(dev==='m'?{viewport:VP,hasTouch:true,isMobile:true}:{viewport:VP});const errs=[];p.on('pageerror',e=>errs.push(e.message));
await p.goto('file://'+STUDY_T);await p.waitForTimeout(1200);const ev=(f,a)=>p.evaluate(f,a);
await ev(()=>window.__d.setStage(12,true));await p.waitForTimeout(1200);await ev(()=>document.querySelectorAll('button').forEach(b=>{if(/ALLE TIPPS AUS/i.test(b.innerText))b.click()}));await p.waitForTimeout(400);
const R=[];const ok=(n,c,v)=>{R.push([n,!!c]);console.log((c?'ok     ':'FEHLER ')+n+(v!==undefined?'  ['+v+']':''))};
const last=()=>ev(()=>{const w=[...document.querySelectorAll('#wins > *')].pop();return w?w.innerText:''});
await ev(()=>{window.__d.openWin('politik',{});document.querySelector('.win [data-wtab="gesetz"]').click()});await p.waitForTimeout(400);
let t=await last();ok('Reiter Gesetze zeigt die Zahl der Gesetze',/Gesetze in 8 Wochen: 0/.test(t));ok('und den Preis des nächsten Gesetzes',/Nächstes Gesetz: ohne Unmut/.test(t));
ok('jedes Gesetz hat ein eigenes Fenster',await ev(()=>document.querySelectorAll('[data-n="dtopen"][data-a^="gz:"]').length)>=5);
/* Drei Gesetze über das Fenster der Entscheidung, mit Rückfrage */
const enact=async(k,i)=>{await ev(k=>window.__d.NACT.dtopen('gz:'+k),k);await p.waitForTimeout(400);await ev(([k,i])=>{const e=[...document.querySelectorAll('#wins > *:last-child [data-n="polaw"]')].find(x=>x.dataset.a===k+':'+i);e.scrollIntoView();e.click()},[k,i]);await p.waitForTimeout(300);const q=await ev(()=>{const d=document.querySelector('dialog.dqm[open]');return d?d.innerText:''});await ev(()=>{const y=document.querySelector('dialog.dqm[open] #dqyes');y&&y.click()});await p.waitForTimeout(400);return q};
let q=await enact('steuer',2);ok('Rückfrage nennt Rat und Berater',/Rat und Berater/.test(q),q.replace(/\s+/g,' ').slice(0,90));
await enact('wehr',1);const o=await ev(()=>__sys.poCourt().map(c=>__sys.poOp(c)));t=await last();ok('Fenster zeigt den Preis des dritten Gesetzes vorher',/verlieren 3 Haltung/.test(t)&&/hält sich daran, mag es nicht/.test(t));
q=await enact('zoll',1);ok('Rückfrage nennt die Haltung, die es kostet',/verlieren 3 Haltung/.test(q));
const s=await ev(()=>({law:__sys.PO.law.zoll,o:__sys.poCourt().map(c=>__sys.poOp(c)),log:__sys.PO.log[0][0]}));
ok('das dritte Gesetz gilt',s.law===1);ok('Rat und Berater murren',/murren/.test(s.log),s.log);ok('die Haltung am Hof sinkt',s.o.every((v,i)=>v<o[i]),o.join('/')+' auf '+s.o.join('/'));
t=await last();ok('das Bild des Rates murrt',/murrt/.test(t));
await ev(()=>window.__d.NACT.dtopen('gz:flut'));await p.waitForTimeout(400);t=await last();ok('Flut-Fenster listet die Gesetze, die noch zählen',/Steuern:? hoch/.test(t)&&/Schutzzoll/.test(t)&&/8 Wochen/.test(t));
await ev(()=>window.__d.openWin('rat',{}));await p.waitForTimeout(400);t=await last();ok('Rat zeigt die Treue-Staffel je Sitz',(t.match(/Treue-Staffel/g)||[]).length===5);
await ev(()=>{__sys.SEATS.kaem.l=25;window.__d.openWin('politik',{});document.querySelector('.win [data-wtab="gesetz"]').click()});await p.waitForTimeout(400);
const bl=await ev(()=>{const b=[...document.querySelectorAll('[data-n="polaw"][data-a^="steuer:"]')].filter(x=>!x.classList.contains('on'));return b.length&&b.every(x=>x.getAttribute('aria-disabled')==='true'&&/blockiert/.test(x.dataset.why||''))});ok('blockiertes Gesetz ist gesperrt und nennt den Grund',bl);
const vg=await ev(()=>document.querySelectorAll('[data-n="vgz"][data-a^="pr:"][aria-disabled="true"]').length);ok('auch das Verwaltungsgesetz des Kämmerers ist gesperrt',vg>0);
if(dev==='m'){const w=await ev(()=>{const e=[...document.querySelectorAll('#wins > *')].pop();return [e.scrollWidth,e.clientWidth]});ok('Handy: kein Querscrollen',w[0]<=w[1]+1,w.join('/'))}
await p.screenshot({path:OUT+'/gz_'+dev+'.png'});ok('keine Skriptfehler',!errs.length,errs.slice(0,2).join(' | '));
const bad=R.filter(r=>!r[1]).length;console.log((bad?'FEHLER ':'ALLES OK ')+(R.length-bad)+' von '+R.length);await b.close();process.exit(bad?1:0)})()
