"""Closed outlines of the shapes the survey left out: builds and verdicts,
head against main (replay, then validate), at each eps."""
import random, sys
from drive import *
def loop(r, k):
    ox, oy = r.choice([0, 300, 900]) + r.random(), r.choice([0, -600, 900]) + r.random()
    w, h, q = r.uniform(5, 60), r.uniform(5, 60), r.uniform(.3, 2)
    a = f'S {f(ox)} {f(oy)} W 1 0 L {f(w)}'
    if k == 0: return a + f' G RL {f(q)} 1.5707963 G L {f(h)} U 1.6 L {f(w/2)} C'
    if k == 1: return a + f' W 0 1 F {f(q)} W -1 0.0{r.randint(1,9)} T {f(ox+w/2)} {f(oy+h)} C'
    if k == 2: return a + f' G RL {f(q)} {f(r.uniform(3.2,4.4),4)} G L {f(r.uniform(.1,1))} C'
    if k == 3: return f'S 0.5 {f(600+r.random())} W 0 -1 L 599.9 W 1 1e-{r.randint(2,5)} Y 0.{r.randint(7,9)}0{r.randint(1,9)} W 0.1 1 L 200 C'.replace('Y 0.', 'Y 0.') 
    return f'S {f(ox)} {f(oy)} W 1 0 RL {f(r.uniform(50,900))} {f(r.uniform(.001,.1),5)} U 1.5 L {f(h)} U 1.5 RR {f(r.uniform(3,9))} {f(r.uniform(.2,1),4)} C'
for eps in ('1e-9', '1e-6', '1.37e-12'):
    for k, n in enumerate(('swept corner', 'filleted', 'hook', 'cancel + shallow', 'far arcs')):
        r = random.Random(k); L = ['q|'+loop(r, k) for _ in range(150)]
        b, h = (probe(t, L, MODE='valid', CAD_TOLERANCE_EPS=eps) for t in ('base', 'rev'))
        diff = [(x, y, p) for x, y, p in zip(b, h, L) if (x[0], x[1:4]) != (y[0], y[1:4])]
        print(f"eps {eps:9} {n:17} valid base {sum(x==['valid'] for x in b)} head {sum(x==['valid'] for x in h)} of {len(L)}; differ {len(diff)}")
        for x, y, p in diff[:1]: print('   ', p[:150], '\n     base', ' '.join(x)[:150], '\n     head', ' '.join(y)[:150])
