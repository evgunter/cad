#!/bin/bash
# run.sh <tree> <out-dir> <name> [<eps>...]: puts short_edges.rs and
# hooked_prisms.rs into the checkout <tree> as test modules of `topo`, runs them
# at each tolerance given (else 1e-9, 1e-6 and the least), writes
# <out-dir>/<name>-<eps>.txt and <out-dir>/<name>-<eps>.hooked, and takes them out
# again. <tree> must have no other change in crates/topo/src/lib.rs.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tree=$1 out=$(cd "$2" && pwd) name=$3
shift 3
cd "$tree"
[ $# -gt 0 ] || set -- 1e-9 1e-6 "$(cat .config/least-eps)"
src=crates/topo/src
git diff --quiet -- $src/lib.rs
trap 'rm -f $src/short_edges.rs $src/hooked_prisms.rs; git checkout -q -- $src/lib.rs' EXIT
cp "$here/short_edges.rs" "$here/hooked_prisms.rs" $src/
sed -i '0,/^#\[cfg(test)\]$/s//#[cfg(test)]\nmod short_edges;\n#[cfg(test)]\nmod hooked_prisms;\n#[cfg(test)]/' $src/lib.rs
for eps; do
    log=$out/$name-$eps.log
    CAD_TOLERANCE_EPS=$eps local-scripts/with-build-slot.sh -- cargo nextest run --profile ci \
        -p topo --lib --no-capture -E 'test(=short_edges::battery) or test(=hooked_prisms::battery)' \
        > "$log" 2>&1 || { tail -40 "$log"; exit 1; }
    grep -aoE '@(roof|prism|cut)\|.*' "$log" | cut -c2- > "$out/$name-$eps.txt"
    grep -aoE '@[a-z ]+/[0-9.]+/[0-9e-]+ .*' "$log" | cut -c2- > "$out/$name-$eps.hooked"
done
