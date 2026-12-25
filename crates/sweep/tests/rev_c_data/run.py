"""run.py scenes.tsv bin [bin2..] : run & judge. env passes through"""
import subprocess,sys,os,re,collections
from oracle import want
from multiprocessing import Pool
N=os.path.dirname(os.path.abspath(__file__))
def go(b,f):
    env=dict(os.environ,REV_SCENES=os.path.abspath(f),REV_THREADS=os.environ.get('REV_THREADS','3'),RUST_BACKTRACE='0')
    p=subprocess.run(['timeout',os.environ.get('REV_LIMIT','900'),N+'/bin/'+b,'--exact','scenes','--nocapture'],env=env,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
    d={}
    for l in p.stdout.splitlines():
        i=l.find('@@')
        if i>=0:
            q=l[i+2:].split('\t'); d[q[0]]=(q[1],int(q[2]) if len(q)>2 else -1)
    return d
def judge(r,w):
    if r is None: return 'NORUN'
    r=r[0]
    if r.startswith('OK'):
        m=re.match(r'OK n=(\d+) sh=\[(.*?)\] v=(\S+)',r); n=int(m[1]); sh=sorted(int(x) for x in m[2].split(',') if x); v=float(m[3])
        bad=re.findall(r'BAD\w+',r)
        if v!=v: return 'NOVOL'
        if abs(v-w[2])>1e-4: return 'WRONGVOL'
        if n!=w[0]: return 'WRONGCOUNT'+('' if w[3] else '-nm')
        if sh!=w[1]: return 'WRONGSHELL'+('' if w[3] else '-nm')
        return 'RIGHT'+(' '+bad[0] if bad else '')
    if r.startswith('PANIC'): return 'PANIC'
    return re.split(r'[|{ (]',r[4:])[0]
def topop(e): return e[1:e.index(' ')]
if __name__=='__main__':
    f=sys.argv[1]; bins=sys.argv[2:]
    S=[l.rstrip('\n').split('\t') for l in open(f)]
    with Pool(3) as p: W=p.map(want,[e for _,e in S],chunksize=8)
    R=[go(b,f) for b in bins]; T=collections.Counter()
    out=open(f+'.out','w')
    for (n,e),w in zip(S,W):
        j=[judge(r.get(n),w) for r in R]; T[(topop(e),*j)]+=1
        print(n,e,w,*j,*[r.get(n) for r in R],sep='\t',file=out)
        h=j[0]
        if h.startswith(('WRONG','PANIC','NORUN','NOVOL')) or (len(j)>1 and j[1].startswith('RIGHT') and not h.startswith('RIGHT')): print(*(['**']+j),e,w,R[0].get(n) and R[0][n][0][:160],sep=' | ')
    for k,c in sorted(T.items()): print(c,*k)
