# lbuild.sh TREE TARGET OUT
cd $1; export CARGO_TARGET_DIR=$2 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1
cargo test -p editor-core --test link_only --no-run > $3.log 2>&1 || { echo buildfail; grep "^error" -A9 $3.log | head -40; exit 1; }
B=$(grep -o "/home[^ )]*deps/link_only-[0-9a-f]*" $3.log | tail -1); [ -z "$B" ] && B=$2/$(grep -o "debug/deps/link_only-[0-9a-f]*" $3.log | tail -1); cp $B $3; echo built; ls -la $3
