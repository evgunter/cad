# nine.py <out> <stack or -> <bin id>=<path>...: the tests the nightly ran in each binary, one process a test, cpu seconds here against the nightly's seconds
import sys,os,glob,subprocess,time,resource,concurrent.futures as cf
exec(open('/root/work/arch/cmp.py').read().split("J={")[0])
n=load(glob.glob('/root/work/ci/ni/0101-*epsdefaultshard*.log'))
T='/root/work/lanes/nbm'; out=open(sys.argv[1],'w'); st_=sys.argv[2]
env={k:v for k,v in os.environ.items() if k!='RUST_MIN_STACK'}
if st_!='-': env['RUST_MIN_STACK']=st_
def one(a):
    b,t,cwd,e=a
    p=subprocess.Popen([b,'--exact',t],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=cwd,env=e)
    w=time.time(); o=p.stdout.read(); _,s,r=os.wait4(p.pid,0); p.returncode=s
    return t,s,r.ru_utime+r.ru_stime,time.time()-w,o
for a in sys.argv[3:]:
    i,b=a.split('='); cwd=f"{T}/crates/{i.split('::')[0]}"; e={**env,'CARGO_MANIFEST_DIR':cwd}
    ts=[k.split(' ',1)[1] for k in n if k.split(' ',1)[0]==i]
    with cf.ThreadPoolExecutor(int(os.environ.get('P','3'))) as x: R=list(x.map(one,[(b,t,cwd,e) for t in ts]))
    cpu=sum(r[2] for r in R); ni=sum(n[i+' '+r[0]][0] for r in R); bad=[r for r in R if r[1]]
    m=max(R,key=lambda r:r[2])
    print(f'{i}: {len(R)} tests, {len(bad)} red, cpu {cpu:.0f}s wall {sum(r[3] for r in R):.0f}s here, nightly {ni:.0f}s; slowest {m[2]:.1f}s {m[0]} (nightly {n[i+" "+m[0]][0]:.1f})',flush=True)
    for r in bad: print('   RED',r[0],r[1],r[4].decode(errors='replace')[-300:].replace('\n',' | '))
    for r in R: out.write(f'{i} {r[0]} {r[1]} {r[2]:.3f} {r[3]:.3f} {n[i+" "+r[0]][0]}\n')
