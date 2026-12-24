# slow.sh <build name> <scope...>: list check, then half 1/2 of the slow set at the default eps
S=/tmp/claude-0/s/804891962778/scratchpad; N=$1; shift; . /home/user/census-env-tip.sh; cd /home/user/census-tip; unset CAD_TOLERANCE_EPS
ls1(){ cargo nextest list "${SC[@]}" --profile ci --ignore-default-filter -E 'not default()' "$@" --message-format json 2>/dev/null | python3 -c "
import json,sys
d=json.load(sys.stdin)
for b,s in d['rust-suites'].items():
    for t,c in s['testcases'].items():
        if c['filter-match']['status']=='matches' and not c['ignored']: print(b,t)" | LC_ALL=C sort; }
SC=("$@")
ls1 > $S/list-$N-all.txt; ls1 --partition count:1/2 > $S/list-$N-1.txt; ls1 --partition count:2/2 > $S/list-$N-2.txt
{ for f in all 1 2; do wc -l < $S/list-$N-$f.txt; sha256sum < $S/list-$N-$f.txt | cut -c1-64; done; LC_ALL=C sort $S/list-$N-1.txt $S/list-$N-2.txt | cmp - $S/list-$N-all.txt && LC_ALL=C comm -12 $S/list-$N-1.txt $S/list-$N-2.txt | wc -l | grep -qx 0 && echo HALVES-OK; } > $S/list-$N.sum 2>&1
echo done > $S/list-$N.done; grep -q HALVES-OK $S/list-$N.sum && [ "$(head -1 $S/list-$N.sum)" -gt 0 ] || exit 1
CAD_REFUSAL_LOG=$S/refusals-$N.tsv cargo nextest run "${SC[@]}" --profile ci --ignore-default-filter -E 'not default()' --partition count:1/2 --no-fail-fast --test-threads 4 --tool-config-file census:/home/user/cad/probes/landing-census/slow-set.nextest.toml > $S/run-$N.log 2>&1
echo "exit $?" >> $S/run-$N.log; cp $CARGO_TARGET_DIR/nextest/ci/junit.xml $S/junit-$N.xml 2>/dev/null; echo done > $S/run-$N.done
