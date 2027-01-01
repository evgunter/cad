#!/bin/bash
# the nightly's build settings on the harnesses in question: opt 0 for them, then opt 2
cd /root/work/lanes/nbm
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_STRIP=debuginfo CARGO_PROFILE_DEV_OPT_LEVEL=2 CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_INCREMENTAL=0
export CARGO_BUILD_JOBS=3
export CARGO_TARGET_DIR=/root/work/targets/nbm RUSTC_WRAPPER=/root/work/timerustc.sh RUSTC_WORKSPACE_WRAPPER=$PWD/scripts/rustc-test-crates-opt0.sh
L="crates/mesh/src/lib.rs crates/step-import/src/lib.rs crates/sweep/src/lib.rs crates/profile/tests/all.rs crates/step-export/tests/all.rs crates/stl/tests/all.rs crates/verbs/tests/all.rs"
b() { cargo test --no-run --color never -p sweep -p step-import -p mesh --lib 2>&1 && cargo test --no-run --color never -p profile -p step-export -p stl -p verbs --test all 2>&1; }
mkdir -p /root/work/nbm0 /root/work/nbm2
TRLOG=/root/work/nbm0/tr.log CAD_OPT0_LOG=/root/work/nbm0/w.log CAD_OPT0_ONLY="$L" b > /root/work/nbm0/build.txt
grep -o 'Executable.*' /root/work/nbm0/build.txt | sed 's/.*Executable \(unittests \)\?\(\S*\) (\(.*\))/\2 \3/' > /root/work/nbm0/bins
while read -r s e; do cp "$e" /root/work/nbm0/; done < /root/work/nbm0/bins
for f in /root/work/targets/nbm/debug/.fingerprint/*/test-*; do d=$(dirname "$f"); echo "$d"; done | sort -u > /root/work/nbm0/fps
while read -r d; do case $d in /root/work/targets/nbm/debug/.fingerprint/*) mv "$d" /root/work/nbm0/;; esac; done < /root/work/nbm0/fps
TRLOG=/root/work/nbm2/tr.log CAD_OPT0_ONLY=none b > /root/work/nbm2/build.txt
echo DONE
