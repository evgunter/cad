"""special.py MODE > cases : faces that a random draw does not make."""
import sys, random
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from cases import *
mode = sys.argv[1]; R = random.Random(4); out = []
PI = math.pi
def put(loops, pl, k, a=1.0, c=(0.5, -1.0, 2.0), fr=(0.0, 0.0), w=0.0, plain=True):
    P = [a, k, *c, *fr, 0.0]+[x for p in pl for x in p]
    out.append(line(len(out), dict(name='', loops=loops, P=P), R, width=w, plain=plain))
east = lambda u: [H, u+H if u+H < PI else u+H-2*PI, 0.0]
west = lambda u: [H, u-H if u-H > -PI else u-H+2*PI, 0.0]
above = lambda s: [0.0, 0.4, s]
below = lambda s: [PI, 0.4, -s]
rect = lambda lo, hi, u0, u1: [above(lo), west(u1), below(hi), east(u0)]
def faces():
    yield [1], [above(.3)]; yield [1], [below(-.2)]
    yield [1, 1], [above(-.3), below(.8)]             # a zone of a whole turn
    yield [1], [east(.3)]                             # half, a great circle through both poles
    yield [2], [east(.3), west(1.3)]                  # a lune, both poles
    yield [3], [above(.2), west(2.), east(.3)]        # a sector from a pole
    yield [4], rect(-.3, .6, 0., 1.1); yield [4], rect(.95, .9999, 0., 1.1)
    yield [4], rect(-1+1e-4, 1-1e-4, 0., 2.5)
    yield [3], [[.7, .9, math.cos(.7)], west(1.5), east(.1)]   # a section through the pole
    yield [1], [[.7, .3, math.cos(.7)]]               # a small circle through the pole
    yield [1], [[.7, .3, -math.cos(.7)]]
    yield [1], [[.7, .3, math.cos(.7)+1e-6]]; yield [1], [[.7, .3, math.cos(.7)-1e-6]]
    yield [1], [[1.0, .3, .99995]]                    # a small disc aslant
    yield [1, 1], [[1.0, .3, -.99995], [0., .2, -.9999]] # all but two small discs, one round the pole
if mode == 'faces':
    for k in [1e-2, .1, .5, 1., 1+1e-9, 1.5, 10., 100.]:
        for loops, pl in faces(): put(loops, pl, k)
elif mode == 'extreme':
    for k in [1e-6, 1e-4, 1e-3, 1e3, 1e4, 1e6]:
        for loops, pl in faces(): put(loops, pl, k)
elif mode == 'band':                                 # planes turned or moved by part of the band, and about it
    for k in [.01, .5, 1.5, 10.]:
        for t in [3e-12, 3e-11, 3e-10, 1e-9, 3e-9, 1e-8, 1e-7]:
            put([4], [[t, .4, -.3], west(1.1), below(.6), east(0.)], k)
            put([4], [above(-.3), [H+t, 1.1-H, 0.], below(.6), east(0.)], k)
            put([4], [above(-.3), [H, 1.1-H, t], below(.6), east(0.)], k)
            put([1], [[t, .4, .3]], k)
elif mode == 'sliver':
    for k in [.01, .1, 1.5, 10., 100.]:
        for e in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5]:
            put([1, 1], [above(.3), below(.3+e)], k)
            put([4], rect(.3, .3+e, 0., 1.), k); put([4], rect(.3, .6, 0., e), k)
            put([1, 1], [[.7, .2, .3], [PI-.7, .2-PI, -.3-e]], k)       # a zone aslant
            put([2], [[.7, .2, .3], [PI-.7+e, .2-PI, -.3+e/9]], k)      # a lens aslant, thin
elif mode == 'far':
    for k in [.1, 10.]:
        for loops, pl in faces(): put(loops, pl, k, c=(3e3, -4e3, 1e3), fr=(1.1, .7), plain=False)
elif mode.startswith('wide'):
    w = float(mode[4:])
    for k in [.1, 1.5, 10.]:
        for loops, pl in faces(): put(loops, [[x+(.0 if x in (0., PI, H) else 0) for x in p] for p in pl], k, w=w)
if mode == 'sliver': pass
print('\n'.join(out))
