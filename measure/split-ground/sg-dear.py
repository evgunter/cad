"""embedwalk-splitground: per refusing ask over 1 s, its splits and seconds by face pair and reason class."""
import sys, collections
S = __import__('os').path.dirname(__import__('os').path.abspath(__file__))
src = open(S + '/sg-summ.py').read().split("ref = {a: v")[0]
exec(src)
for a, v in sorted(asks.items(), key=lambda kv: -kv[1]['secs']):
    if not v['verdict'].startswith('Refused') or v['secs'] < 1: continue
    N, C = nodes[a], codes[a]
    has_child = collections.Counter(N[n]['parent'] for n in N)
    print(f"\n## {a} {v['test'].split('::')[-1][:50]} {v['verdict']} secs {v['secs']:.1f} splits {v['splits']} cand {v['cand']} rk {v['rk']} rdepth {v['rdepth']}")
    by = collections.defaultdict(lambda: [0, 0, 0.0])
    for n in N:
        c = C.get(N[n]['reason'], '') if N[n]['reason'] else ''
        h = c.split('#')[0]
        if h.startswith('touch:'):
            r = h.split(':', 2)[2]
            parts = r.split(':')
            key = parts[0] + ':' + (parts[1] if parts[0] == 'both-presented' else '') + ' ' + ('ext-rounding' if 'ext=rounding' in r else '')
        else:
            key = h or ('leaf' if not has_child[n] else '?')
        b = by[(N[n]['k'], pairs[a].get(N[n]['k'], ('', '', ''))[2], key)]
        b[0] += 1; b[1] += bool(has_child[n]); b[2] += N[n]['secs']
    for k, b in sorted(by.items(), key=lambda kv: -kv[1][2])[:8]:
        print(f"  pair {k[0]:3d} {k[1]:14s} {k[2]:45s} nodes {b[0]:6d} splits {b[1]:6d} secs {b[2]:9.2f}")
