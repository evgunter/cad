# one.sh name expr want limit
f=$(mktemp -p /tmp/claude-0/s/502947266702/scratchpad); printf '%s\t%s\n' "$1" "$2" > $f
for b in head base; do a=$(date +%s%N); r=$(REV_THREADS=1 REV_SCENES=$f timeout ${4:-40} bin/$b --exact scenes --nocapture 2>/dev/null | grep -o '@@.*' | cut -f2 | cut -c1-110); echo "$1 want $3 | $b | ${r:-TIMEOUT} | $(( ($(date +%s%N)-a)/1000000 ))ms"; done
