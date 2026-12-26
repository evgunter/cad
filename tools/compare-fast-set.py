import re,sys
a=re.compile(r'\x1b\[[0-9;]*m'); r=re.compile(r'PASS\s*\[\s*([\d.]+)s\]\s*\(\s*(\d+)/(\d+)\)\s+(\S+)\s+(\S+)')
def L(f):
    # one dict per full pass: a new pass begins at a nextest "Starting" line
    P=[]
    for l in open(f,errors='replace'):
        l=a.sub('',l)
        if re.search(r'\bStarting \d+ tests',l): P.append({})
        m=r.search(l)
        if m and P: P[-1][m[4]+' '+m[5]]=float(m[1])
    return [p for p in P if len(p)>1000]
A,B=L(sys.argv[1]),L(sys.argv[2])
print([len(p) for p in A],[len(p) for p in B])
for i,(x,y) in enumerate(zip(A,B)):
    c=set(x)&set(y); print('PASS',i,'common',len(c),round(sum(x[k] for k in c),1),round(sum(y[k] for k in c),1))
    for k in sorted(c,key=lambda k:x[k]-y[k])[:10]: print(f'  {x[k]:.3f} -> {y[k]:.3f}  {k}')
