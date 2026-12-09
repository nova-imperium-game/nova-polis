# Builds ../build/full.html and ../build/full_t.html (with test access).
set -e
export OUT="$(realpath -m "${OUT:-$(dirname "$0")/../build}")"
cd "$(dirname "$0")"
bash build.sh >/dev/null 2>&1; python3 - <<'PY'
import re,os
s=open(os.environ['OUT']+'/full.html').read()
sc=max(re.findall(r'<script>(.*?)</script>',s,re.S),key=len);open(os.environ['OUT']+'/x.js','w').write(sc)
PY
node --check "$OUT/x.js" && sed 's/^boot();$/window.__d={HALOS:(typeof HALOS!=="undefined"?HALOS:null),jgLinks:(typeof jgLinks!=="undefined"?jgLinks:null),defOf,defScore:(typeof defScore!=="undefined"?defScore:null),PO:(typeof PO!=="undefined"?PO:null),PC:(typeof PC!=="undefined"?PC:null),WO,WT,MENU,WORLDS,flyTo,cam,plW,SF,SFR,S,NV,GI,openWin,sgPrep,sfPlace,sf3d,sfRender,sfMerge,sfGroup,moonSwitch,NACT,DROPS,sfWo,city,sfFx,get lh(){return lineHits},get hits(){return hits},SYSP,PLID,setStage:(typeof setStage!=="undefined"?setStage:null),MENUX:()=>MENU.map(m=>m[0]),gateSite:(typeof gateSite!=="undefined"?gateSite:null),gx:(n,w)=>gainXp(n,w),MIS:(typeof MIS!=="undefined"?MIS:null),PW:(typeof PW!=="undefined"?PW:null),SG3:(typeof SG3!=="undefined"?SG3:null),sgRun:()=>sgRun(),sgStart:k=>{sgStart(k);refreshWin("siege")},BT:(typeof btOpen!=="undefined"?{open:btOpen,act:btAct,BV,sim:btSim,make:btMake,BORD0,go:btGo}:null)};boot();/' "$OUT/full.html" > "$OUT/full_t.html" && echo BUILT
