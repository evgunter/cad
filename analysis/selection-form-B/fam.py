import pickle, collections
for eps in ('1e-12', '1e-09', '1e-06'):
    rows = pickle.load(open('brk_%s.pkl' % eps, 'rb'))
    c = collections.defaultdict(collections.Counter)
    for r in rows:
        p = r['p']; gp = r['gap']
        if r['tag'].startswith('merging'): continue
        fam = r['tag'].split(' k=')[0].split(' dt=')[0].split(' theta')[0].split(' tilt')[0].split(' far')[0].split(',')[0]
        if 'cores crossing' in fam:
            th = float(r['tag'].split('theta=')[1].split(' ')[0]); fam += ' (tangent cores)' if th <= 1e-3 else ' (at an angle)'
        truth = 'Z' if gp <= p.zero else ('T' if gp >= p.esc else 'band')
        c[fam]['n'] += 1
        if r['v'] == 'U' and truth == 'T': c[fam]['U past band'] += 1
        if r['v'] == 'U' and truth == 'Z': c[fam]['U inside zero'] += 1
        if r['v'] == 'T' and truth != 'T': c[fam]['WRONG T'] += 1
        far = 'far' in r['tag']
        c['all far-centre poses' if far else 'all near poses']['n'] += 1
        if r['v'] == 'U' and truth != 'band': c['all far-centre poses' if far else 'all near poses']['U out of band'] += 1
    print(eps); [print('  ', k, dict(v)) for k, v in sorted(c.items())]
