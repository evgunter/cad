import re,sys
docs={d.split('\n')[0]:d for d in open('names.docs').read().split('\n==')[1:]}
out={d.split('\n')[0].replace('== ',''):d for d in open(sys.argv[1]).read().split('\n== ')}
def inside(p,poly):
    r=False;n=len(poly)
    for i in range(n):
        (x1,y1),(x2,y2)=poly[i],poly[i-1]
        if (y1>p[1])!=(y2>p[1]) and p[0]<(x2-x1)*(p[1]-y1)/(y2-y1)+x1: r=not r
    return r
bad=0;tot=0
for t,d in docs.items():
    o=out.get(t)
    if not o or ('intersect' not in t): continue
    foot={}
    for i,l in enumerate(x for x in d.split('\n')[1:] if x.startswith('prism')):
        w=l.split(); ps=[tuple(map(float,q.split(','))) for q in w[3:]]; n=len(ps)
        for k in range(n):
            a,b=ps[k],ps[(k+1)%n]
            if a[1]==b[1]==1.0 and abs(a[0]-b[0])>1e-9: foot[i]=(min(a[0],b[0]),max(a[0],b[0]),float(w[1]),float(w[2]))
    node={}
    for m in re.finditer(r'(\d+) prism\d+ @"@node(\d+)"',o): node[int(m.group(2))-(0 if m.group(1)=='0' else 1)]=int(m.group(1))
    last=re.split(r'\n(?=\d+ intersect)',o)[-1]
    if 'FAILS' in last.split('\n')[0]: print(t,'FAILS'); continue
    for l in last.split('\n'):
        m=re.match(r"   face \[(.*?)\] is (.*)",l)
        if not m: continue
        P=[(float(a),float(b)) for a,b in re.findall(r"y (-?[\d.]+) x (-?[\d.]+)",m.group(1))]
        def depth_split(s):
            i=s.find('Fragment('); return s if i<0 else s[:i]
        # drop every Fragment(...) subterm
        s=m.group(2); r='';i=0
        while i<len(s):
            if s.startswith('Fragment(',i):
                k=i+9;dep=1
                while dep: dep+= (s[k]=='(')-(s[k]==')'); k+=1
                i=k
            else: r+=s[i]; i+=1
        named={node[int(x)] for x in re.findall(r"RecipeNodeId\(@node(\d+)\), path: \[Lateral",r)}
        ys=[p[0] for p in P];xs=[p[1] for p in P]; N=200; got=set()
        for i in range(N):
            for j in range(N):
                q=(min(ys)+(i+.5)/N*(max(ys)-min(ys)),min(xs)+(j+.5)/N*(max(xs)-min(xs)))
                if inside(q,P): got|={k for k,f in foot.items() if f[0]+1e-6<q[0]<f[1]-1e-6 and f[2]+1e-6<q[1]<f[3]-1e-6}
        tot+=1
        if named!=got: bad+=1; print('WRONG',t,'named',sorted(named),'holds',sorted(got),[(round(a,3),round(b,3)) for a,b in P],'\n   feet',foot)
print(tot,'faces',bad,'wrong')
