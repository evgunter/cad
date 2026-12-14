#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1
cd $W/mut && git checkout -q -- . 
for c in bef9fe6965 686f510837; do
  git checkout -q --detach $c
  cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(an_ellipses_form_stays_within_its_bound_on_every_chart)' > $W/d2/out/bis_$c.log 2>&1; echo "exit $?" >> $W/d2/out/bis_$c.log
done
