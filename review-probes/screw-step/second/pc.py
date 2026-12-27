import re,sys,collections,math
c=collections.Counter();ex={}
for f in sys.argv[1:]:
  for l in open(f):
    m=re.match(r'FILE gen/(\w+?)_([\d.]+)_(.*)\.step: (.*)',l)
    if not m: continue
    if m[1]=='pie': th=float(m[2]); th=min([0.3,math.pi-1e-3,math.pi,math.pi+1e-3,math.pi+.1,4.5,6.0,2*math.pi-1e-3],key=lambda t:abs(t-th)); want=th/2; key=m[3]
    else: want=math.pi; key=m[0].split(':')[0]
    v=re.search(r'volume Ok\(\(([-\d.e]+), ([-\d.e]+)',m[4])
    if v:
        k='OK' if abs(float(v[1])-want)<2e-5+float(v[2]) else 'WRONG'
        ms=re.search(r'vol ([-\d.e]+)',m[4])
        if not ms or abs(float(ms[1])-want)>2e-2*want+1e-3: k+=' badmesh'
        if 'Nurbs' in m[4]: k+=' nurbs'
    else: k='refused '+re.sub(r'#\d+|[\d.]+e?-?\d*','N',m[4])[:150]
    c[k]+=1; ex.setdefault(k,[]).append(l[:60])
for k,n in c.most_common(): print(n,k,ex[k][:4])
