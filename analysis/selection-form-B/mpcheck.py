import pickle, gapform as g, collections, sys, time
t=time.time(); c = collections.Counter(); diff=[]
for f, cap in (('rows_sq.pkl', 2000), ('rows_fz12.pkl', 3000)):
    rows = pickle.load(open(f,'rb'))
    for r in rows:
        if r['info']['reads'] > cap: continue
        v2, i2 = g.sweep(r['p'], g.MA)
        c[(f[5:9], r['p'].kind, r['v']==v2)] += 1
        if v2 != r['v']: diff.append((f[5:9], r['p'].kind, r['v'], v2, r['gap']/r['p'].zero, r['info'].get('why'), i2.get('why')))
    print(f, time.time()-t, flush=True)
print(dict(c))
for d in diff: print(d)
