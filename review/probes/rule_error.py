"""The error of rule.rs's `along`, with no rounding in it: its panels (chosen at f64 as the code
chooses them) and eight nodes, at 50 digits, against an adaptive quadrature.  For the value, the
rate in kappa, and the rate where the height moves as 1, cos t and sin t."""
import sys, math, random
sys.path.insert(0, __file__.rsplit('/', 1)[0])
import oracle
from oracle import *
mp.dps = 50
G8 = gl(8)
CLEAR, LONGEST, HALVINGS = 8.0, math.pi/8, 48

def branches(k, at, c, s):
    bend = (k-1)*(k+1)
    pole = k/math.sqrt(abs(bend)) if bend else math.inf
    reach, top = math.hypot(c, s), math.atan2(s, c)
    out = []
    for sg in (1, -1):
        if bend > 0:
            re, im = ((sg*pole-at)/reach if reach else sg*math.inf), 0.0
        else: re, im = (-at/reach if reach else -math.inf), (pole/reach if reach else math.inf)
        f, n = math.hypot(re+1, im), math.hypot(re-1, im)
        S, L = .5*(f+n), .5*(f-n)
        if math.isinf(S) or math.isnan(L): continue
        x, y = math.acos(max(-1, min(1, L))), math.acosh(max(S, 1))
        out += [(top+x, y), (top-x, y)]
    return out

def clear(br, x, h, C):
    if h > LONGEST: return False
    for re, im in br:
        o = x-re; o -= 2*math.pi*round(o/(2*math.pi))
        if math.hypot(o, im) < C*h: return False
    return True

def panels(k, hts, t0, t1, C=CLEAR):
    br = branches(k, *hts); st = [(0, 0)]; out = []; deep = 0
    while st:
        i, d = st.pop(); n = 2**d; step = (t1-t0)/n; m = t0+step*(i+.5)
        if d < HALVINGS and not clear(br, m, .5*abs(step), C):
            st += [(2*i+1, d+1), (2*i, d+1)]; continue
        out.append((i, n)); deep = max(deep, d)
        if len(out) > 20000: return out, deep
    return out, deep

def form(k, d, lean):
    """The circle at height d about an axis at `lean`: s = d cos + r sin cos t ; sweep."""
    k, d, lean = mpf(k), mpf(d), mpf(lean)
    r = sqrt(1-d*d); cl, sl = cos(lean), sin(lean); e2 = 1-k*k; e = sqrt(abs(e2))
    def V(s):
        w = sqrt(k*k+e2*s*s)
        if e2 == 0: return s, s-s**3/3, w
        L = (asinh(e*s/k) if e2 > 0 else asin(e*s/k))/e
        v = (s*w+k*k*L)/2
        return v, k*(L-(v-k*k*L)/e2), w
    M, Mk, _ = V(mpf(1))
    def f(t):
        c, s_ = cos(t), sin(t); s = d*cl+r*sl*c
        # 1 - s^2 without loss: (the point's cross with the axis)^2
        x, y = d*sl-r*cl*c, r*s_
        ro = x*x+y*y
        sw = r*r*cl-d*r*sl*c
        v, vk, w = V(s)
        g = (v-M*s)/ro; gs = (w-M+2*s*g)/ro
        return [g*sw, (vk-Mk*s)/ro*sw, gs*sw, gs*sw*c, gs*sw*s_]
    return f, (float(d*cl), float(r*sl), 0.0)

def err(k, d, lean, t0, t1, C=CLEAR):
    f, hts = form(k, d, lean)
    ps, deep = panels(float(k), hts, t0, t1, C)
    T0, T1 = mpf(t0), mpf(t1); tot = None; size = [mpf(0)]*5
    for i, n in ps:
        a, b = T0+(T1-T0)*i/n, T0+(T1-T0)*(i+1)/n; m, h = (a+b)/2, (b-a)/2
        for x, w in G8:
            v = f(m+h*x)
            size = [s+abs(w*h*q) for s, q in zip(size, v)]
            tot = [w*h*q for q in v] if tot is None else [s+w*h*q for s, q in zip(tot, v)]
    true = [mpf(0)]*5
    for i, n in ps:
        a, b = T0+(T1-T0)*i/n, T0+(T1-T0)*(i+1)/n
        true = [x+y for x, y in zip(true, quad(f, a, b, tol=mpf(10)**-30))]
    return [float(abs(x-y)/s) if s else 0. for x, y, s in zip(tot, true, size)], len(ps), deep

if __name__ == '__main__':
    R = random.Random(int(sys.argv[1])); N = int(sys.argv[2]); C = float(sys.argv[3]) if len(sys.argv) > 3 else CLEAR
    worst = [(0,)]*5; most = (0,)
    for _ in range(N):
        k = 10**R.choice([R.uniform(-2, 2), R.uniform(-2, 2), R.uniform(-6, 6), R.uniform(-.01, .01)])
        fam = R.choice(['great', 'pole', 'small', 'any', 'par'])
        lean = R.uniform(0, math.pi)
        if fam == 'great': d = 0.0; lean = R.choice([math.pi/2, math.pi/2+10**R.uniform(-8, -1), lean])
        elif fam == 'pole': d = min(.9999, max(-.9999, abs(math.cos(lean))+R.choice([0, 10**R.uniform(-9, -2)])))*(1 if lean < math.pi/2 else -1)
        elif fam == 'small': d = 1-10**R.uniform(-9, -2)
        elif fam == 'par': lean = R.choice([1e-8, 1e-4, 1e-2]); d = R.uniform(-.99, .99)
        else: d = R.uniform(-.99, .99)
        t0 = R.uniform(-math.pi, math.pi); t1 = t0+R.choice([2*math.pi, 2*math.pi, R.uniform(.01, 6), 1e-3])
        e, n, deep = err(k, d, lean, t0, t1, C)
        for j in range(5):
            if e[j] > worst[j][0]: worst[j] = (e[j], fam, k, d, lean, t0, t1)
        most = max(most, (n, deep, fam, k, d, lean))
    for j, w in enumerate(worst): print(['value', 'kappa', 'level', 'cos', 'sin'][j], w)
    print('most panels', most)
