# per log: verdict counts by scalar, and the refusals' exit+corner
for f in "$@"; do
  echo "== $(basename $f .log)"
  grep -o 'TMPGATE.*' $f | sed -E 's/.*door=\S+ (\S+) .*verdict=([A-Za-z]+).*/\1 \2/' | sort | uniq -c | tr '\n' ';'; echo
  grep -o 'TMPREFUSE.*' $f | sed -E 's/.*site=(\S+) depth=(\S+).* :: exit=(\S+) x=(\S+) (\S+).* y=(\S+) (\S+).*/\1@\2 \3 x=\4 \5 y=\6 \7/' | cut -c1-200 | sort | uniq -c
done
