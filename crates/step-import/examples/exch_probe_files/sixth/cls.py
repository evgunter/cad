import re,ast,itertools,sys
def shape(t):
    if t.startswith("prism"):
        loops,z=t[5:].rsplit("z",1); return ast.literal_eval(loops),ast.literal_eval(z)
    b=ast.literal_eval(t); (a,c),(d,e),z=b; return [[(a,d),(c,d),(c,e),(a,e)]],z
def cells(loops,n=12):
    out=set()
    for i in range(n):
        for j in range(n):
            x,y=i+.5,j+.5; k=0
            for l in loops:
                for (x0,y0),(x1,y1) in zip(l,l[1:]+l[:1]):
                    if (y0>y)!=(y1>y) and x0>x: k+=1
            if k%2: out.add((i,j))
    return out
def comps(s,corner=True):
    s=set(s);n=0
    while s:
        n+=1;t=[s.pop()]
        while t:
            i,j=t.pop()
            for a in(-1,0,1):
                for b in(-1,0,1):
                    if (corner or a*b==0) and (i+a,j+b) in s: s.remove((i+a,j+b));t.append((i+a,j+b))
    return n
def residue(case):
    m=dict(re.findall(r"(m\d)=(.*?)(?= m\d=| want)",case)); sh={k:shape(v) for k,v in m.items()}
    tops=[cells(l) for l,z in sh.values() if z==[0,2]]; cov=[cells(l) for l,z in sh.values() if z[0]==1]
    for f in tops:
        for i,c in enumerate(cov):
            rest=cov[:i]+cov[i+1:]
            for r in range(len(rest)+1):
                for sub in itertools.combinations(rest,r):
                    if comps((f&c)-set().union(*sub))>1: return True
    return False
