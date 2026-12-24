#!/bin/bash
# angles.sh BIN MODE TURNS N : N start angles, two at a time; prints builds, refusals and worst times
B=$1 M=$2 T=$3 N=$4 O=$(mktemp -d)
seq 0 $((N-1)) | xargs -P2 -I{} sh -c 'a=$(awk "BEGIN{print 6.283185307*{}/'$N'}"); timeout 60 '$B' mode='$M' turns='$T' a0=$a > '$O'/{} 2>&1; echo "exit $?" >> '$O'/{}'
echo "mode=$M turns=$T angles=$N whole=$(grep -l 'exit 0' $O/* | xargs grep -l '^MESH' | wc -l) refused=$(grep -l REFUSED $O/* | wc -l) other=$(grep -L 'exit 0' $O/* | wc -l)"
for k in FINISH CUT DIE JOIN VOLUME MESH; do echo "  $k worst $(grep -h "^$k" $O/* | awk '{print $2+0}' | sort -g | tail -1) s"; done
grep -h REFUSED $O/* | cut -c1-200 | sort | uniq -c | head -5; echo "  logs $O"
