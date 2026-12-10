# Runs the regression tests; logs and screenshots go to $OUT (default ../build/out).
cd "$(dirname "$0")"
export OUT="$(realpath -m "${OUT:-../build/out}")"
mkdir -p "$OUT"
run(){ n=$1; shift; timeout -k 2 $1 node $2.js $3 > "$OUT/reg_$n.out" 2>&1; echo "$n exit $? : $(tail -2 "$OUT/reg_$n.out" | tr '\n' ' ' | cut -c1-260)"; }
run dtd 150 dt d; run dtm 150 dt m; run hsd 150 hs d; run hsm 150 hs m; run wn 150 wn; run wzd 150 wz d; run wrd 150 wr d; run wrm 150 wr m; run pfd 150 pf d; run rc 150 rc; run ib 150 ib; run au 150 au; run n1m 150 n1 m; run u1m 150 u1 m; run play 200 play; run lkd 150 lk d; run ort 150 ort; run z35 150 z35 d; run a1m 200 a1 m; run rtd 150 rt d; run rtt 150 rt t; run rtm 150 rt m; run gzd 150 gz d; run gzm 150 gz m; run grd 150 gr d; run grm 150 gr m; run dr 300 dr alle
echo ALLDONE
