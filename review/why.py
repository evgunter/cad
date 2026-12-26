import sys,collections; sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from judge import *
eps=float(sys.argv[2])
def bow(s):
    if s.k=='L': return 0.
    a,b=s.at(0.),s.at(1.); l=((b[0]-a[0])**2+(b[1]-a[1])**2).sqrt()
    return max(abs(float(((b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0]))/l)) for p in (s.at(t) for t in (.3,.5,.7)))
def work(line):
    t,f,i,r,fnd,un,l=judge(line)
    w=[c for c in fnd if c[0]>10*eps and c[2]>10*eps]
    if f!='VALID' or not w: return None
    c=max(w); segs=[seg_of(x) for x in line.rstrip().split('|')[4].split(';') if x]; n=len(segs)
    H=[Held(k,v,segs[(j+1)%n][1][:2]) for j,(k,v) in enumerate(segs)]
    a,b=c[3],c[4]; A_,B_=H[a],H[b]
    if not(b==a+1 or (b+1)%n==a): return t[0],'far pair',line,c
    lobe=max(x[1] for x in w)/eps
    if lobe<.02: return t[0],'lobe under .02e (rounding, sound by the body)',line,c
    if c[0]<13*eps: return t[0],'crossing within 13e',line,c
    if min(bow(A_),bow(B_))<1.1*eps and not (A_.k=='L' or B_.k=='L') or (A_.k!='L' and bow(A_)<1.1*eps) or (B_.k!='L' and bow(B_)<1.1*eps): return t[0],'a segment bows under 1.1e',line,c
    # the other carrier root, and the most the curves part between the two
    e,o=(A_,B_) if A_.k!='L' else (B_,A_)
    pts=crossings(e,o); 
    tr=[float(e.turned(*e.of(x,y))) for x,y in pts]
    q=e.b if (e is A_)==(b==a+1) else e.a
    mine=min(range(len(pts)),key=lambda j:abs(float(((pts[j][0]-q[0])**2+(pts[j][1]-q[1])**2).sqrt())-c[0]))
    best=9e9
    for j in range(len(pts)):
        if j==mine: continue
        d=tr[j]-tr[mine]
        while d>math.pi: d-=2*math.pi
        while d<-math.pi: d+=2*math.pi
        m=0
        for k in range(1,20):
            th=(tr[mine]+d*k/20)*(1 if e.w>0 else -1); co,si=math.cos(th),math.sin(th)
            x=e.ph[0]*A(co)-e.ph[1]*A(si); y=e.ph[1]*A(co)+e.ph[0]*A(si)
            m=max(m,abs(o.off(*e.xy(x,y))))
        best=min(best,m/eps)
    if best<1.05: return t[0],'two roots, one touch (dip under e)',line,c
    if best<10: return t[0],'two roots, dip e..10e',line,c
    return t[0],'UNEXPLAINED dip %.3g'%best if False else 'UNEXPLAINED',line,c
T=collections.Counter(); keep=[]
with Pool(4) as p:
    for x in p.imap(work,open(sys.argv[1]),64):
        if x:
            T[x[:2]]+=1
            if x[1] in('UNEXPLAINED','two roots, dip e..10e','far pair'): keep.append(x)
for k,v in sorted(T.items()): print(v,*k,sep='\t')
for x in keep[:6]: print('   ',x[1],[y/eps for y in x[3][:3]],x[3][3:],x[2].strip()[:700])
if len(sys.argv)>3:
    for line in open(sys.argv[1]):
        x=work(line)
        if x and x[1].startswith('a segment') and x[0]=='E':
            segs=[seg_of(t) for t in line.rstrip().split('|')[4].split(';') if t]; n=len(segs)
            H=[Held(k,v,segs[(j+1)%n][1][:2]) for j,(k,v) in enumerate(segs)]
            print([(h.k,round(bow(h)/eps,3)) for h in H],[y/eps for y in x[3][:3]],x[3][3:])
