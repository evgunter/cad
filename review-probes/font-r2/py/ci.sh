set -u; cd ~/.local/share/cad-work/review-font-r2/cad; export CARGO_TARGET_DIR=/home/user/review-font-r2-target CARGO_INCREMENTAL=0
S=/tmp/claude-0/s/247852690265/scratchpad/rev-font-r2
echo "== repo .cargo/config.toml with a release profile"
cp .cargo/config.toml $S/cfg; printf '\n[profile.release]\nopt-level = 2\n' >> .cargo/config.toml
font-readers/build.sh harfrust-0.16.2 $S/w/cfg.wasm; cp $S/cfg .cargo/config.toml
echo "== root wasmi pin to 2.0.4 style change: native-check --locked"
cp Cargo.toml $S/root.toml
sed -i 's/"portable-dispatch", "deterministic"\]/"portable-dispatch"]/' Cargo.toml; (cd font-readers/native-check && cargo metadata --locked --format-version=1 >/dev/null 2>$S/e; echo feature-drop exit $?; tail -2 $S/e)
cp $S/root.toml Cargo.toml; sed -i 's/wasmi = { version = "2.0.5"/wasmi = { version = "2.0.6"/' Cargo.toml; (cd font-readers/native-check && cargo metadata --locked --format-version=1 >/dev/null 2>$S/e; echo bump exit $?; tail -3 $S/e)
cp $S/root.toml Cargo.toml; git status --short
