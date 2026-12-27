#!/bin/bash
cd /home/user/rv-head/crates/step-import
o=$(RVM=$1 CAD_TOLERANCE_EPS=1e-9 timeout 900 ~/bin/allm --test-threads 1 --include-ignored a_drilled_spline a_folded_printed 2>&1)
echo "I$1: $(echo "$o" | grep -E '^test .*FAILED' | sed 's/test //;s/ \.\.\. FAILED//' | tr '\n' ' ') | $(echo "$o" | grep 'test result')" >> ~/w/mi.out
