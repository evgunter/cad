#!/bin/bash
# one.sh build mode seed
ulimit -v 7000000
if [ "$2" = lab ]; then timeout 60 /home/user/rv-12000-target/$1/debug/lab $3 $(($3+1)) 1 2>/dev/null; else timeout 60 /home/user/rv-12000-target/$1/debug/cmp b $3 $(($3+1)) 1 2>/dev/null; fi
exit 0
