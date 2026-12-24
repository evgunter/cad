"""size.py BLAME SCALE: for each (cap, test) first hit of a door, how the outcomes differ."""
import sys,os,re,json,subprocess as sp,collections
from concurrent.futures import ThreadPoolExecutor as T
bins=json.load(open('bins.json'));scale=sys.argv[2]
jobs=[];t=None;have={(l.split(' | ')[0],l.split(' | ')[2]) for l in open(sys.argv[3])} if len(sys.argv)>3 else set()
for l in open(sys.argv[1]):
    if l.startswith('    '):
        w=l.split()
        if w[1]!='(refuses/answers)': jobs.append((w[0],t,w[1],w[2],int(w[3])))
    elif ' hits=' in l: t=tuple(l.split()[:2])
num=re.compile(r'^(\s*(?:\w+: )?)(-?[\d.]+(?:e-?\d+)?),$')
def run(t,i,env):
    os.makedirs('tmpd/show',exist_ok=True)
    e=dict(os.environ,CAP_LOG='tmpd/show',CAP_SHOW=i,CAD_FUZZ_SEED='1',RUST_MIN_STACK='8388608',CARGO_MANIFEST_DIR=bins[t[0]][1],**env);e['CAP_LOG']=os.path.abspath('tmpd/show')
    x=sp.run([bins[t[0]][0],'--exact',t[1],'--nocapture'],env=e,cwd=bins[t[0]][1],stdout=sp.DEVNULL,stderr=sp.PIPE,text=True).stderr
    j=x.find('CAP_SHOW'); k=x.find('CAP_SHOW',j+5); x=x[j:k if k>0 else None]; m=x.find("\nthread '"); return x[:m if m>0 else None].rstrip().split('\n')
def one(j):
    c,t,d,i,n=j
    a=run(t,i,{});b=run(t,i,{'CAP_SCALE':scale,'CAP_ONLY':c})
    if len(a)!=len(b): return j,f'STRUCTURE: {len(a)} lines against {len(b)}'
    m=0;o=0;k=0;keys=collections.Counter();ctx=''
    for x,y in zip(a,b):
        s=re.match(r'\s*(\w+)(: |\()',x); 
        if s: ctx=s[1]
        if x==y: continue
        p,q=num.match(x),num.match(y);k+=1
        if p and q: 
            dl=abs(float(p[2])-float(q[2]));m=max(m,dl);keys[ctx]+=1
        else:o+=1;keys['other:'+x.strip()[:50]+'/'+y.strip()[:50]]+=1
    return j,f'{k} of {len(a)} lines, largest {m:.1e}, not numbers {o}; {dict(keys.most_common(5))}'
with T(int(os.environ.get('J','3'))) as ex:
    for (c,t,d,i,n),s in ex.map(one,sorted(j for j in jobs if (j[0],j[1][1]) not in have)): print(c,'|',d,i,'|',t[1],'|',n,'|',s,flush=True)
