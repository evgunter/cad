"""A section arc's own parameter jumps where its count of pieces does (sweep
17/16 of a quarter turn): the ruled wall to a second section moves with it.
Closed form, no kernel: the wall and the area at half height, either side."""
import numpy as np
T = np.pi/2*1.0625
def arc(th, u, m):
    k = np.clip(np.floor(u*m), 0, m-1); h = th/m
    t = -th/2 + (k+.5)*h + 2*np.arctan((2*(u*m-k)-1)*np.tan(h/4))
    r = 1/np.sin(th/2); return np.stack([1-r*np.cos(th/2)+r*np.cos(t), r*np.sin(t)], 1)
u = np.linspace(0, 1, 40001)
def far(a, b): # one curve's distance off the other, square to it
    d = np.gradient(b, axis=0); n = np.stack([d[:, 1], -d[:, 0]], 1); n /= np.linalg.norm(n, axis=1)[:, None]
    from numpy import interp
    # nearest by polyline search on a coarse set
    best = 0
    for p in a[::200]:
        i = np.argmin(((b-p)**2).sum(1)); best = max(best, abs((p-b[i])@n[i]))
    return best
area = lambda c: 0.5*np.sum(c[:-1, 0]*c[1:, 1]-c[1:, 0]*c[:-1, 1])
for name, other in [('a line', np.stack([1+0*u, 2*u-1], 1)), ('60 degrees', arc(np.pi/3, u, 1)), ('170 degrees', arc(np.radians(170), u, 2))]:
    one, two = [(arc(T, u, m)+other)/2 for m in (1, 2)]
    print(f'95.625 degrees under {name}: the wall at half height moves {far(one, two):.2e} square to itself, its area by {area(one)-area(two):.2e}')
