#!/bin/sh
# Ten batches of random drawers side by side. Arguments: seed offset, seconds.
cd "$(dirname "$0")/.." || exit 1
T=$(mktemp -d); for i in 0 1 2 3 4 5 6 7 8 9; do node scripts/drawers.ts $((${1:-0}+i*1000+1)) 500 ${2:-40} > "$T/$i.json" 2> "$T/$i.err" & done; wait
node -e '
const fs=require("fs"),t=process.argv[1],n={},bad=[]
for(let i=0;i<10;i++){const l=fs.readFileSync(`${t}/${i}.json`,"utf8").trim().split("\n").pop();if(!l){bad.push("batch "+i+" stopped: "+fs.readFileSync(`${t}/${i}.err`,"utf8").slice(-300));continue}
const j=JSON.parse(l);bad.push(...j.bad);for(const k in j.tally)n[k]=(n[k]??0)+j.tally[k]}
console.log(JSON.stringify(n),bad.length,"faults");const by={};for(const b of bad){const k=b.replace(/^\d+: /,"").replace(/[\d.,-]+/g,"N").slice(0,60);(by[k]??=[]).push(b)}
for(const k in by)console.log(by[k].length,"x",by[k].slice(0,3).map(b=>b.slice(0,220)).join("\n     "))' "$T"
rm -r "$T"
