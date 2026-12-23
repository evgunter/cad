import pickle, sys, collections
out = collections.defaultdict(collections.Counter); ex = collections.defaultdict(list)
for f in sys.argv[1:]:
    rows = pickle.load(open(f + '.pkl', 'rb')); A = [l.split() for l in open(f + '.A')]
    for i, (r, a) in enumerate(zip(rows, A)):
        if r.get('tag', '').startswith('merging'): continue
        p = r['p']; gp = r['gap']; va = {'T': 'T', 'Z': 'Z', 'E': 'U'}[a[1]]; vb = r['v']
        truth = 'Z' if gp <= p.zero else ('T' if gp >= p.esc else 'band')
        key = (f.split('_')[0], p.kind, '%g' % p.zero)
        out[key][('gap ' + truth, 'A ' + va, 'B ' + vb)] += 1
        if (va == 'T' and truth != 'T') or (va == 'Z' and truth != 'Z'): ex[(key, truth, va)].append((f, i, gp / p.zero, r.get('tag', '')))
    if len(A) < len(rows): print(f, 'A ran', len(A), 'of', len(rows))
for k in sorted(out):
    print(k, dict(sorted(out[k].items())))
for k in sorted(ex): print(k, len(ex[k]), ex[k][:4])
pickle.dump(dict(ex), open('exA.pkl', 'wb'))
