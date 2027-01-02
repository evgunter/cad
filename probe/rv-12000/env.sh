export CARGO_INCREMENTAL=0 RUST_MIN_STACK=268435456 CARGO_PROFILE_DEV_OPT_LEVEL=1
bld(){ w=$1; shift; (cd /home/user/rv-12000-lab/$w && CARGO_TARGET_DIR=/home/user/rv-12000-target/$w flock /tmp/cad-build.lock cargo "$@"); }
