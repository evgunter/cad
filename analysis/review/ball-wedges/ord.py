import bw,sys,collections,concurrent.futures as cf
near=lambda a,b:len(a)==len(b) and all(x==y or (x!='tie' and y!='tie' and len(x)==len(y) and all(abs(s-t)<.035 for s,t in zip(x,y))) for x,y in zip(a,b))
same=lambda a,b:set(a)==set(b) and all(near(a[k],b[k]) for k in a)
def f(k):
    h=bw.scenes[k](); return k,{p+q:'same' if same(h[p]['n'],h[q]['n']) else 'differ' for p,q in('IJ','UV','NM') if p in h and q in h and 'v' in h[p] and 'v' in h[q]},{o:x['ERR'][-80:] for o,x in h.items() if 'ERR' in x}
C=collections.Counter()
with cf.ProcessPoolExecutor(4) as ex:
    for k,r,e in ex.map(f,sys.argv[1:]):
        for a,b in r.items(): C[a,b]+=1
        if 'differ' in r.values() or e: print(k,r,e)
print(C)
