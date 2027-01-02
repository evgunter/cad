bash /tmp/mkprobe.sh /home/user/cad; . /tmp/env.sh; cd /home/user/cad; export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=4
flock /tmp/cad-build.lock cargo test -p sweep --test zz_touching --no-run 2>&1 | grep -E "^error|Executable" && cp $(ls -t $CARGO_TARGET_DIR/debug/deps/zz_touching-* | grep -v '\.d$' | head -1) /tmp/zt.cure
cd /home/user/cad; git checkout -q crates/sweep/Cargo.toml; rm -rf crates/sweep/probes
