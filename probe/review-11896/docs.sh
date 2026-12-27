# docs.sh BIN LIMIT_S SPECS...  : each spec in its own process, 3 at once, 4.6 GB
BIN=$1; L=$2; shift 2
printf '%s\n' "$@" | xargs -P 3 -I{} bash -c 'set -o pipefail; ulimit -v 4600000; o=$(RV_DOC={} timeout '$L' '$BIN' --ignored --exact --nocapture rv_docs::rv_box_against_members 2>&1); c=$?; echo "$o" | { grep -E "certified in|refused in|NOT DRIVEN" | cut -c1-520; } || echo "{}: NO ANSWER exit $c $(echo "$o" | grep -E "panick|alloc" | head -2 | cut -c1-200)"'
