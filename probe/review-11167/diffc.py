import sys,collections
c=collections.Counter(); shown=collections.Counter()
for f in sys.argv[1:]:
    A,B=[{(p[0],p[1]):p[2] for p in (l.rstrip('\n').split(' ',2) for l in open(h+f)) if len(p)==3} for h in('56.','67.')]
    for k in A.keys()|B.keys():
        a,b=A.get(k),B.get(k)
        if a is None or b is None: c['only in '+('67' if a is None else '56')]+=1; continue
        s=lambda x:'ERR' if x[:3]=='ERR' else 'PANIC' if x[:5]=='PANIC' else 'built'
        k2='same' if a==b else s(a)+'->'+s(b)
        c[k2]+=1
        if a!=b:
            r=(k2,a[:110] if a[:3]=='ERR' else 'B', b[:110] if b[:3]=='ERR' else 'B')
            shown[r]+=1
            if shown[r]<4 : print(f,*k,'\n   ',a[:200],'\n   ',b[:200])
print(c); [print(n,*r) for r,n in shown.most_common()]
