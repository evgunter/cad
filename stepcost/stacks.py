"""Sampled stacks (sample.py): the share of the time each kernel function was
open, and the innermost of each sample under a named one.

stacks.py <samples> [under]
"""
import signal, sys
signal.signal(signal.SIGPIPE, signal.SIG_DFL)
from collections import Counter
S = [l.strip().split(';') for l in open(sys.argv[1])]
under = sys.argv[2] if len(sys.argv) > 2 else None
if under:
    S = [s[:next(i for i, f in enumerate(s) if under in f) + 1] for s in S if any(under in f for f in s)]
print(len(S), 'samples', 'under ' + under if under else '')
kernel = lambda f: f.startswith(('topo::', 'geom', 'sweep::', '<topo', '<geom', '<sweep')) and 'Interval as core' not in f and 'interval_trans' not in f
c = Counter(f for s in S for f in {x[:110] for x in s if kernel(x)})
for f, n in c.most_common(45):
    print(f'{n / len(S):6.1%}  {f}')
