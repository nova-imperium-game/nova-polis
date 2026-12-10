// Klickgrenze der Szenarien (Peter, 2026-12-10): höchstens 4 Klicks je Aktion, die Aktion eingerechnet.
// Liest das letzte Ergebnis von messen.js (stand-szenarien.json) und die Grenzen aus klickgrenze.json.
// Rot (Exit 1): ein Szenario über der Grenze, das nicht in „offen“ steht; ein Szenario der schnellen Liste über 2;
// ein gescheitertes Szenario; ein Eintrag in „offen“, der die Grenze schon hält (dann streichen).
// Aufruf: node klickgrenze.js [stand-szenarien.json]
const fs = require("fs");
const path = require("path");
const G = JSON.parse(fs.readFileSync(path.join(__dirname, "klickgrenze.json"), "utf8"));
const datei = process.argv[2] || path.join(__dirname, "stand-szenarien.json");
const S = JSON.parse(fs.readFileSync(datei, "utf8")).out;
const SZ = require("./szenarien.js").map((s) => s.id);
const fehler = [];
const byId = Object.fromEntries(S.map((o) => [o.id, o]));
for (const id of SZ) if (!byId[id]) fehler.push(`${id}: fehlt im Ergebnis`);
for (const id of [...G.schnell.ids, ...G.offen])
  if (!SZ.includes(id)) fehler.push(`${id}: kein Szenario dieses Namens`);
for (const o of S) {
  const k = o.clicks;
  if (o.fail) fehler.push(`${o.id}: gescheitert (${o.fail})`);
  const offen = G.offen.includes(o.id);
  if (k > G.ort && !offen) fehler.push(`${o.id}: ${k} Klicks bis zum Ort, ${k + 1} mit der Aktion (Grenze ${G.ort + 1})`);
  if (k <= G.ort && offen) fehler.push(`${o.id}: hält die Grenze jetzt (${k + 1}), aus „offen“ streichen`);
  if (G.schnell.ids.includes(o.id) && k > G.schnell.ort)
    fehler.push(`${o.id}: schnelle Liste, ${k} Klicks bis zum Ort (Grenze ${G.schnell.ort})`);
}
const ueber = S.filter((o) => o.clicks > G.ort).map((o) => `${o.id} ${o.clicks + 1}`);
console.log(
  `KLICKGRENZE ${S.length} Szenarien · über ${G.ort + 1} Klicks: ${ueber.length} (${ueber.join(", ") || "keine"}) · schnelle Liste ${G.schnell.ids.length}`,
);
if (fehler.length) {
  console.log("ROT\n  " + fehler.join("\n  "));
  process.exit(1);
}
console.log("GRÜN");
