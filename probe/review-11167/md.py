import sys,collections,re
def rd(f): return {tuple(p[:2]):p[2] for p in (l.rstrip('\n').split(' ',2) for l in open(f)) if len(p)==3}
A=rd('i.none')
for m in sys.argv[1:]:
    B=rd('i.'+m); c=collections.Counter()
    for k,a in A.items():
        b=B.get(k,'missing')
        if a!=b:
            f=lambda x: x[:105] if x[:3]=='ERR' else 'BODY'
            c[f(a)+' -> '+f(b)+(' '+a.split()[-1]+'->'+b.split()[-1]+(' SAMEGEOM' if a.split()[1]==b.split()[1] else ' OTHERGEOM') if b[:4]=='BODY' and a[:4]=='BODY' else '')]+=1
    print('==',m); [print(n,k) for k,n in c.most_common(12)]
