"""python3 report.py OUT : how every reading stands to the truth."""
import sys,collections
from compare import *
rows=[]
for f in faces(sys.argv[1]):
    along=f['id'].split(':')[2]=='1' if ':' in f['id'] else True
    c=check(f,along); rows.append((f,c))
print(len(rows),'faces')
errs=collections.Counter()
for f,c in rows:
    for r in('f64','clo','qua'):
        if isinstance(c[r],str): errs[(r,'asked' if r=='qua' or f['R'][0 if r=='f64' else 1]==0 else 'not its lane',c[r][:110])]+=1
for k,v in sorted(errs.items()): print('refused',v,k)
nofs=[f['id'] for f,c in rows if isinstance(c['qua'],str) and (f['R'][1] or isinstance(c['clo'],str))]
print('measured by neither:',len(nofs),nofs[:12])
for r in('clo','qua'):
    for i,n in((0,'area'),(1,'flux')):
        got=[(c[r][i],f['id'],c) for f,c in rows if not isinstance(c[r],str)]
        if not got: continue
        miss=sorted(((g[0],g[3],g[4],g[1],id) for g,id,_ in got if g[0]>0),reverse=True)
        print(r,n,'read',len(got),'missed',len(miss),'by more than 1 ulp',sum(m[0]>1 for m in miss),'widest',max(g[2] for g,_,_ in got),'largest off/half',max(g[1] for g,_,_ in got))
        for m in miss[:12]:
            if m[0]>0.3: print('   MISS %.3g ulps, %.3e of width %.3e, off/half %.3f %s'%m)
for i,n in((0,'area'),(1,'flux')):
    got=sorted(((c['f64'][i][0],c['f64'][i][1],f['id']) for f,c in rows if not isinstance(c['f64'],str) and f['R'][0]==0),reverse=True)
    if got: print('f64',n,len(got),'worst',got[:6])
print('stood off at most',max(float(f['T'][8]) for f,_ in rows))
