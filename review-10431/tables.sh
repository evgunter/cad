#!/usr/bin/env bash
# The review's cost and area tables, taken again. Seconds are CPU, then wall.
#   tables.sh build  <checkout> <target-dir>    builds the importer there
#   tables.sh cost   <importer> <kind,p,q,m,n>...   import time (m, n: spans in u, v)
#   tables.sh area   <importer> <kind,p,q,m,n>...   volume, area and stop
#   tables.sh bool   <importer> <kind,p,q,m,n>...   cuts with three bricks
#   tables.sh same   <importer a> <importer b> <file.step>...   bit identity at three eps
# Kinds: ell (rational, uneven weights), poly (parabola), cw (constant weight 2).
# Use a target directory per checkout: one shared by two serves a stale binary.
# LIMIT is the time limit in seconds (600).
set -u
here=$(cd "$(dirname "$0")" && pwd); limit=${LIMIT:-600}; mode=$1; shift
if [ "$mode" = build ]; then
  cp "$here/rv_import.rs" "$1/crates/step-import/examples/rv_import.rs"
  cd "$1" && CARGO_TARGET_DIR=$2 cargo build --release -p step-import --example rv_import; exit
fi
if [ "$mode" = same ]; then
  a=$1 b=$2; shift 2
  read_with() { CAD_TOLERANCE_EPS=$2 timeout "$limit" "$1" "$3" props 2>&1 | sed -E 's/(import|props) [0-9.]+s/\1/'; }
  for f in "$@"; do for e in 1e-6 1e-9 1e-12; do
    [ "$(read_with "$a" $e "$f")" = "$(read_with "$b" $e "$f")" ] && echo "same $e $f" || echo "DIFF $e $f"
  done; done; exit
fi
bin=$1; shift; dir=$(mktemp -d); trap 'rm -rf "$dir"' EXIT; TIMEFORMAT='%U %R'
case $mode in cost) arg= ;; area) arg=props ;; bool) arg=bool ;; *) echo "unknown mode $mode"; exit 2 ;; esac
for w in "$@"; do
  python3 "$here/walls.py" "$dir" "$w"; f=$dir/g_${w//,/_}.step
  { time timeout "$limit" "$bin" "$f" $arg > "$dir/out" 2>&1; } 2> "$dir/time"
  echo "$w: $(cat "$dir/time")"; sed "s|$dir/||" "$dir/out" | cut -c1-260
done
