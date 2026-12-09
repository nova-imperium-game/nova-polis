cd /home/user/work && bash build.sh >/dev/null 2>&1; python3 - <<'PY'
import re
s=open('/home/user/work/full.html').read()
sc=max(re.findall(r'<script>(.*?)</script>',s,re.S),key=len);open('/tmp/x.js','w').write(sc)
PY
node --check /tmp/x.js && sed 's/^boot();$/window.__d={HALOS:(typeof HALOS!=="undefined"?HALOS:null),jgLinks:(typeof jgLinks!=="undefined"?jgLinks:null),defOf,defScore:(typeof defScore!=="undefined"?defScore:null),PO:(typeof PO!=="undefined"?PO:null),PC:(typeof PC!=="undefined"?PC:null),WO,WT,MENU,WORLDS,flyTo,cam,plW,SF,SFR,S,NV,GI,openWin,sgPrep,sfPlace,sf3d,sfRender,sfMerge,sfGroup,moonSwitch,NACT,DROPS,sfWo,city,sfFx,get lh(){return lineHits},get hits(){return hits},SYSP,PLID,setStage:(typeof setStage!=="undefined"?setStage:null),MENUX:()=>MENU.map(m=>m[0]),gateSite:(typeof gateSite!=="undefined"?gateSite:null),gx:(n,w)=>gainXp(n,w),MIS:(typeof MIS!=="undefined"?MIS:null),PW:(typeof PW!=="undefined"?PW:null),SG3:(typeof SG3!=="undefined"?SG3:null),sgRun:()=>sgRun(),sgStart:k=>{sgStart(k);refreshWin("siege")},BT:(typeof btOpen!=="undefined"?{open:btOpen,act:btAct,BV,sim:btSim,make:btMake,BORD0,go:btGo}:null)};boot();/' full.html > full_t.html && echo BUILT
