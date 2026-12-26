# split file into 4 and judge; merge tallies
f=$1; grep ^ARC $f > $f.arc; split -n r/4 $f.arc $f.p.; for p in $f.p.a?; do timeout 500 ./${J:-judgel} 2 < $p > $p.out & done; wait
cat $f.p.a?.out | grep -v ' arcs ' > $f.bad; cat $f.p.a?.out | python3 -c "
import sys,collections
T=collections.defaultdict(collections.Counter)
for l in sys.stdin:
    if ' arcs ' not in l: continue
    h,r=l.split(': ',1) if not l.startswith('box') else l.split(': ',1)
    for x in r.split(';')[:-1]:
        k,n=x.strip().rsplit(' ',1); T[h][k]+=int(n)
for h in sorted(T): print(h, dict(T[h]))"; rm -f $f.p.* $f.arc
