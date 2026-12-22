#!/bin/bash
# install_probe.sh <tree>
set -e
cp /home/user/review-scratch/probes/review_probe.rs "$1/crates/topo/src/review_probe.rs"
grep -q "mod review_probe;" "$1/crates/topo/src/lib.rs" || printf '\n#[cfg(test)]\nmod review_probe;\n' >> "$1/crates/topo/src/lib.rs"
