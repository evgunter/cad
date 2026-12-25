import sys,os,json,subprocess,concurrent.futures as cf
which,mod,out=sys.argv[1:4]; flt=sys.argv[4] if len(sys.argv)>4 else ''
env=dict(os.environ,STAGE=f'/home/user/stage2-{which}',PYTHONDONTWRITEBYTECODE='1')
code='import sys,json;sys.path.insert(0,".");M=__import__(sys.argv[1]);print("@@"+json.dumps(M.scenes[sys.argv[2]]()))'
names=subprocess.run([sys.executable,'-c',f'import sys;sys.path.insert(0,".");print("\\n".join(__import__("{mod}").scenes))'],env=env,capture_output=True,text=True)
if names.returncode: print(names.stderr[-800:]); sys.exit(1)
def go(n):
    try: p=subprocess.run([sys.executable,'-c',code,mod,n],env=env,capture_output=True,text=True,timeout=int(os.environ.get('TO','200')))
    except subprocess.TimeoutExpired: return n,{'ERR':'TIMEOUT'}
    o=[l for l in p.stdout.splitlines() if l.startswith('@@')]
    return n,json.loads(o[0][2:]) if o else {'ERR':'CRASH '+p.stderr[-400:]}
res={}
with cf.ThreadPoolExecutor(int(os.environ.get('J','2'))) as ex:
    for n,r in ex.map(go,[n for n in names.stdout.split() if flt in n]): res[n]=r; json.dump(res,open(out,'w'),indent=1)
print(len(res),'done')
