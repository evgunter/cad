#!/bin/bash
cd ~/.local/share/cad-work/r2-plant/crates/geom-brep; export CAD_TOLERANCE_EPS=1e-9
L=$(../../../gbitest --list 2>/dev/null | sed -n 's/: test$//p' | grep -E "^(m5_pr7_ssi|review_m5_pr7b_ssi|cylinder_pair_section|pair_section)::")
for F in 2 4 11; do for t in $L; do echo $F $t; done; done | xargs -P 2 -L1 bash -c 'FAULT=$0 timeout 120 ../../../gbitest --exact $1 >/dev/null 2>&1; echo $0 $1 $? >> ../../../pl/int.log'
L=$(../../../gbtest --list 2>/dev/null | sed -n 's/: test$//p' | grep -E "^(pair_section::(wiring|carried)|pair_section::winds|ssi::tests)")
for F in 11 2 4; do for t in $L; do echo $F $t; done; done | xargs -P 2 -L1 bash -c 'FAULT=$0 timeout 120 ../../../gbtest --exact $1 >/dev/null 2>&1; echo $0 $1 $? >> ../../../pl/int.log'
