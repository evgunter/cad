#!/bin/bash
cd ~/.local/share/cad-work/r2-plant/crates/geom-brep; export CAD_TOLERANCE_EPS=1e-9; P=../../../pl
while read F n; do echo "$F $n"; done | xargs -P 3 -L1 bash -c 'r=$(FAULT=$0 timeout 170 ../../../gbitest --exact $1 2>&1 | grep -o "test result: [a-zA-Z]*"); echo "$0 $1 ${r:-TIMEOUT}"' >> $P/i.all
