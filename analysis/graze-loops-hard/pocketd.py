"""The pocket at depths d (loop bottom d eps under the end, top d/2 eps under it) and three widths
along the rim (the loop spans 0.16 s of u). Writes cases.pocketd.txt / truth.pocketd.txt."""
import sys
from hardfix import *
def pocketd(eps, d, s, sign):
    U = lambda x: F('.5') + (F(x)-F('.5'))*s
    UB = [U(x) for x in ['.44', '.46', '.48', '.5', '.52', '.54', '.56']]
    VB = ['.4', '.45', '.5', '.55', '.6']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    G = F('.01')
    level = shape(KV, lambda v: -d*eps*(mpf(1)/2 if v < F('.5') else 1))
    zt = [(cst(KU, 1), level),
          (exact(KU, lambda u: -F('.05')*B((u-F('.5'))/(F('.02')*s))), exact(KV, lambda v: B((v-F('.5'))/F('.05'))))]
    gt = [(exact(KU, lambda u: G*((u-F('.5'))/(F('.08')*s))**2), cst(KV, 1)),
          (cst(KU, 1), exact(KV, lambda v: G*((v-F('.5'))/F('.3'))**2 - (G if sign > 0 else -G)))]
    return net(UB, KV, gt, zt), dict(box=(U('.38'), U('.62'), '.1', '.9'), inside=('.5', '.5'))
g = lambda x: mp.nstr(x, 5)
with open('cases.pocketd.txt', 'w') as out, open('truth.pocketd.txt', 'w') as truth:
    k = 0
    for es, widths in (('1e-6', ['1', '0.25', '0.0625']), ('1e-9', ['1']), ('1e-12', ['1', '0.0625'])):
        for s in widths:
            for d in ['0.3', '0.5', '0.7', '0.9', '1', '1.1', '1.3', '1.5', '2', '3', '5', '9', '11', '20']:
                for sg in (1, -1):
                    if sg < 0 and d != '0.9': continue
                    name = f"pocketd|{es}|d={d}|w={s}|{'loop' if sg > 0 else 'twin'}"
                    nt, hint = pocketd(F(es), F(d), F(s), sg); c = check(nt, 'cyl', hint)
                    if c['loop']: c['top_over_end_in_eps'] = c['top']/F(es); c['bottom_in_eps'] = c['bottom']/F(es)
                    line = f"{k}\t{name}\t" + ' '.join(f"{a}={v if isinstance(v, (bool, int)) else g(v)}" for a, v in c.items())
                    print(line, flush=True); truth.write(line+'\n')
                    assert c['loop'] is (sg > 0), name
                    KU, KV, P, W = nt
                    out.write('\t'.join([name, es, ' '.join(map(repr, KU)), ' '.join(map(repr, KV)), ' '.join(repr(x) for p in P for x in p), ' '.join(map(repr, W)), 'cyl', '-1 0'])+'\n'); out.flush()
                    k += 1
