import re,sys,math
# an.py <body.txt> [block index] : the refused pair's faces, loops, vertices, edge kinds and lengths
txt=open(sys.argv[1]).read().split('=== ')[1:]; bi=int(sys.argv[2]) if len(sys.argv)>2 else 0
extra=sys.argv[3:]
b=txt[bi]; print('blocks',len(txt)); L=b.split('\n')
for l in L:
    if l.startswith('FINDING'): print(l[:400])
V={};E={};F={}
P=lambda s:tuple(float(x) for x in re.findall(r'[xyz]: ([-\d.e+]+)',s)[:3])
for i,l in enumerate(L):
    if l.startswith('VERTEX'): V[re.search(r'VertexKey\((\w+)\)',l)[1]]=P(l)
    if l.startswith('EDGE'):
        k=re.search(r'EdgeKey\((\w+)\)',l)[1]; ends=re.findall(r'VertexKey\((\w+)\)',l)[:2]
        c=re.search(r'carrier: (\w+)\(',l); E[k]=(ends,c[1] if c else '?',l)
    if l.startswith('FACE'):
        k=re.search(r'FaceKey\((\w+)\)',l)[1]; kind=re.search(r'Ok\((\w+)',l); F[k]=[kind[1] if kind else '?',l,[]]; cur=k
    if l.startswith('  LOOP'): F[cur][2].append((re.search('outer=(\w+)',l)[1],re.findall(r'VertexKey\((\w+)\):EdgeKey\((\w+)\)',l)))
want=set(extra) or set(re.findall(r'FaceKey\((\w+)\)',''.join(l for l in L if l.startswith('FINDING'))))
print('faces',{k:v[0] for k,v in F.items()})
d=lambda a,b:math.dist(a,b)
for f in F:
    if f not in want: continue
    kind,l,loops=F[f]; print('FACE',f,l[l.index('Ok('):][:700])
    for o,lp in loops:
        print('  loop outer',o)
        n=len(lp)
        for i,(v,e) in enumerate(lp):
            w=lp[(i+1)%n][0]; p,q=V[v],V[w]
            nb=[g for g in F if g!=f and any(e==x for _,q2 in F[g][2] for _,x in q2)]
            t=re.search(r'param_start: ([-\d.e+]+), param_end: ([-\d.e+]+)',E[e][2])
            pr=lp[i-1]; ang=''
            if E[e][1]=='Line' and E[pr[1]][1]=='Line':
                a=[V[pr[0]][j]-p[j] for j in range(3)]; c=[q[j]-p[j] for j in range(3)]
                na,nc=math.hypot(*a),math.hypot(*c)
                if na and nc:
                    dot=sum(x*y for x,y in zip(a,c)); cr=(a[1]*c[2]-a[2]*c[1],a[2]*c[0]-a[0]*c[2],a[0]*c[1]-a[1]*c[0])
                    th=math.degrees(math.atan2(math.hypot(*cr),dot))
                    ax=re.search(r'axis: Vec3 \{ x: ([-\d.e+]+), y: ([-\d.e+]+), z: ([-\d.e+]+)',l)
                    if ax and kind=='Plane':
                        s=sum(float(ax[j+1])*cr[j] for j in range(3)); s=s if 'FaceSense(true)' in l else -s
                        # cross(prev,next): interior angle convex if negative for ccw loops
                        th=th if s<0 else 360-th
                    ang='ang %.5g'%th
            print('   V%s (%.12g, %.12g, %.12g) %s  --E%s %s chord %.4g t[%s] nb %s'%(v,*p,ang,e,E[e][1],d(p,q),(t[1]+','+t[2]) if t else '',nb))
