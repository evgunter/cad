cd /home/user/ra10699
flock /home/user/build.lock env CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/ra10699/target CARGO_BUILD_JOBS=2 cargo test -p topo --lib --no-run > /home/user/ra10699/r10699-build.log 2>&1
echo "exit $?" >> /home/user/ra10699/r10699-build.log
