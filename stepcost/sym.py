"""symbolise stacks: sym.py <binary> <dir or .stk>... -> <dir>/stacks.txt lines: n \t op \t outer \t inner \t f1<f2<... (innermost first, inlined frames too)"""
import sys,glob,subprocess,re,os,pickle
b=sys.argv[1]; cache={}
cf='/home/user/symcache-'+os.path.basename(b)+'.pkl'
if os.path.exists(cf): cache=pickle.load(open(cf,'rb'))
fs=[x for a in sys.argv[2:] for x in glob.glob(a+'/*.stk')]
need=set()
for f in fs:
    for l in open(f): need.update(l.rstrip('\n').split('\t')[4].split())
need=[a for a in need if a not in cache]
print(len(need),'addresses',file=sys.stderr)
def clean(s):
    s=re.sub(r'::h[0-9a-f]{16}$','',s)
    while True:
        t=re.sub(r'<[^<>]*>','',s)
        if t==s: break
        s=t
    return s.replace('::{closure#','{').replace('{{closure}}','{}')
for i in range(0,len(need),4000):
    c=need[i:i+4000]
    o=subprocess.run(['llvm-addr2line','-a','-i','-f','-C','-s','-e',b],input='\n'.join('0x'+a for a in c),capture_output=True,text=True).stdout.split('\n')
    cur=None
    j=0
    while j<len(o):
        if re.match(r'0x[0-9a-f]+$',o[j]): cur=format(int(o[j],16),'x'); cache[cur]=[]; j+=1; continue
        if j+1<len(o): cache[cur].append((clean(o[j]),o[j+1].split(' ')[0])); j+=2
        else: break
pickle.dump(cache,open(cf,'wb'))
from collections import Counter
out=Counter()
for f in fs:
    for l in open(f):
        n,op,ou,inn,ad=l.rstrip('\n').split('\t')
        s=[]
        for a in ad.split(): s+= [f'{x[0]}@{x[1]}' for x in cache.get(a,[])]
        out[(op,ou,inn,'<'.join(s))]+=int(n)
d=sys.argv[2] if os.path.isdir(sys.argv[2]) else os.path.dirname(sys.argv[2])
with open(d+'/stacks.txt','w') as g:
    for k,n in out.most_common(): g.write(f'{n}\t'+'\t'.join(k)+'\n')
print(sum(out.values()),'samples',len(out),'stacks',file=sys.stderr)
