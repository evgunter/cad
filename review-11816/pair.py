import sys,collections
def rd(fs):
    r={}
    for f in fs:
        for l in open(f):
            l=l.split()
            if l[0] in('READ','RUN'): r[l[0],int(l[1])]=l
    return r
w,v=rd(sys.argv[1].split(',')),rd(sys.argv[2].split(','))
S=collections.defaultdict(list)
for k in sorted(w):
    if k[0]!='RUN' or k not in v: continue
    a,b=w[k],v[k]
    if a[3]=='ERR' or b[3]=='ERR':
        if (a[3]=='ERR')!=(b[3]=='ERR'): print('one errs',a[:6],b[:6])
        else: S[a[2],'err'].append((1,1,1,1))
        continue
    wa,wb=float(a[4])-float(a[3]),float(b[4])-float(b[3])
    apart=float(a[3])>float(b[4]) or float(b[3])>float(a[4])
    if apart: print('APART',a,b)
    if a[5:7]!=b[5:7] : print('AREA',k,a[5:7],b[5:7])
    S[a[2],''].append((wa/wb,float(a[-1])/float(b[-1]),k[1],a[7],b[7],wa,wb,a[-1],b[-1]))
for g in sorted(S,key=lambda g:int(g[0])):
    s=S[g]
    if g[1]: print(g,len(s));continue
    q=sorted(x[0] for x in s);t=sorted(x[1] for x in s)
    print('kind',g[0],len(s),'width ratio %.2e %.2e %.2e'%(q[0],q[len(q)//2],q[-1]),'time %.2f %.2f %.2f'%(t[0],t[len(t)//2],t[-1]),'wider than main',[(x[2],round(x[0],2),x[3],x[4],'%.1e'%x[5]) for x in s if x[0]>1.0001][:6], 'slower',[(x[2],round(x[1],1),x[-2],x[-1]) for x in s if x[1]>1.3][:5])
