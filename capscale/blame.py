"""blame.py BASE RUN SCALE: for each test with a hit, scale each cap alone; name the caps that alone move a hit door."""
import sys,os,subprocess as sp,json,tempfile,shutil,collections as c
from concurrent.futures import ThreadPoolExecutor as T
from capcmp import load
S='/tmp/claude-0/s/919140844830/scratchpad'
base,run,scale=sys.argv[1:4]
A,_,_=load(base);B,_,_=load(run)
SKIP={'shell_cavity_embedded::valid_bodies_shell_at_both_certifying_scalars','lane1_r2_probes::the_certified_doors_form_at_the_symbolic_tier_and_answer_the_base_bits'}|set(open(os.environ['DONE']).read().split() if 'DONE' in os.environ else [])
hits=c.defaultdict(list)
for k,a in A.items():
    b=B.get(k)
    if k[0][1] in SKIP or k[1].startswith('M_'): continue
    if b and a[0][2]==b[0][2]=='A' and {x[3] for x in a}!={x[3] for x in b}: hits[k[0]].append((a[0][0],k[1],k[2]))
bins=json.load(open(S+'/bins.json'))
import re,glob
ALL=sorted({m for f in glob.glob('/home/user/cad-switch/crates/**/*.rs',recursive=True) for m in re.findall(r'Cap::new\(\s*"([^"]+)"',open(f).read())})
def go(t,env,d):
    os.makedirs(d,exist_ok=True)
    e=dict(os.environ,CAP_LOG=d,CAD_FUZZ_SEED='1',RUST_MIN_STACK='8388608',NEXTEST_BINARY_ID=t[0],**env)
    e['CARGO_MANIFEST_DIR']=bins[t[0]][1]
    try: r=sp.run([bins[t[0]][0],'--exact',t[1],'--nocapture'],env=e,cwd=bins[t[0]][1],stdout=sp.DEVNULL,stderr=sp.DEVNULL,timeout=float(os.environ.get('TO','300')))
    except sp.TimeoutExpired: pass
    o=load(d);shutil.rmtree(d);return o
def caps(run_caps,): return run_caps
def one(t):
    root=tempfile.mkdtemp(dir=S+'/tmpd')
    b,cb,_=go(t,{},root+'/b')
    # candidate caps: whatever the test spends any of
    names=[]
    for n,(cap,s,_) in cb.items():
        num,den=map(int,(scale+'/1').split('/')[:2])
        if num*1.0/den<1 and s*2<cap: continue
        if num/den>1 and s<cap: continue
        names.append(n)
    out=[]
    def ask(group):
        r,_,_=go(t,{'CAP_SCALE':scale,'CAP_ONLY':','.join(group)},root+'/r')
        m=[(b[k][0][0],k[1],k[2]) for k in b if k in r and b[k][0][2]==r[k][0][2]=='A' and {x[3] for x in b[k]}!={x[3] for x in r[k]}]
        l=[k for k in b if k in r and b[k][0][2]!=r[k][0][2]]
        if not m and not l: return
        if len(group)>1:
            h=len(group)//2; ask(group[:h]); ask(group[h:]); return
        n=group[0]
        if m: m.sort(); out.append((n,m[0][1],m[0][2],len(m),'doors',sorted({x[1] for x in m})))
        if l: out.append((n,'(refuses/answers)',l[0][1],len(l)))
    ask(names+[n for n in ALL if n not in cb])
    shutil.rmtree(root,ignore_errors=True)
    return t,names,out
os.makedirs(S+'/tmpd',exist_ok=True)
with T(int(os.environ.get("J","4"))) as ex:
    for t,names,out in ex.map(one,sorted(hits)):
        print(f'{t[0]} {t[1]} hits={len(hits[t])} first={sorted(hits[t])[0][1:]} tried={len(names)}')
        for o in out: print('   ',*o)
        sys.stdout.flush()
