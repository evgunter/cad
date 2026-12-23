cd /root/.local/share/cad-work/sect-r-proj/scratch/work
cp ../probes/rv_sweep.rs crates/geom-brep/src/pcurve_cache/projected/
grep -q rv_sweep crates/geom-brep/src/pcurve_cache/projected.rs || printf '\n#[cfg(test)]\nmod rv_sweep;\n' >> crates/geom-brep/src/pcurve_cache/projected.rs
export CARGO_TARGET_DIR=/home/user/sect-r-proj-target CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
timeout 1700 local-scripts/with-build-slot.sh -- cargo test -p geom-brep --lib ${1:-rv_sweep} -- ${2:-} --nocapture
