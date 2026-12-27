export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0
cd /home/user/es-$1; CARGO_TARGET_DIR=/home/user/es-$1-t cargo build -p geom-brep --example rv --features test-support 2>&1 | grep -E "^error|Finished" -A9
