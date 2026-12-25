import glob,re,collections
S='/tmp/claude-0/s/377668757204/scratchpad/out/'
def load(t):
    d={}
    for f in glob.glob(S+f'chain-{t}-*.txt'):
        for l in open(f):
            m=re.match(r'C (\d+)\.(\d) (.*?)\| (.*)',l)
            if m: d[int(m[1]),int(m[2])]=(m[3],m[4])
    return d
a,b=load('rule'),load('main')
def k(s):
    if s.startswith('REFUSED'): return 'REFUSED '+s.split()[1]
    if s.startswith('INVALID'): return 'INVALID '+(re.search(r'\[(\w+)',s) or [0,s[:60]])[1]
    return s.split(' ')[0]+(' census-bad' if 'census Err' in s else '')
c=collections.Counter((q[1],k(a[q][1]),k(b[q][1])) for q in a.keys()&b.keys())
for x,n in sorted(c.items(),key=lambda t:(t[0][0],-t[1])): print(n,x)
for q in sorted(a):
    if a[q][1][:2] in('OK','WR','CE','BU') or 'census Err' in a[q][1] or (q in b and k(b[q][1])[:2]=='OK'): print(q,re.sub(r'st=\[.*?\] deg','deg',a[q][0]),a[q][1][:200],'|| main',b.get(q,('','-'))[1][:90])
