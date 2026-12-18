import sys,collections
src=open('oracle.py').read().replace('\nmain()\n','\n'); ns={}; exec(src,ns); judge=ns['judge']; K=10
t=collections.Counter()
for l in open(sys.argv[1]):
    r=l.rstrip('\n').split('\t')
    if r[0] not in('ray','door'): continue
    j=judge(r); eps=j['eps']; v=j['verdict']; depth=j['depth']; out=abs(depth)>K*eps; w=False
    if r[0]=='ray':
        w=(v.startswith('two') and depth<-eps) or (v=='miss' and depth>eps) or (v=='tangent' and out)
    else:
        if v.startswith('meet') and out:
            n=int(v[4]); lo,hi=j['t0'],j['t1']
            if j['roots'] is None: must=may=0
            else:
                must=sum(1 for x in j['roots'] if lo+K*eps*1e3<x<hi-K*eps*1e3); may=sum(1 for x in j['roots'] if lo-K*eps*1e3<=x<=hi+K*eps*1e3)
            w=(depth<0 and n>0) or (depth>0 and (n<must or n>may)) or (depth>0 and 'Touch' in v)
    if w: t[(r[0],r[1],'D='+r[6],'r='+r[4])]+=1; t[(r[0],r[1],'D='+r[6])]+=1; t[(r[0],'place='+r[3])]+=1
for k in sorted(t,key=str):
    if len(k)<4: print(k,t[k])
print('by radius', {k[3]:sum(v for kk,v in t.items() if len(kk)==4 and kk[3]==k[3]) for k in t if len(k)==4})
