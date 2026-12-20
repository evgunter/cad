#!/bin/bash
# usage: run.sh <logname> <filter-expr> [env assignments...]
S=/home/user/.local/share/cad-work/share-nothing-review
. $S/env.sh
name=$1; prof=$2; filt=$3; shift 3
cd /home/user/cad
start=$(date +%s)
env "$@" cargo nextest run --profile $prof -p topo -p sweep -E "$filt" --no-fail-fast --failure-output final --success-output never > $S/$name.log 2>&1
echo "rc=$? secs=$(( $(date +%s) - start ))" >> $S/$name.log
