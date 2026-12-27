import re,sys
def split(src,dst,k,which=None):
    L=open(src).read().split('\n'); R={}
    for i,l in enumerate(L):
        m=re.match(r'#(\d+) ?= ?(.*);$',l)
        if m:R[int(m[1])]=(i,m[2])
    pt=lambda n:[float(x) for x in re.search(r"\(([^()]*)\)\)$",R[n][1])[1].split(',')]
    nx=[2000000]; new=[]
    def a(t): nx[0]+=1; new.append('#%d = %s;'%(nx[0],t)); return nx[0]
    rep={}; done=0
    for e,(i,t) in list(R.items()):
        m=re.match(r"EDGE_CURVE\('', #(\d+), #(\d+), #(\d+), \.(T|F)\.\)",t)
        if not m: continue
        c=R[int(m[3])][1]
        b=re.search(r"B_SPLINE_CURVE_WITH_KNOTS\('', (\d+), \(([^)]*)\), [^(]*\(([^)]*)\), \(([^)]*)\)",c)
        if not b: continue
        if which is not None and done not in which: done+=1; continue
        done+=1
        assert m[4]=='T'
        p=int(b[1]);P=[pt(int(x[1:])) for x in b[2].split(', ')]
        U=[];
        for mu,v in zip(b[3].split(','),b[4].split(',')): U+= [float(v)]*int(mu)
        lo,hi=U[0],U[-1]; cuts=[lo+(hi-lo)*j/k for j in range(1,k)]
        for u in cuts:
            while U.count(u)<p:
                s=max(j for j in range(len(U)) if U[j]<=u); r=U.count(u); Q=[]
                for j in range(len(P)+1):
                    if j<=s-p: Q.append(P[j])
                    elif j>s-r: Q.append(P[j-1])
                    else:
                        al=(u-U[j])/(U[j+p]-U[j]); Q.append([al*x+(1-al)*y for x,y in zip(P[j],P[j-1])])
                P=Q; U.insert(s+1,u)
        ks=[lo]+cuts+[hi]; vs=[int(m[1])]; es=[]; at=0
        for j in range(k):
            ins=[u for u in U if ks[j]<u<ks[j+1]]; n=len(ins)+p+1; seg=P[at:at+n]; at+=n-1
            d=sorted(set(ins)); mult=[p+1]+[ins.count(u) for u in d]+[p+1]; kn=[ks[j]]+d+[ks[j+1]]
            ids=[a("CARTESIAN_POINT('', (%r, %r, %r))"%tuple(q)) for q in seg]
            cu=a("B_SPLINE_CURVE_WITH_KNOTS('', %d, (%s), .UNSPECIFIED., .F., .F., (%s), (%s), .UNSPECIFIED.)"%(p,', '.join('#%d'%x for x in ids),', '.join(map(str,mult)),', '.join(map(repr,kn))))
            v=int(m[2]) if j==k-1 else a("VERTEX_POINT('', #%d)"%ids[-1])
            es.append(a("EDGE_CURVE('', #%d, #%d, #%d, .T.)"%(vs[-1],v,cu))); vs.append(v)
        rep[e]=es
    for o,(i,t) in R.items():
        m=re.match(r"EDGE_LOOP\('', \((.*)\)\)",t)
        if not m: continue
        out=[]
        for x in m[1].split(', '):
            q=re.match(r"ORIENTED_EDGE\('', \*, \*, #(\d+), \.(T|F)\.\)",R[int(x[1:])][1]); e=int(q[1])
            if e in rep:
                for y in (rep[e] if q[2]=='T' else rep[e][::-1]): out.append('#%d'%a("ORIENTED_EDGE('', *, *, #%d, .%s.)"%(y,q[2])))
            else: out.append(x)
        L[i]="#%d = EDGE_LOOP('', (%s));"%(o,', '.join(out))
    j=[i for i,l in enumerate(L) if l.startswith('ENDSEC')][-1]
    open(dst,'w').write('\n'.join(L[:j]+new+L[j:])); print(dst,len(rep),'edges cut in',k)
for k in(2,3,4): split('steps/rod2lh.step','steps/cut%d.step'%k,k)
split('steps/rod2lh.step','steps/cut2one.step',2,[0])
