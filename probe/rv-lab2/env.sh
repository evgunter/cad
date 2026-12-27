export CARGO_INCREMENTAL=0 RUST_MIN_STACK=268435456
bld(){ w=$1; shift; (cd /home/user/rv-lab2/$w && CARGO_TARGET_DIR=/home/user/rv-11920-target/$w flock /tmp/cad-build.lock cargo "$@"); }
