#!/bin/bash
set -x; NEW=f0871c3aefd59c45b248ad5e0627e9b57ba44806; OLD=4c6045c414fc342cd33177edc0d196fd270c86ee; R=$PWD; W=$RUNNER_TEMP/w; mkdir -p $W
export CARGO_INCREMENTAL=0; unset RUSTC_WORKSPACE_WRAPPER
git fetch -q --depth 1 origin $NEW $OLD
git worktree add -q --detach $W/new $NEW; git worktree add -q --detach $W/old $OLD
cap="$R/scripts/capped-build.sh 20G 12G"
case $1 in
bench) for w in new old; do [ $w = old ] && cap=; cp lcb/*.rs $W/$w/crates/sweep/examples/; (cd $W/$w && CARGO_TARGET_DIR=$W/t-$w $cap cargo build --release -p sweep --example cost_ab) || exit 1; done
 set +x
 for i in 1 2 3 4; do for w in new old; do $W/t-$w/release/examples/cost_ab 2>&1 | sed "s/^/$w#/"; done; done ;;
tour) cd $W/new/demos/tour && CARGO_TARGET_DIR=$W/t $cap cargo nextest run --no-run --cargo-profile ci-tour && CARGO_TARGET_DIR=$W/t cargo nextest run --cargo-profile ci-tour --no-fail-fast ;;
wild) for w in new old; do [ $w = old ] && cap=; (cd $W/$w/demos/wild && CARGO_TARGET_DIR=$W/t-$w $cap cargo build --release && CARGO_TARGET_DIR=$W/t-$w cargo run --release -- $W/out-$w; echo "WILD $w EXIT $?"); done
 ls $W/out-new | wc -l; diff -rq $W/out-new $W/out-old && echo "WILD SAME" ;;
esac
