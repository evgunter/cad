#!/usr/bin/env python3
"""Q1-Q3: fuse distance verdict vs placeholder certification; kill and move-first fan; rebinds."""
import collections, glob, os, re, sys

def cert_class(post):
    if post is None: return 'no-post'
    if post == 'Ok': return 'certified'
    if 'DescriptionUncertified' in post and 'Escalated' in post: return 'escalated'
    if 'DescriptionUncertified' in post: return 'refused'
    return 'other-err'

for d in sys.argv[1:]:
    table = collections.Counter(); off = collections.defaultdict(set)
    kev = collections.Counter(); mf = collections.Counter(); mfdiff = collections.defaultdict(set)
    g = []
    reb = collections.Counter(); rebtests = collections.defaultdict(lambda: [0, 0.0, 0.0])
    nulls = set(); keys = collections.Counter(); diffpairs = 0
    for f in glob.glob(os.path.join(d, '*.log')):
        cur = None
        for line in open(f, errors='replace'):
            p = line.rstrip('\n').split('\t')
            if len(p) < 4: continue
            test = p[1]
            if p[2] == 'FUSEPRE':
                if len(p) < 9:
                    continue
                v = p[6].split('=', 1)[1]
                verdict = 'Zero' if v.startswith('Zero') else 'definite' if v.startswith('Positive') else 'undecided' if v.startswith('Escalated') else v
                cur = dict(test=test, keys=p[3], bitwise=p[4], dist=p[5], verdict=verdict, vfull=v, ends=p[7], mf=p[8].split('=', 1)[1], mint=None, kev=None)
                keys[p[3]] += 1
            elif p[2] == 'FUSEPOST' and cur is not None:
                if p[3] == 'mint':
                    cur['mint'] = p[4]
                    if p[4] != 'Ok':
                        done = cur; cur = None
                    else:
                        continue
                else:
                    cur['kev'] = p[4]; done = cur; cur = None
                c = cert_class(done['mint'])
                if done['keys'] == 'two-keys':
                    table[(done['verdict'], c)] += 1
                    if not (done['verdict'] == 'Zero' and c == 'certified'):
                        off[(done['verdict'], c)].add(f"{done['test']} [{done['dist']} {done['vfull'][:90]}]")
                    if done['bitwise'] == 'bitwise=Some(false)':
                        diffpairs += 1
                        k = 'Ok' if (done['kev'] or '').startswith('Ok') else (done['kev'] or 'n/a')[:120]
                        kev[k] += 1
                        mfk = 'Ok' if done['mf'].startswith('Ok') else done['mf'][:120]
                        mf[(mfk, k[:2])] += 1
                        if mfk[:2] != k[:2]:
                            mfdiff[(mfk, k)].add(done['test'])
                if 'a_far_near_tangent_row' in done['test'] and done['bitwise'] != 'bitwise=Some(true)':
                    g.append(f"{done['dist']} verdict={done['vfull'][:160]} | {done['ends']} | mint={done['mint']} kev={(done['kev'] or '')[:60]} movefirst={done['mf'][:60]}")
            elif p[2] == 'REBIND':
                door = p[3]
                if len(p) < 9: reb[(door, p[4])] += 1; continue
                differ = int(p[5].split('=')[1]); md = float(p[6].split('=')[1]); we = float(p[8].split('=')[1]); nn = int(p[9].split('=')[1])
                reb[(door, 'calls')] += 1
                if differ:
                    reb[(door, 'calls-with-differing-points')] += 1
                    t = rebtests[(door, test)]; t[0] += 1; t[1] = max(t[1], md); t[2] = max(t[2], we)
                if nn: nulls.add((door, test, nn))
    print(f'## {os.path.basename(d)}  fuse joints by keys: {dict(keys)}; two-key pairs not bitwise: {diffpairs}')
    print('Q1 two-key joints: verdict x placeholder certification')
    for (v, c), n in sorted(table.items()): print(f'   {v:10s} {c:10s} {n}')
    for k, ts in sorted(off.items()):
        print(f'   OFF-DIAGONAL {k}: {len(ts)} tests')
        for t in sorted(ts)[:12]: print(f'      {t}')
    print(f'Q2 kill (kev_describing) on non-bitwise pairs: {dict(kev)}')
    print(f'Q2 move-first fan vs kill: {dict(mf)}')
    for k, ts in mfdiff.items(): print(f'   DIFFERS {k}: {sorted(ts)[:6]}')
    for x in g[:8]: print(f'   g_family: {x}')
    print(f'Q3 rebinds: {dict(reb)}')
    for (door, t), (n, md, we) in sorted(rebtests.items()): print(f'   {door} {t}: {n} calls, max_dist={md:.3g}eps, worst edge-end residual at new point={we:.3g}eps')
    for x in sorted(nulls)[:10]: print(f'   NULL EDGE TOUCHED {x}')
