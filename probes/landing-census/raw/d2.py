# d2.py: the blended bodies refused in review_d2_adv_probes, by their print: tests, corner of the box they stand on, blend radii, refusing pairs
import re,sys,collections
S='/tmp/claude-0/s/804891962778/scratchpad/'; sys.path.insert(0,S)
from gap import parse
C=collections.OrderedDict()
for c in parse(S+'t2d-pairs.tsv'):
    if 'd2_' not in c['t']: continue
    r=c['ref']; s=re.search(r'shared: (Edge|Vertex)\(\w+\((\w+)\)\), arm: (\w+)',r); b=re.search(r'stop: (\w+)',r)
    e=C.setdefault(c['body'],{'t':set(),'p':{},'r':set(),'ax':set()}); e['t'].add(c['t'].split('::')[-1])
    for f in c['f']:
        m=re.search(r'radius: (?:Size\()?([-\d.e]+)',f['s'])
        if m: e['r'].add(float(m[1]))
        if 'Plane' in f['s'][:40]:
            a=[abs(float(x)) for x in re.search(r'axis: Vec3 \{ x: ([-\d.e]+), y: ([-\d.e]+), z: ([-\d.e]+)',f['s']).groups()]; e['ax'].add('on the axes' if max(a)>1-1e-12 else 'turned')
    e['p'][c['pair']]=(c['kinds'].replace(' ','/'),f'{s[1]} {s[2]} {s[3]}' if s else 'Budget/'+b[1])
print('the bodies refused in sweep::all review_d2_adv_probes, before each test met its cap of 900 CPU s; embedgate/gate-with-smooth-corners 04b48b49c0, default eps')
for b,v in C.items():
    print('\nbody',b,'| radius',*sorted(v['r']),'| planes',*sorted(v['ax']),'|',*sorted(v['t']))
    for p,x in v['p'].items(): print('  ',p.replace('FaceKey',''),*x)
