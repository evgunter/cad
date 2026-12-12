#!/usr/bin/env python3
"""Review battery generator + 60-digit oracle. Bodies are built about their fillet."""
import sys, json, struct, itertools
from mpmath import mp, mpf, cos, sin, sqrt, atan2, pi
mp.dps = 60
K = 10

def hexf(x):
    return struct.pack('>d', float(x)).hex()
def u(a): return (cos(a), sin(a))
def add(a, b): return (a[0]+b[0], a[1]+b[1])
def sub(a, b): return (a[0]-b[0], a[1]-b[1])
def mul(a, s): return (a[0]*s, a[1]*s)
def norm(a): return sqrt(a[0]*a[0]+a[1]*a[1])
def perp(a): return (-a[1], a[0])
def dot(a, b): return a[0]*b[0]+a[1]*b[1]
def cross(a, b): return a[0]*b[1]-a[1]*b[0]
def F(p): return (mpf(float(p[0])), mpf(float(p[1])))
def wrap(a):
    while a > pi: a -= 2*pi
    while a <= -pi: a += 2*pi
    return a

def design(d):
    """d: tin,vin,tout,vout,sigma,r,a1,da,run_in,run_out,phi,tx,ty -> body line, oracle dict"""
    r = mpf(d['r']); sg = d['sigma']
    P = add((mpf(d['tx']), mpf(d['ty'])), (cos(d['phi'])*mpf('0.3')*r - sin(d['phi'])*mpf('-0.2')*r,
                                             sin(d['phi'])*mpf('0.3')*r + cos(d['phi'])*mpf('-0.2')*r))
    a = [mpf(d['a1'])+d['phi'], mpf(d['a1'])+d['phi']+sg*mpf(d['da'])]
    legs = []
    for i, (t, v, run) in enumerate([(d['tin'], d['vin'], d['run_in']), (d['tout'], d['vout'], d['run_out'])]):
        run = mpf(run); ui = u(a[i]); J = add(P, mul(ui, r))
        sign = -1 if i == 0 else 1
        if t == 'N':
            rho = mpf(v); O = sub(P, mul(ui, rho)); R = r + rho; wd = sg; ja = a[i]
        elif t == 'O':
            R = mpf(v); O = add(P, mul(ui, r+R)); wd = -sg; ja = a[i]+pi
        if t == 'L':
            tdir = mul(perp(ui), sg); anchor = add(J, mul(tdir, sign*run))
            legs.append(dict(t=t, dir=F(tdir), anchor=F(anchor)))
        else:
            anchor = add(O, mul(u(ja + sign*wd*run/R), R))
            legs.append(dict(t=t, O=F(O), wd=wd, anchor=F(anchor)))
    rf = mpf(float(r))
    A, B = legs
    wd = lambda L: '1' if L['wd'] > 0 else '0'
    pt = lambda p: hexf(p[0])+' '+hexf(p[1])
    if A['t'] != 'L' and B['t'] != 'L':
        line = ' '.join(['AA', pt(A['O']), wd(A), pt(A['anchor']), hexf(rf), pt(B['O']), wd(B), pt(B['anchor'])])
    elif A['t'] == 'L':
        line = ' '.join(['LA', pt(A['anchor']), pt(A['dir']), hexf(rf), pt(B['O']), wd(B), pt(B['anchor'])])
    else:
        line = ' '.join(['AL', pt(A['O']), wd(A), pt(A['anchor']), hexf(rf), pt(B['dir']), pt(B['anchor'])])
    return line, oracle(legs, rf, sg, F(P))

def oracle(legs, r, sg, Pd):
    """Exact (60-digit) geometry of the f64 inputs. Offsets are toward the designed centre."""
    o = {}
    offs = []
    for L in legs:
        if L['t'] == 'L':
            t = mul(L['dir'], 1/norm(L['dir'])); n = perp(t)
            side = 1 if dot(sub(Pd, L['anchor']), n) > 0 else -1
            offs.append(('L', add(L['anchor'], mul(n, side*r)), t))
        else:
            R = norm(sub(L['anchor'], L['O']))
            rho = R - r if L['t'] == 'N' else R + r
            L['R'] = R; L['rho'] = rho
            offs.append(('C', L['O'], rho))
    cands = []
    (k1, p1, q1), (k2, p2, q2) = offs
    if k1 == 'C' and k2 == 'C':
        dv = sub(p2, p1); dd = norm(dv)
        if dd > 0:
            al = (dd*dd + q1*q1 - q2*q2)/(2*dd); h2 = q1*q1 - al*al
            if h2 >= 0:
                h = sqrt(h2); e = mul(dv, 1/dd)
                cands = [add(add(p1, mul(e, al)), mul(perp(e), s*h)) for s in (1, -1)]
            o['gap_ext'] = q1 + q2 - dd; o['gap_int'] = dd - abs(q1 - q2)
    else:
        (lp, lt), (cc, cr) = ((p1, q1), (p2, q2)) if k1 == 'L' else ((p2, q2), (p1, q1))
        hh = cross(lt, sub(cc, lp)); foot = sub(cc, mul(perp(lt), hh)); h2 = cr*cr - hh*hh
        o['gap_lc'] = cr - abs(hh)
        if h2 >= 0:
            h = sqrt(h2); cands = [add(foot, mul(lt, s*h)) for s in (1, -1)]
    if not cands:
        o['centre'] = None; return o
    Pc = min(cands, key=lambda c: norm(sub(c, Pd)))
    o['centre'] = [float(Pc[0]), float(Pc[1])]
    o['centre_off_design'] = float(norm(sub(Pc, Pd)))
    for i, L in enumerate(legs):
        nm = 'in' if i == 0 else 'out'
        if L['t'] == 'L':
            t = mul(L['dir'], 1/norm(L['dir']))
            J = add(L['anchor'], mul(t, dot(sub(Pc, L['anchor']), t)))
            run = dot(sub(L['anchor'], J), t) * (1 if i == 1 else -1)
            o['run_'+nm] = float(run); o['R_'+nm] = None; o['rho_'+nm] = None
            o['W_'+nm] = None
        else:
            d = sub(Pc, L['O']); J = add(L['O'], mul(d, L['R']/norm(d)))
            aj = atan2(d[1], d[0]); an = sub(L['anchor'], L['O']); aa = atan2(an[1], an[0])
            ang = wrap(L['wd']*(aa-aj)) * (1 if i == 1 else -1)
            o['run_'+nm] = float(ang*L['R']); o['R_'+nm] = float(L['R']); o['rho_'+nm] = float(L['rho'])
            o['mlt_'+nm] = float(L['R']/min(L['R'], L['rho']))
        o['anchor_off_fillet_'+nm] = float(abs(norm(sub(L['anchor'], Pc)) - r))
    return o

if __name__ == '__main__':
    pass
