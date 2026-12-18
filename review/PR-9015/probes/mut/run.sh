#!/bin/bash
# usage: run.sh M? ; applies the mutant to the head tree, builds geom-brep's lib tests, runs them all, restores the tree
m=$1; cd /home/user/cad || exit 1
git status --porcelain | grep -q . && { echo "tree dirty"; exit 1; }
python3 /home/user/rv/mut/apply.py $m || { git checkout -- crates; exit 1; }
git diff --stat | tail -1
CARGO_TARGET_DIR=/home/user/review-target cargo test -p geom-brep --lib --no-run > /home/user/rv/mut/$m.build.log 2>&1
if grep -q '^error' /home/user/rv/mut/$m.build.log; then echo BUILD-FAILED; grep -A12 '^error' /home/user/rv/mut/$m.build.log | head -40; else
T=$(grep -o '/home/user/review-target/debug/deps/geom_brep-[0-9a-f]*' /home/user/rv/mut/$m.build.log | tail -1)
timeout 900 $T --test-threads 3 line_quadric curve_face:: curve_pair::pose curve_pair::meet_rows far_graze > /home/user/rv/mut/$m.run.log 2>&1
grep -E '^test result' /home/user/rv/mut/$m.run.log; fi
git checkout -- crates; git status --porcelain | head -3
echo done-$m
