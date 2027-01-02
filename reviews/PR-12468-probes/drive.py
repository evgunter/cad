"""Random programs through the probe built on the merge base and on the head;
each tip against the one its written f64 numbers fix, at 160 bits.
Families are ones the PR's survey did not draw."""
import random, struct, subprocess, sys, os, math
from mpmath import mp, mpf, sin, cos, sqrt
mp.prec = 200
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def d(h): return struct.unpack('>d', bytes.fromhex(h))[0]
def probe(tree, lines, **env):
    r = subprocess.run([f'{S}/p-{tree}/target/release/probe'], input='\n'.join(lines), text=True, capture_output=True, env={**os.environ, **env})
    assert r.returncode == 0, r.stderr[-2000:]
    return [l.split('|', 1)[1].split() for l in r.stdout.splitlines()]
def exact(prog, h=0):  # a '~' number is moved by h
    t = prog.split(); i = 0; x = y = mpf(0); u = None
    def n():
        nonlocal i; w = t[i]; i += 1; return mpf(float(w[1:])) + h if w[0] == '~' else mpf(float(w))
    def turn(u, a): s, c = sin(a), cos(a); return (u[0]*c-u[1]*s, u[0]*s+u[1]*c)
    while i < len(t):
        k = t[i]; i += 1
        if k == 'S': x, y = n(), n()
        elif k == 'W': a, b = n(), n(); m = sqrt(a*a+b*b); u = (a/m, b/m)
        elif k == 'A': u = turn((mpf(1), mpf(0)), n())
        elif k == 'U': u = turn(u, n())
        elif k == 'G': pass
        elif k == 'L': l = n(); x += l*u[0]; y += l*u[1]
        elif k == 'X': to = n(); l = (to-x)/u[0]; x = to; y += l*u[1]
        elif k == 'Y': to = n(); l = (to-y)/u[1]; y = to; x += l*u[0]
        elif k in ('RL', 'RR'):
            r, a = n(), n(); a = a if k == 'RL' else -a
            m = turn(u, a/2); c = 2*r*abs(sin(a/2)); x += m[0]*c; y += m[1]*c; u = turn(u, a)
        else: raise ValueError(k)
    return x, y
f = lambda v, p=3: f'{v:.{p}f}'
def fam_cancel_short(r):  # far written number, back to the origin, then many short legs
    far = r.choice([300, 600, 950]) + r.random()
    p = f'S {f(far)} {f(r.random())} W -1 0 L {f(far - r.random()/2)}'
    for k in range(200): p += f' U {f(r.choice([-1,1])*(1+r.random()),4)} L {f(0.01+0.05*r.random(),4)}'
    return p
def fam_cancel_height(slope):
    def g(r):  # down from a height to near 0, a shallow leg to a written height
        far = f(r.choice([300, 600, 950]) + r.random()); lo = float(far) - float(f(float(far) - 0.3*r.random()))
        to = f(lo + slope*(20+50*r.random()), 9)
        return f'S 0 {far} W 0 -1 L {float(far)-lo!r} W 1 {slope} Y {to}'
    return g
def fam_arcs(big, small):
    def g(r):
        p = f'S {f(r.uniform(-900,900))} {f(r.uniform(-900,900))} A {f(r.uniform(0,6.2),5)}'
        for k in range(12):
            p += f' {r.choice(["RL","RR"])} {f(r.uniform(big/3,big))} {f(r.uniform(small/3,small),5)}' + (' G' if k % 2 else f' U {f(r.uniform(.2,1.5),4)}')
        return p + f' L {f(r.uniform(1,9))}'
    return g
def fam_mixed(r):
    p = f'S {f(r.uniform(-900,900))} {f(r.uniform(-900,900))} A {f(r.uniform(0,6.2),5)}'
    for k in range(25):
        p += f' L {f(r.uniform(.5,40))} U {f(r.choice([-1,1])*r.uniform(.3,2.5),4)}' if k % 3 else f' {r.choice(["RL","RR"])} {f(r.uniform(.5,20))} {f(r.uniform(.1,6.2),4)} U {f(r.uniform(.3,2.5),4)}'
    return p + ' L 1.5'
def fam_big_then_small(r):  # out 1400 m and back along a slant, then many short legs near the start
    a = r.uniform(.2, 1.3)
    p = f'S {f(r.random())} {f(r.random())} A {f(a,5)} L {f(r.uniform(700,900))} U 3.1 L {f(r.uniform(700,900))}'
    for k in range(200): p += f' U {f(r.choice([-1,1])*(1+r.random()),4)} L {f(0.01+0.05*r.random(),4)}'
    return p
F = [('cancel, 200 short legs', fam_cancel_short)] + [(f'cancel, height at 1:{1/s:.0f}', fam_cancel_height(s)) for s in (1e-2, 1e-3, 1e-4, 1e-5, 2e-6)] + \
    [('arcs r<900 sweep<0.01', fam_arcs(900, .01)), ('arcs r<300 sweep<1', fam_arcs(300, 1)), ('arcs r<20 sweep<6.28', fam_arcs(20, 6.28)), ('mixed', fam_mixed), ('out and back, 200 short', fam_big_then_small)]
if __name__ == '__main__':
    N = int(sys.argv[1]) if len(sys.argv) > 1 else 150
    for name, g in F:
        r = random.Random(7); L = [g(r) for _ in range(N)]; T = [exact(p) for p in L]; res = {}
        for tree in ('base', 'rev'):
            o = probe(tree, [f'q|{p}' for p in L])
            res[tree] = [None if x[0] == 'ERR' else float(sqrt((mpf(d(x[0]))-t[0])**2+(mpf(d(x[1]))-t[1])**2)) for x, t in zip(o, T)]
        ok = [(a, b, p) for a, b, p in zip(res['base'], res['rev'], L) if a is not None and b is not None]
        w = max(ok, key=lambda z: z[1]-z[0])
        print(f"{name:26} n {len(ok):4} ERR {res['base'].count(None)}/{res['rev'].count(None)}  worst base {max(z[0] for z in ok):.2e} head {max(z[1] for z in ok):.2e}  median {sorted(z[0] for z in ok)[len(ok)//2]:.2e} {sorted(z[1] for z in ok)[len(ok)//2]:.2e}  worst loss {w[0]:.2e}->{w[1]:.2e}  worse in {sum(z[1]>z[0] for z in ok)}")
        if len(w[2]) < 120: print('     ', w[2])
