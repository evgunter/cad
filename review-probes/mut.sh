#!/bin/bash
S=/tmp/claude-0/s/796588781816/scratchpad; cd /home/user/rev/crates/topo
echo "== $1: $(PROBE_MUT=$1 timeout ${2:-45} $S/topo_tests --exact --test-threads 1 $(cat $S/rows.txt) 2>/dev/null | grep -E "FAILED$|^test result" | sed -E 's/^test (.*) \.\.\. FAILED/\1/' | tr '\n' ';' | sed 's/finished in//')"
