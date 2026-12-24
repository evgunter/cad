#!/bin/bash
# hunt.sh <out dir> <size> <poses> <jobs> [cap s] < families: a process and a file for each family and mode
export O=$1 Z=$2 P=$3 CAP=${5:-180}; mkdir -p "$O"
while read -r f; do echo "$f rest_off"; echo "$f on"; done |
xargs -P "$4" -L 1 bash -c 'PROBE_MUT=$1 "${HUNT_BIN:-/home/user/hunt-bin}" "$0" $Z $P $CAP > "$O/$0_$Z.$1" 2>&1 || echo "EXIT $0 z=$Z $1 $?" >> "$O/$0_$Z.$1"'
