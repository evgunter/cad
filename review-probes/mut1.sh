#!/bin/bash
cd /home/user/rev/crates/topo; m=$1; shift
echo "== $m: $(PROBE_MUT=$m timeout 55 /tmp/claude-0/s/796588781816/scratchpad/topo_tests --exact --test-threads 1 "$@" 2>/dev/null | grep -E "FAILED$|^test result" | tr '\n' ';' | cut -c1-500)"
