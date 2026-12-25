import sys,re,collections
c=collections.Counter(); ex={}
for f in sys.argv[1:]:
    for l in open(f):
        s,j,mg,w,T=eval(l); w=re.sub(r'refused at .*?: ','refused: ',w); k=(j,re.sub(r'[0-9a-f]{12}|-?\d[\d.e-]*','#',w)[:125]); c[k]+=1; ex.setdefault(k,[]).append((s['seed'],s['kind'],s['k'],s['verb'],round(mg,4)))
for k,n in sorted(c.items()): print(n,*k,ex[k][:2])
