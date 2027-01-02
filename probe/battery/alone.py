"""NEVER MERGE. alone.py DIR TEST CAP LIST [rounds]: one process at a time on the box, chunks of 8 documents by turns on batA and batB.
ms from a case's first marker to its last; files as dbatch.py writes, and DIR/alone.tsv: case, tree, round, kind, ms, ROW seconds, counts."""
import subprocess,sys,os,re,time,threading
B='/home/user/swp-out/'; out=B+sys.argv[1]; test=sys.argv[2]; cap=float(sys.argv[3]); L=[c for c in open(B+'bat/'+sys.argv[4]).read().split('\n') if c]; R=int(sys.argv[5]) if len(sys.argv)>5 else 1
suf=os.environ.get('SUF','').split(',') ; L=[c+s for s in suf for c in L]
os.makedirs(out,exist_ok=True); tsv=open(out+'/alone.tsv','a'); fn=lambda c,t:f'{out}/{c.replace("/","_")}.{t}'
def rec(c,t,r,k,rc,ms,o):
    m=re.search(r'^ROW [^\n]*?\|(c\d+ r\d+ s\d+)\|(?:[^\n]*\|)?([0-9.]+)$',o,re.M)
    if r==0: open(fn(c,t),'w').write(f'END {c} {t} {k} rc={rc} row={k=="ok"} drive={ms/1000:.3f}\n'+o)
    tsv.write(f'{c}\t{t}\t{r}\t{k}\t{ms:.0f}\t{m and m[2]}\t{m and m[1]}\n'); tsv.flush()
def run(t,r,cs):
    while cs:
        p=subprocess.Popen(['bash','-c',f'ulimit -v {os.environ.get("VMX","9000000")}; exec {B}{t}.bin {test} --exact --nocapture'],text=True,errors='replace',cwd=f'/home/user/{t}/crates/editor-core',
            env=dict(os.environ,ZZ_CASE=';'.join(cs),RUST_MIN_STACK='8388608'),stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        st={'c':None,'t':time.time(),'o':'','kill':False}
        def watch():
            while p.poll() is None:
                if st['c'] and time.time()-st['t']>cap: st['kill']=True; p.kill(); return
                time.sleep(.5)
        threading.Thread(target=watch,daemon=True).start(); n=0
        for l in p.stdout:
            now=time.time(); l=re.sub(r'^test \S+ \.\.\. ','',l)
            if l.startswith('== end'): rec(st['c'],t,r,'ok',0,(now-st['t'])*1000,st['o']); st['c']=None; n+=1
            elif l.startswith('== '): st.update(c=l[3:].strip(),t=now,o='')
            elif len(st['o'])<200000: st['o']+=l
        rc=p.wait()
        if n<len(cs): rec(cs[n],t,r,'timeout' if st['kill'] else 'mem' if 'memory allocation' in st['o'] else 'rc',rc,(time.time()-st['t'])*1000,st['o']); n+=1
        cs=cs[n:]
for r in range(R):
    for i in range(0,len(L),8):
        for t in (['batA','batB'] if (i//8+r)%2==0 else ['batB','batA']):
            run(t,r,[c for c in L[i:i+8] if r or not os.path.exists(fn(c,t))])
