#!/bin/bash
# hunt.sh <out dir> <cap s> <jobs> < lines of "family size pose": each asked with the rest ask and
# without, every run a process of its own under the cap
O=$1 CAP=$2 J=$3; export O CAP
export HB=${HUNT_BIN:-/home/user/hunt-bin}
mkdir -p "$O"
while read -r f z p; do echo "$f $z $p on"; echo "$f $z $p rest_off"; done |
xargs -P "$J" -L 1 bash -c 'n="$O/$0_$1_$2.$3"; s=$(date +%s.%N)
PROBE_MUT=$3 timeout "$CAP" "$HB" "$0" "$1" "$2" > "$n" 2> "$n.err"; r=$?
[ $r = 0 ] || echo "ROW $0 z=$1 p=$2 | EXIT $r after $(echo "$(date +%s.%N)-$s" | bc)s" >> "$n"; [ -s "$n.err" ] || rm -f "$n.err"'
