S=$1; w=$2; g=$3; tag=$4; B=$S/zz-$w
for k in 0 1 2 3; do PROBE_FILE=$S/$g.txt PROBE_SHARD=$k/4 timeout ${TO:-900} $B > $S/o-$w-$tag-$k.txt 2>&1 & done; wait; echo FIN >> $S/o-$w-$tag.fin
