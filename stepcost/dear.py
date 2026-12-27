"""Operations of 1.5 billion and more, and the dearest question inside at two
levels; the dearest question that answers at each: dear.py <suite>=<dir> ..."""
import sys, glob
ops, best = [], {}
for a in sys.argv[1:]:
    suite, d = a.split('=')
    for f in glob.glob(d + '/*.tsv'):
        test = '?'; marks = []; mine = []; near = []
        for l in open(f, errors='replace'):
            p = l.rstrip('\n').split('\t')
            if p[0] == 'T': test = p[3].split('::', 1)[-1]; continue
            if p[0] == 'D' and p[4].startswith('scene:'): marks.append((int(p[1]), p[4]))
            if p[0] not in 'QUO' or len(p) < 35: continue
            a, w, s = dict(x.split('=', 1) for x in p[34].split(';') if x), int(p[26]), int(p[1])
            if p[0] == 'O' and a['outer'] == '1' and w >= 1.5e9 or p[0] == 'O' and a['outer'] == '1' and p[8] != 'refused' and w > 2e8:
                g = lambda t: next(((k[len(t):], int(v)) for k, v in a.items() if k.startswith(t)), ('-', 0))
                mine.append([w, p[4], p[8], s, g('usual!'), g('most!'), int(a.get('n', 0))])
            level = {'U': 'named'}.get(p[0]) or ('outermost' if a['outer'] == '1' else None) if p[0] != 'O' else None
            fine = p[8] not in ('refused', 'cap')
            for lv in ([level] if level else []) + (['innermost'] if p[0] == 'Q' and p[11] == '0' else []):
                if fine: near.append((w, lv, p[4], s))
        at = lambda s: suite + ' ' + (next((n for q, n in sorted(marks) if q > s), 'after') if len(marks) > 1 else test[:60])
        ops += [m + [at(m[3])] for m in mine]
        for w, lv, n, s in near:
            b = best.setdefault((lv, n), (0, ''))
            if w > b[0]: best[(lv, n)] = (w, at(s))
print('operations of 1.5 billion and more; share of the dearest named question, and of the dearest outermost one')
for w, op, end, s, u, m, n, at in sorted(ops, key=lambda o: -o[0]):
    if w >= 1.5e9: print(f'  {w/1e9:.2f} {op} {end or "answers"} {at}: {u[0]} {u[1]/w:.1%}; {m[0]} {m[1]/w:.1%}; {n} outermost')
print('dearest that builds or answers, by operation:'); seen = set()
for o in sorted(ops, key=lambda o: -o[0]):
    if o[1] not in seen and o[2] != 'refused': seen.add(o[1]); print(f'  {o[0]/1e9:.3g} {o[1]} {o[-1]}')
for lv in ('named', 'outermost', 'innermost'):
    print('dearest that answers,', lv)
    for (l, n), (w, at) in sorted(best.items(), key=lambda b: -b[1][0]):
        if l == lv and w > 4e7: print(f'  {w/1e9:.3g} {n} {at}')
