# summ.sh dir: per test, verdict counts and refusal exits
for f in $1/*.log; do
  echo "== $(basename $f .log) $(grep -q '^test result: ok' $f && echo PASS || echo FAIL)"
  grep -o 'TMPGATE .*verdict=[A-Za-z]*' $f | grep -o ' f64 \| Interval \|verdict=[A-Za-z]*' | paste -d' ' - - | sort | uniq -c
  grep -h TMPREFUSE $f | sed -E 's/.*site=([^ ]*) depth=([0-9]*).*arm: ([A-Za-z]*).*exit=([^ ]*) x=([A-Za-z]*):[^ ]* ([A-Za-z]*(\(Vertices)?)[^|]*\| y=([A-Za-z]*):[^ ]* ([A-Za-z]*(\(Vertices)?).*/\1@\2 \3 \4 \5:\6 x \8:\9/' | sort | uniq -c | sort -rn | head -${N:-8}
done
