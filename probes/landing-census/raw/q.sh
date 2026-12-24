cd /tmp/claude-0/s/804891962778/scratchpad; N=${1:-ts}; sed 's/\x1b\[[0-9;]*m//g' run-$N.log | grep -E '^\s*(PASS|FAIL|TIMEOUT|SIG\w*|ABORT|LEAK\S*) \[' | sed -E 's/.*\) +(\S+) (\S+).*/\1 \2/' > order.txt; python3 tip.py run-$N.log refusals-$N.tsv tip-1.tsv; python3 - <<'P'
T=set(open('told.txt').read().split('\n')); L=open('tip-1.tsv').read().rstrip('\n').split('\n')
open('tip-q.tsv','w').write('\n'.join([L[0]]+[l for l in L[1:] if l.split('\t')[0] not in T])+'\n')
P
python3 cmp.py tip-q.tsv | cut -c1-340; tail -n +2 tip-q.tsv | cut -f4 | sort | uniq -c; date -u
