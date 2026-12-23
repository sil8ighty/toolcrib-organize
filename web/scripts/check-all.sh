#!/bin/sh
# Ten batches of random designs side by side. First argument: seed offset.
cd "$(dirname "$0")/.." || exit 1
T=$(mktemp -d); for i in 0 1 2 3 4 5 6 7 8 9; do node scripts/check.ts $((${1:-0}+i*1000+1)) 80 ${2:-45} > "$T/$i.json" 2> "$T/$i.err" & done; wait
node -e '
const fs=require("fs"),t=process.argv[1];let d=0,bad=[],ref={},med=[],long=[],w=0
for(let i=0;i<10;i++){const l=fs.readFileSync(`${t}/${i}.json`,"utf8").trim().split("\n").pop();if(!l){bad.push("batch "+i+" stopped: "+fs.readFileSync(`${t}/${i}.err`,"utf8").slice(-300));continue}
const j=JSON.parse(l);d+=j.done;long.push(...j.long);bad.push(...j.bad);med.push(j.median);w=Math.max(w,j.worst);for(const k in j.refused)ref[k]=(ref[k]??0)+j.refused[k]}
console.log(d,"designs built,",bad.length,"faults; typical",med.sort((a,b)=>a-b)[5],"ms, slowest",w,"ms; refused with a reason:",JSON.stringify(ref),long.length?"slow: "+long.join(", "):"");for(const b of bad)console.log(b.slice(0,420))' "$T"
rm -r "$T"
