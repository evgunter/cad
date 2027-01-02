import sys,struct,collections
from mpmath import mpf
h=lambda s: struct.unpack('>d',bytes.fromhex(s))[0]
ST={}
f=sys.argv[1]; role={};kind={}
for l in open(f+'.txt'):
    p=l.split()
    if p[0]=='case': c=p[1];open('/dev/null');ST[c]=p[3];k=0;ed=[e for q in p[4:] for e in q.split(',')];own=p[3]=='2'
    if p[0]=='s':
        v=[h(x) for x in p[1:]]; nz=[i for i,x in enumerate(v) if x]
        if k<9 and len(nz)==1:
            i=nz[0]; per=16 if own else 13
            r=['Cx','Cy','Cz','kx','ky','kz','xx','xy','xz','a','c'][i] if i<11 else 'e'+ed[(i-11)//per]+['o','o','o','n','n','n','u','u','u','r1','r2','t0','t1','v','v','v'][(i-11)%per]
        else: r='joint%d'%k
        role[c,k]=r; k+=1
T={}
for l in open(f+'.truth'):
    p=l.split(); T.setdefault(p[0],[mpf(x) for x in p[4:]])
cnt=collections.Counter();tot=collections.Counter();ex={}
for l in open(f+'.rates'):
    p=l.split(); c,k=p[0],int(p[1])
    if p[2]!='ok':continue
    if ST[c]=='0': p[9:11]=[p[9],p[10]]
    v=[h(x) for x in p[3:]];t=T[c];S=(len(t)-2)//2
    for j,(tr) in ((1,t[2+k]),(2,t[2+S+k]))[:1 if ST[c]=='0' else 2]:
        lo,hi=v[2*j+2],v[2*j+3]; r=role[c,k]+' st'+ST[c]+(' A' if j==1 else ' F'); tot[r]+=1
        d=max(lo-tr,tr-hi)
        if d>1e-19*max(1,abs(tr)): cnt[r]+=1; ex.setdefault(r,[]).append((float(d),c,k,float(tr),lo,hi))
for r in sorted(tot):
    if cnt[r]: print(r,cnt[r],'/',tot[r],max(ex[r]))
