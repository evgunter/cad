"""Tables from the verdicts of run.py: python3 summary.py [--shape] OUT.jsonl...
--shape keeps one sketch of each design (same pieces and relations in the same order)."""
import collections, json, sys
C = collections.Counter
args = sys.argv[1:]; by_shape = '--shape' in args
R = []; seen = set(); dup = 0
for f in [a for a in args if a != '--shape']:
    for l in open(f):
        r = json.loads(l)
        k = r.get('shape' if by_shape else 'key')
        if k is None or k in seen: dup += 1; continue
        seen.add(k); R.append(r)
print('sketches', len(R), 'copies dropped', dup)
print('not analysed:', dict(C(r['skip'] for r in R if 'skip' in r)))
print('set aside as trivial:', {k: '%d (%.1f%%)' % (v, 100 * v / len(R)) for k, v in C(r['triv'] for r in R if r.get('triv')).items()})
X = [r for r in R if 'dof' in r]
lost = [r for r in R if r.get('skip') in ('timeout', 'large') and not r.get('triv')]
print('ANALYSED, not trivial:', len(X), '; too slow or large', len(lost), 'pieces', sorted(r['pieces'] for r in lost)[:3], '..')
BIN = [('2-5', 0, 5), ('6-10', 6, 10), ('11-20', 11, 20), ('21-50', 21, 50), ('51+', 51, 10 ** 9), ('all', 0, 10 ** 9)]
MODES = ['a', 'ah', 'a+', 'b', 'b+', 'b*']


def table(title, rows, ok):
    print('\n' + title + '\n| pieces | n | ' + ' | '.join(MODES) + ' |')
    for n, lo, hi in BIN:
        S = [r for r in rows if lo <= r['pieces'] <= hi]
        if S: print('| %s | %d | ' % (n, len(S)) + ' | '.join('%.1f' % (100 * sum(ok(r[m]) for r in S) / len(S)) for m in MODES) + ' |')


for r in X:                                            # double roots: the rules reach what the rank calls free
    r['state'] = 'full' if r['dof'] == 0 else 'under'
part = [r for r in X if r['a']['want'] or r['nfixed']]
table('fully constrained sketches ordered, %', [r for r in X if r['dof'] == 0], lambda v: v['fixed_ok'])
table('fixed part ordered, % of the sketches that have one', part, lambda v: v['fixed_ok'])
table('fixed part of under-constrained sketches ordered', [r for r in part if r['dof']], lambda v: v['fixed_ok'])
table('whole sketch ordered, free freedoms set to their drawn value, %', X, lambda v: v['whole'])
print('pieces (points, lines) of the fixed part reached, %:', {m: '%.1f' % (100 * sum(r[m]['reach'] for r in part) / max(1, sum(r[m]['want'] for r in part))) for m in MODES})
for m in ('a+', 'b+', 'b*'):
    g = C(min(r[m].get('wguess', r[m]['guess']) if r['dof'] else r[m]['guess'], 4) for r in X if r[m]['whole'])
    print('values carried in sketches ordered by', m, dict(sorted(g.items())))

print('\nlargest simultaneous block, % of all analysed (0 = ordered)')
def big(r, m):
    if r[m]['whole']: return (0, 0, 0)
    b = r[m].get('wblocks')
    if b is None: return None
    b = [x for x in b if x[1] > 1]
    if not b: return (1, 1, 0)                         # what is left is single pieces: a gap in the rules
    return max(x[0] for x in b), max(x[1] for x in b), max(x[2] for x in b)
def cut(v, e):
    for x in e:
        if v <= x: return '<=%d' % x
    return '>%d' % e[-1]
for m in ('a', 'ah', 'b'):
    for t, S in (('all', X), ('full', [r for r in X if r['dof'] == 0])):
        B = [big(r, m) for r in S]; n = len(B); k = [b for b in B if b]
        print(m, t, n, 'no verdict', n - len(k), '| scalars', {q: '%.1f' % (100 * c / n) for q, c in sorted(C(cut(b[0], (0, 1, 4, 8, 16, 32)) for b in k).items(), key=lambda t: int(t[0].strip('<=>')))},
              '| pieces', {q: '%.1f' % (100 * c / n) for q, c in sorted(C(cut(b[1], (0, 1, 2, 4, 8, 16)) for b in k).items(), key=lambda t: int(t[0].strip('<=>')))},
              '| left after linear', {q: '%.1f' % (100 * c / n) for q, c in sorted(C('ordered' if not b[0] else cut(b[2], (0, 1, 2, 4, 8)) for b in k).items())})

