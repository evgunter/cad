"""`peanut`: the hook with a waist. g = G (((u - .5)/.08)^2 + q(v)); q has a small well (the head,
v about 0.03) and a large one (the body, to v = 0.8), with a saddle of phi between them at
v about 0.06 where phi is -waist*G, decided. The row is 0.9 eps under the end and off the partner;
z rises from it for v < 0.2 to 0.3 eps under the end, so head and waist are within the sliver, and
hooks down to 5 cm under the end in the body. Writes cases.peanut.txt."""
from hardfix import *
def peanut(eps, waist, sign):
    row = F('-0.9')
    VB = ['.02', '.04', '.06', '.08', '.1', '.2', '.35', '.5', '.65', '.8']
    KU, KV = clamped([], 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    G = F('.01')
    pts = [(0, '.05'), ('.01', 0), ('.03', '-.1'), ('.06', -waist), ('.1', '-.15'), ('.2', '-.5'), ('.45', -1), ('.8', 0), (1, '.6')]
    pts = [(F(a), F(b)) for a, b in pts]
    def f(v):
        for (a, fa), (b, fb) in zip(pts, pts[1:]):
            if v <= b: return fa + (fb-fa)*(v-a)/(b-a) + (0 if sign > 0 else 2)
    nb = len(KV)-4
    mu = Spl(KV, [mpf(0)]*(nb-5) + [F('.1'), F('.3'), F('.55'), F('.8'), mpf(1)])
    para = exact(KV, lambda v: row*eps + F('.6')*eps*v*(F('.4')-v)/F('.04'))
    zs = Spl(KV, [a - F('.05')*c for a, c in zip(para.c, mu.c)])
    zt = [(cst(KU, 1), zs)]
    gt = [(exact(KU, lambda u: G*((u-F('.5'))/F('.08'))**2), cst(KV, 1)), (cst(KU, 1), shape(KV, lambda v: G*f(v)))]
    return net([], KV, gt, zt), dict(box=('.38', '.62', '.002', '.95'), inside=('.5', '.45'))
if __name__ == '__main__':
    g = lambda x: mp.nstr(x, 5)
    with open('cases.peanut.txt', 'w') as out, open('truth.peanut.txt', 'w') as truth:
        k = 0
        for es in EPS:
            for wa in ['0.02', '0.005', '0.0005']:
                for sg in (1, -1):
                    if sg < 0 and wa != '0.02': continue
                    name = f"peanut|{es}|waist={wa}|{'loop' if sg > 0 else 'twin'}"
                    nt, hint = peanut(F(es), F(wa), sg); c = check(nt, 'cyl', hint, 96)
                    if c['loop']: c['top_over_end_in_eps'] = c['top']/F(es); c['bottom_under_end'] = -c['bottom']
                    line = f"{k}\t{name}\t" + ' '.join(f"{a}={v if isinstance(v, (bool, int)) else g(v)}" for a, v in c.items())
                    print(line, flush=True); truth.write(line+'\n')
                    assert c['loop'] is (sg > 0), name
                    KU, KV, P, W = nt
                    out.write('\t'.join([name, es, ' '.join(map(repr, KU)), ' '.join(map(repr, KV)), ' '.join(repr(x) for p in P for x in p), ' '.join(map(repr, W)), 'cyl', '-1 0'])+'\n'); out.flush()
                    k += 1
