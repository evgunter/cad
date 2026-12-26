"""One unit for all: the same questions' time over counts taken at the leaves.

units.py <log dir, timed> <log dir of a `step_ops` build> [least ms, default 1]

The two runs are joined by test and place in it, so the time is that of the
build that counts little and the counts are those of the one that counts all.
"""
import sys
from collections import defaultdict
import numpy as np
from read import by_test, load, t, wq

EXTRA = ('ival', 'isum', 'iprod', 'iquot', 'itrig', 'alloc', 'bytes')


SEARCHES = ('offset_fit', 'embedding', 'embedding.walk', 'volume.reading', 'volume.refine', 'face_flux')


def joined(timed, counted, least=1e6):
    """The questions of `least` ns and more, and all of [`SEARCHES`]; `outer`
    is whether no counted question holds it."""
    out, lost = [], 0
    A, B = by_test(timed), by_test(counted)
    for test, files in A.items():
        if test not in B or len(files) != len(B[test]):
            lost += 1
            continue
        qs, _, _ = load(None, files)
        held = {(q.file, q.seq): q for q in qs}
        want = {}
        for q in qs:
            if q.name not in SEARCHES and (q.kind != 'Q' or q.ns < least):
                continue
            p = held.get((q.file, q.parent))
            while p is not None and p.kind != 'Q':
                p = held.get((q.file, p.parent))
            q.outer = p is None
            want[(q.seq, q.name)] = q
        cs, _, _ = load(None, B[test], keep={n for _, n in want})
        for c in cs:
            q = want.get((c.seq, c.name))
            if q is not None and c.spent == q.spent and c.leaf['decide'] == q.leaf['decide']:
                q.leaf = dict(q.leaf, **{k: c.leaf.get(k, 0) for k in EXTRA})
                out.append(q)
                del want[(c.seq, c.name)]
        lost += len(want)
    return out, lost


def fit(C, ns, w, rounds=300):
    """Rates r >= 0 with C r near ns, by the log of the ratio."""
    from numpy.linalg import lstsq
    keep = C.sum(0) > 0
    r = np.where(keep, (ns * w).sum() / np.maximum((C * w[:, None]).sum(0), 1) / max(keep.sum(), 1), 0.0)
    x = np.log(np.maximum(r, 1e-6))
    lam = 1.0
    def res(x):
        return np.sqrt(w) * (np.log(C @ np.exp(x) + 1e-9) - np.log(ns))
    e = res(x)
    for _ in range(rounds):
        p = C @ np.exp(x) + 1e-9
        J = np.sqrt(w)[:, None] * C * np.exp(x) / p[:, None]
        A = J.T @ J
        step = lstsq(A + lam * np.diag(np.diag(A) + 1e-6), -J.T @ e, rcond=None)[0]
        y = np.clip(x + np.clip(step, -2, 2), -14, 14)
        f = res(y)
        if f @ f < e @ e:
            done = e @ e - f @ f < 1e-10 * (e @ e)
            x, e, lam = y, f, lam / 3
            if done:
                break
        else:
            lam *= 4
            if lam > 1e12:
                break
    return np.exp(x)


def say(what, x, w, note=''):
    a, b, c = wq(x, w, (.1, .5, .9))
    print(f'  {what:44s} n={len(x):6d}  p10 {t(a):>8s}  p50 {t(b):>8s}  p90 {t(c):>8s}  most {t(max(x)):>8s}   p90/p10 {c/a:6.1f}  most/p10 {max(x)/a:7.0f}  most/p50 {max(x)/b:6.0f} {note}')


COLS = {
    'margins': lambda l: [l['decide']],
    'coefficients': lambda l: [l['coeff']],
    'interval operations': lambda l: [l['ival']],
    'allocations': lambda l: [l['alloc']],
    'margins, coefficients': lambda l: [l['decide'], l['coeff']],
    'margins, coefficients, symbolic': lambda l: [l['decide'], l['coeff'], l['sym']],
    'interval ops, allocations': lambda l: [l['ival'], l['alloc']],
    'margins, coeff., interval ops, symbolic': lambda l: [l['decide'], l['coeff'], l['ival'], l['sym']],
    'all of them': lambda l: [l['decide'], l['coeff'], l['isum'] + l['iprod'], l['iquot'], l['itrig'], l['sym'], l['alloc'], l['spline']],
}


def kind(q):
    if q.name in ('embedding', 'clearance_bound'):
        a = q.attrs
        return 'embedding, ' + ('planar' if not a['curved'] else 'spline' if a['spline'] else 'curved')
    return q.name


def weights(g):
    """Every test counts alike, whatever the poses it asks."""
    n = defaultdict(float)
    for q in g:
        n[(q.test, kind(q))] += q.w
    return np.array([q.w / n[(q.test, kind(q))] for q in g])


if __name__ == '__main__':
    least = float(sys.argv[3]) * 1e6 if len(sys.argv) > 3 else 1e6
    qs, lost = joined(sys.argv[1], sys.argv[2], least)
    print(len(qs), 'joined,', lost, 'not')
    three = ('offset_fit', 'embedding', 'volume.reading', 'volume.refine')
    sets = {
        'the three searches': [q for q in qs if q.name in three and q.ns >= least],
        'every counted question under no other': [q for q in qs if q.kind == 'Q' and q.ns >= least and q.outer],
        'every counted question, nested or not': [q for q in qs if q.kind == 'Q' and q.ns >= least],
    }
    for title, g in sets.items():
        print(f'== {title}, {t(least)} and more: {len(g)} questions of {len({q.test for q in g})} tests, {t(sum(q.ns * q.w for q in g))}')
        if len(g) < 10:
            continue
        ns = np.array([q.ns for q in g])
        for wname, w in (('by question', np.array([float(q.w) for q in g])), ('every test and kind alike', weights(g))):
            print(' ', wname)
            tests = sorted({q.test for q in g})
            half = np.array([tests.index(q.test) % 2 for q in g])
            for name, col in COLS.items():
                C = np.array([col(q.leaf) for q in g], float)
                if C.sum() == 0:
                    continue
                ok = C.sum(1) > 0
                if C.shape[1] == 1:
                    say(name, (ns[ok] / C[ok, 0]), w[ok], '' if ok.all() else f'({(~ok).sum()} with none)')
                else:
                    x = np.full(len(g), np.nan)
                    for h in (0, 1):
                        a, b = ok & (half == h), ok & (half != h)
                        if a.sum() < 5 or b.sum() < 1:
                            continue
                        x[b] = ns[b] / (C[b] @ fit(C[a], ns[a], w[a]) + 1e-9)
                    good = np.isfinite(x)
                    r = fit(C[ok], ns[ok], w[ok])
                    say(name + ' *', x[good], w[good], 'rates ns ' + ' '.join(f'{v:.3g}' for v in r))
        if title.startswith('the three'):
            for k in sorted({kind(q) for q in g}):
                h = [q for q in g if kind(q) == k]
                if len(h) >= 5:
                    print('   ', k)
                    for name in ('margins', 'coefficients', 'interval operations', 'allocations'):
                        v = [(q.ns / COLS[name](q.leaf)[0], q.w) for q in h if COLS[name](q.leaf)[0]]
                        if len(v) >= 5:
                            say(name, [x[0] for x in v], [x[1] for x in v])
