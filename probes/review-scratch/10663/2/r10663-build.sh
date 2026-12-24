cd /home/user/rb10663
flock /home/user/build.lock env CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/rb10663/target CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 cargo test -p topo --lib --no-run > r10663-build.log 2>&1
echo "exit $?" >> r10663-build.log
