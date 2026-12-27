cd ~/.local/share/cad-work/review-d
export CARGO_TARGET_DIR=~/.local/share/cad-work/review-d-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0
cargo test -j 2 -p geom-brep --lib --test rd --no-run; echo STEP4 $?
