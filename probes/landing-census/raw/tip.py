# tip.py <run log> <refusal log> <out.tsv> [eps]: a row a test of a nextest run: test, head, eps, verdict, seconds, refusal, refused_inside
import re,sys,collections
log,ref,out=sys.argv[1:4]; eps=sys.argv[4] if len(sys.argv)>4 else 'default'; H='be8ea023f5'
R=collections.defaultdict(list)
try:
    for l in open(ref,errors='replace'):
        a=l.rstrip('\n').split('\t')
        f=a[4]; w=re.search(r'arm: (\w+)',f); s=re.search(r'shared: (\w+)',f); b=re.search(r'stop: (\w+)',f)
        n=(w[1]+' at '+s[1]) if w and s else 'Budget/'+b[1] if b else re.sub(r'\W*refusal: ','',re.match(r'\w+',f)[0]+(' '+re.search(r'refusal: (\w+)',f)[1] if 'refusal: ' in f else ''))
        R[a[0]].append(n+' '+'/'.join(re.sub(r'.*=','',k) for k in a[3].split()))
except FileNotFoundError: pass
V={}
for l in open(log,errors='replace'):
    l=re.sub(r'\x1b\[[0-9;]*m','',l); m=re.match(r'\s*(PASS|FAIL|TIMEOUT|SIG\w+|ABORT|LEAK\S*|TRY \d+ \w+) \[\s*([\d.]+)s\](?: \(\s*\d+/\d+\))? (\S+) (\S+)',l)
    if m: V.setdefault(m[3]+' '+m[4],(m[1],float(m[2])))
with open(out,'w') as o:
    o.write('test\thead\teps\tverdict\tseconds\trefusal\trefused_inside\n')
    for t in sorted(V):
        v,s=V[t]; r=collections.Counter(R.get(t,[])); r='; '.join(f'{k} x{n}' for k,n in r.most_common(6))
        d={'PASS':'pass','LEAK':'pass','FAIL':'red','TIMEOUT':'no-verdict'}.get(v,'killed: '+v)
        o.write('\t'.join([t,H,eps,d,f'{s:.1f}',r if d!='pass' else '',r if d=='pass' else ''])+'\n')
C=collections.Counter(V[t][0] for t in V); print(len(V),dict(C),'passing with a refusal',sum(V[t][0]=='PASS' and t in R for t in V))
