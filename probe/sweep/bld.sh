# bld.sh NAME: build the integration tree's test binary, copy it to all-NAME and register it as tree all-NAME's
cd /home/user/swp-all; export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/swp-all-target
L=/home/user/swp-out/build-$1.log; cargo test --no-run -p editor-core --test all > $L 2>&1; rc=$?
[ $rc = 0 ] && cp $(grep -ao '/home/user/swp-all-target/debug/deps/all-[0-9a-f]*' $L | tail -1) /home/user/swp-out/all-$1 && echo /home/user/swp-out/all-$1 > /home/user/swp-out/bin.$1 && ln -sfn /home/user/swp-all /home/user/swp-$1
echo "rc $rc" >> $L
