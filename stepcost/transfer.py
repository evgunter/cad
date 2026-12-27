"""Weights fitted on other suites, read on one that they never saw.

transfer.py <least ms> <timed:counted read> <timed:counted fitted on> ...
"""
import sys
from collections import defaultdict
import numpy as np
from read import t, wq
from units import joined, fit
least = float(sys.argv[1]) * 1e6
SETS = [('interval', ['ival']), ('+ margins', ['ival', 'decide']), ('+ margins, symbolic', ['ival', 'decide', 'sym']),
        ('+ allocations', ['ival', 'decide', 'sym', 'alloc']), ('+ coefficients instead', ['ival', 'decide', 'sym', 'coeff'])]
def get(a, volumes=False):
    qs, lost = joined(*a.split(':'), least)
    return [q for q in qs if q.kind == 'Q' and q.ns >= least and (q.outer or volumes) and sum(q.leaf.get(k, 0) for _, ks in SETS for k in ks)], lost
C = lambda g, ks: np.array([[q.leaf.get(k, 0) for k in ks] for q in g], float)
seen, lost = get(sys.argv[2], True)
outer = [q for q in seen if q.outer]
train = [get(a)[0] for a in sys.argv[3:]]
print(f'{len(outer)} questions under no other of {least / 1e6:g} ms and more, {t(sum(q.ns * q.w for q in outer))}, {lost} not joined; fitted on {[len(g) for g in train]}')
def rate(gs, ks):
    # every suite counts alike, however many questions it asks
    c = np.vstack([C(g, ks) for g in gs]); ns = np.concatenate([[q.ns for q in g] for g in gs])
    w = np.concatenate([np.array([q.w for q in g], float) / sum(q.w for q in g) for g in gs]); ok = c.sum(1) > 0
    return np.array([wq(ns[ok] / c[ok, 0], w[ok], (.5,))[0]]) if len(ks) == 1 else fit(c[ok], ns[ok], w[ok] * len(w))
def say(what, g, r, ks):
    if not g: return
    x = np.array([q.ns for q in g]) / np.maximum(C(g, ks) @ r, r.min())
    w = np.array([float(q.w) for q in g]); T = np.array([q.ns for q in g]) * w
    a, b, c = wq(x, w, (.1, .5, .9)); far = (x > 10 * b) | (x < b / 10)
    print(f'    {what:34s} n={int(w.sum()):6d} p10 {a:.3g} p50 {b:.3g} p90 {c:.3g} least {min(x):.3g} most {max(x):.3g}: p90/p10 {c / a:.3g}; over ten times off {far @ w / w.sum():.1%}, {T[far].sum() / T.sum():.2%} of the time')
for n, ks in SETS:
    for whose, r in (('fitted on the others', rate(train, ks)), ("fitted on its own", rate([outer], ks))):
        print(f'{n}, {whose}:', ', '.join(f'{k} {v:.3g} ns' for k, v in zip(ks, r)))
        say('every question', outer, r, ks)
        if whose.startswith('fitted on the'):
            for name in ('volume.reading', 'volume.refine', 'bisect@ssi/exhaust.rs:920', 'bisect@ssi/one_arc.rs:1436'):
                say(name, [q for q in seen if q.name == name], r, ks)
print('\nthe dearest volumes: time, units, time a unit; interval operations, time for one; margins, coefficients, allocations')
for q in sorted((q for q in seen if q.name.startswith('volume.re')), key=lambda q: -q.ns)[:16]:
    l = q.leaf
    print(f'  {q.name:15s} {t(q.ns):>8s} {q.spent:12,} {t(q.ns / q.spent) if q.spent else "-":>8s} | {l["ival"]:14,} {t(q.ns / max(l["ival"], 1)):>8s} | {l["decide"]:,} {l["coeff"]:,} {l["alloc"]:,}', q.attrs)
by = [q for q in seen if q.name.startswith('volume.re')]
for n in ('volume.reading', 'volume.refine'):
    g = [q for q in by if q.name == n and q.spent and q.leaf['ival']]
    if g:
        w = [q.w for q in g]
        for what, x in (('a unit today', [q.ns / q.spent for q in g]), ('an interval operation', [q.ns / q.leaf['ival'] for q in g])):
            a, b, c = wq(x, w, (.1, .5, .9)); print(f'{n}: {what:22s} n={sum(w)} p10 {t(a)} p50 {t(b)} p90 {t(c)} most {t(max(x))} p90/p10 {c / a:.3g}')
