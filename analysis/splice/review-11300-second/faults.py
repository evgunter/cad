import sys,re,collections
exec(open('./newt3.py').read().split("m,_=")[0])
m,_=load(sys.argv[1]);h,p=load(sys.argv[2])
F='JoinDesync|ClassificationInvariant|CarryRefused|ResultInvalid|StaleContact|PANIC|Invariant|Desync'
c=collections.Counter();ex={}
name=lambda s: None if s is None else (re.search(F,s) or re.match(r'refused (\w+)',s) or re.match(r'\w+',s))[0]
for k,b in h.items():
    if re.search(F,b):
        t=(name(m.get(k)),name(b)); c[t]+=1; ex.setdefault(t,[]).append((k,b[:260],(m.get(k) or '-')[:150]))
for t,n in sorted(c.items(),key=str): print(n,t, ex[t][0][0] if t[0]==t[1] else ex[t][:3], p[ex[t][0][0][0]] if t[0]!=t[1] else '')
