import re,math
def run(src,dst,H,FL,K):
    # FL: list of (face id, surf id, bound, loop, S edge, E edge, h1(F), h2(T))
    t=open(src).read(); D=dict((int(m[1]),m[2]) for m in re.finditer(r'#(\d+) = (.*);\n',t))
    pt=lambda n:[float(x) for x in re.search(r"\(([^()]*)\)\)$",D[n])[1].split(',')]
    nx=[3000000];new=[]
    def a(s): nx[0]+=1; new.append('#%d = %s;'%(nx[0],s)); return nx[0]
    def ins(U,p,rows,u): # rows: list along the direction, each a list of points
        while U.count(u)<p:
            s=max(j for j in range(len(U)) if U[j]<=u); r=U.count(u); Q=[]
            for j in range(len(rows)+1):
                if j<=s-p: Q.append(rows[j])
                elif j>s-r: Q.append(rows[j-1])
                else:
                    al=(u-U[j])/(U[j+p]-U[j]); Q.append([[al*x+(1-al)*y for x,y in zip(A,B)] for A,B in zip(rows[j],rows[j-1])])
            rows=Q; U.insert(s+1,u)
        return U,rows
    def expand(m,k): 
        U=[]
        for mu,v in zip(m.split(', '),k.split(', ')): U+=[float(v)]*int(mu)
        return U
    def col(U): d=sorted(set(U)); return ', '.join(str(U.count(x)) for x in d),', '.join(map(repr,d))
    def halves(U,p,rows,u=.5):
        U,rows=ins(U,p,rows,u); n=len([x for x in U if x<u]); 
        return (U[:n]+[u]*(p+1),rows[:n]),([u]*(p+1)+[x for x in U if x>u],rows[n-1:])
    def pieces(U,p,rows):
        lo,hi=U[0],U[-1]; cs=[lo+(hi-lo)*j/K for j in range(1,K)]
        for u in cs: U,rows=ins(U,p,rows,u)
        ks=[lo]+cs+[hi]; o=[]; at=0
        for j in range(K):
            I=[u for u in U if ks[j]<u<ks[j+1]]; n=len(I)+p+1; o.append(([ks[j]]*(p+1)+I+[ks[j+1]]*(p+1),rows[at:at+n])); at+=n-1
        assert at+1==len(rows),(at,len(rows),p,K,U[:8],U[-8:],[U.count(c) for c in cs]); return o
    P=lambda q:a("CARTESIAN_POINT('', (%r, %r, %r))"%tuple(q))
    def curve(U,p,pts):
        ids=[P(q) for q in pts]; m,k=col(U)
        return a("B_SPLINE_CURVE_WITH_KNOTS('', %d, (%s), .UNSPECIFIED., .F., .F., (%s), (%s), .UNSPECIFIED.)"%(p,', '.join('#%d'%i for i in ids),m,k)),ids
    HH={}
    for h in H:
        e=re.match(r"EDGE_CURVE\('', #(\d+), #(\d+), #(\d+), \.T",D[h]); c=re.search(r"KNOTS\('', (\d+), \(([^)]*)\), [^(]*\(([^)]*)\), \(([^)]*)\)",D[int(e[3])]); p=int(c[1])
        ps=pieces(expand(c[3],c[4]),p,[[pt(int(x[1:]))] for x in c[2].split(', ')]); vs=[int(e[1])]; es=[]; at=[]
        for j,(U,R) in enumerate(ps):
            cu,ids=curve(U,p,[r[0] for r in R]); v=int(e[2]) if j==K-1 else a("VERTEX_POINT('', #%d)"%ids[-1])
            es.append(a("EDGE_CURVE('', #%d, #%d, #%d, .T.)"%(vs[-1],v,cu))); vs.append(v); at.append(R[-1][0])
        HH[h]=(es,vs,at)
    oe=lambda e,f:a("ORIENTED_EDGE('', *, *, #%d, .%s.)"%(e,'T' if f else 'F'))
    faces={}
    for (f,s,S,E,h1,h2) in FL:
        c=re.search(r"KNOTS\('', (\d+), (\d+), \((.*)\)\), \.UNSP[^(]*\(([^)]*)\), \(([^)]*)\), \(([^)]*)\), \(([^)]*)\)",D[s]); pu,pv=int(c[1]),int(c[2])
        G=[[pt(int(x)) for x in re.findall(r'#(\d+)',r)] for r in re.findall(r'\(([^)]*)\)',c[3]+')')]
        rows=[list(r) for r in zip(*G)]
        ps=pieces(expand(c[5],c[7]),pv,rows); U=expand(c[4],c[6]); mu,ku=col(U); out=[]; prev=None
        for j,(V,R) in enumerate(ps):
            if j<K-1:
                mid=R[-1]; p,q=HH[h1][2][j],HH[h2][2][j]; UM=U
                if math.dist(mid[0],p)>math.dist(mid[-1],p): mid=mid[::-1]; UM=[U[0]+U[-1]-x for x in U[::-1]]
                assert math.dist(mid[0],p)<1e-12 and math.dist(mid[-1],q)<1e-12
                m=a("EDGE_CURVE('', #%d, #%d, #%d, .T.)"%(HH[h1][1][j+1],HH[h2][1][j+1],curve(UM,pu,mid)[0]))
            uses=[(S,1) if j==0 else (prev,1),(HH[h2][0][j],1),(E,0) if j==K-1 else (m,0),(HH[h1][0][j],0)]; prev=m
            net=[list(r) for r in zip(*R)]; mv,kv=col(V)
            sf=a("B_SPLINE_SURFACE_WITH_KNOTS('', %d, %d, (%s), .UNSPECIFIED., .F., .F., .F., (%s), (%s), (%s), (%s), .UNSPECIFIED.)"%(pu,pv,', '.join('('+', '.join('#%d'%P(q) for q in r)+')' for r in net),mu,mv,ku,kv))
            l=a("EDGE_LOOP('', (%s))"%', '.join('#%d'%oe(*u) for u in uses)); b=a("FACE_OUTER_BOUND('', #%d, .T.)"%l)
            out.append(a("ADVANCED_FACE('', (#%d), #%d, .T.)"%(b,sf)))
        faces[f]=out
    L=t.split('\n')
    for i,l in enumerate(L):
        m=re.match(r"#(\d+) = EDGE_LOOP\('', \((.*)\)\);",l)
        if m:
            o=[]
            for x in m[2].split(', '):
                q=re.match(r"ORIENTED_EDGE\('', \*, \*, #(\d+), \.(.)",D[int(x[1:])]); e=int(q[1])
                if e in HH: o+=['#%d'%oe(y,q[2]=='T') for y in (HH[e][0] if q[2]=='T' else HH[e][0][::-1])]
                else: o.append(x)
            L[i]="#%s = EDGE_LOOP('', (%s));"%(m[1],', '.join(o))
        if 'CLOSED_SHELL' in l:
            for f,o in faces.items(): L[i]=re.sub(r'#%d\b'%f,', '.join('#%d'%x for x in o),L[i])
    j=[i for i,l in enumerate(L) if l.startswith('ENDSEC')][-1]
    open(dst,'w').write('\n'.join(L[:j]+new+L[j:])); print(dst)
H=[739,796,1548,2247]
A=(1552,1490,135,57,796,1548); B=(2948,2941,100,24,2247,739)
for k in(2,3,4,8):
    run('steps/rod2lh.step','steps/fl%d.step'%k,H,[A,B],k)
CR=[(800,683,148,39,739,796),(2251,2189,117,72,1548,2247)]
run('steps/rod2lh.step','steps/crest4.step',H,[A,B,CR[0]],4)
run('steps/rod2lh.step','steps/all4.step',H,[A,B]+CR,4)
