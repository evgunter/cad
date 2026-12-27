import sys,collections
def load(f): return {p[0]:p for p in (l.rstrip('\n').split('|') for l in open(f,errors='replace')) if len(p)==5}
H=load(sys.argv[1]); 
try: B=load(sys.argv[2])
except Exception: B={}
n=int(sys.argv[3])
t=collections.Counter();c=collections.Counter();ex=collections.defaultdict(list)
for k,h in H.items():
    b=B.get(k); was='?' if b is None else ('same' if b[1]==h[1] else b[1][:2])
    t[(was,h[1][:2],'open' if h[2] else 'clean')]+=1
    ks=tuple(sorted({x.split('<')[0] for x in h[3].split(';') if x}))
    if ks: kk=(was,h[1][:2],'open' if h[2] else 'clean',ks); c[kk]+=1; ex[kk].append('|'.join(h)[:460])
print(len(H),len(B)); print(*sorted(t.items()),sep='\n')
for k in sorted(c,key=str):
    print('**',k,c[k]); [print('     ',e) for e in ex[k][:n]]
if len(sys.argv)>4 and sys.argv[4]=='lost':
    for k,h in H.items():
        b=B.get(k)
        if b and b[1][:2]=='OK' and (h[1]!=b[1] or (h[2] and not b[2])): print('LOST','|'.join(b)[:300],'\n     ','|'.join(h)[:300])
