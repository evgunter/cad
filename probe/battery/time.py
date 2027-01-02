"""NEVER MERGE. time.py MAIN OTHER ROUNDS: each document alone, by turns, processor seconds of the whole process, its leaves and seconds a leaf."""
import subprocess,os,re,resource,sys
O='/home/user/swp-out/'; T=sys.argv[1:3]; R=int(sys.argv[3])
base=dict(os.environ,RUST_MIN_STACK='8388608',CAD_TOLERANCE_EPS='1e-9',ZZ_LEAVES='1',ZZ_DEPTH='0',ZZ_SET='every')
C=[c for c in open(O+'bat/time.txt').read().split('\n') if c]; f=open(O+'bat/time.out','a')
for r in range(R):
    for c in C:
        for t in (T if r%2==0 else T[::-1]):
            u0=resource.getrusage(resource.RUSAGE_CHILDREN).ru_utime
            try: o=subprocess.run([O+t+'.bin','zz_sweep::zz_case','--exact','--nocapture'],env=dict(base,ZZ_CASE=c),cwd=f'/home/user/{t}/crates/editor-core',capture_output=True,text=True,errors='replace',timeout=600).stdout
            except subprocess.TimeoutExpired: o='|timeout|'
            u=resource.getrusage(resource.RUSAGE_CHILDREN).ru_utime-u0; m=re.search(r'\|c(\d+) r(\d+) s(\d+)\|',o); n=m and sum(map(int,m.groups()))
            d=re.search(r'^ROW .*\|([0-9.]+)$',o,re.M); f.write(f'{c}|{t}|{r}|{u:.2f}|{m and m[0].strip("|")}|{d and d[1]}|{float(d[1])/n if d and n else ""}\n'); f.flush()
f.write('TIMEDONE\n')
