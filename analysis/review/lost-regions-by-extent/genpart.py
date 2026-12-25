"""genpart.py <seed> <n> <out> [s]: unions where 2 to 4 flush tops merge (some with a hole or an L, some
overlapping) and one or two covers, some with a hole, lie over several of them. 's' shears the plan."""
import random,sys,time
import oracle
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); out=sys.argv[3]; r=R.choice
if len(sys.argv)>4: oracle.PLAN=(0.9,0.55,-0.3,1.1)
T=oracle.tmap; g=lambda v:repr(round(v,12))
def pts(l): return ' '.join(f"{g(T(x,y,0)[0])},{g(T(x,y,0)[1])}" for x,y in l)
def rect(x0,x1,y0,y1,z,hole=None):
    s=f"0,0,{z[0]}/1,0,0/0,1,0/{z[1]-z[0]}/"+pts([(x0,y0),(x1,y0),(x1,y1),(x0,y1)])
    if not hole: return s,[(x0,x1,y0,y1,*z)]
    a,b,c,d=hole
    return s+'|'+pts([(a,c),(a,d),(b,d),(b,c)]),[(x0,x1,y0,c,*z),(x0,x1,d,y1,*z),(x0,a,c,d,*z),(b,x1,c,d,*z)]
def ell(x0,x1,y0,y1,cx,cy,z):
    return f"0,0,{z[0]}/1,0,0/0,1,0/{z[1]-z[0]}/"+pts([(x0,y0),(x1,y0),(x1,cy),(cx,cy),(cx,y1),(x0,y1)]),[(x0,x1,y0,cy,*z),(x0,cx,y0,y1,*z)]
G=list(range(0,10))
def sp(lo,hi):
    a=r(range(0,10-lo)); return a,min(9,a+R.randint(lo,hi))
def body(z,big):
    x,y=(sp(3,7),sp(3,7)) if big else (sp(1,8),sp(1,8)); q=R.random()
    if x[1]-x[0]>2 and y[1]-y[0]>2:
        if q<.25:
            a=r(range(x[0]+1,x[1]-1)); c=r(range(y[0]+1,y[1]-1)); return rect(*x,*y,z,(a,R.randint(a+1,x[1]-1),c,R.randint(c+1,y[1]-1)))
        if q<.45: return ell(*x,*y,R.randint(x[0]+1,x[1]-1),R.randint(y[0]+1,y[1]-1),z)
    return rect(*x,*y,z)
def top(b): return {(x,y) for a in b for x in range(a[0],a[1]) for y in range(a[2],a[3])}
S=open(out+'.txt','w'); O=open(out+'.oracle','w'); k=0; t0=time.time()
while k<n and time.time()-t0<100:
    f=r([2,3,3,4]); m={}
    for c in 'abcd'[:f]: m[c]=body((0,2),True)
    cov='fgh'[:r([1,2,2])]
    for c in cov: m[c]=body(r([(1,3),(1,4)]),R.random()<.6)
    tops=[top(m[c][1]) for c in 'abcd'[:f]]
    if not any(sum(bool(top(m[c][1])&t) for t in tops)>1 for c in cov): continue
    oracle.CROSS[0]=0
    try: tb=oracle.table({a:b for a,(_,b) in m.items()},('U',*m))
    except (AssertionError,KeyError): continue
    if tb is None or sum('{' in x for x in tb)<2: continue
    if len(set(tb))<4: continue
    nm=f"p{sys.argv[1]}-{k}"
    S.write(f"{nm}; "+' & '.join(f"{a}={s}" for a,(s,_) in m.items())+f"; U({','.join(m)})\n"); O.write(f"== {nm}\n"+'\n'.join(tb)+'\n'); k+=1
print(k)
