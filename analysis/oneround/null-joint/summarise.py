#!/usr/bin/env python3
"""Summarise a NULLPROBE_DIR row: MINT per site, READ per location."""
import collections, glob, os, re, sys

def rows(d):
    for f in glob.glob(os.path.join(d, '*.log')):
        for line in open(f, errors='replace'):
            parts = line.rstrip('\n').split('\t')
            if len(parts) >= 3:
                yield parts

def main(d):
    sites = collections.OrderedDict()
    reads = collections.defaultdict(lambda: {'tests': set(), 'bt': ''})
    for p in rows(d):
        binary, test, kind = p[0], p[1], p[2]
        if kind == 'MINT':
            site, arity = p[3], p[4]
            s = sites.setdefault(site, dict(n=0, one=0, two=0, nonbit=0, maxd=0.0, nonbit_tests=set(), carriers=collections.Counter(), endbits=collections.Counter()))
            s['n'] += 1
            s[arity if arity in ('one', 'two') else 'one'] += 0
            if arity == 'one':
                s['one'] += 1
            elif arity == 'two':
                s['two'] += 1
                ab = p[6]
                dist = re.search(r'Some\(([^)]*)\)', p[7])
                if ab == 'ab_bitwise=None':
                    s['nobits'] = s.get('nobits', 0) + 1
                    s['nobits_tests'] = s.get('nobits_tests', set()) | {test}
                elif ab != 'ab_bitwise=Some(true)':
                    s['nonbit'] += 1
                    s['nonbit_tests'].add(f'{test} [{ab} {p[7]}]')
                if dist:
                    s['maxd'] = max(s['maxd'], float(dist.group(1)))
            if len(p) > 5:
                s['carriers'][p[5]] += 1
            m = re.search(r'start=p:(\S+) end=p:(\S+)', line_of(p))
            if m:
                s['endbits'][f'start=p:{m.group(1)} end=p:{m.group(2)}'] += 1
        elif kind == 'READ':
            getter, loc = p[3], p[4]
            if 'null_probe.rs' in loc:
                continue
            r = reads[(loc, getter)]
            r['tests'].add(test)
            if len(p) > 6 and p[5] == 'BT' and not r['bt']:
                r['bt'] = p[6]
    print(f'# {d}')
    for site, s in sites.items():
        print(f"MINT {site}: n={s['n']} one={s['one']} two={s['two']} two_nonbitwise={s['nonbit']} max_dist/eps={s['maxd']:g} carriers={dict(s['carriers'])} ends={dict(s['endbits'])}")
        if s.get('nobits'):
            print(f"   no-bit-channel scalar: {s['nobits']} mints in {sorted(s['nobits_tests'])[:5]}")
        for t in sorted(s['nonbit_tests'])[:20]:
            print(f'   nonbit: {t}')
    for (loc, getter), r in sorted(reads.items(), key=lambda kv: (-len(kv[1]['tests']), kv[0])):
        bt = r['bt'].replace('/home/user/cad/', '')
        print(f"READ {getter:14s} {loc.replace('/home/user/cad/', '')}  tests={len(r['tests'])}  e.g. {sorted(r['tests'])[0]}\n      BT {bt[:600]}")

def line_of(p):
    return '\t'.join(p)

if __name__ == '__main__':
    for d in sys.argv[1:]:
        main(d)


def by_site(d):
    """READ locations seen in tests whose only placeholder mints are at one site set."""
    mints = collections.defaultdict(set)
    reads = collections.defaultdict(set)
    for p in rows(d):
        test = (p[0], p[1])
        if p[2] == 'MINT':
            mints[test].add(p[3])
        elif p[2] == 'READ' and 'null_probe.rs' not in p[4]:
            reads[test].add((p[4].replace('/home/user/cad/', ''), p[3]))
    combos = collections.defaultdict(lambda: collections.Counter())
    ntests = collections.Counter()
    for test, sites in mints.items():
        key = ' + '.join(sorted(sites))
        ntests[key] += 1
        for r in reads.get(test, ()):
            combos[key][r] += 1
    orphan = [t for t in reads if t not in mints]
    print(f'# by mint-site set: {d}  (tests reading a placeholder with no logged mint: {len(orphan)} e.g. {orphan[:3]})')
    for key, c in sorted(combos.items(), key=lambda kv: -ntests[kv[0]]):
        print(f'== [{key}] tests={ntests[key]}')
        for (loc, getter), n in sorted(c.items(), key=lambda kv: kv[0]):
            print(f'   {n:5d}  {getter:20s} {loc}')

if __name__ == '__main__' and os.environ.get('BYSITE'):
    for d in sys.argv[1:]:
        by_site(d)
