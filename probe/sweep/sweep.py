#!/usr/bin/env python3
"""sweep.py DIR WORKERS CAP_S VMEM_KB case|a-b ...   one process a case and tree; each result is a file, written as it lands.
With RETRY=<dir>, only the jobs whose result in <dir> is not ok."""
import subprocess,sys,os,time,resource
from concurrent.futures import ThreadPoolExecutor
B='/home/user/swp-out/'; out=B+sys.argv[1]; W=int(sys.argv[2]); cap=sys.argv[3]; vm=sys.argv[4]
os.makedirs(out,exist_ok=True); cases=[]
for a in sys.argv[5:]:
    if a.replace('-','').isdigit() and '-' in a:
        x,y=map(int,a.split('-')); cases+=[str(i) for i in range(x,y+1)]
    else: cases.append(a)
fn=lambda d,c,t:f'{d}/{c.replace("/","_")}.{t}'
def job(j):
    c,t=j; f=fn(out,c,t)
    if os.path.exists(f): return
    R=os.environ.get('RETRY')
    if R and open(fn(B+R,c,t)).readline().split()[3]=='ok': return
    b=open(f'{B}bin.{t}').read().strip(); s=time.time()
    p=subprocess.Popen(['bash','-c',f'ulimit -v {vm}; exec timeout -k 10 {cap} {b} zz_sweep::zz_case --exact --nocapture'],
        cwd=f'/home/user/swp-{t}/crates/editor-core',env=dict(os.environ,ZZ_CASE=c,RUST_MIN_STACK='8388608'),
        stdout=open(f+'.raw','wb'),stderr=subprocess.STDOUT)
    _,st,ru=os.wait4(p.pid,0); rc=os.waitstatus_to_exitcode(st); d=time.time()-s
    o=open(f+'.raw',errors='replace').read()
    if len(o)>400000: o=o[:200000]+'\n...CUT...\n'+o[-200000:]
    row='\nROW ' in '\n'+o
    k='ok' if rc==0 and row else 'timeout' if rc in(124,137) else 'mem' if 'memory allocation' in o else 'rc'
    h=f'END {c} {t} {k} rc={rc} row={row} wall={d:.1f} rss={ru.ru_maxrss//1024}M\n'
    open(f+'.tmp','w').write(h+o); os.rename(f+'.tmp',f); os.remove(f+'.raw'); open(out+'/log','a').write(h)
with ThreadPoolExecutor(W) as ex: list(ex.map(job,[(c,t) for c in cases for t in os.environ.get('TREES','main,del').split(',')]))
open(out+'/done','w').write('done\n')
