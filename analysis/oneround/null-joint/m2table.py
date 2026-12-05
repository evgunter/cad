#!/usr/bin/env python3
"""M2: per row and site, mints / two-vertex / non-bitwise / max distance, and every non-bitwise test."""
import collections, glob, os, re, sys
for d in sys.argv[1:]:
    st = collections.OrderedDict()
    for f in glob.glob(os.path.join(d, '*.log')):
        for line in open(f, errors='replace'):
            p = line.rstrip('\n').split('\t')
            if len(p) < 5 or p[2] != 'MINT':
                continue
            s = st.setdefault(p[3], dict(n=0, two=0, nb=0, nobits=0, mx=0.0, tests=collections.defaultdict(float)))
            s['n'] += 1
            if p[4] != 'two':
                continue
            s['two'] += 1
            if p[6] == 'ab_bitwise=None':
                s['nobits'] += 1
                continue
            m = re.search(r'Some\(([^)]*)\)', p[7])
            dv = float(m.group(1)) if m else float('nan')
            if p[6] != 'ab_bitwise=Some(true)':
                s['nb'] += 1
                s['mx'] = max(s['mx'], dv)
                s['tests'][p[1]] = max(s['tests'][p[1]], dv)
    print(f'## {os.path.basename(d)}')
    for site, s in st.items():
        print(f"{site}: mints={s['n']} two={s['two']} nonbitwise={s['nb']} (no-bit-scalar {s['nobits']}) max_dist={s['mx']:.3g}eps")
        for t, dv in sorted(s['tests'].items()):
            print(f'    {dv:.3g}eps  {t}')
