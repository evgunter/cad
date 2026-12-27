from spin import run
import re,collections,math
from concurrent.futures import ThreadPoolExecutor
def look(seed):
    r=run(seed)
    if not r or not r[1]: return None
    want,ops=r; out=[]
    for op in ops:
        vs={'A':set(),'B':set()}
        for l in op['arcs']:
            o=re.search(r'arcs (\w)',l)[1]; vs[o]|=set(re.findall(r'VertexKey\((\w+)\)',l))
        if not vs['A'] or not vs['B']: continue
        rays=[];none=0
        for l in op['pairs']:
            v=re.findall(r'VertexKey\((\w+)\)',l)[:2]
            if v[0] in vs['A'] and v[1] in vs['B']:
                for t in re.findall(r'\((?:In, Out|Out, In)\), (Some\(\[[^\]]*\]\)|None)\)',l):
                    if t=='None': none+=1; continue
                    x=[float(y) for y in re.findall(r'Some\((-?[\d.e-]+)\)',t)]; n=math.hypot(*x); rays.append(tuple(round(y/n,5)+0.0 for y in x))
        c=collections.Counter(rays); out.append((want,len(rays)+none,len(c)+none,sum(v>1 for v in c.values()),none))
    return seed,out
with ThreadPoolExecutor(4) as ex: R=[r for r in ex.map(look,range(300,1600)) if r and r[1]]
t=collections.Counter(); eg={}
for s,o in R:
    for w,n,u,d,none in o: k=(f'link {w} records {n} rays {u} doubled {d} rayless {none}'); t[k]+=1; eg.setdefault(k,set()).add(s)
for k,v in t.most_common(): print(v,k,sorted(eg[k])[:6],len(eg[k]))
