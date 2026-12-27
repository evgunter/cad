#!/usr/bin/env bash
# usage: run_one.sh <cases> <lanes> <mutant>  -> <cases>.out.<lanes>.m<mutant>
G=~/.local/share/cad-work/ovoid/target-q9/debug/deps/geom_brep-8b83a56cd8fa41c1
c=$(realpath $1)
cd ~/.local/share/cad-work/ovoid/rev-q9/crates/geom-brep
Q9_MUTANT=$3 Q9_CASES=$c Q9_OUT=$c.out.$2.m$3 Q9_LANES=$2 $G --exact curve_pair::review_q9_probes::q9_run_cases 2>&1 | grep -E "panicked" -A3 | cut -c1-300
