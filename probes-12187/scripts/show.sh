#!/bin/bash
# show.sh BIN SEED INDEX EPS
timeout 60 $1 $2 100000000 $4 q $3 2>/dev/null | python3 -c "
import sys
for l in sys.stdin:
    l=l.rstrip(); print(l if len(l)<900 else l[:400]+' ... '+l[-250:])"
