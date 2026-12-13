import re, sys, collections, mpmath as M
M.mp.dps=50
u=2.0**-53
num=r'(-?[0-9.]+(?:e-?[0-9]+)?|NaN|inf)'
def vec(s, key):
    m=re.search(key+r' (?:Point3|Vec3) \{ x: '+num+', y: '+num+', z: '+num+' \}', s); return [M.mpf(m.group(i)) for i in (1,2,3)]
def ivec(s,key):
    m=re.search(key+r' (?:Point3|Vec3) \{ x: (.*?), y: (.*?), z: (.*?) \}', s)
    return [mid(m.group(i)) for i in (1,2,3)]
def mid(x):
    m=re.search(r'lo: '+num+', hi: '+num, x); return (M.mpf(m.group(1)),M.mpf(m.group(2)))
def sub(a,b): return [x-y for x,y in zip(a,b)]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
def norm(a): return M.sqrt(dot(a,a))
def res(P,co,ca,r,po,pn):
    w=norm(cross(sub(P,co),ca))/norm(ca)-r
    pl=dot(sub(P,po),pn)/norm(pn)
    return w,pl
agg=collections.defaultdict(lambda:[0.0,0.0,0.0,0.0]); arg={}
iw=collections.defaultdict(float); icont=0; inot=[]
for line in open(sys.argv[1]):
    if ' OK ' not in line: continue
    tag=line.split(' OK')[0]; kind=tag[0]
    fields=dict(re.findall(r'(r|tilt|xi)(-?[0-9.e-]+)', tag))
    tilt=float(re.search(r'tilt([0-9.e-]+)',tag).group(1)); r=M.mpf(re.search(r' r ([0-9.e-]+) po',line).group(1))
    if kind=='F':
        A=[M.mpf(x) for x in re.search(r'OK A '+num+' '+num+' '+num, line).groups()]
        co,ca,po,pn=vec(line,'co'),vec(line,'ca'),vec(line,'po'),vec(line,'pn')
        w,pl=res(A,co,ca,r,po,pn)
        scale=u*(norm(A)+r)
        # the pivot: foot of reach on axis; scale of f
        k=('tilt%g'%tilt, 'r%g'%float(r))
        g=agg[k]
        g[0]=max(g[0],float(abs(w)/scale)); g[1]=max(g[1],float(abs(pl)/scale))
        # other points on the curve
        for key in ['pts']:
            pass
        ph=float(re.search(r'phase '+num,line).group(1)); c0=M.cos(ph)
        g[2]=max(g[2], float(abs(c0)-(1-0.5*tilt)))  # >0 means hold violated (c~tilt approx)
        if float(abs(w)/scale)==g[0] or float(abs(pl)/scale)==g[1]: arg[k]=tag
    else:
        Ai=[mid(x) for x in re.search(r'OK A (Interval\(.*?\)) (Interval\(.*?\)) (Interval\(.*?\))', line).groups()]
        width=max(hi-lo for lo,hi in Ai)
        A=[(lo+hi)/2 for lo,hi in Ai]
        co=[ (a+b)/2 for a,b in ivec(line,'co')]; ca=[(a+b)/2 for a,b in ivec(line,'ca')]; po=[(a+b)/2 for a,b in ivec(line,'po')]; pn=[(a+b)/2 for a,b in ivec(line,'pn')]
        w,pl=res(A,co,ca,r,po,pn)
        k=('tilt%g'%tilt,'r%g'%float(r))
        rel=float(width/(u*(norm(A)+r)))
        iw[k]=max(iw[k],rel)
        # containment: the box half-width must reach the residual of its midpoint (both surfaces)
        if abs(w)>width or abs(pl)>width: inot.append((tag,float(w),float(pl),float(width)))
for k in sorted(agg): print('F',k,'wall %.3g plane %.3g  (u(|A|+r))  hold-excess %.2g'%tuple(agg[k][:3]), arg.get(k))
for k in sorted(iw): print('I',k,'anchor width %.3g u(|A|+r)'%iw[k])
print('I midpoints off a surface by more than the box width:',len(inot)); print(inot[:5])
