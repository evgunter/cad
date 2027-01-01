import re,glob,statistics as st,collections,sys
A=re.compile(r'\x1b\[[0-9;]*m')
R=re.compile(r'(PASS|FAIL|TIMEOUT|LEAK|SLOW)? *\[\s*([\d.]+)s\] \(\s*\d+/\d+\) (\S+) (.*)')
def load(fs):
    t={}
    for f in fs:
        for l in open(f,errors='replace'):
            m=R.search(A.sub('',l))
            if m and m[1]!='SLOW': t.setdefault(m[3]+' '+m[4].strip(),[]).append(float(m[2]))
    return t
J={l.split('\t')[0]:l.strip().split('\t') for l in open('jobs.txt')}
def eps(n): 
    m=re.search(r'eps (\S+?)\)',n); return m[1] if m else 'default'
N={}
for e in ('default','least','1E-06'):
    a=load(glob.glob(f'/root/work/ci/ni/1231-*eps{e}shard*.log')); b=load(glob.glob(f'/root/work/ci/ni/0101-*eps{e}shard*.log'))
    N[e]={k:(a.get(k,[None])[0],b.get(k,[None])[0]) for k in a.keys()|b.keys()}
tot=collections.defaultdict(lambda:[0,0,0,[]])
for f in sorted(glob.glob('l/*.log')):
    i=f[2:-4]; n=J[i][3] if i in J else i; e={'1e-6':'1E-06'}.get(eps(n),eps(n))
    if e not in N: continue
    t=load([f]); r=[];o=w=0
    for k,v in t.items():
        p=N[e].get(k)
        if not p or None in p: continue
        m=(p[0]+p[1])/2
        if m>=1 or v[0]>=1: r.append(v[0]/m if m else 99); o+=v[0]; w+=m
        g=tot[(e,k.split()[0])]
        if m>=1 or v[0]>=1: g[0]+=v[0];g[1]+=m;g[2]+=1;g[3].append(v[0]/max(m,1e-3))
    if r: print(f'{i} {n[:44]:44} tests {len(t):6} cmp {len(r):4} sum opt0/1 {o/60:7.1f} opt2 {w/60:7.1f} ratio {o/w:5.2f} median {st.median(r):5.2f}')
for k,g in sorted(tot.items()): print(k,g[2],f'{g[0]/60:.0f} {g[1]/60:.0f} ratio {g[0]/g[1]:.2f} median {st.median(g[3]):.2f}')
