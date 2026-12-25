# hq.py <stage> <out.json> <mod>... : runs modules on one build, resumable
import sys,json,os,time,concurrent.futures as cf,pathlib
import all as A
stage,out=sys.argv[1:3]; got=json.load(open(out)) if os.path.exists(out) else {}
end=time.time()+float(os.environ.get('SEC','100')); work=[]
for m in sys.argv[3:]:
    p=A.python(stage,A.LIST,m); 
    if p.returncode: print(p.stderr[-600:]); continue
    work+=[(m,n) for n in p.stdout.split() if f'{m} {n}' not in got and os.environ.get('F','') in n]
def go(w):
    if time.time()>end: return w,None
    return w,A.scene(stage,*w,int(os.environ.get('TO','300')))
with cf.ThreadPoolExecutor(int(os.environ.get('J','3'))) as ex:
    for w,r in ex.map(go,work):
        if r is not None: got[' '.join(w)]=r
json.dump(got,open(out,'w')); print(len(got),'done; left',sum(' '.join(w) not in got for w in work))
