import json,sys,re,collections
t=open(sys.argv[1]).read()
i=t.rfind(']')
for cut in range(3):
    try: S=json.loads(t); break
    except Exception:
        j=t.rfind('"], ["'); t=t[:j]+'"]]'
S=[s for s in S if s and not s[0].startswith(('__GI_sched','syscall','futex','__futex'))]
n=len(S); rx=re.compile(sys.argv[2]); c=collections.Counter(); k=int(sys.argv[3]) if len(sys.argv)>3 else 12
tests=collections.Counter()
for s in S:
    idx=[i for i,f in enumerate(s) if rx.search(f)]
    if idx:
        i=idx[-1]
        for f in dict.fromkeys(s[i+1:]): c[f]+=1
        te=[f for f in s if re.match(r'all::\w+::',f)]
        tests[te[-1] if te else '?']+=1
m=sum(tests.values()); print(n,m)
for f,v in tests.most_common(k): print('T',v,f[:120])
for f,v in c.most_common(40): print(v,f[:140])
