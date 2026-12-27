import re,sys,math
from fractions import Fraction as F
f,out=sys.argv[1:3]; t=open(f).read()
E={int(a):b for a,b in re.findall(r'#(\d+) = (.*?);\n',t.replace('\r',''),re.S)}
ref=lambda s:[int(x) for x in re.findall(r'#(\d+)',s)]
vec=lambda i:tuple(float(x) for x in re.search(r'\(([-\d.E+, ]+)\)',E[i])[1].split(','))
edges={}
for i,b in E.items():
    if b.startswith('ADVANCED_FACE'):
        rs=ref(b)
        for bd in rs[:-1]:
            for lp in ref(E[bd]):
                for oe in ref(E[lp]): edges.setdefault(ref(E[oe])[0],set()).add(rs[-1])
move={}; worst=0
for e,ss in edges.items():
    pl=[s for s in ss if E[s].startswith('PLANE')]; w=[s for s in ss if 'B_SPLINE_SURFACE' in E[s]]
    if not(pl and w): continue
    r=ref(E[ref(E[pl[0]])[0]]); o,n=vec(r[0]),vec(r[1]); L=math.sqrt(sum(x*x for x in n)); n=[x/L for x in n]
    g=re.search(r'B_SPLINE_SURFACE\w*\((?:\'\', )?\d+, \d+, \(\((.*?)\)\)',E[w[0]],re.S)[1]
    rows=[ref(x) for x in re.split(r'\),\s*\(',g)]
    sides=[rows[0],rows[-1],[r[0] for r in rows],[r[-1] for r in rows]]
    for side in sides:
        ds=[sum((a-b)*c for a,b,c in zip(vec(k),o,n)) for k in side]
        if max(map(abs,ds))<1e-6:
            for k,d in zip(side,ds):
                worst=max(worst,abs(d)); p=vec(k)
                q=tuple(a-d*c for a,c in zip(p,n))
                if k in move and max(abs(a-b) for a,b in zip(move[k],q))>1e-12: print('two caps move',k)
                move[k]=q
for k,q in move.items():
    a=E[k]; b=re.sub(r'\(([-\d.E+, ]+)\)','(%s)'%', '.join(repr(x).upper() if '.' in repr(x) else repr(x).upper().replace('E','.E') for x in q),a,count=1)
    t=t.replace('#%d = %s;'%(k,a),'#%d = %s;'%(k,b))
open(out,'w').write(t); print(f.split('/')[-1],len(move),'poles moved, at most %.2e'%worst)
