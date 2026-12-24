cd /home/user/rb10663
flock /home/user/build.lock sh -c '
i=0; while [ $(free -m | awk "/Mem/{print \$7}") -lt 10500 ] && [ $i -lt 30 ]; do sleep 10; i=$((i+1)); done
env CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/rb10663/target CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 cargo rustc -p topo --lib --profile test -- -C codegen-units=256' > r10663-build2.log 2>&1
echo "exit $?" >> r10663-build2.log
