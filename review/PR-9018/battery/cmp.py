#!/usr/bin/env python3
import sys, collections, re
name = sys.argv[1]; verbose = len(sys.argv) > 2
def load(p): return {l.split(' # ')[0]: [x.strip() for x in l.rstrip('\n').split(' # ')[1:]] for l in open(p)}
orc, head, base = load(name+'.oracle'), load(name+'.head'), load(name+'.base')
def cls(res, allowed):
    r = res[0]
    if 'Escalated' in r: return 'refused:Escalated:' + (re.search(r'predicate: Some\("([a-z_]*)', r) or [0,'?'])[1]
    if r.startswith('Ok('):
        v = r[3:-1]
        return 'right' if v in allowed else ('WRONG:'+v)
    m = re.search(r'what: "([^"]*)"', r)
    return 'refused:' + (m.group(1) if m else r[:40])
cnt = collections.Counter(); ex = {}
for k, o in orc.items():
    if o[0] == 'holes' or k.startswith('corner-rL'): continue
    allowed = o[-1].split(' / ')
    h, b = cls(head[k], allowed), cls(base[k], allowed)
    key = (b.split(':')[0] if not verbose else b, h if True else h)
    key = (b, h, 'same-out' if head[k] == base[k] else 'diff-out')
    cnt[key] += 1; ex.setdefault(key, []).append(k)
for key, n in sorted(cnt.items(), key=lambda x: -x[1]):
    print(n, key, ex[key][:3])
    if verbose:
        for k in ex[key][:2]:
            print('    oracle', orc[k]); print('    head  ', head[k]); print('    base  ', base[k])
