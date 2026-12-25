#!/bin/bash
# whole queue, one after another
while pgrep -f "sweep.sh (main|head) 1e-9 1 40" >/dev/null; do sleep 3; done
for r in "1e-6 1 60" "1e-9 41 70" "1e-12 1 20"; do set -- $r
 ./sweep.sh main $1 $2 $3 2 & ./sweep.sh head $1 $2 $3 2 & wait; done
