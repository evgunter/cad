# $1 label env... ; run both trees and compare
S=/root/.local/share/cad-work/review-12174-scratch; cd $S/out
run(){ n=$1; shift; for b in ph pm; do timeout 280 $S/bin/$b "$@" > $n.$b.txt 2>$n.$b.err & done; wait
python3 - $n <<'P'
import sys,collections
n=sys.argv[1]
def rd(b):
    d={}
    for l in open(f'{n}.{b}.txt'):
        if l[:1].isdigit():
            i,r=l.split(' ',1); d[int(i)]=r.split(' | ')[0]
    return d
h,m=rd('ph'),rd('pm')
c=lambda d:dict(collections.Counter('ok' if v=='ok' else 'WRONG' if v[:5]=='WRONG' else 'PANIC' if v[:5]=='PANIC' else 'refused' for v in d.values()))
print(n,'head',c(h),'main',c(m),'| main ok -> head not:',[(i,h.get(i,'-')[:150]) for i in m if m[i]=='ok' and h.get(i)!='ok'][:6])
print('   head refusals',collections.Counter(v[:150] for v in h.values() if v!='ok' and v[:5]!='WRONG').most_common(7))
w=[(i,v,m.get(i)) for i,v in h.items() if v[:5]=='WRONG']
if w: print('   WRONG',w[:5])
P
}
