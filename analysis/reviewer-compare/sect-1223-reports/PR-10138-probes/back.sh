cd /root/.local/share/cad-work/sect-r-proj/scratch/work; git checkout -q -f 164c93d7189; git clean -fdq
cp ../probes/rv_dump.rs crates/geom-brep/src/pcurve_cache/; sed -i 's/^mod by_turn_rows;/mod by_turn_rows;\n#[cfg(test)]\nmod rv_dump;/' crates/geom-brep/src/pcurve_cache.rs
[ "$1" = mut ] && python3 - <<'P'
p='crates/geom-brep/src/pcurve_cache/projected.rs';s=open(p).read();a="        for side in 0..4 {\n            let reach";assert a in s;open(p,'w').write(s.replace(a,a.replace("0..4","2..4")))
P
cp ../probes/rv_sweep.rs crates/geom-brep/src/pcurve_cache/projected/; printf '\n#[cfg(test)]\nmod rv_sweep;\n' >> crates/geom-brep/src/pcurve_cache/projected.rs
export CARGO_TARGET_DIR=/home/user/sect-r-proj-target CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1
local-scripts/with-build-slot.sh -- cargo test -p geom-brep --lib $2 -- --nocapture --test-threads 1
