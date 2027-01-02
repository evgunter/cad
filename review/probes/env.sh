export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1
W=~/.local/share/cad-work/ovoid
S=${S:?a scratch directory that holds the built test binaries}
head_env(){ cd $W/rev-w3; export CARGO_TARGET_DIR=$W/target-w3; }
base_env(){ cd $W/rev-w3-base; export CARGO_TARGET_DIR=$W/target-w3-base; }
r(){ local b=$1 t=$2; (cd $W/rev-w3/crates/profile; $S/$b w3_probe::$t --exact --ignored --nocapture --test-threads 1); }
