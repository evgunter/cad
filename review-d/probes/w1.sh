cd ~/.local/share/cad-work/review-d
export CARGO_TARGET_DIR=~/.local/share/cad-work/review-d-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0
while pgrep -f "cd ~/.local/share/cad-work/lathe-ev-kin[d]" >/dev/null; do sleep 5; done
cargo test -j 3 -p geom-brep --test rd --no-run; echo STEP1 $?
cargo test -j 3 -p geom-brep --lib --test all --no-run; echo STEP2 $?
cargo test -j 3 -p sweep --test rdb --test rdc --no-run; echo STEP3 $?
