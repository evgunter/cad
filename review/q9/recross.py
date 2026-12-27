"""Every pair that some lane answers clear, put to the whole-span crossing check.
usage: recross.py <meta> <out> [n]"""
import sys, json, collections
from geo import Seg, crossings
meta = {json.loads(l)['id']: json.loads(l) for l in open(sys.argv[1])}
n = int(sys.argv[3]) if len(sys.argv) > 3 else 4000
tally = collections.Counter(); bad = []
for l in open(sys.argv[2]):
    p = [x.strip() for x in l.split('|')]; cid = p[0]; lanes = {}
    for x in p[1:]:
        w = x.split()
        if len(w) >= 3 and w[1].startswith('clear'):
            lanes[w[0]] = 'old' if w[2].startswith('clear') else 'new'
    if not lanes: continue
    m = meta[cid]
    shared = [] if m['shared'] == '-' else [(w[0], w[1]) for w in m['shared'].split('+')]
    xs = [x for x in crossings(Seg(*m['a']), Seg(*m['b']), shared, m['eps'], n) if x[1] > 1.0]
    for lane, age in lanes.items():
        tally[(lane, age, 'crosses' if xs else 'no crossing')] += 1
    if xs: bad.append((cid, m['tag'], m['eps'], m['a'][0] + m['b'][0], lanes, [(round(x, 2), round(d, 2)) for x, d in xs[:4]]))
for k in sorted(tally): print(k, tally[k])
print(len(bad), 'clear pairs that change side past ten eps of every shared corner, having stood more than one eps off before')
for b in bad: print(b)
