cd ~/.local/share/cad-work/review-d
export CARGO_TARGET_DIR=~/.local/share/cad-work/review-d-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0
cargo test -j 3 -p geom-brep --lib --no-run; echo LIBX; cargo test -j 3 -p sweep --test rde --no-run; echo STEPX $?
