import json,sys,re,collections
t=open(sys.argv[1]).read()
try: S=json.loads(t)
except Exception:
    j=t.rfind('"], ["'); S=json.loads(t[:j]+'"]]')
S=[s for s in S if s and not s[0].startswith(('__GI_sched','syscall','futex','__futex'))]
rx=re.compile(sys.argv[2]); ex=re.compile(sys.argv[4]) if len(sys.argv)>4 else None
c=collections.Counter(); m=0
for s in S:
    idx=[i for i,f in enumerate(s) if rx.search(f)]
    if not idx or (ex and ex.search(' '.join(s))): continue
    m+=1
    for f in dict.fromkeys(s[:idx[-1]]): c[re.sub(r'::<.*$','',f) if not f.startswith('<') else f]+=1
print(len(S),m)
for f,v in c.most_common(int(sys.argv[3])): print(v,f[:150])
