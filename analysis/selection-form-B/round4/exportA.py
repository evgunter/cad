import pickle, sys, math
kinds = {'LINE': 0, 'CIRCLE': 1, 'CONE': 2}
def line(p):
    size = p.r2 if p.kind == 'CIRCLE' else (math.atan2(p.sn, p.cs) if p.kind == 'CONE' else 0.0)
    f = [p.zero, kinds[p.kind], *p.c, *p.a, *p.u, p.R, *p.o, *p.d, size, p.ra, p.rb]
    return ' '.join(repr(float(x)) for x in f)
for f in sys.argv[1:]:
    rows = pickle.load(open(f, 'rb'))
    open(f.replace('.pkl', '.poses'), 'w').write('\n'.join(line(r['p']) for r in rows) + '\n')
    print(f, len(rows))
