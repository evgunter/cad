"""`hook`: lip2 with the loop's top brought to v = vtop, inside the cells that touch the row. The
row is 0.9 eps under the end and off the partner; the wall rises from it (z_v > 0 for v < 0.2,
to 0.3 eps under the end) and hooks down to 5 cm under it. Writes cases.hook.txt."""
from hardfix import *
def hook(eps, vtop, sign):
    row = F('-0.9')
    VB = ['.05', '.2', '.35', '.5', '.65', '.8']
    KU, KV = clamped([], 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    G, vc = F('.01'), F('.45'); b = vc - vtop
    nb = len(KV)-4
    mu = Spl(KV, [mpf(0)]*(nb-5) + [F('.1'), F('.3'), F('.55'), F('.8'), mpf(1)])
    para = exact(KV, lambda v: row*eps + F('.6')*eps*v*(F('.4')-v)/F('.04'))
    zs = Spl(KV, [a - F('.05')*c for a, c in zip(para.c, mu.c)])
    zt = [(cst(KU, 1), zs)]
    gt = [(exact(KU, lambda u: G*((u-F('.5'))/F('.08'))**2), cst(KV, 1)),
          (cst(KU, 1), exact(KV, lambda v: G*((v-vc)/b)**2 - (G if sign > 0 else -G)))]
    return net([], KV, gt, zt), dict(box=('.38', '.62', vtop/2, '.95'), inside=('.5', '.5'))
g = lambda x: mp.nstr(x, 5)
with open('cases.hook.txt', 'w') as out, open('truth.hook.txt', 'w') as truth:
    k = 0
    for es in EPS:
        for vt in ['0.03', '0.012', '0.004', '0.001', '0.0001']:
            for sg in (1, -1):
                if sg < 0 and vt != '0.004': continue
                name = f"hook|{es}|vtop={vt}|{'loop' if sg > 0 else 'twin'}"
                nt, hint = hook(F(es), F(vt), sg); c = check(nt, 'cyl', hint)
                if c['loop']: c['top_over_end_in_eps'] = c['top']/F(es); c['bottom_under_end'] = -c['bottom']
                line = f"{k}\t{name}\t" + ' '.join(f"{a}={v if isinstance(v, (bool, int)) else g(v)}" for a, v in c.items())
                print(line, flush=True); truth.write(line+'\n')
                assert c['loop'] is (sg > 0), name
                KU, KV, P, W = nt
                out.write('\t'.join([name, es, ' '.join(map(repr, KU)), ' '.join(map(repr, KV)), ' '.join(repr(x) for p in P for x in p), ' '.join(map(repr, W)), 'cyl', '-1 0'])+'\n'); out.flush()
                k += 1
