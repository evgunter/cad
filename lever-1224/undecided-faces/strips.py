# 1-D roof profile (unit eps). strips=(p,q); pair readings and the run rule, per operation's bound.
import numpy as np, itertools, sys
K=10
def line(s): (x0,y0),(x1,y1)=s; m=(y1-y0)/(x1-x0); return lambda x:y0+m*(x-x0)
def off(ln,pts): return max(abs(y-ln(x)) for x,y in pts)
def pair(a,b):  # faces: dict(cells, ln)
    v=max(off(a['ln'],b['cells']),off(b['ln'],a['cells'])); return v,('Zero' if v<=1 else 'band' if v<K else 'two')
def once(F,link,orig):
    runs=[[0]]
    for i in range(1,len(F)):
        r=pair(F[i-1],F[i])[1]
        (runs[-1].append(i) if r in link else runs.append([i]))
    out=[]
    for r in runs:
        if len(r)==1: out.append(F[r[0]]);continue
        for k in orig(r,F):
            cells=[c for i in r for c in F[i]['hist']]
            if off(F[k]['ln'],cells)<=1:
                xs=[c for i in r for c in F[i]['cells']]; ends=[min(xs),max(xs)]
                out.append(dict(cells=ends,ln=F[k]['ln'],hist=cells,name='+'.join(F[i]['name'] for i in r)+'@'+F[k]['name'].split('@')[-1])); break
        else: out+= [F[i] for i in r]
    return out
def mk(P,names): return [dict(cells=[P[i],P[i+1]],ln=line((P[i],P[i+1])),hist=[P[i],P[i+1]],name=names[i]) for i in range(len(P)-1)]
fwd=lambda r,F:r; rev=lambda r,F:r[::-1]
def show(t,F): print(t,[f['name'] for f in F],'pairs',[ '%.2f %s'%pair(F[i],F[i+1]) for i in range(len(F)-1)])
def restheld(a,b): # what a value check at rest sees: cells present only
    c=a['cells']+b['cells']; return [round(off(f['ln'],c),2) for f in(a,b)]
for far in(8,13):
    P=[(0,0),(1,0),(1.5,.5),(far,.5)]
    for o,n in((fwd,'A first'),(rev,'B first')):
        F=mk(P,'ABC'); show(f'ramp C to {far} start',F)
        G=once(F,('Zero','band'),o); show('  '+n+' pass1',G)
        H=once(G,('Zero','band'),o); show('  '+n+' pass2',H)
P=[(0,0),(.4,0),(.5,-.9),(.6,0),(1,0),(1.5,.5),(80,.5+78.5*.1)]
F=mk(P,['A','v','w','D','B','C']); show('dimple start',F)
G=once(F,('Zero','band'),fwd); show('  pass1',G); print('  value check at rest: worst cell off each record',restheld(*G[:2]))
print('  operation bound: operand cells off C: %.2f, off A: %.2f'%(off(G[1]['ln'],G[0]['hist']+G[1]['hist']),off(G[0]['ln'],G[0]['hist']+G[1]['hist'])))
show('  pass2 (operand cells)',once(G,('Zero','band'),fwd))
