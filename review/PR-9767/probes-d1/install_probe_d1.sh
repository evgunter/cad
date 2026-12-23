#!/bin/bash
# install_probe_d1.sh <tree> [head]: the common probe everywhere, the head-only one where "head" is given
set -e
cp /home/user/review-scratch/probes/review_probe.rs "$1/crates/topo/src/review_probe.rs"
grep -q "mod review_probe;" "$1/crates/topo/src/lib.rs" || printf '\n#[cfg(test)]\nmod review_probe;\n' >> "$1/crates/topo/src/lib.rs"
if [ "$2" = head ]; then
  cp /home/user/review-scratch/probes/review_probe_d1.rs "$1/crates/topo/src/review_probe_d1.rs"
  grep -q "mod review_probe_d1;" "$1/crates/topo/src/lib.rs" || printf '\n#[cfg(test)]\nmod review_probe_d1;\n' >> "$1/crates/topo/src/lib.rs"
fi
