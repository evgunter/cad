"""NEVER MERGE. off.py LIST OUT [workers]: each wide case of bat/LIST boxed off its nominal, each side, one leaf, on BASE (sideA.bin) and NEW (side.bin).
Boxes of 1e-4 from 1e-6, and from the largest of 1e-2, 3e-3, 1e-3, 3e-4, 1e-4 at which BASE certifies that side. OUT.tsv: case, side, offset, tree, c|r|err, first lines."""
import subprocess,sys,os,re,threading,queue
O='/home/user/swp-out/'; L=[c for c in open(O+'bat/'+sys.argv[1]).read().split('\n') if c]; out=O+sys.argv[2]; W=int(sys.argv[3]) if len(sys.argv)>3 else 3
lock=threading.Lock(); done=set()
if os.path.exists(out+'.done'): done=set(open(out+'.done').read().split('\n'))
def run(t,c,off):
    b,tree=(O+'sideA.bin','batA') if t=='BASE' else (O+'side.bin','batB')
    try: s=subprocess.run(['bash','-c',f'ulimit -v 4600000; exec {b} zz_member::zz_side --exact --nocapture'],env=dict(os.environ,ZZ_SET='wide',ZZ_W=os.environ.get('ZZ_W','1e-4'),ZZ_N='1',ZZ_LO=repr(off),ZZ_HI=repr(off+1e-4),ZZ_CASE=c,RUST_MIN_STACK='8388608',CAD_TOLERANCE_EPS='1e-9'),
        cwd=f'/home/user/{tree}/crates/editor-core',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',timeout=300).stdout
    except subprocess.TimeoutExpired as e: s=(e.stdout or b'').decode(errors='replace') if isinstance(e.stdout,bytes) else (e.stdout or ''); s+='\nTIMEOUT'
    s=re.sub(r'RecipeNodeId\(MintId \{ ordinal: (\d+), digest: \d+ \}\)',r'N\1',s); r={}
    for side in ('below','above'):
        m=re.search(r'SIDE '+re.escape(c)+r'\|'+side+r'\|[^\n]*\|(c\d+) r\d+ s\d+\|[^\n]*\|([0-9.]+)\n((?:  [^\n]*\n)*)',s)
        r[side]=(m and ('cert' if m[1]=='c1' else 'ref'),' / '.join(x.strip() for x in m[3].split('\n') if x.startswith(('  OPEN','  ERR'))) if m else s[-400:].replace('\n',' '),m and m[2])
    with lock:
        for side,(k,w,sec) in r.items(): open(out+'.tsv','a').write(f'{c}\t{side}\t{off}\t{t}\t{k}\t{sec}\t{w[:3000]}\n')
    return r
def lost(c,side,off,a,b):
    if a[0]=='cert' and b[0]!='cert':
        with lock: open(out+'.lost','a').write(f'{c}\t{side}\t{off}\t{b[0]}\t{b[1][:1500]}\n')
    if b[0]=='cert' and a[0]!='cert':
        with lock: open(out+'.gained','a').write(f'{c}\t{side}\t{off}\t{a[0]}\t{a[1][:600]}\n')
def one(c):
    a,b=run('BASE',c,1e-6),run('NEW',c,1e-6)
    for s in a: lost(c,s,1e-6,a[s],b[s])
    left={'below','above'}
    for off in (1e-2,3e-3,1e-3,3e-4,1e-4):
        a=run('BASE',c,off); hit={s for s in left if a[s][0]=='cert'}
        if hit:
            b=run('NEW',c,off)
            for s in hit: lost(c,s,off,a[s],b[s])
            left-=hit
        if not left: break
    with lock: open(out+'.done','a').write(c+'\n')
q=queue.Queue(); [q.put(c) for c in L if c not in done]
def work():
    while True:
        try: c=q.get_nowait()
        except queue.Empty: return
        try: one(c)
        except Exception as e: open(out+'.exc','a').write(f'{c} {e!r}\n')
T=[threading.Thread(target=work) for _ in range(W)]; [t.start() for t in T]; [t.join() for t in T]; open(out+'.done','a').write('END\n')
