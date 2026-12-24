#!/usr/bin/env bash
# time.sh <rounds> <name=binary>...: interleaved rounds, one process at a time, rows on stdout.
set -euo pipefail
export ZZ_DOCS="${ZZ_DOCS:-$(cd "$(dirname "$0")" && pwd)/docs}" ZZ_REPEAT=1
cases=${CASES:-'pin_in_bore#v37;kitchen_sink#v4;heat_sink#v7;measured_web#v6;die_composed#v18'}
rounds=$1; shift
for ((r = 0; r < rounds; r++)); do for s in "$@"; do ZZ_CASE="$cases" "${s#*=}" | sed "s/^/${s%%=*} /"; done; done
