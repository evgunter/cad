# seed z n : both trees on the same draws, then the truth of those that differ
S=/tmp/claude-0/s/067335930218/scratchpad; t=$1-$2-${RV_MODE:-0}${RV_SMOOTH:+s}
for x in head main; do RV_SEED=$1 RV_Z=$2 RV_N=$3 RV_SECS=400 RV_OUT=$S/o-$t.$x timeout 450 /home/user/es-$x-t/debug/examples/rv hunt > $S/s-$t.$x 2>&1 & done; wait
tail -qn1 $S/s-$t.head $S/s-$t.main
python3 - $S/o-$t $S/ids-$t <<'P'
import sys,collections
def rd(p): return {tuple(l.split(' ')[:2]):l for l in open(p)}
h,m=rd(sys.argv[1]+'.head'),rd(sys.argv[1]+'.main')
c=collections.Counter(); ids=[]
f=lambda l:l.split(' | ')[1]
for k in h:
    if k not in m: continue
    a,b=f(h[k]),f(m[k]); A,B=a.startswith('ok'),b.startswith('ok')
    if A and B: c['same' if a==b else 'ok, other count']+=1
    elif A: c['gained']+=1
    elif B: c['LOST']+=1
    else: c['both refuse']+=1
    if (A or B) and a!=b and k[0] not in ids: ids.append(k[0])
print(dict(c)); open(sys.argv[2],'w').write(' '.join(ids))
P
RV_IDS=$S/ids-$t RV_Z=$2 RV_SECS=100 RV_OUT=$S/t-$t.head timeout 200 /home/user/es-head-t/debug/examples/rv hunt > $S/v-$t.head 2>&1 &
RV_IDS=$S/ids-$t RV_Z=$2 RV_SECS=100 RV_OUT=$S/t-$t.main timeout 200 /home/user/es-main-t/debug/examples/rv hunt > $S/v-$t.main 2>&1 & wait
echo "truth of those that differ, head then main:"; cut -c1-300 $S/v-$t.head | tail -12; tail -1 $S/v-$t.main
