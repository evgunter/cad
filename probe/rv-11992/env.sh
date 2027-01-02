export CARGO_INCREMENTAL=0 RUST_MIN_STACK=268435456 CARGO_BUILD_JOBS=3
bld(){ w=$1; shift; f=; [ $w != base ] && f="--features head"; (cd /home/user/rv-11992-target/lab/$w && CARGO_TARGET_DIR=/home/user/rv-11992-target/$w flock /root/.local/share/cad-work/build.lock cargo build --offline $f "$@"); }