print('\nstate by size\n| pieces | n | dof 0 | 1-2 | 3-5 | 6+ | any redundant | redundant, median of those |')
for n, lo, hi in BIN:
    S = [r for r in X if lo <= r['pieces'] <= hi]
    if not S: continue
    p = lambda f: '%.1f' % (100 * sum(map(f, S)) / len(S))
    e = sorted(r['red'] for r in S if r['red'])
    print('|', n, '|', len(S), '|', p(lambda r: r['dof'] == 0), '|', p(lambda r: 1 <= r['dof'] <= 2), '|', p(lambda r: 3 <= r['dof'] <= 5), '|',
          p(lambda r: r['dof'] > 5), '|', p(lambda r: r['red'] > 0), '|', e[len(e) // 2] if e else 0, '|')
print('redundant count', dict(sorted(C(cut(r['red'], (0, 1, 2, 4, 8, 16)) for r in X).items())))
ex = C(); exs = C()
for r in X:
    for k, v in r['extra'].items(): ex[k] += v; exs[k] += 1
    if r['red0']: ex['merge'] += r['red0']; exs['merge'] += 1
print('redundant by kind of equation', ex.most_common(12), 'sketches', exs.most_common(12))
print('fully constrained and no redundancy %.1f%%' % (100 * sum(r['dof'] == 0 and r['red'] == 0 for r in X) / len(X)))
TOOL = ('MIRROR', 'CIRCULAR_PATTERN', 'LINEAR_PATTERN', 'OFFSET', 'PROJECTED')
NT = [r for r in X if not any(t in r['con'] for t in TOOL)]
if len(NT) < len(X): print('without mirror, pattern, offset, projection: n', len(NT), 'redundant %.1f%%' % (100 * sum(r['red'] > 0 for r in NT) / len(NT)), 'full %.1f%%' % (100 * sum(r['dof'] == 0 for r in NT) / len(NT)))
print('rank ambiguous', sum(r['amb'] for r in X), 'relations not met at the recorded position', sum(r['res'] > 1e-5 for r in X),
      'reached by the rules though the rank calls it free (double roots)', sum(r['b'].get('unsound', 0) > 0 for r in X))

print('\nsteps of the sketches ordered by b')
KIND = {}
def kind(s):
    t, _, w, dirk = s
    if t == 'M': return 'cluster merge'
    if t == 'A': return 'circle by three relations'
    if not w: return 'one root'
    k = set(w)
    if t == 'P':
        if k == {'on'}: return 'one root'
        if 'cluster' in k: return 'point carried by a cluster'
        if k == {'on', 'along'}: return 'length along a line'
        if 'circle' in k: return 'line or circle by circle'
        return 'side of a line'
    if len(w) == 1: return 'one root' if w[0] == 'on' else 'cluster line' if w[0] == 'cluster' else 'side of a line'
    return 'one root' if k == {'on'} else 'tangent line'
tot = C(); pres = C(); n2 = []; ons = C(); m = 0
for r in X:
    v = r['b']
    if not v['whole']: continue
    st = v['steps'] if r['dof'] == 0 else v['wsteps']
    c = C(kind(s) for s in st); m += 1; tot.update(c); pres.update(c.keys())
    two = sum(q for k, q in c.items() if k not in ('one root', 'cluster merge', 'point carried by a cluster', 'cluster line'))
    n2.append(two); ons['two-root steps'] += two; ons['decided by a side'] += c['side of a line']
    ons['sketches whose every two-root step is a side'] += two > 0 and two == c['side of a line']
    ons['sketches with a two-root step'] += two > 0
n2.sort()
print('sketches', m, dict(ons), 'two-root steps per sketch: median', n2[m // 2], '90%', n2[int(m * .9)], 'max', n2[-1])
print({k: '%d steps, in %.0f%%' % (v, 100 * pres[k] / m) for k, v in tot.most_common()})
SH = {'EQUAL', 'MIDPOINT', 'MIRROR', 'OFFSET', 'CIRCULAR_PATTERN', 'LINEAR_PATTERN', 'Equal', 'Symmetric'}
c = sorted(sum(v for k, v in r['con'].items() if k in SH) for r in X)
print('\nrelations that equate without a value: in %.1f%%, median %d, 75%% %d, 90%% %d' % (100 * sum(x > 0 for x in c) / len(c), *[c[int(len(c) * f)] for f in (.5, .75, .9)]))
for n, lo, hi in BIN:
    S = [sum(v for k, v in r['con'].items() if k in SH) for r in X if lo <= r['pieces'] <= hi]
    if S: S.sort(); print('  ', n, 'any %.0f%%' % (100 * sum(x > 0 for x in S) / len(S)), 'mean %.1f median %d' % (sum(S) / len(S), S[len(S) // 2]))
print('polygon rule used', sum('polygon' in r.get('flags', ()) for r in X))
