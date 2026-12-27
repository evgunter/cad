cd ~/.local/share/cad-work/review-b
export CARGO_TARGET_DIR=~/.local/share/cad-work/review-b-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0
cargo test -j 3 -p geom-brep --test rb --no-run; echo STEP1 $?
cargo test -j 3 -p sweep --test rb --no-run; echo STEP2 $?
cargo test -j 3 -p geom-brep --lib --test all --no-run; echo STEP3 $?
