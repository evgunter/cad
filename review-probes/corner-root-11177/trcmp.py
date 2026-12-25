import glob,re,collections,sys
S='/tmp/claude-0/s/377668757204/scratchpad/out/'
P,L=sys.argv[1],sys.argv[2]
def load(t):
    d={}
    for f in glob.glob(S+f'{P}-{t}-*.txt'):
        for l in open(f):
            m=re.match(L+r' ([\d.]+) (.*?)\| (.*)',l)
            if m: d[m[1]]=(m[2],m[3])
    return d
def k(s):
    if s.startswith('REFUSED'):
        s=re.sub(r'^REFUSED(\(n.*?\)->\(.*?\)\))?','REFUSED',s); return ' '.join(s.split()[:2])
    if s.startswith('INVALID'): return 'INVALID '+(re.search(r'\[(\w+)',s) or [0,s[:60]])[1]
    return s.split(' ')[0]+(' census-bad' if 'census Err' in s else '')
a,b=load(sys.argv[3]),load(sys.argv[4])
part=(lambda q:q.split('.')[1]) if P=='tr' else (lambda q:'')
ks=a.keys()&b.keys(); print(len(a),len(b),len(ks))
for x,n in sorted(collections.Counter((part(q),k(a[q][1]),k(b[q][1])) for q in ks if 'NOPOSE' not in a[q][1]).items(),key=lambda t:(t[0][0],-t[1])): print(n,x)
for q in sorted(ks):
    x,y=k(a[q][1]),k(b[q][1])
    if x!=y and (y[:2]=='OK' or x[:2] in('WR','CE','IN')) or x[:2] in ('WR','CE') : print(q,re.sub(r'st=\[.*?\] deg','deg',a[q][0]),a[q][1][:170],'|| other',b[q][1][:80])
