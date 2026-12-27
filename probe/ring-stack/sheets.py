import math,re,subprocess,os
def arcpts(p,q,b,n=40):
    if b==0: return [p]
    # bulge b = tan(quarter angle), left of travel positive sagitta to the right side convention as in the kernel: sample both by circle
    th=4*math.atan(b); cx,cy=q[0]-p[0],q[1]-p[1]; d=math.hypot(cx,cy); r=d/2/math.sin(th/2); h=r*math.cos(th/2)
    mx,my=(p[0]+q[0])/2,(p[1]+q[1])/2; ox,oy=mx-cy/d*h,my+cx/d*h
    a0=math.atan2(p[1]-oy,p[0]-ox); return [(ox+abs(r)*math.cos(a0+th*i/n),oy+abs(r)*math.sin(a0+th*i/n)) for i in range(n)]
def poly(P):
    out=[]
    for i,(p,b) in enumerate(P): out+=arcpts(p,P[(i+1)%len(P)][0],b)
    return out
def ins(x,y,P):
    r=False
    for i in range(len(P)):
        (x1,y1),(x2,y2)=P[i],P[i-1]
        if (y1>y)!=(y2>y) and x<(x2-x1)*(y-y1)/(y2-y1)+x1: r=not r
    return r
D={}
for s in (233,757,5016,5225,5848):
    o=subprocess.run(['python3','grid.py','holes',str(s)],capture_output=True,text=True).stdout.split('\n')
    prisms=[]; ang=float(o[0].split('turn ')[1])
    for l in o[1:]:
        if l.strip():
            m=re.match(r'\s+(\[.*\]) \((.*)\)$',l); prisms.append((eval(m[1]),tuple(map(float,m[2].split(',')))))
    e=subprocess.run(['bin/ring.head','holes',str(s),str(s+1)],capture_output=True,text=True).stdout.split('\n')
    names=[(l.split('/')[2].split(' ')[0],l) for l in e if l.startswith('holes')]; plate=[n for n in names if re.match(r'[ab]\d',n[0])]
    tools={}; it=iter([p for p in prisms]); cur=None; A=[];B=[]
    # order: a's square, its holes and plugs in order, b's square, ...
    pl=[n for n,_ in plate]; ka=[n for n in pl if n[0]=='a']; kb=[n for n in pl if n[0]=='b']; ok={n:('ERR' not in l) for n,l in plate}
    # a tool drawn twice where one was refused has no row of its own; keep those with a row
    ai=[i for i,(P,z) in enumerate(prisms) if len(P)==4 and P[1][0][0]-P[0][0][0]>=3 and P[1][0][1]==P[0][0][1]]
    D[s]=(ang,prisms,ai,ka,kb,ok)
    def build(sq,items,keys):
        ops=[]
        rest=list(items)
        for k in keys:
            if not rest: break
            P,z=rest.pop(0); ops.append(('+' if k.endswith('f') else '-',poly(P),ok[k]))
        return (poly(prisms[sq][0]),ops)
    a=build(ai[0],prisms[ai[0]+1:ai[1]],ka); b=build(ai[1],prisms[ai[1]+1:],kb)
    def mat(S,x,y):
        m=ins(x,y,S[0])
        for o_,P,good in S[1]:
            if not good: continue
            i=ins(x,y,P); m=(m or i) if o_=='+' else (m and not i)
        return m
    raw=subprocess.run(['bin/ring.raw','holes',str(s),str(s+1)],env=dict(os.environ,REVIEW_RAW='1'),capture_output=True,text=True).stdout
    for l in raw.split('\n'):
        m=re.match(r'holes/\d+/(ab(?:ab|ba)) (\w+) ERR LineWedges.*from: "\(([-\d.]+), ([-\d.]+)',l)
        if not m: continue
        x,y=float(m[3]),float(m[4]); c,n=math.cos(ang),math.sin(ang); X,Y=c*x+n*y,-n*x+c*y
        P,Q=(a,b) if m[1]=='abab' else (b,a); f={'Intersect':lambda u,v:u and v,'Subtract':lambda u,v:u and not v,'Union':lambda u,v:u or v}[m[2]]
        N=3600; ring=[f(mat(P,X+1e-3*math.cos(2*math.pi*(i+.37)/N),Y+1e-3*math.sin(2*math.pi*(i+.37)/N)),mat(Q,X+1e-3*math.cos(2*math.pi*(i+.37)/N),Y+1e-3*math.sin(2*math.pi*(i+.37)/N))) for i in range(N)]
        ch=[i for i in range(N) if ring[i]!=ring[i-1]]
        print(s,m[1],m[2],'at',(round(X,4),round(Y,4)),'sheets',len(ch),'sectors of material',[round((b_-a_)%N*360/N,1) for a_,b_ in zip(ch,ch[1:]+ch[:1]) if ring[a_]], 'plates',ok)
