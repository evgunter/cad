"""Reads the step logs (`steplog.rs`) of a run: one record a question."""
import glob, os, re, sys
import numpy as np

HZ = 2.1  # ticks of the counter in a nanosecond; each log's Z line says it too
LEAF = ['decide', 'spline', 'coeff', 'ival', 'sym', 'alloc', 'hit', 'miss', 'bytes',
        'isum', 'iprod', 'iquot', 'itrig']  # the last four from a `step_ops` build


class Q:
    __slots__ = ('kind', 'seq', 'parent', 'depth', 'name', 'scalar', 'cap', 'spent', 'end', 'ns',
                 'child', 'counted', 'w', 'leaf', 'attrs', 'test', 'file', 'outer')


def short(s):
    """`geom_core::interval::Interval` as `Interval`."""
    return re.sub(r'[a-z_0-9]+::', '', s)


def load(dir, files=None, keep=None, kinds='QD'):
    """`dir`'s logs, or `files`; `keep` names the records to hold in memory."""
    out, sums, files = [], {}, sorted(files or glob.glob(os.path.join(dir, '*.tsv')))
    paths, files = files, {}
    for f in paths:
        test, last = '?', {}
        for line in open(f, errors='replace'):
            p = line.rstrip('\n').split('\t')
            if p[0] == 'T':
                test = p[3] if p[3] != '?' else p[1]
                if p[1]:
                    test = p[1] + ' ' + test
            elif p[0] in kinds and len(p) >= 23:
                if keep and p[4] not in keep:
                    continue
                q = Q()
                q.kind, q.seq, q.parent, q.depth = p[0], int(p[1]), int(p[2]), int(p[3])
                q.name, q.scalar = p[4], short(p[5])
                q.cap, q.spent, q.end = int(p[6]), int(p[7]), p[8]
                q.ns, q.child, q.counted = (int(x) / HZ for x in p[9:12])
                q.w = int(p[12])
                q.leaf = dict(zip(LEAF, map(int, p[13:-1])))
                q.attrs = dict((k, int(v)) for k, v in
                               (a.split('=') for a in p[-1].split(';') if a))
                q.test, q.file = test, f
                out.append(q)
            elif p[0] == 'S':
                # A log may hold its sums many times over: the last stand.
                last[(p[1], short(p[2]))] = np.array([int(p[3]), int(p[4]) / HZ, int(p[5]) / HZ, int(p[6])])
            elif p[0] == 'Z':
                files[f] = (test, int(p[1]) / HZ, int(p[2]), int(p[3]) / HZ)
        for k, v in last.items():
            sums[k] = sums.get(k, 0) + v
    return out, sums, files


def by_test(dir):
    """The log files of each test."""
    at = {}
    for f in glob.glob(os.path.join(dir, '*.tsv')):
        with open(f, errors='replace') as h:
            at.setdefault(h.readline().rstrip('\n').split('\t')[-1], []).append(f)
    return at


def wq(x, w, at):
    """Quantiles of `x` weighted by `w`."""
    x, w = np.asarray(x, float), np.asarray(w, float)
    if not len(x):
        return [float('nan')] * len(at)
    i = np.argsort(x)
    c = np.cumsum(w[i]) - w[i] / 2
    return list(np.interp(np.array(at) * w.sum(), c, x[i]))


def t(ns):
    for u, k in (('s', 1e9), ('ms', 1e6), ('us', 1e3)):
        if ns >= k:
            return f'{ns / k:.3g} {u}'
    return f'{ns:.3g} ns'


def table(qs, key=lambda q: q.name, least=1):
    by = {}
    for q in qs:
        if q.spent >= least:
            by.setdefault(key(q), []).append(q)
    for k, g in sorted(by.items(), key=lambda x: -sum(q.ns * q.w for q in x[1])):
        per = [q.ns / q.spent for q in g]
        own = [(q.ns - q.counted) / q.spent for q in g]
        w = [q.w for q in g]
        a, b, c = wq(per, w, (.1, .5, .9))
        lo, hi = min(g, key=lambda q: q.ns / q.spent), max(g, key=lambda q: q.ns / q.spent)
        ends = {}
        for q in g:
            ends[q.end or '-'] = ends.get(q.end or '-', 0) + q.w
        cap = max(q.cap for q in g)
        print(f'{k}: {sum(w)} questions, cap {cap}, ends {ends}, total {t(sum(q.ns*q.w for q in g))}, most spent {max(q.spent for q in g)}')
        print(f'   a step p10 {t(a)}  p50 {t(b)}  p90 {t(c)}  max {t(hi.ns/hi.spent)}  least {t(lo.ns/lo.spent)}   p90/p10 {c/a:.1f}  max/p10 {hi.ns/hi.spent/a:.0f}')
        a2, b2, c2 = wq(own, w, (.1, .5, .9))
        print(f'   less other counted questions: p10 {t(a2)}  p50 {t(b2)}  p90 {t(c2)}  max {t(max(own))}')
        print(f'   whole cap: p50 {t(b*cap)}  p90 {t(c*cap)}  most {t(hi.ns/hi.spent*cap)}')
        print(f'   least at {lo.test} [{lo.scalar}] {lo.spent} steps {lo.attrs}')
        print(f'   most  at {hi.test} [{hi.scalar}] {hi.spent} steps {hi.attrs}')


if __name__ == '__main__':
    qs, sums, files = load(sys.argv[1])
    pat = re.compile(sys.argv[2]) if len(sys.argv) > 2 else None
    least = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    if pat:
        qs = [q for q in qs if pat.search(q.name)]
    print(len(qs), 'records,', len(files), 'files')
    table([q for q in qs if q.kind == 'Q' or pat], least=least)
