cd /root/.local/share/cad-work/sect-r-proj/scratch/work; git checkout -q -f $1; git clean -fdq
cp ../probes/rv_dump.rs crates/geom-brep/src/pcurve_cache/; sed -i 's/^mod by_turn_rows;/mod by_turn_rows;\n#[cfg(test)]\nmod rv_dump;/' crates/geom-brep/src/pcurve_cache.rs
export CARGO_TARGET_DIR=/home/user/sect-r-proj-target CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1
local-scripts/with-build-slot.sh -- cargo test -p geom-brep --lib rv_spans -- --nocapture
