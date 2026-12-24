# run.py head|base scenes.py [filter]  -- parallel, one process a scene
import sys,os,subprocess,json,concurrent.futures as cf
which,mod=sys.argv[1:3]; flt=sys.argv[3] if len(sys.argv)>3 else ''
env=dict(os.environ,STAGE=f'/home/user/stage2-{which}')
code='import sys,json,time;sys.path.insert(0,".");M=__import__(sys.argv[1]);t=time.time();r=M.scenes[sys.argv[2]]();r["t"]=round(time.time()-t,1);print("@@"+json.dumps(r))'
names=subprocess.run([sys.executable,'-c',f'import sys;sys.path.insert(0,".");M=__import__("{mod}");print("\\n".join(M.scenes))'],env=env,capture_output=True,text=True)
if names.returncode: print(names.stderr); sys.exit(1)
def go(n):
    try: p=subprocess.run([sys.executable,'-c',code,mod,n],env=env,capture_output=True,text=True,timeout=int(os.environ.get('TO','100')))
    except subprocess.TimeoutExpired: return n,'TIMEOUT'
    o=[l for l in p.stdout.splitlines() if l.startswith('@@')]
    return n,(o[0][2:] if o else 'CRASH '+(p.stderr.strip().splitlines() or ['?'])[-1][:300])
with cf.ThreadPoolExecutor(int(os.environ.get('J','2'))) as ex:
    for n,r in ex.map(go,[n for n in names.stdout.split() if flt in n]): print(n,r,flush=True)
