import sys,re,collections
sys.path.insert(0,'/root/.local/share/cad-work/boxfinish-m4')
from m20 import load
def cls(f): return f['cls']+('/'+re.split(r'[ {]',f['detail'])[0] if f['cls']=='Budget' else '')+('(turned=0)' if f['cls']=='FlipCrossing' and f['detail'].startswith('turned=0 structure=0') else '')
def box(sp): return tuple((float(a),float(b)) for a,b in re.findall(r'=\[([^,]+),([^\]]+)\]',sp))
def inside(a,b): return all(bl<=al and ah<=bh for (al,ah),(bl,bh) in zip(a,b))
a,b=sys.argv[1],sys.argv[2]; A=load(a);B=load(b)
tot=[collections.defaultdict(lambda:[0,0.0]),collections.defaultdict(lambda:[0,0.0])]
changed=[]
for dr in sorted(set(A['final'])|set(B['final'])):
    per=[collections.defaultdict(float),collections.defaultdict(float)]
    for i,R in enumerate((A,B)):
        for f in R['final'].get(dr,[]): tot[i][cls(f)][0]+=1; tot[i][cls(f)][1]+=f['vol']; per[i][cls(f)]+=f['vol']
    if any(abs(per[0][k]-per[1][k])>1e-9 for k in set(per[0])|set(per[1])): changed.append((dr,dict(per[0]),dict(per[1])))
print(a,'->',b,'drives',len(A['final']),len(B['final']))
for k in sorted(set(tot[0])|set(tot[1])): print('  %-28s n %6d -> %6d  volume %10.4f -> %10.4f'%(k,tot[0][k][0],tot[1][k][0],tot[0][k][1],tot[1][k][1]))
print('  drives whose volume by class differs:',len(changed))
for dr,x,y in changed[:12]: print('   ',dr[-70:],{k:round(v,4) for k,v in x.items()},'->',{k:round(v,4) for k,v in y.items()})
# flips in b: what was there in a
grow=collections.Counter(); n=0
for dr,fs in B['final'].items():
    fa=[(box(f['spans']),f) for f in A['final'].get(dr,[])]
    for f in fs:
        if f['cls']!='FlipCrossing': continue
        bx=box(f['spans']); n+=1
        same=[g for b2,g in fa if b2==bx]
        if same: grow['same box, was '+cls(same[0])]+=1; continue
        parts=[g for b2,g in fa if inside(b2,bx)]
        if parts:
            c=collections.Counter()
            for g in parts: c[cls(g)]+=g['vol']
            grow['larger box; inside it before: '+' + '.join('%s %.0f%%'%(k,100*v/f['vol']) for k,v in sorted(c.items()))]+=1
        else:
            sup=[g for b2,g in fa if inside(bx,b2)]
            grow['smaller box inside a former '+(cls(sup[0]) if sup else '?')]+=1
print('  flip leaves under',b,':',n)
for k,v in grow.most_common(14): print('    %4d %s'%(v,k))
