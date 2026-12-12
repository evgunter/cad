import math, random
from mpmath import mp, mpf
mp.dps = 50
def new(ps, pc, dt):
    sm, cm = math.sin(dt*0.5), math.cos(dt*0.5)
    sdt, cdt = math.sin(dt), math.cos(dt)
    to_middle = math.sqrt((ps-cm)**2 + (pc-sm)**2)
    to_gap = math.sqrt((ps+cm)**2 + (pc+sm)**2)
    f = (2.0*math.sin(dt*0.25) - to_middle) if dt - math.pi <= 0 else (to_gap - 2.0*math.sin((math.tau-dt)*0.25))
    ca = math.sqrt((ps-1.0)**2 + pc**2); cb = math.sqrt((ps-cdt)**2 + (pc-sdt)**2)
    return math.copysign(min(ca, cb), f)
def old(ps, pc, dt):
    sd2, cd2 = math.sin(dt*0.5), math.cos(dt*0.5)
    sdt, cdt = math.sin(dt), math.cos(dt)
    f = ps*cd2 + pc*sd2 - cd2
    ca = math.sqrt((ps-1.0)**2 + pc**2); cb = math.sqrt((ps-cdt)**2 + (pc-sdt)**2)
    return math.copysign(min(ca, cb), f)
def truth(ps, pc, dt):
    """Signed angular distance (rad, exact on the f64 inputs) of the direction to the span [0, dt]: + inside."""
    a = mp.atan2(mpf(pc), mpf(ps))
    if a < 0: a += 2*mp.pi
    dt = mpf(dt)
    if a <= dt: return min(a, dt - a)
    return -min(a - dt, 2*mp.pi - a)
random.seed(3)
stats = {'new': [0, 0.0], 'old': [0, 0.0]}; n = 0; differ = 0; worstdiff = 0
for _ in range(400000):
    kind = random.random()
    if kind < 0.2: dt = 10**random.uniform(-9, 0)
    elif kind < 0.4: dt = math.pi + random.choice([-1, 1])*10**random.uniform(-16, -1)
    elif kind < 0.7: dt = math.tau - 10**random.uniform(-12, 0)
    elif kind < 0.75: dt = math.tau
    else: dt = random.uniform(0, math.tau)
    w = random.random()
    off = random.choice([-1, 1]) * 10**random.uniform(-17, -6)
    if w < 0.3: a = off
    elif w < 0.6: a = dt + off
    elif w < 0.7: a = dt/2 + math.pi + off
    elif w < 0.8: a = dt/2 + off
    else: a = random.uniform(0, math.tau)
    r = 1.0
    ps, pc = r*math.cos(a), r*math.sin(a)
    t = truth(ps, pc, dt); n += 1
    gn, go = new(ps, pc, dt), old(ps, pc, dt)
    for name, g in (('new', gn), ('old', go)):
        if (g > 0) != (t > 0) and t != 0:
            stats[name][0] += 1
            stats[name][1] = max(stats[name][1], float(abs(t)))
    if (gn > 0) != (go > 0):
        differ += 1; worstdiff = max(worstdiff, float(abs(t)))
print('directions', n)
for name in stats: print(name, 'sign wrong:', stats[name][0], ' largest angular distance from the span end with a wrong sign: %.3g rad' % stats[name][1])
print('old vs new signs differ:', differ, ' largest |angular distance| among them: %.3g rad' % worstdiff)
