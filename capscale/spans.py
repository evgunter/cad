"""spans.py A B EPS: each carrier_image hit between runs A (old) and B (new): control points old, new."""
import sys,re,os,json,capcmp,subprocess as sp
A,_,_=capcmp.load(sys.argv[1]);B,_,_=capcmp.load(sys.argv[2]);bins=json.load(open('bins.json'))
def run(t,i,env):
    e=dict(os.environ,CAP_LOG=os.path.abspath('tmpd/show'),CAP_SHOW=i,CAD_FUZZ_SEED='1',RUST_MIN_STACK='8388608',CARGO_MANIFEST_DIR=bins[t[0]][1],**env)
    if len(sys.argv)>3: e['CAD_TOLERANCE_EPS']=sys.argv[3]
    x=sp.run([bins[t[0]][0],'--exact',t[1],'--nocapture'],env=e,cwd=bins[t[0]][1],stdout=sp.DEVNULL,stderr=sp.PIPE,text=True).stderr
    j=x.find('CAP_SHOW');k=x.find('CAP_SHOW',j+5);return x[j:k if k>0 else None]
def sz(x): 
    m=re.search(r'multiplicities: \[([^\]]*)\]',x);
    if not m: return x[:150]
    d=int(re.search(r'degree: (\d+)',x)[1]);v=[int(q) for q in m[1].replace('\n',' ').split(',') if q.strip()]
    return f'{len(v)-1} spans, {sum(q==d for q in v[1:-1])} breaks'
os.makedirs('tmpd/show',exist_ok=True);done=set()
for (t,d,i),a in A.items():
    b=B.get((t,d,i))
    if d!='carrier_image' or not b or i in done: continue
    if a[0][2:]!=b[0][2:]:
        done.add(i);print(a[0][2],b[0][2],t[1],i,'|',sz(run(t,i,{'CAP_OLD_IMAGE':'1'})),'->',sz(run(t,i,{})),flush=True)
