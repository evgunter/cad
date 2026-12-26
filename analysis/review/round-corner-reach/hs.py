import sys,collections,re
c=collections.Counter(); ex={}
for f in sys.argv[1:]:
    for l in open(f):
        s,j,g,w,T=eval(l); k=(s['site'],s['lk'],j,re.sub(r'-?\d[\d.e-]*','#',re.sub(r'refused at .*?: ','',w))[:85]); c[k]+=1; ex.setdefault(k,[]).append((s['seed'],round(g,3)))
for k,n in sorted(c.items()): print(n,*k,ex[k][:4])
