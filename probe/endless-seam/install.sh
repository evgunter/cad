# puts the hunts into a tree as plain code
S=/tmp/claude-0/s/067335930218/scratchpad; D=$1/crates/geom-brep
sed -e 's/^#\[test\]$//' $S/rv_rows.rs > $D/src/curve_pair/walk/rv_rows.rs
case $1 in *main) sed -i '/^\/\/ ---- Bounds/,/^\/\/ ---- Boxes/d' $D/src/curve_pair/walk/rv_rows.rs; echo 'fn rv_bounds() {} fn rv_two() {}' >> $D/src/curve_pair/walk/rv_rows.rs;; esac
cat >> $D/src/curve_pair/walk/rv_rows.rs <<'X'
pub fn run(w: &str) { match w { "hunt" => rv_hunt(), "bounds" => rv_bounds(), "boxes" => rv_boxes(), "one" => rv_one(), "grid" => rv_grid(), "two" => rv_two(), _ => panic!("{w}") } }
X
cd $1; git checkout -q crates/geom-brep/src/curve_pair/walk.rs crates/geom-brep/src/curve_pair.rs crates/geom-brep/src/lib.rs
printf '\n#[allow(missing_docs)]\npub mod rv_rows;\n' >> $D/src/curve_pair/walk.rs
printf '\n/// x\npub fn rv(w: &str) { walk::rv_rows::run(w) }\n' >> $D/src/curve_pair.rs
printf '\n/// x\npub fn rv(w: &str) { curve_pair::rv(w) }\n' >> $D/src/lib.rs
mkdir -p $D/examples; echo '//! x
fn main() { std::thread::Builder::new().stack_size(1<<26).spawn(|| geom_brep::rv(&std::env::args().nth(1).unwrap())).unwrap().join().unwrap() }' > $D/examples/rv.rs
