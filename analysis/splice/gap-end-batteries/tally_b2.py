"""Tally a judged battery file against another, line for line.

usage: python3 tally_b2.py <judged.new> <judged.old> [<judged.old2> ...]
A judged line is the read line (`zz_gapend_read`) and the judge's verdict
(`zz_gapjudge`: OK, WRONG ..., REF, PANIC, NOTRUTH) and the ends' class;
the verdict is the field before the last (the 864 rows tag `E`). Files
judged with extra columns keep the verdict four from the end.
"""
import collections, sys

def load(path):
    out = []
    for line in open(path):
        p = line.rstrip('\n').split('\t')
        tag = 'E' if p[0] == 'E' else 'R'
        q = p[2:] if tag == 'E' else p[1:]
        key = (tag, p[1] if tag == 'E' else p[0], q[0], q[1])
        verdict = p[-2] if p[-1].startswith('ends=') and not p[-3].replace('.', '').replace(',', '').replace('e', '').replace('-', '').isdigit() else p[-4]
        if not p[-1].startswith('ends='):
            verdict = p[-1]
        out.append((key, tag, verdict.split()[0] if verdict else '?', verdict, p))
    return out

new = load(sys.argv[1])
olds = [load(a) for a in sys.argv[2:]]
for old in olds:
    assert [x[0] for x in old] == [x[0] for x in new], 'files differ in their arcs'
for tag in ['R', 'E']:
    c = collections.Counter()
    for i, x in enumerate(new):
        if x[1] != tag:
            continue
        c[tuple(o[i][2] for o in olds) + (x[2],)] += 1
    print(tag, sum(c.values()), 'arcs; columns:', ' -> '.join(sys.argv[2:] + [sys.argv[1]]))
    for k, n in sorted(c.items(), key=lambda kv: -kv[1]):
        print('   ', ' -> '.join(k), n)
print('WRONG in', sys.argv[1])
for x in new:
    if x[2] == 'WRONG':
        print('   ', x[1], x[0][1], x[3][:160])
