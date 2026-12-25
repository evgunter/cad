"""Same nets and rounds on main and on the branch: do the brackets meet, is the new one ever wider."""
import sys; S='.'; seed=int(sys.argv[1]); n=int(sys.argv[2])
src=open(S+'/sweep.py').read().split("cs = [case")[0]; sys.argv=[S+'/sweep.py',str(seed),str(n),'x']; exec(src)
cs=[]
while len(cs)<n:
    c=case(len(cs))
    if c['p']<=9: cs.append(c)
rs=(0,5)
inp="\n".join(line(f"{c['id']}:{r}",(c['p'],c['q']),c['ku'],c['kv'],c['pts'],c['wu'],c['loops'],c['width'],r,r) for c in cs for r in rs)+"\n"
P=[subprocess.Popen([S+'/'+e],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True) for e in('door2_main','door2_new')]
import threading
o=[None,None]
def go(i): o[i]=dict(l.split(" ",1) for l in P[i].communicate(inp)[0].splitlines())
T=[threading.Thread(target=go,args=(i,)) for i in(0,1)]; [t.start() for t in T]; [t.join() for t in T]
st=collections.Counter(); wide=[]
for c in cs:
    for r in rs:
        a,b=(x.get(f"{c['id']}:{r}","err none").split() for x in o)
        if a[0]=='err' or b[0]=='err': st[f'main {a[0]} new {b[0]}']+=1; continue
        (al,ah),(bl,bh)=((unbits(x[1]),unbits(x[2])) for x in(a,b))
        st['both']+=1
        if not(al<=bh and bl<=ah): st['DISJOINT']+=1
        if bh-bl>ah-al: st[f'wider r{r}']+=1; wide.append(((bh-bl)/(ah-al),c['p'],r)); print(f"seed {seed} #{c['id']} r{r} p{c['p']} q{c['q']} sp {c['sp']} size {c['size']} far {c['far']} main [{al:.6e}] w {ah-al:.2e} rem {a[3]} new w {bh-bl:.2e} rem {b[3]} spans {len(set(c['ku']))-1} width {c['width']} loop {c['loops'][0][0]}")
        elif bh-bl<ah-al: st[f'narrower r{r}']+=1
        st['spent more' if int(b[4])>int(a[4]) else 'spent no more']+=1
print(seed,dict(st),'widest ratios',[(round(w,2),p,r) for w,p,r in sorted(wide)[-5:]])
