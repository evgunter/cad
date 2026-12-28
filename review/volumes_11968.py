"""The four mended poses' volumes by slices of the profile, at 30 digits."""
from mpmath import mp, mpf, quad, sqrt, atan, sin, pi, linspace
mp.dps = 25
rt = lambda t: sqrt(t) if t > 0 else mpf(0)
def clip(lo, hi, y0, y1): return max(mpf(0), min(hi, y1) - max(lo, y0))
def disc(r, cx=0):
    return lambda x, y0, y1: clip(-rt(r*r-(x-cx)**2), rt(r*r-(x-cx)**2), y0, y1) if abs(x-cx) < r else mpf(0)
D, H = disc(mpf(1)), disc(mpf('0.6'))
big = disc(mpf('1.25'), mpf('-0.75'))
def moon(x, y0, y1): return D(x, y0, y1) - (big(x, y0, y1) if x < mpf('0.5') else 0) if x > 0 else mpf(0)
def ring(x, y0, y1): return D(x, y0, y1) - H(x, y0, y1)
def bored(x, y0, y1): return (clip(mpf(-3), mpf(3), y0, y1) if abs(x) < 3 else 0) - D(x, y0, y1)
def obround(x, y0, y1):
    e = abs(x) - 1; h = mpf('0.5')
    w = h if e <= 0 else rt(h*h - e*e)
    return clip(-w, w, y0, y1) if e < h else mpf(0)
P = [
 ("a moon", moon, 4.5152289788769675, (5.932209357555419e-19, 0.009688033091150287), -1,
  [(0.5495468547499791, 1.8495468547499792), (-0.14425892801723078, 0.9557410719827693), (-3.085887615314041, -1.4293413635629266)], 0.549201021467208, None, [0, mpf('0.5'), 1]),
 ("a ring", ring, 1.0, (1.6860814754893512e-19, 0.0027535800145205404), 1,
  [(-0.07325705652718972, 1.2267429434728103), (-0.4245770034744785, 0.6754229965255216), (0.22210552100590208, 0.7778944789940979)], 0.2902289542141846, None, [-0.6, 0.6, 1]),
 ("a bored plate", bored, 3.819475095581239, (0.012029661638118819, 0.009141406663171599), -1,
  [(0.080692773912458, 1.380692773912458), (0.2833272859694904, 1.3833272859694905), (-2.959292829991955, -0.860182265589284)], 2.04347003261798, None, [1]),
 ("an obround", obround, 0.7889862090834706, (0.003175448909765857, -0.0015213520133914235), 1,
  [(0.6780784754179014, 1.9780784754179015), (0.06754809618140045, 1.1675480961814007), (0.16267609552689574, 0.6263101135565748)], 0.1399978476450023, None, [1, 1.5]),
]
for name, f, depth, (sx, sy), up, box, stated, _, marks in P:
    (x0, x1), (y0, y1), (z0, z1) = [[mpf(t) for t in p] for p in box]
    def area(z):
        s = abs(z) / mpf(depth); dx, dy = sx * s, sy * s
        a, b, c, d = x0 - dx, x1 - dx, y0 - dy, y1 - dy
        cuts = {a, b} | {mpf(m) for m in marks}
        for r, cx in ((1, 0), (mpf('0.6'), 0), (mpf('1.25'), mpf('-0.75')), (mpf('0.5'), 1)):
            for y in (c, d):
                if abs(y) < r: cuts |= {cx + rt(r*r - y*y), cx - rt(r*r - y*y)}
        cuts = sorted(t for t in cuts if a <= t <= b)
        return quad(lambda x: f(x, c, d), cuts)
    got = quad(area, linspace(z0, z1, 3), maxdegree=4)
    print(f"{name}: shared {mp.nstr(got, 17)} against the row's {stated!r}: {float(got - mpf(stated)):+.1e}")
