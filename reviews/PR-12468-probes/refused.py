"""After a leg down from `far` to near 0 and a shallow leg to a written
height, a leg straight up to the point over the corner the numbers fix
(rounded to f64): main accepts all, head refuses."""
from drive import *
for eps in ('1e-9', '1e-6', '1.37e-12'):
    for s in (1e-2, 1e-3, 1e-4, 1e-5, 2e-6):
        r = random.Random(2); L = []; w = None
        for _ in range(100):
            far = f(r.uniform(300, 950)); down = f(float(far) - r.uniform(.05, .4)); to = f(float(far)-float(down) + s*r.uniform(20, 70), 9)
            pre = f'S 0 {far} W 0 -1 L {down} W 1 {s!r} Y {to}'; x = float(exact(pre)[0])
            L.append(f'q|{pre} W 0 1 P {x!r} 200.5 P 0.5 {far} C')
        b, h = (probe(t, L, MODE='valid', CAD_TOLERANCE_EPS=eps) for t in ('base', 'rev'))
        bad = [(p, y) for p, y in zip(L, h) if y != ['valid']]
        print(f'eps {eps} 1:{1/s:.0f}: valid base {sum(x==["valid"] for x in b)} head {100-len(bad)}', ('\n    ' + bad[0][0] + '\n    ' + ' '.join(bad[0][1])[:170]) if bad else '')
