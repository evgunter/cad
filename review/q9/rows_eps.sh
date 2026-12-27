#!/usr/bin/env bash
# usage: mutants.sh <out> <mutant>...   — runs the PR's rows in geom-brep and profile under each mutant
# (Q9_MUTANT switches are in geom-brep's beside.rs, plane.rs and pose.rs; 0 is the PR as it is)
R=~/.local/share/cad-work/ovoid/rev-q9
T=~/.local/share/cad-work/ovoid/target-q9/debug/deps
out=$(realpath $1); shift
for m in "$@"; do
  echo "== eps $m" >> $out
  cd $R/crates/geom-brep
  CAD_TOLERANCE_EPS=$m timeout 1500 $T/geom_brep-8b83a56cd8fa41c1 curve_pair::in_one_plane_rows:: curve_pair::apart curve_pair::beside curve_pair::pose 2>&1 | grep -E "^test .*FAILED|^test result" | cut -c1-220 >> $out
  cd $R/crates/profile
  CAD_TOLERANCE_EPS=$m timeout 1500 $T/profile-1e352a7bded2b763 plane_differential:: --skip q9_dump 2>&1 | grep -E "^test .*FAILED|^test result" | cut -c1-220 >> $out
  CAD_TOLERANCE_EPS=$m timeout 1500 $T/all-5c1042385b723aba ellipse_pairs:: ellipse_segment:: rejections:: --skip review_q9 --skip over_symbols 2>&1 | grep -E "^test .*FAILED|^test result" | cut -c1-220 >> $out
done
echo finished >> $out
