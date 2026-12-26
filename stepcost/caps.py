"""One line a cap, over every log directory given.

caps.py <log dir> ...      a markdown table; then the bodies at each end
"""
import re, sys
from collections import Counter, defaultdict
from read import load, t, wq

by = defaultdict(list)
free = defaultdict(lambda: [0, 0.0])
for d in sys.argv[1:]:
    qs, _, _ = load(d, kinds='Q')
    for q in qs:
        if q.kind == 'Q' and q.spent == 0:
            free[q.name][0] += q.w
            free[q.name][1] += q.ns * q.w
        if q.kind == 'Q' and q.spent > 0:
            # A `quad@` budget is what its caller had left: the walk's name says the cap.
            by[q.name].append(q)


def cells(g):
    x = [q.ns / q.spent for q in g]
    a, b, c = wq(x, [q.w for q in g], (.1, .5, .9))
    return a, b, c, max(x)


print('| cap | size | questions (weighed) | reached | total | most spent | a step p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap p50, p90 | inner counted | ended with nothing charged |')
print('|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|')
order = sorted(by.items(), key=lambda x: -sum(q.ns * q.w for q in x[1]))
ends = []
for k, g in order:
    cap = Counter(q.cap for q in g).most_common(1)[0][0]
    n = sum(q.w for q in g)
    total = sum(q.ns * q.w for q in g)
    a, b, c, m = cells(g)
    inner = sum(q.counted * q.w for q in g) / max(total, 1)
    reached = sum(q.w for q in g if q.end == 'cap')
    big = [q for q in g if q.spent >= max(8, cap / 256)] if cap else []
    print(f'| {k} | {cap or "none"} | {n} | {reached} | {t(total)} | {max(q.spent for q in g)} | {t(a)} | {t(b)} | {t(c)} | {t(m)} | {c/a:.3g} | {m/a:.3g} | {t(b*cap)}, {t(c*cap)} | {inner:.0%} | {free[k][0]}, {t(free[k][1])} |')
    if len(big) >= 5 and len(big) < len(g):
        a, b, c, m = cells(big)
        print(f'| … {max(8, cap // 256)} and more | | {sum(q.w for q in big)} | | | | {t(a)} | {t(b)} | {t(c)} | {t(m)} | {c/a:.3g} | {m/a:.3g} | {t(b*cap)}, {t(c*cap)} | | |')
    lo, hi = min(g, key=lambda q: q.ns / q.spent), max(g, key=lambda q: q.ns / q.spent)
    longest = max(g, key=lambda q: q.ns)
    ends.append((k, lo, hi, longest))
print()
for k, lo, hi, longest in ends:
    print(k)
    for what, q in (('least', lo), ('most', hi), ('longest', longest)):
        print(f'   {what:8s}{t(q.ns / q.spent):>9s} a step, {q.spent} steps, {t(q.ns)}, {q.end or "-"}, [{q.scalar}] {q.test} {q.attrs}')

print('questions that charged nothing, of caps that no question above was charged to:')
for k, (n, ns) in sorted(free.items(), key=lambda x: -x[1][1]):
    if k not in by:
        print(f'   {k}: {n}, {t(ns)}')
