export CARGO_INCREMENTAL=0 RUST_MIN_STACK=268435456
L=/tmp/claude-0/s/306411531847/scratchpad/rv-11980/lab
bld(){ w=$1; shift; (cd $L/$w && CARGO_TARGET_DIR=/home/user/rv-11980-target/$w flock /tmp/cad-build.lock cargo "$@"); }
