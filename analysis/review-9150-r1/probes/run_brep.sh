#!/bin/bash
# $1 = tree, $2 = out dir
cd "$1" && REVIEW_OUT="$2" cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(review_doors) | test(review_near_gap)' > "$2/run.log" 2>&1
echo "exit $?" >> "$2/run.log"
