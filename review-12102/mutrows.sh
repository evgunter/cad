cd /tmp/claude-0/s/671013510833/scratchpad
run(){ MUT=$1 timeout 200 ./probe-mut one $3 1 0 0 2>/dev/null | awk -F'|' -v m=$1 -v n="$2" '{print m, n, $2}'; }
export -f run
for m in 0 1 2 3 4 5 6 7 8 9 10; do while IFS=: read n a; do echo "$m;$n;$a"; done <<X
tips25:through 25 3 0 2 2 0 0 0.5
far45:through 45 1.5 0 2 2 0 0 2.5
thin25:through 25 1.5 0 2 2 0 0 2.5
tip18:through 18 1.5 0 2 2 2.002 1.015 2.5
loop48:through 48.65 2 0 2 2 -1.05 -3.07 2.5
order38plus:through 38.2 1 1 3 3 0.67 0.009 2.5
order39.7:through 39.7 1 5.93 3 2 3.14159265 0 1.5
pass25:through 25 1.5 0 2 2 0.6 0.1 0.5
pass60:through 60 1.5 0 2 2 0.6 0.1 2.5
X
done | xargs -P2 -d'\n' -I{} bash -c 'IFS=";" read m n a <<< "{}"; run "$m" "$n" "$a"'
