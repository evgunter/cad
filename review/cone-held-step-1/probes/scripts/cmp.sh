#!/bin/bash
# cmp.sh <suffix> [a] [b]
cd ~/.local/share/cad-work/review-cone-held/logs; A=${2:-head}; B=${3:-main}
echo "$(wc -l < $A-$1.out) $(wc -l < $B-$1.out)"; diff <(cut -f1-4 $A-$1.out) <(cut -f1-4 $B-$1.out) > d-$1.txt; grep -c '^<' d-$1.txt; grep '^<' d-$1.txt | head -${N:-20}
[ -f $A-$1.margins ] && [ -f $B-$1.margins ] && diff $A-$1.margins $B-$1.margins
