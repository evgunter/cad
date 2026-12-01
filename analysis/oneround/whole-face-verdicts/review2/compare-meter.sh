#!/bin/bash
# usage: compare-meter.sh <base.tsv> <head.tsv>
b=$1; h=$2; t=$(mktemp -d)
for k in PAIR ALIGN; do
  grep "^$k" $b | sort | uniq -c | awk '{c=$1; $1=""; print $0 "\t#" c}' | sort > $t/b.$k
  grep "^$k" $h | sort | uniq -c | awk '{c=$1; $1=""; print $0 "\t#" c}' | sort > $t/h.$k
  grep "^$k" $b | sort -u > $t/bu.$k; grep "^$k" $h | sort -u > $t/hu.$k
  echo "$k: base $(grep -c "^$k" $b) readings ($(wc -l < $t/bu.$k) distinct); head $(grep -c "^$k" $h) readings ($(wc -l < $t/hu.$k) distinct)"
  echo "  distinct readings only on the base: $(comm -23 $t/bu.$k $t/hu.$k | wc -l)"
  echo "  distinct readings only on the head: $(comm -13 $t/bu.$k $t/hu.$k | wc -l)"
done
echo "split_sector_coplanar, by verdict:"
for f in $b $h; do echo "  $(basename $f): $(grep "^ALIGN.split_sector_coplanar" $f | awk -F'\t' '{print $NF}' | sort | uniq -c | tr '\n' ' ')"; done
echo "head-only distinct split_sector_coplanar readings that are not Oblique (a lower-reach reading in the band or Zero, or a new row's):"
comm -13 $t/bu.ALIGN $t/hu.ALIGN | grep "split_sector_coplanar" | awk -F'\t' '$NF != "Oblique" {print "  arm=" $7 " " $NF}' | sort | uniq -c
echo "base-only distinct readings (first 5):"; comm -23 $t/bu.ALIGN $t/hu.ALIGN | head -5 | cut -c1-300; comm -23 $t/bu.PAIR $t/hu.PAIR | head -5 | cut -c1-300
