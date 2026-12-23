import pickle, collections, glob, sys
sets = {'fuzz+square-wall': ['rows_fz12.pkl', 'rows_sq.pkl', 'rows_fz9.pkl', 'rows_fz6.pkl'],
        'breakers': ['brk_1e-12.pkl', 'brk_1e-09.pkl', 'brk_1e-06.pkl'],
        'folds': ['fold_1e-12.pkl', 'fold_1e-09.pkl', 'fold_1e-06.pkl']}
for name, files in sets.items():
    c = collections.defaultdict(collections.Counter)
    for f in files:
        try: rows = pickle.load(open(f, 'rb'))
        except Exception as e: print('missing', f); continue
        for r in rows:
            p = r['p']; z, e = p.zero, p.esc; gp = r['gap']; k = (p.kind, '%.0e' % z)
            if r.get('tag', '').startswith('merging'): continue
            truth = 'Z' if gp <= z else ('T' if gp >= e else 'band')
            c[k]['poses'] += 1
            v = r['v']
            if v == 'T' and truth != 'T': c[k]['new wrong T'] += 1
            if v == 'Z' and gp > 1.2 * z: c[k]['new Z, crit value > 1.2 zero'] += 1
            if v == 'Z' and z < gp <= 1.2 * z: c[k]['new Z, crit value in (1, 1.2] zero'] += 1
            if v == 'U' and truth == 'T': c[k]['new U past band'] += 1
            if v == 'U' and truth == 'Z': c[k]['new U inside zero'] += 1
            if v == 'U' and truth == 'band': c[k]['new U in band'] += 1
            if p.today != '?':
                t = p.today
                if t == 'T' and truth != 'T': c[k]['today wrong T'] += 1
                if t == 'Z' and gp > 1.2 * z: c[k]['today Z, crit value > 1.2 zero'] += 1
                if t == 'U' and truth == 'T': c[k]['today U past band'] += 1
                if t == 'U' and truth == 'Z': c[k]['today U inside zero'] += 1
    print('==', name)
    for k in sorted(c): print(' ', k, dict(c[k]))
