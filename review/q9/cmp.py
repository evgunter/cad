"""Which answers differ between two runs of one case file (head and a mutant), and what my
oracle says of each pair that is clear in one and not in the other.
usage: cmp.py <meta> <head.out> <mutant.out>"""
import sys, json, collections
from geo import Seg, judge

def load(path):
    out = {}
    for l in open(path):
        p = [x.strip() for x in l.split('|')]
        for x in p[1:]:
            w = x.split()
            if len(w) >= 3: out[(p[0], w[0])] = w[1]
    return out

def kind(a): return a.split(':')[0] if not a.startswith('clear') else 'clear'

if __name__ == '__main__':
    meta = {json.loads(l)['id']: json.loads(l) for l in open(sys.argv[1])}
    h, m = load(sys.argv[2]), load(sys.argv[3])
    moves = collections.Counter(); shown = 0
    for k in h:
        if k not in m: continue
        if kind(h[k]) != kind(m[k]) or (kind(h[k]) == 'meets' and h[k] != m[k]):
            mm = meta[k[0]]
            verdict = ''
            if 'clear' in (kind(h[k]), kind(m[k])):
                shared = [] if mm['shared'] == '-' else [(w[0], w[1]) for w in mm['shared'].split('+')]
                wrong, info = judge(Seg(*mm['a']), Seg(*mm['b']), shared, mm['eps'])
                verdict = 'oracle: ' + (str([(w[0], round(w[1], 3)) for w in wrong[:3]]) if wrong else 'parts %s' % [round(x, 3) for x in info.get('least', [])])
            moves[(k[1], kind(h[k]), '->', kind(m[k]), 'oracle faults the clear' if 'oracle: [' in verdict else '')] += 1
            if shown < 25:
                shown += 1
                print(k, mm['tag'], mm['eps'], mm['a'][0] + mm['b'][0], h[k][:40], '->', m[k][:40], verdict[:200])
    for k in sorted(moves): print(k, moves[k])
    print('compared', len([k for k in h if k in m]))
