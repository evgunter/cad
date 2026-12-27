# Values each dumped form and its expression at members, in 80 digits.
import sys, random
from mpmath import mp, mpf
mp.dps = 80
M = mpf; PI = +mp.pi; EPS = mpf(10)**-60; TOL = mpf(10)**-25
class NoValue(Exception): pass
def DIV(a, b):
    if abs(b) < EPS: raise NoValue('div')
    return a / b
def SQRT(x):
    if x < 0:
        if x > -EPS: return M(0)
        raise NoValue('sqrt')
    return mp.sqrt(x)
def ASIN(x):
    if abs(x) > 1:
        if abs(x) < 1 + EPS: x = mp.sign(x)
        else: raise NoValue('asin')
    return mp.asin(x)
def ATAN2(y, x):
    y = M(0) if abs(y) < EPS else y; x = M(0) if abs(x) < EPS else x
    if y == 0 and x == 0: return M(0)
    return mp.atan2(y, x)
def DIRA(y, x):
    if abs(y) < EPS and abs(x) < EPS: raise NoValue('dir')
    return ATAN2(y, x)
def POISON(): raise NoValue('poison')
SIN, COS, ATAN, ABS = mp.sin, mp.cos, mp.atan, abs
def SQ(x): return x * x
G = globals()
def special(r):
    k = r.randrange(16)
    if k < 9: return [M(0), M(1), M(-1), mpf(10)**-9, -mpf(10)**-9, 1-mpf(10)**-9, -1+mpf(10)**-9, M(1)/2, mp.sqrt(M(1)/2)][k]
    if k < 14: return M(r.uniform(-1, 1))
    return M(r.uniform(-4, 4))
def main(path, start, step):
    r = random.Random(start * 7 + 1)
    n = same = nov = 0; bad = 0; lost = 0
    for i, line in enumerate(open(path)):
        if i % step != start: continue
        idx, frozen, expr, defs, top = line.rstrip('\n').split('\t')
        try:
            ce = compile(expr, 'e', 'eval'); cd = [compile(d, 'd', 'eval') for d in defs.split(';') if d]; ct = compile(top, 't', 'eval')
        except (RecursionError, MemoryError, SyntaxError) as e: continue
        n += 1
        for _ in range(14):
            env = dict(p=special(r), q=special(r), r=special(r))
            g = dict(G); g.update(env)
            try: want = eval(ce, g)
            except NoValue: nov += 1; continue
            try:
                for k, c in enumerate(cd): g[f'a{k}'] = eval(c, g)
                got = eval(ct, g)
            except NoValue as e:
                lost += 1
                if lost <= 3: print('FORM-NO-VALUE', idx, e, {k: mp.nstr(v, 8) for k, v in env.items()}, expr[:400], '=>', mp.nstr(want, 8))
                continue
            if abs(got - want) > TOL * (1 + abs(want)):
                bad += 1
                if bad <= 5: print('MISMATCH', idx, 'frozen', frozen, {k: mp.nstr(v, 12) for k, v in env.items()}, expr[:600], 'form', mp.nstr(got, 15), 'value', mp.nstr(want, 15))
            else: same += 1
    print(f'{path} [{start}/{step}] forms {n}, agree {same}, expression without value {nov}, form alone without value {lost}, MISMATCH {bad}')
main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]))
