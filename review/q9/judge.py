"""Judges the probe's readings by reviewer q9's own oracle.
usage: judge.py <prefix> [out-suffix]   (reads <prefix>.meta and <prefix>.out)"""
import sys, json, collections, math
import numpy as np
from geo import Seg, judge

prefix = sys.argv[1]; suffix = sys.argv[2] if len(sys.argv) > 2 else '.out'
meta = {}
for line in open(prefix + '.meta'):
    m = json.loads(line); meta[m['id']] = m
tally = collections.Counter()
wrongs, flips, loud, slow, lost = [], [], [], [], []
for line in open(prefix + suffix):
    parts = [p.strip() for p in line.split('|')]
    cid = parts[0]; m = meta[cid]
    a, b = Seg(*m['a']), Seg(*m['b'])
    eps = m['eps']
    shared = [] if m['shared'] == '-' else [(w[0], w[1]) for w in m['shared'].split('+')]
    lanes = {}
    for p in parts[1:]:
        w = p.split()
        if w[0] == 'c':
            tally[(m['tag'], eps, 'census', w[1] + ' ' + w[2])] += 1
            continue
        lane, got, alone, micros = w
        lanes[lane] = (got.split(':')[0], alone.split(':')[0], int(micros), got)
    far = max(abs(x) for x in a.v[0:2]) > 100
    verdict = {}
    def v(edge):
        if edge not in verdict: verdict[edge] = judge(a, b, shared, eps, edge=edge)
        return verdict[edge]
    for lane, (got, alone, micros, full) in lanes.items():
        key = (m['tag'], eps, lane)
        new = got == 'clear' and alone != 'clear'
        tally[key + (got + ('+new' if new else ''),)] += 1
        if alone in ('clear', 'meets') and got != alone:
            loud.append((cid, lane, alone, full))
        if micros > 300000: slow.append((micros, cid, lane, full))
        if got == 'clear':
            wide = {'iW': 1.5, 'iw': 0.02}.get(lane, 0.0)
            w = v(9.5 if far else 9.9)[0]
            w = [x for x in w if not (x[0] == 'in-band-past-corner' and x[1] > 9.9 - wide * 4)]
            if w:
                wrongs.append((cid, lane, 'new' if new else 'old', m['tag'], eps, a.kind + b.kind, w))
        elif got == 'refused' and lane == 'f':
            # what is refused and stands apart, or parts for good, by 1.1 escalations
            w, info = v(11.0)
            if not w:
                tally[key + ('refused-though-it-parts-past-11',)] += 1
                lost.append((cid, m['tag'], eps, a.kind + b.kind, [round(x, 2) for x in info.get('least', [])], full))
            else:
                tally[key + ('refused:' + w[0][0],)] += 1
    f = [lanes[l][0] for l in ('f', 'fs') if l in lanes]
    if len(set(f)) > 1: flips.append((cid, m['tag'], eps, a.kind + b.kind, {l: lanes[l][3] for l in ('f', 'fs')}, v(9.9)[1].get('least')))
print('== tally (tag, eps, lane, answer)')
for k in sorted(tally, key=str): print(k, tally[k])
print('== answers of the carriers that the reader does not give:', len(loud)); [print(x) for x in loud[:10]]
new = [w for w in wrongs if w[2] == 'new']
print('== wrong clears among what the spans newly answer:', len(new), 'in', len({w[0] for w in new}), 'cases')
def off(cid):
    m = meta[cid]; out = []
    for k in 'ab':
        sg = Seg(*m[k])
        out += [round(float(np.hypot(*(sg.end('S') - sg.a)) / m['eps']), 2), round(float(np.hypot(*(sg.end('E') - sg.b)) / m['eps']), 2)]
    return out
for w in new[:80]: print(str(w)[:300], 'own ends off their vertices, eps:', off(w[0]))
old = collections.Counter((w[1], w[4], w[6][0][0]) for w in wrongs if w[2] == 'old')
print('== clears that the carriers gave already and the oracle faults (lane, eps, how):')
for k in sorted(old, key=str): print(k, old[k])
print('== order flips (f vs fs):', len(flips))
for w in flips[:30]: print(w)
print('== refused at f64 though apart past 11 eps:', len(lost))
for w in lost[:40]: print(w)
print('== slow (>0.3 s):', len(slow))
for w in sorted(slow, reverse=True)[:10]: print(w)
json.dump({'wrongs': wrongs, 'flips': flips, 'lost': lost}, open(prefix + suffix + '.judged', 'w'))
