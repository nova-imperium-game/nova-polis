// Generische Tests je Designregel über alle Ansichten des Manifests (Phase 5).
// Liest die Ergebnisse von bewertung.js (auch mehrere Teile, TEIL=k/n) und prüft je Regel jede Fundstelle.
// Jede Fundstelle ist ein Fall, der rot ist, bis er behoben ist. Bekannte offene Fälle stehen in
// regeln-offen-<gerät>.json; so fällt eine neue Fundstelle (Rückschritt) sofort auf und eine behobene muss
// dort gestrichen werden (Ratsche: die Liste wird nur kürzer).
//
// Aufruf:
//   node regeltest.js <d|t|m> <bewertung.json ...>            Rückschritt-Test: rot bei neuen oder behobenen, nicht gestrichenen Fällen
//   node regeltest.js <d|t|m> --streng [D1,D4] <bewertung.json ...>   rot bei jeder Fundstelle (alle oder die genannten Regeln)
//   node regeltest.js <d|t|m> --stand <bewertung.json ...>    schreibt regeln-offen-<gerät>.json neu
const fs = require('fs');
const path = require('path');

const REGELN = {
  D1: 'Zielgröße',
  D2: 'Abstand',
  D3: 'Raster',
  D4: 'Ein Hauptknopf',
  D5: 'Anzahl in einer Gruppe',
  D6: 'Anzahl Aktionen',
  D8: 'Beschriftung',
  D9: 'Doppelte Information',
  D10: 'Gefährliche Aktion',
  D11: 'Gleiche Breite',
  D12: 'Schrift',
  D14: 'Barrierefreiheit (sonst)',
  D15: 'Textkontrast',
  D16: 'Kontrast von Bedienelementen',
  D17: 'Fokus',
  D18: 'Tastatur',
  D19: 'Bewegung',
  D23: 'Name, Rolle, Wert',
  D24: 'Abgeschnittener Text',
  D26: 'Kartenfeld',
  D27: 'Rahmen',
  D28: 'Kaputter Wert',
  D30: 'Abstand vor Abschnitt',
  D31: 'Verdeckter Text',
};

// Messwerte (px, Verhältnisse, Prozente, Spielzahlen) schwanken mit kleinen Layoutänderungen;
// der Fall ist derselbe, wenn Regel, Ansicht und Wortlaut ohne Zahlen gleich sind.
const norm = (t) =>
  String(t)
    .replace(/\d+([.,]\d+)*\s*(px|:1|%|k)?/g, '#')
    .replace(/#(,\s*#)+/g, '#…') // Listen von Werten (etwa Schriftgrößen): der Fall ist derselbe, egal wie viele
    .replace(/\s+/g, ' ')
    .trim();

function faelle(dateien) {
  const F = new Map();
  const fehler = [];
  for (const d of dateien) {
    const r = JSON.parse(fs.readFileSync(d, 'utf8'));
    for (const v of r.results) {
      if (v.error) {
        fehler.push(v.title + ': ' + v.error.slice(0, 80));
        continue;
      }
      for (const [regel, liste] of Object.entries(v.V || {})) {
        if (!REGELN[regel]) continue;
        for (const t of liste) {
          const k = [regel, v.file, norm(t)].join('\t');
          if (!F.has(k))
            F.set(k, {
              regel,
              ansicht: v.title,
              datei: v.file,
              text: String(t),
            });
        }
      }
    }
  }
  return { F, fehler };
}

const args = process.argv.slice(2);
const dev = args.shift();
if (!/^[dtm]$/.test(dev || '')) {
  console.error('Gerät d, t oder m fehlt');
  process.exit(2);
}
let modus = 'rueckschritt',
  nur = null;
if (args[0] === '--streng') {
  modus = 'streng';
  args.shift();
  if (args[0] && /^D\d/.test(args[0])) nur = new Set(args.shift().split(','));
} else if (args[0] === '--stand') {
  modus = 'stand';
  args.shift();
}
if (!args.length) {
  console.error('keine Ergebnisdatei von bewertung.js');
  process.exit(2);
}

const { F, fehler } = faelle(args);
const OFFEN = path.join(__dirname, 'regeln-offen-' + dev + '.json');
let rot = false;

if (fehler.length) {
  rot = true;
  console.log('ROT  ' + fehler.length + ' Ansichten ließen sich nicht öffnen:');
  fehler.slice(0, 10).forEach((f) => console.log('     ' + f));
}

if (modus === 'stand') {
  const liste = [...F.keys()].sort();
  fs.writeFileSync(OFFEN, JSON.stringify(liste, null, 1) + '\n');
  console.log(
    liste.length +
      ' offene Fälle nach ' +
      path.basename(OFFEN) +
      ' geschrieben',
  );
  process.exit(fehler.length ? 1 : 0);
}

const bekannt = new Set(
  fs.existsSync(OFFEN) ? JSON.parse(fs.readFileSync(OFFEN, 'utf8')) : [],
);
const jeRegel = {};
for (const r of Object.keys(REGELN))
  jeRegel[r] = { offen: 0, neu: [], behoben: 0 };
for (const [k, f] of F) {
  jeRegel[f.regel].offen++;
  if (!bekannt.has(k)) jeRegel[f.regel].neu.push(f);
}
for (const k of bekannt) if (!F.has(k)) jeRegel[k.split('\t')[0]].behoben++;

for (const [r, s] of Object.entries(jeRegel)) {
  const name = (r + ' ' + REGELN[r]).padEnd(34);
  if (modus === 'streng') {
    if (nur && !nur.has(r)) continue;
    const ok = s.offen === 0;
    rot = rot || !ok;
    console.log(
      (ok ? 'GRÜN ' : 'ROT  ') + name + (ok ? '' : s.offen + ' Fälle'),
    );
    if (!ok)
      [...F.values()]
        .filter((f) => f.regel === r)
        .slice(0, 3)
        .forEach((f) =>
          console.log('       ' + f.ansicht + ': ' + f.text.slice(0, 100)),
        );
  } else {
    const ok = !s.neu.length && !s.behoben;
    rot = rot || !ok;
    console.log(
      (ok ? 'GRÜN ' : 'ROT  ') +
        name +
        s.offen +
        ' offen' +
        (s.neu.length ? ', ' + s.neu.length + ' NEU' : '') +
        (s.behoben
          ? ', ' +
            s.behoben +
            ' behoben (aus ' +
            path.basename(OFFEN) +
            ' streichen: --stand)'
          : ''),
    );
    s.neu
      .slice(0, 5)
      .forEach((f) =>
        console.log('       neu: ' + f.ansicht + ': ' + f.text.slice(0, 100)),
      );
  }
}
process.exit(rot ? 1 : 0);
