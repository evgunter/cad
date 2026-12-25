#!/bin/bash
# par.sh <tag> <eps> <n per job> <jobs' firsts...> -- <probe args with F and N>: both builds, 2 at a time each
tag=$1 eps=$2 n=$3; shift 3; fs=(); while [ "$1" != -- ]; do fs+=($1); shift; done; shift; mkdir -p par
export NOVOL=1 CAD_TOLERANCE_EPS=$eps
for f in ${fs[@]}; do for p in main head; do echo "$p $f"; done; done | xargs -P 4 -L1 bash -c 'a="'"$*"'"; a=${a/ F / $1 }; a=${a/ N / '$n' }; timeout 250 ./bin-$0 $a > par/'$tag.$eps'.$0.$1 2>/dev/null'
