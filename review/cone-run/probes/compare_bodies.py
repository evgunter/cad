"""Delta review, D4: main's body rows against the fix head's (the output of
`delta_body_probe.rs` on each tree)."""
import sys, collections
def load(p):
    d = {}
    for l in open(p):
        head = l.split(' :: ')[0].split()
        i = [k for k, x in enumerate(head) if x in ('union', 'solid-block', 'block-solid', 'common')][0]
        key = ' '.join(head[1:i + 1]); res = head[i + 1:]
        d[key] = ('built ' + res[-1], l) if res[0] == 'built' else ('refused ' + res[1], l)
    return d
b, h = load(sys.argv[1]), load(sys.argv[2])
assert b.keys() == h.keys()
fam = collections.defaultdict(collections.Counter); lost = []; wrong = []
for k in b:
    f = k.split()[0]
    kb, kh = b[k][0].split()[0], h[k][0].split()[0]
    fam[f][(kb, kh)] += 1
    if kb == 'built' and kh == 'refused': lost.append((k, h[k][0], h[k][1].split(' :: ')[1][:150].strip()))
    for side, d in (('main', b), ('head', h)):
        if d[k][0].startswith('built') and not d[k][0].endswith('ok'): wrong.append((side, d[k][1].strip()[:170]))
for f in fam:
    print(f, len([k for k in b if k.split()[0] == f]), 'operations:', {' -> '.join(k): v for k, v in sorted(fam[f].items())})
print('built on main, refused on the head:', len(lost))
for l in lost: print('  ', *l)
print('built with a volume off the oracle by more than 2e-6:', len(wrong))
for w in wrong[:10]: print('  ', *w)
