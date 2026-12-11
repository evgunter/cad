import sys
def load(p):
    rows=[]
    for l in open(p):
        f=l.rstrip('\n').split('\t')
        eps=float(f[0]); label=f[1]; root=float(f[2]); dm=float(f[3]); sg=float(f[4])
        on=int(f[5].split()[1]); v=f[6]; t0=float(f[7]); speed=float(f[8]); d0=float(f[9])
        roots=[float(x) for x in f[10].split(',')] if len(f)>10 and f[10] else []
        if v.startswith('ok'):
            parts=v.split(':'); ts=[float(x.lstrip('P')) for x in parts[2].split(',')] if len(parts)>2 and parts[2] else []
            ans=('ok',ts)
        else: ans=('ref',None)
        rows.append(dict(eps=eps,label=label,root=root,dm=dm,sg=sg,on=on,ans=ans,t0=t0,speed=speed,d0=d0,roots=roots))
    return rows
def judge(r):
    # 'right', 'end' (one extra meeting at an arc end where a root lies just outside), or 'wrong:...'
    k,ts=r['ans']
    if k=='ref': return 'refused'
    eps,sp=r['eps'],r['speed']
    tol=eps/sp
    roots=list(r['roots'])
    used=[False]*len(roots); extra=[]
    for t in ts:
        best=None
        for i,x in enumerate(roots):
            if not used[i] and abs(t-x)<=tol and (best is None or abs(t-x)<abs(t-roots[best])): best=i
        if best is None: extra.append(t)
        else: used[best]=True
    missed=used.count(False)
    if missed==0 and not extra: return 'right'
    if missed==0 and len(extra)==1:
        t=extra[0]; ref=r['t0']-r['sg']*r['dm']/sp
        if abs(t-ref)<=tol or abs(t-r['t0'])<=tol: return 'end'
    return f'wrong:missed{missed}:extra{len(extra)}'
main=load(sys.argv[1]); st=load(sys.argv[2])
from collections import Counter
print('main',Counter(judge(r) for r in main)); print('state',Counter(judge(r) for r in st))
ans=[(m,s) for m,s in zip(main,st) if m['ans'][0]=='ok']
print('main answers',len(ans))
print('state refuses',sum(1 for m,s in ans if s['ans'][0]=='ref'))
for m,s in ans:
    if s['ans'][0]=='ref': print('  REF',m['eps'],m['label'],'dm',m['dm'],'sg',m['sg'],'d0',m['d0'],'main',judge(m),m['ans'][1])
diff=[(m,s) for m,s in ans if s['ans'][0]=='ok' and (len(m['ans'][1])!=len(s['ans'][1]) or any(abs(a-b)>m['eps']/m['speed'] for a,b in zip(m['ans'][1],s['ans'][1])))]
print('answered differently',len(diff))
for m,s in diff: print('  DIFF',m['eps'],m['label'],m['dm'],m['sg'],'main',judge(m),m['ans'][1],'state',judge(s),s['ans'][1])
print('main wrong:')
for m in main:
    j=judge(m)
    if j.startswith('wrong') or j=='end': print(' ',j,m['eps'],m['label'],m['dm'],m['sg'],m['ans'][1],m['roots'],'d0',m['d0'])
ends=[s for s in st if judge(s)=='end']
print('state end meetings',len(ends),'max |d0|',max(abs(s['d0']) for s in ends), 'max dm', max(s['dm'] for s in ends))
for e in sorted(ends,key=lambda s:-abs(s['d0']))[:3]: print('  ',e['eps'],e['label'],e['dm'],e['sg'],e['d0'])
