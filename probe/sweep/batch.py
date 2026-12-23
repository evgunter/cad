#!/usr/bin/env python3
"""batch.py DIR WORKERS CAP_S N name ...   N cases a process; the unfinished ones of a stopped process start a new one,
except the case it stopped in, which is recorded (timeout or mem) if it had CAP_S to itself."""
import re,subprocess,sys,os,time,threading,queue
B='/home/user/swp-out/'; out=B+sys.argv[1]; W=int(sys.argv[2]); cap=float(sys.argv[3]); N=int(sys.argv[4]); cases=sys.argv[5:]
os.makedirs(out,exist_ok=True); vm=os.environ.get('VM','4600000'); lock=threading.Lock()
fn=lambda c,t:f'{out}/{c.replace("/","_")}.{t}'
q=queue.Queue()
for t in os.environ.get('TREES','main,del').split(','):
    todo=[c for c in cases if not os.path.exists(fn(c,t))]
    for i in range(0,len(todo),N): q.put((t,todo[i:i+N]))
def rec(c,t,k,rc,d,o):
    h=f'END {c} {t} {k} rc={rc} row={k=="ok"} drive={d:.1f}\n'
    open(fn(c,t)+'.tmp','w').write(h+o); os.rename(fn(c,t)+'.tmp',fn(c,t))
    with lock: open(out+'/log','a').write(h)
def run():
    while True:
        try: t,cs=q.get_nowait()
        except queue.Empty: return
        b=open(f'{B}bin.{t}').read().strip()
        p=subprocess.Popen(['bash','-c',f'ulimit -v {vm}; exec {b} zz_sweep::zz_case --exact --nocapture'],text=True,errors='replace',
            cwd=f'/home/user/swp-{t}/crates/editor-core',env=dict(os.environ,ZZ_CASE=';'.join(cs),RUST_MIN_STACK='8388608'),stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        st={'cur':None,'t':time.time(),'o':'','kill':False}
        def watch():
            while p.poll() is None:
                if st['cur'] and time.time()-st['t']>cap: st['kill']=True; p.kill(); return
                time.sleep(1)
        threading.Thread(target=watch,daemon=True).start()
        done=0
        for l in p.stdout:
            l=re.sub(r'^test zz_sweep::zz_case \.\.\. ','',l)
            if l.startswith('== end'): rec(st['cur'],t,'ok',0,time.time()-st['t'],st['o']); st['cur']=None; done+=1
            elif l.startswith('== '): st.update(cur=l[3:].strip(),t=time.time(),o='')
            elif len(st['o'])<200000: st['o']+=l
        rc=p.wait()
        if done<len(cs):
            k='timeout' if st['kill'] else 'mem' if 'memory allocation' in st['o'] else 'rc'
            rec(cs[done],t,k,rc,time.time()-st['t'],st['o'])
            if cs[done+1:]: q.put((t,cs[done+1:]))
T=[threading.Thread(target=run) for _ in range(W)]; [x.start() for x in T]; [x.join() for x in T]
open(out+'/done','w').write('done\n')
