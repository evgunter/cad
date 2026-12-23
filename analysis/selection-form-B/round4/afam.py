import gapform as g, ref, re, sys, math, pickle, collections, multiprocessing as mp_
from ast import literal_eval
def conv(l):
    A, B, C = l.strip().split(' | '); t = A.split()
    C = re.sub(r'\] \[', '],[', C); C = re.sub(r'\] (-?\d)', r'],\1', C); C = re.sub(r'(\d) \[', r'\1,[', C)
    c, a, u, big, o, d, size, radii = literal_eval('(' + C + ')')
    eps = float(t[1]); kind = ['LINE', 'CIRCLE', 'CONE'][int(t[3])]
    p = g.Pose(c=tuple(c), a=tuple(a), u=tuple(u), R=big, kind=kind, o=tuple(o), d=tuple(d), ra=radii[0], rb=radii[1], zero=eps, esc=10 * eps, today='?')
    if kind == 'CIRCLE': p.r2 = size
    if kind == 'CONE': p.cs = math.cos(size); p.sn = math.sin(size)
    p.fam = int(t[2]); p.av = {'T': 'T', 'Z': 'Z', 'E': 'U'}[B.split()[0]]
    return p
def one(p):
    try:
        v, info = g.sweep(p); r = ref.reference(p)
        return dict(p=p, v=v, gap=float(r['gap']))
    except Exception as x:
        return dict(p=p, v='X', gap=float('nan'), err=repr(x)[:100])
if __name__ == '__main__':
    P = [conv(l) for f in sys.argv[1:] for l in open(f)]
    with mp_.Pool(4) as pool: rows = pool.map(one, P, chunksize=4)
    pickle.dump(rows, open('afam.pkl', 'wb'))
    c = collections.defaultdict(collections.Counter)
    for r in rows:
        p = r['p']; gp = r['gap'] / p.zero; truth = 'Z' if gp <= 1 else ('T' if gp >= 10 else 'band')
        c[(p.kind, '%g' % p.zero)][('gap ' + truth, 'A ' + p.av, 'B ' + r['v'])] += 1
    for k in sorted(c): print(k, dict(sorted(c[k].items())))
