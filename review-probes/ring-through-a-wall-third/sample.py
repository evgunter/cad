import subprocess,sys,os,json,random,math,concurrent.futures as cf
mods='s1 s2 s3 s4 s5 s6 s7 s8 s10 n2 n3 n4 n5 n7 n8'.split()
def run(w,m,n):
    e=dict(os.environ,STAGE=f'/home/user/stage2-{w}',PYTHONDONTWRITEBYTECODE='1')
    try: p=subprocess.run([sys.executable,'names.py',m,n],env=e,capture_output=True,text=True,timeout=150)
    except subprocess.TimeoutExpired: return None
    o=[l for l in p.stdout.splitlines() if l.startswith('@@')]
    return json.loads(o[0][2:]).get('cells') if o else None
allv=[]
for m in mods:
    e=dict(os.environ,STAGE='/home/user/stage2-head')
    p=subprocess.run([sys.executable,'-c',f'import sys;sys.path.insert(0,".");print("\\n".join(__import__("{m}").scenes))'],env=e,capture_output=True,text=True)
    allv+=[(m,n) for n in p.stdout.split()]
random.Random(20261225).shuffle(allv)
pick=allv[:int(sys.argv[1])]
def one(s):
    h,b=run('head',*s),run('base',*s)
    if not h or not b: return s,None
    out=[]
    for k,nm,pl in h:
        near=[(k2,n2,p2) for k2,n2,p2 in b if k2==k and math.dist(pl,p2)<(1e-3 if k=='V' else 6e-3)]
        if near and nm not in [x[1] for x in near] and len(near)==1: out.append((k,pl,near[0][1],nm))
    return s,out
res=[]
with cf.ThreadPoolExecutor(4) as ex:
    for s,o in ex.map(one,pick):
        res.append((s,o)); json.dump(res,open(sys.argv[2],'w'))
print('done',len(res))
