"""Analyse a corpus: python3 run.py onshape|freecad IN.jsonl OUT.jsonl FROM TO [reading]
Takes sketches FROM..TO of one fixed shuffle, so that slices run apart and add up to one sample.
reading: strong|weak for Onshape's external references, nopoly for FreeCAD.
One JSON line of verdicts for each sketch; no geometry is written."""
import collections, hashlib, json, math, os, random, signal, sys, time
os.environ.setdefault('OPENBLAS_NUM_THREADS', '1')
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from analyse import analyse, MODES
from onshape import Skip


class Late(Exception): pass


def late(*a): raise Late()


def shape(s):
    """Same pieces and relations in the same order, whatever the sizes: one design, perhaps resized."""
    ix = {}
    for n, e in enumerate(s['e']):
        for j in ('id', 's', 'e', 'c'):
            if e.get(j) not in (None, ''): ix.setdefault(str(e[j]), '%d%s' % (n, j))
    k = ([e['t'] for e in s['e']],
         [(c['t'], [(a, ix.get(str(v), '') if isinstance(v, str) else v if a != 'Value' else 0)
                    for a, v in sorted(c['p'].items()) if a not in ('length', 'angle')]) for c in s['c']])
    return hashlib.sha1(json.dumps(k).encode()).hexdigest()[:12]


def key(s):
    """Same pieces, same relations, same sizes: taken as one sketch copied."""
    ln = lambda e: round(math.log10(abs(e['b'] - e['a']) + 1e-9), 3) if e.get('a') is not None else 0
    k = (sorted((e['t'], ln(e), round((e['g'] or {}).get('radius', 0) or 0, 6)) for e in s['e']),
         sorted(c['t'] for c in s['c']))
    return hashlib.sha1(json.dumps(k).encode()).hexdigest()


def triviality(m, s):
    curves = [e for e in m.ent if e[0] != 'Point']
    solid = [e[0] for e in curves if not e[1]]
    if not curves: return 'points only'
    if not m.idx or all(k == 'S' for k, i in m.idx): return 'all imported or fixed'
    if len(curves) == 1: return 'one curve'
    if solid == ['Line'] * 4 and all(e[0] == 'Line' for e in curves):
        L = [m.lv[i][0] for i, e in zip(m.entL, [e for e in m.ent if e[0] == 'Line']) if not e[1]]
        if all(min(abs(math.sin(a - L[0])), abs(math.cos(a - L[0]))) < 1e-6 for a in L): return 'one rectangle'
    if len(solid) and set(solid) == {'Circle'} and len(curves) == len(solid) == 2: return 'two circles'
    return ''


def main():
    corpus, src, dst, lo, hi = sys.argv[1:4] + [int(sys.argv[4]), int(sys.argv[5])]
    if corpus == 'onshape':
        from onshape import build; ext = sys.argv[6] if len(sys.argv) > 6 else 'mixed'
        make = lambda s: build(s, ext)
    else:
        from freecad import build
        make = lambda s: build(s, len(sys.argv) < 7)            # any sixth argument: no polygon rule
    S = [json.loads(l) for l in open(src)]
    random.Random(5).shuffle(S); S = S[lo:hi]
    seen = set(); t0 = time.time(); signal.signal(signal.SIGALRM, late)
    with open(dst, 'w') as out:
        for i, s in enumerate(S):
            k = key(s)
            if k in seen: out.write(json.dumps(dict(skip='duplicate')) + '\n'); continue
            seen.add(k)
            r = dict(key=k[:14], shape=shape(s), ent=collections.Counter(e['t'] for e in s['e']),
                     con=collections.Counter(c['t'] + ('*' if 'driven' in c['p'] else '') for c in s['c']))
            m = None
            try:
                signal.alarm(20)
                m = make(s)
                if 'spline' in m.flags or not m.ent: r['skip'] = 'spline' if m.ent else 'text only'
                else:
                    r['pieces'] = len(m.ent); r['triv'] = triviality(m, s); r['flags'] = sorted(m.flags)
                    r['used'] = collections.Counter(':'.join(u) for u in m.used)
                    r['nrel'] = len(m.used)
                    if m.n > 700: r['skip'] = 'large'
                    elif not r['triv']: r.update(analyse(m))
            except Skip as e: r['skip'] = str(e)
            except Late: r['skip'] = 'timeout'
            finally: signal.alarm(0)
            r['i'] = lo + i
            out.write(json.dumps(r) + '\n')
    print(len(S), 'sketches', round(time.time() - t0, 1), 's')


if __name__ == '__main__': main()
