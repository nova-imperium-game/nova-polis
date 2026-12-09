// Deterministischer Test: Jedes Szenario nennt mindestens eine Anforderung, und jede Anforderung hat mindestens ein Szenario oder eine begründete Ausnahme.
// Anforderungen sind die Abschnitte von okf/features/v3-study-ideas.md (S1 bis S84), abgelegt in anforderungen.json.
// Aufruf: node abdeckung.js [--streng]   Code 1, wenn ein Szenario keine oder eine unbekannte Anforderung nennt. Mit --streng auch, wenn eine Anforderung offen ist.
const A=require('./anforderungen.json'),SZ=require('./szenarien.js'),FR=require('./fragen.js');const all=[...(SZ.SZ||SZ),...(FR.FR||FR)];
const by={};let bad=0;all.forEach(s=>{const r=s.req||[];if(!r.length){bad++;console.log('OHNE ANFORDERUNG  '+s.id)}r.forEach(k=>{if(!A.anforderungen[k]){bad++;console.log('UNBEKANNT '+k+' in '+s.id)}(by[k]=by[k]||[]).push(s.id)})});
const keys=Object.keys(A.anforderungen),open=keys.filter(k=>!by[k]&&!A.ausnahmen[k]),cov=keys.filter(k=>by[k]);
console.log('\nABGEDECKT '+cov.length+' von '+keys.length+' · begründete Ausnahmen '+Object.keys(A.ausnahmen).length+' · offen '+open.length);
cov.forEach(k=>console.log('  '+k.padEnd(4)+' '+by[k].length+' Szenarien  '+A.anforderungen[k].slice(0,60)+'  ['+by[k].join(', ')+']'));
console.log('\nOFFEN, noch ohne Szenario:');open.forEach(k=>console.log('  '+k.padEnd(4)+' '+A.anforderungen[k]));
console.log('\n'+all.length+' Szenarien und Fragen · ohne oder mit unbekannter Anforderung: '+bad);process.exit(bad||(process.argv.includes('--streng')&&open.length)?1:0)
