#!/bin/bash
# run.sh <tree> <out-dir> <name> [<eps>...]: puts short_edges.rs into the checkout <tree>
# as a test module of `topo`, runs it at each tolerance given (the three), writes
# <out-dir>/<name>-<eps>.txt, and takes it out again. <tree> must have no
# other change in crates/topo/src/lib.rs.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tree=$1 out=$(cd "$2" && pwd) name=$3
shift 3
cd "$tree"
[ $# -gt 0 ] || set -- 1e-9 1e-6 "$(cat .config/least-eps)"
lib=crates/topo/src/lib.rs
git diff --quiet -- $lib
cp "$here/short_edges.rs" crates/topo/src/short_edges.rs
sed -i '0,/^#\[cfg(test)\]$/s//#[cfg(test)]\nmod short_edges;\n#[cfg(test)]/' $lib
trap 'rm -f crates/topo/src/short_edges.rs; git checkout -q -- $lib' EXIT
for eps; do
    CAD_TOLERANCE_EPS=$eps local-scripts/with-build-slot.sh -- cargo nextest run --profile ci \
        -p topo --lib --no-capture -E 'test(=short_edges::battery)' > "$out/$name-$eps.log" 2>&1 \
        || { tail -40 "$out/$name-$eps.log"; exit 1; }
    grep -a '@' "$out/$name-$eps.log" | sed 's/^[^@]*@//' > "$out/$name-$eps.txt"
done
