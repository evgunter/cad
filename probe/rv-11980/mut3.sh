cd /home/user/rv-11980; export CARGO_INCREMENTAL=0 RUST_MIN_STACK=8388608 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_OPT_LEVEL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_TARGET_DIR=/home/user/rv-11980-target/test
flock /tmp/cad-build.lock cargo test -j1 -p geom-brep --lib --no-run 2>&1 | tail -3
for m in none half residue neg; do echo "geom-brep $m"; RV_MUT=$m cargo test -p geom-brep --lib conic_bend 2>&1 | grep -E "^test .*FAILED|^test result|^error"; done
flock /tmp/cad-build.lock cargo test -j1 -p topo --lib --no-run 2>&1 | tail -3
for m in none half residue neg rides; do echo "topo $m"; RV_MUT=$m cargo test -p topo --lib -- bound_side cone_fuzz boolean::sectors vtxfac 2>&1 | grep -E "^test .*FAILED|^test result|^error"; done
echo ALLDONE
