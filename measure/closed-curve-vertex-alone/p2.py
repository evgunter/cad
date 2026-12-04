import re,sys,collections
# one row per tied vertex: (test, vertex, tie edges)
ties=collections.OrderedDict()
for path in sys.argv[1:]:
  for l in open(path):
    if not l.startswith('TMPP2'): continue
    test=l.rsplit(' test=',1)[1].strip() if ' test=' in l else path
    v=re.search(r'v=(\S+)',l).group(1)
    edges=re.search(r'edges=(\[[^\]]*\])',l).group(1)
    fx,fy=re.search(r'faces=(\S+)/(\S+)',l).groups()
    ix,iy=re.search(r'impx=(\w+) impy=(\w+)',l).groups()
    t=ties.setdefault((test,v,edges),{'reach':{},'near':set()})
    if l.startswith('TMPP2 kept'):
        t['near'].add((ix=='true') and (iy=='true'))
    else:
        r=t['reach'].setdefault(tuple(sorted([(fx,ix),(fy,iy)])),{'cert':set(),'sides':set()})
        r['cert'].add(re.search(r'certified=(\w+)',l).group(1)=='true')
        r['sides'].add(re.search(r'sides=(\w+)',l).group(1))
c=collections.Counter(); rows=[]
for (test,v,e),t in ties.items():
    if not t['reach']:
        c['not reached by tied_apart']+=1
        rows.append(f"{test} {v} tie={e} not-reached (near pairs both-carrier: {sorted(t['near'])})")
        continue
    for f,r in t['reach'].items():
        imp='both' if all(i=='true' for _,i in f) else ('one' if any(i=='true' for _,i in f) else 'none')
        cert='yes' if True in r['cert'] else 'no'
        sides='/'.join(sorted(r['sides']))
        c[f'reached carrier={imp} certifies={cert} sides={sides}']+=1
        rows.append(f"{test} {v} {f[0][0]}/{f[1][0]} tie={e} carrier={imp} certifies={cert} sides={sides}")
print('tied vertices (test, vertex, tie):',len(ties))
for k,n in sorted(c.items()): print(f'  {n:5d} {k}')
print('--')
print('\n'.join(sorted(rows)))
