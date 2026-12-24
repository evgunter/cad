#!/bin/bash
# table.sh BIN MODE TURNS... : one line of figures per turn count, run one at a time
B=$1; M=$2; shift 2
for t in "$@"; do timeout 100 $B mode=$M turns=$t $EXTRA > /tmp/t.$$ 2>&1; echo "--- mode=$M turns=$t exit=$?"; grep -E 'BUILD|FINISH|CUT|DIE|JOIN|WALLS|VOLUME|MESH|REFUSED|panicked' /tmp/t.$$ | cut -c1-400; done
