import sys,collections,re
S='/tmp/claude-0/s/455872748832/scratchpad/'
def L(f):
    d={}
    for l in open(f):
        p=l.rstrip('\n').split(' | ')
        if len(p)==3: d[(int(p[0].split()[0]),p[1])]=(p[0],p[2])
    return d
a,n=L(S+sys.argv[1]),L(S+sys.argv[2])
k=lambda x:'ERR' if x.startswith('ERR') else x.split()[0]
v=lambda x:float(re.search(r' v([-0-9.]+)',x).group(1))
s=lambda x:re.search(r'BODY n(\d+)',x).group(1)
c=collections.Counter(); lost=[]; mv=[]; tail=[]; names=collections.Counter()
for q in n:
    if q not in a: continue
    x,y=a[q][1],n[q][1]; c[(k(x),k(y))]+=1
    if k(x)!='ERR' and k(x)!=k(y): lost.append((n[q][0],q[1],x,y))
    if k(x)==k(y)=='BODY':
        d=abs(v(x)-v(y))
        if d>0 or s(x)!=s(y): mv.append((d,s(x)!=s(y),n[q][0],q[1]))
        strip=lambda t:re.sub(r' v[-0-9.]+| want [-0-9.]+','',t)
        if strip(x)!=strip(y): tail.append((n[q][0],q[1],x,y))
    if k(x)==k(y)=='ERR' and x!=y: names[(x,y)]+=1
print('runs',len([q for q in n if q in a]),'docs',len({q[0] for q in n}),dict(c)); print('lost',lost[:8]); print('moved',len(mv),'largest',max(mv,default=None),'solids differ',sum(m[1] for m in mv)); print('ending differs',tail[:6]); print('refusal words moved',names.most_common(8))
print('flags',sorted({q[0] for q in n if 'BAD' in n[q][1]}),'panics',sum('PANIC' in n[q][1] for q in n))
