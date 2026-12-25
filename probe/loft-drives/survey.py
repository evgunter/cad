import subprocess,sys
from concurrent.futures import ThreadPoolExecutor as T

names=[l.split('\t')[1] for l in subprocess.run([b],capture_output=True,text=True).stdout.splitlines()]
done={tuple(l.split('\t')[:2]) for l in open(out)}; f=open(out,'a')
def go(j):
    i,h=j
    if (names[i],h) in done: return
    try:
        r=subprocess.run(['bash','-c',f'ulimit -v 5000000; exec {b} {i} {h}'],capture_output=True,text=True,timeout=200)
        o=r.stdout.strip() or f'{names[i]}\t{h}\tCRASH {r.returncode}\t{r.stderr[-500:]!r}'
    except subprocess.TimeoutExpired: o=f'{names[i]}\t{h}\tTIMEOUT'
    f.write(o+'\n'); f.flush()
with T(2) as p: list(p.map(go,[(i,h) for h in ('1e-3','6e-11') for i in range(len(names))]))
with T(2) as p: list(p.map(go,[(i,h) for h in ('1e-7','5e-2') for i in range(len(names))]))
print('survdone')
