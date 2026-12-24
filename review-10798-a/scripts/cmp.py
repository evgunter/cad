import sys,collections
def rd(f):
    d={}
    for l in open(f):
        if not l[0].isdigit(): continue
        t=l.split(); i=t.index('ms'); d[int(t[0])]=(t[1],' '.join(t[2:i]),float(t[i+1]))
    return d
C=collections.Counter(); ratios=collections.defaultdict(list); tm=collections.defaultdict(lambda:[0,0]); dear=[]
for h,m in zip(sys.argv[1::2],sys.argv[2::2]):
    H,M=rd(h),rd(m)
    for k in H:
        if k not in M: continue
        c=H[k][0]; tm[c][0]+=M[k][2]; tm[c][1]+=H[k][2]; ratios[c].append(H[k][2]/max(M[k][2],1e-3))
        if H[k][1]!=M[k][1]: C[(c,M[k][1],'->',H[k][1])]+=1
        elif H[k][1].startswith('ok') and H[k][2]>2*M[k][2] and H[k][2]>1: dear.append((h,k,c,M[k][2],H[k][2]))
for k,v in sorted(C.items()): print(v,*k)
for c in tm:
    r=sorted(ratios[c]); print(c,'main %.0f head %.0f ms; ratio p10 %.2f p50 %.2f p90 %.2f max %.2f'%(*tm[c],r[len(r)//10],r[len(r)//2],r[9*len(r)//10],r[-1]))
print('dear',len(dear),dear[:15])
