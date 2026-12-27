#!/usr/bin/env bash
# usage: run_parts.sh <prefix> <lanes> [mutant]   — runs each <prefix>.part.NN not yet done
D=~/.local/share/cad-work/ovoid/rev-q9/review/q9/data
G=~/.local/share/cad-work/ovoid/target-q9/debug/deps/geom_brep-8b83a56cd8fa41c1
cd ~/.local/share/cad-work/ovoid/rev-q9/crates/geom-brep
tag=${3:-0}
for part in $D/$1.part.??; do
  out=$part.out.$2.m$tag
  [ -f $out.done ] && continue
  Q9_MUTANT=$tag Q9_CASES=$part Q9_OUT=$out Q9_LANES=$2 $G --exact curve_pair::review_q9_probes::q9_run_cases 2>&1 | grep -E "panicked" -A3 | cut -c1-500 > $out.log
  touch $out.done
done
echo all-done
