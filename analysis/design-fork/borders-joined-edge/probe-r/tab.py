# Tables per shape and reader from probe logs. usage: tab.py [-v] logs...
import re,sys,collections
v='-v' in sys.argv; fs=[a for a in sys.argv[1:] if a!='-v']
runs=[]
for f in fs:
    cur=None
    for l in open(f,errors='replace'):
        i=l.find('ORD ')
        if i>=0:
            _,n,o=l[i:].split(); cur=[n,o,[],'?',0]; runs.append(cur); continue
        if cur is None: continue
        if l.startswith('RR '): cur[2].append(l.strip())
        elif l.startswith('RERUN'): cur[4]+=int(l.split()[1])
        elif l.startswith('END'): cur[3]=l[4:].strip()[:260]; 
def name(s,o):
    o=o.split(',')
    s=re.sub(r'(#\d+(?:\+#\d+)*)',lambda m:'+'.join(sorted(o[int(x[1:])] for x in m[1].split('+'))),s)
    # resort sets after relabelling
    def st(m): return '{'+', '.join(sorted(re.findall(r'"[^"]*"',m[1])))+'}'
    return ' | '.join(sorted(re.sub(r'\{([^}]*)\}',st,s).strip('<>').split(' | ')))
by=collections.OrderedDict()
for r in runs: by.setdefault(r[0],[]).append(r)
def norm(s,o):
    if s.startswith('REFUSES'): return 'REFUSES '+re.sub(r'(FaceKey|EdgeKey|VertexKey|HalfEdgeKey)\([^)]*\)','K',s)[8:150]
    return name(s,o)
for n,rs in by.items():
    ends=collections.Counter(re.sub(r'\d+v\d+','K',r[3])[:200] for r in rs)
    print(f'== {n}: {len(rs)} orders; rerun pairs {sorted(set(r[4] for r in rs))}; ends {dict(ends)}')
    for k in ('obs','rep','raw'):
        t=collections.OrderedDict()
        for r in rs:
            parts=[]
            for l in r[2]:
                m=re.match(r'RR obs=(.*) rep=(.*) raw=(.*)$',l)
                parts.append(norm(m[{'obs':1,'rep':2,'raw':3}[k]],r[1]))
            t.setdefault(tuple(sorted(parts)) or ('NOT REACHED',),[]).append(r[1])
        print(f'  {k}: {len(t)} tables',[len(x) for x in t.values()], 'refusing orders',sum(len(o) for p,o in t.items() if any('REFUSES' in q for q in p)))
        if v:
            for p,o in t.items():
                print('    --',len(o),'e.g.',o[0])
                for q in p: print('       ',q)
