"""Review probe: a cap of a spheroid (a = 1) above an exact parallel, z = sin v. Seeds: the ratio, the circle following
its spheroid; the plane's distance, likewise; the circle leaning about its own diameter; the plane leaning about the
spheroid's centre, the circle as the section is to the first order; the circle raised alone."""
import struct
hx = lambda x: '%016x' % struct.unpack('>Q', struct.pack('>d', float(x)))[0]
import math
for kap in (.1, .5, 1.0, 1.5, 10.0):
    for s in (.3, .9):
        r = math.sqrt(1 - s * s); z = kap * s; n = 24
        x = [0, 0, 0, 0, 0, 1, 1, 0, 0, 1, kap] + [0, 0, z, 0, 0, 1, 1, 0, 0, r, r, 0, 2 * math.pi]
        def sd(**k):
            v = [0.0] * n
            for a, b in k.items(): v[int(a[1:])] = b
            return v
        # section of x^2+y^2+z^2/k^2=1 by z = z0 + q x, its centre's first order in q: x = -q z0/k^2
        seeds = [sd(i10=1, i13=s), sd(i13=kap, i20=-s / r, i21=-s / r), sd(i14=1, i19=-1), sd(i14=-1, i19=1, i11=-z / kap**2), sd(i13=1)]
        print('case', f'lean-{kap}-{s}', '1 1 C+'); print('x', *map(hx, x)); print('w', *[hx(0)] * n)
        for q in seeds: print('s', *map(hx, q))
