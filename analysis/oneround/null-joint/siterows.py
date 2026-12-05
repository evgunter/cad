#!/usr/bin/env python3
"""M3(a): pcurve site-row outcomes at a placeholder mint, attributed to the next MINT in the same process."""
import collections, glob, os, sys
for d in sys.argv[1:]:
    c = collections.Counter(); tests = collections.defaultdict(set)
    for f in glob.glob(os.path.join(d, '*.log')):
        pending = []
        for line in open(f, errors='replace'):
            p = line.rstrip('\n').split('\t')
            if len(p) < 4:
                continue
            if p[2] == 'SITEROWS':
                pending.append(p[3])
            elif p[2] == 'MINT':
                for what in pending:
                    if what != 'walked':
                        c[(p[3], what)] += 1
                        if what.startswith('mint'):
                            tests[(p[3], what)].add(p[1])
                pending = []
        for what in pending:
            if what != 'walked':
                c[('(no MINT after: Chord sugar or test)', what)] += 1
    print(f'## {os.path.basename(d)}')
    for (site, what), n in sorted(c.items()):
        print(f'{n:6d}  {site:40s} {what}')
        for t in sorted(tests.get((site, what), ()))[:6]:
            print(f'          {t}')
