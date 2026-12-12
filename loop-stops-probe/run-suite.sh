#!/bin/bash
# usage: run-suite.sh <tree> <target> <eps> <out-prefix> <filterset-or-empty> <pkgs...>
tree=$1; tgt=$2; eps=$3; out=$4; filt=$5; shift 5
cd $tree
pk=""; for p in "$@"; do pk="$pk -p $p"; done
if [ "$eps" = default ]; then unset CAD_TOLERANCE_EPS; else export CAD_TOLERANCE_EPS=$eps; fi
export LS_MARK=$out.marks
rm -f $out.marks $out.done
if [ -n "$filt" ]; then
  CARGO_TARGET_DIR=$tgt cargo nextest run --release $pk --no-fail-fast --status-level all --final-status-level none -E "$filt" > $out.out 2> $out.err
else
  CARGO_TARGET_DIR=$tgt cargo nextest run --release $pk --no-fail-fast --status-level all --final-status-level none > $out.out 2> $out.err
fi
echo DONE > $out.done
