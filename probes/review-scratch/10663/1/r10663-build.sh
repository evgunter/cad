cd /home/user/ra10663
exec flock /home/user/build.lock env CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/ra10663/target CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p topo --lib --no-run
