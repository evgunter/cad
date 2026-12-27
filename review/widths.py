"""python3 widths.py old new: how much wider the new head's enclosures are, by method, quantity and kappa."""
import sys,struct,statistics as st,collections
f=lambda s:struct.unpack('<d',struct.pack('<Q',int(s,16)))[0]
def rd(p):
    d={};k=None
    for l in open(p):
        if l[:2]=='F ':k=l.split()[1];d[k]={}
        if l[:3]in('clo','qua') and l[4:6]=='OK': w=l.split(); d[k][l[:3]]=[f(x) for x in w[2:6]]
    return d
o,n=rd(sys.argv[1]),rd(sys.argv[2]); c=collections.defaultdict(list)
for k in n:
    kap=float(k.split(':')[3]); b='k<0.1' if kap<.1 else 'k 0.1-0.8' if kap<.8 else 'k 0.8-1.25' if kap<1.25 else 'k 1.25-10' if kap<10 else 'k>10'
    for t in('clo','qua'):
        if t in o.get(k,{}) and t in n[k]:
            for q,i in(('area',0),('flux',2)):
                a=o[k][t][i+1]-o[k][t][i]; z=n[k][t][i+1]-n[k][t][i]
                if a>0: c[(t,q,b)].append((z/a,k,a,z,abs(n[k][t][i])))
for k in sorted(c):
    r=sorted(x[0] for x in c[k]); m=max(c[k]); print(*k,len(r),'median %.2f  p90 %.2f  max %.2f'%(st.median(r),r[int(.9*len(r))],r[-1]),'worst',m[1],'%.1e -> %.1e of %.1e'%m[2:])
