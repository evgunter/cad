#!/bin/bash
grep -E "^\s+(FAIL|TIMEOUT|SIG)|Summary|BUILD FAILED|PATCH FAILED" $1 | awk '!s[$0]++' | sed -E 's/^\s+//' | cut -c1-165
echo "passes: $(grep -E '^\s+PASS' $1 | awk '!s[$0]++' | wc -l)"
