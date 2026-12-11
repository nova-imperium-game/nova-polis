# Builds ../build/full.html from the parts in this folder.
set -e
OUT="$(realpath -m "${OUT:-$(dirname "$0")/../build}")"
cd "$(dirname "$0")"
mkdir -p "$OUT"
python3 - <<'P'
b=open('base1.html').read();n=open('newcss.txt').read()
open('css.html','w').write(b.replace('/*NEWCSS*/',n,1))
P
cat css.html body.html jsA.txt jsB.txt jsC1.txt jsC2.txt jsC2b.txt jsC3.txt jsC4.txt jsE.txt jsF.txt jsG.txt jsH.txt jsI.txt jsJ.txt jsK.txt jsL.txt jsM.txt jsN.txt jsO.txt jsQ.txt jsS.txt jsT.txt jsU.txt jsSnd.txt jsR.txt jsR2.txt jsG2.txt jsV.txt jsV2.txt jsV3.txt jsV4.txt jsP.txt jsW.txt jsX.txt jsY.txt jsV5.txt jsV6.txt jsZ.txt jsZ2.txt jsZ3.txt jsZ4.txt jsZ5.txt jsZ6.txt jsZ7.txt jsZ8.txt jsZ9.txt jsZ10.txt jsZ11.txt jsZ12.txt jsZ13.txt jsZ14.txt jsZ15.txt jsZ16.txt jsZ17.txt jsZ18.txt jsZ19.txt jsZ20.txt jsZ21.txt jsZ22.txt jsZ23.txt jsZ24.txt jsZ25.txt jsZ26.txt jsZ27.txt jsZ28.txt jsZ29.txt jsZ30.txt jsZ31.txt jsZ32.txt jsZ33.txt jsZ34.txt jsZ35.txt jsZ36.txt jsZ37.txt jsZ38.txt jsZ39.txt jsZ40.txt jsZ41.txt jsZ42.txt jsZ43.txt jsZ44.txt jsZ45.txt jsZ46.txt jsZ47.txt jsZ48.txt jsZ49.txt jsZ50.txt jsZ51.txt jsZ52.txt jsZ53.txt jsZ54.txt jsZ55.txt jsZ56.txt jsZ57.txt jsZ58.txt jsZ59.txt jsZ60.txt jsP5reiter.txt jsP5haupt.txt jsP5wahl.txt jsP5kopf.txt jsP5namen.txt jsP5tasten.txt jsPfadflug.txt jsP5karte.txt jsPfadmenu.txt jsP5mehr.txt jsP5deck.txt jsP6dock.txt jsP6welt.txt jsP7ordal.txt jsP7tor.txt jsD.txt > "$OUT/full.html"
sed -i 's/G\.name\.toUpperCase()/galName(G.id).toUpperCase()/; s/\${GAL\[G-1\]\.name}/${galName(G)}/g' "$OUT/full.html"
sed -i 's/„Hilfe & Optionen“/„Einstellungen und Konto“ unter „Ich“/g; s/„Hilfe \&amp; Optionen“/„Einstellungen und Konto“ unter „Ich“/g' "$OUT/full.html"
OUT="$OUT" python3 - <<'EFP'
import os
p=os.environ['OUT']+'/full.html';s=open(p).read()
R=[('(inInfl(to)?.9:1)','efF(to)'),('(inInfl(pl)?.9:1)','efF(pl)'),('tm=base*(infl?.9:1)','tm=base*efF(to)'),('${infl?` <span class="ontime">−10 % Einfluss</span>`:\'\'}','${efWhy(to)?` <span class="ontime">${efWhy(to)}</span>`:\'\'}'),('if(S.infl&&k>.6&&k<9){const a=clamp((9-k)/4','if(0){const a=clamp((9-k)/4')]
for a,b in R:
    n=s.count(a); print(a[:30],n); s=s.replace(a,b)
open(p,'w').write(s)
EFP
# D12 (Phase 5): Schriftskala als Token. Jede feste Schriftgröße der Quellen wird beim Bauen auf die Skala 12, 14, 17, 20, 26, 34 Pixel gelegt [V];
# Größen über 34 (Startbild) bleiben. So hat jede Ansicht höchstens sechs Größen und keine unter 12 Pixel.
OUT="$OUT" python3 - <<'SKALA'
import os,re
p=os.environ['OUT']+'/full.html';s=open(p).read()
def stufe(v):
    v=float(v)
    if v>34: return v
    for g,z in ((12.5,12),(15,14),(18,17),(22,20),(30,26)):
        if v<=g: return z
    return 34
fmt=lambda z:('%g'%z)
n=[0]
def r1(m): n[0]+=1; return m.group(1)+fmt(stufe(m.group(2)))+'px'
s=re.sub(r'(font-size:\s*)(\d+(?:\.\d+)?)px',r1,s)
s=re.sub(r'(font:(?:italic |normal )?(?:\d00 |bold )?)(\d+(?:\.\d+)?)px',r1,s)
def r2(m): n[0]+=1; return 'font-size="'+fmt(stufe(m.group(1)))+'"'
s=re.sub(r'font-size="(\d+(?:\.\d+)?)"',r2,s)
open(p,'w').write(s);print('Schriftskala',n[0])
SKALA
cp ../medien/* "$OUT/"
