"""How many panels the walk takes at most, and whether it ends."""
import sys, math, random
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from rule_error import panels
R = random.Random(3)
for lo, hi in [(-2, 2), (-6, 6), (-14, 14), (-150, 150)]:
    most = (0,)
    for _ in range(4000):
        k = 10**R.uniform(lo, hi); d = R.choice([0., R.uniform(-1, 1), 1-10**R.uniform(-12, -2)]); l = R.choice([math.pi/2, R.uniform(0, math.pi)])
        if R.random() < .3: d = math.cos(l)*(1-10**R.uniform(-16, -3))
        r = math.sqrt(max(0, 1-d*d))
        t0 = R.uniform(-3, 3)
        ps, deep = panels(k, (d*math.cos(l), r*math.sin(l), 0.0), t0, t0+2*math.pi)
        most = max(most, (len(ps), deep, k, d, l))
    print(lo, hi, most)
