import sys, statistics as st
from collections import defaultdict
mode=sys.argv[1]; paths=sys.argv[2:]
g=defaultdict(list)
for path in paths:
  for l in open(path):
    f=l.rstrip('\n').split('\t')
    if f[0]!='TIMING': continue
    d={'test':f[1],'via':f[2]}
    for kv in f[4:]:
        k,_,v=kv.partition('='); d[k]=v
    full=float(d['full'].split('x')[0]); bet=float(d['between'].split('x')[0])
    parts=[p.split(':') for p in d['emb'].split(',')] if ':' in d['emb'] else []
    if mode=='touch':
        if int(d['insolid_findings'])==0: continue
        cr=[float(p[2].split('x')[0]) for p in parts if p[1] in('Crosses','Refused')]
        if not cr: continue
        emb=max(cr); verdict=[p[1] for p in parts if p[1]!='Embedded'][0]
    else:
        if d['errs']!='0' or not parts or any(p[1]!='Embedded' for p in parts): continue
        emb=sum(float(p[2].split('x')[0]) for p in parts); verdict='Embedded'
    faces=int(d['plane'])+int(d['curved'])
    key=(d['test'].split('::')[-1][:58], 'curved' if int(d['curved']) else 'plane', faces)
    g[key].append((full,full-bet,emb,verdict))
rows=[]
for k,v in g.items():
    full=st.median(x[0] for x in v); ins=st.median(x[1] for x in v); emb=st.median(x[2] for x in v)
    rows.append((k,len(v),full,ins,emb,v[0][3]))
rows.sort(key=lambda r:(r[0][1],r[4]))
print("| body (test, last segment) | kind | faces | n | census total ms | in-solid ms (share) | embedded ms | emb/in-solid |")
print("|---|---|---|---|---|---|---|---|")
for k,n,full,ins,emb,vd in rows:
    share = ins/full*100 if full>0 else 0
    ratio = emb/ins if ins>1e-6 else float('inf')
    print(f"| {k[0]} | {k[1]} | {k[2]} | {n} | {full*1e3:.2f} | {ins*1e3:.2f} ({share:.0f}%) | {emb*1e3:.1f} {vd} | {ratio:.0f}x |")
