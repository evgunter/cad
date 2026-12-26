import sys,re,math
from collections import defaultdict
def load(fs):
    P,R,O={}, {}, {}
    for f in fs:
        g=re.sub(r'.*/|-(head|main|h2)-.*','',f)
        for l in open(f):
            c=l.rstrip('\n').split('\t')
            if len(c)>1: c[1]=g+':'+c[1]
            if c[0]=='P': P[c[1]]=(c[2],c[3])
            elif c[0]=='R': R[c[1]]=tuple(map(float,c[2:]))
            elif c[0]=='O': O[(c[1],c[2])]=c[3:]
            elif c[0]=='X': P[c[1]]=P.get(c[1],('?','?'))+('operand',)
    return P,R,O
n=len(sys.argv[1:])//2
H=load(sys.argv[1:1+n]); M=load(sys.argv[1+n:])
stat=defaultdict(int); th=tm=0
def vols(o): 
    out=[]
    for f in o[6:9]:
        v,p,s,t=f.rsplit(',',3); out.append((float(v),float(p),s,float(t)))
    return out
short=lambda s: re.sub(r'[\d.e+-]{6,}','#',s)[:150]
for k in sorted(M[2],key=lambda k:(k[0],k[1])):
    if k not in H[2]: stat['missing in head']+=1; continue
    h,m=H[2][k],M[2][k]; th+=float(h[1]); tm+=float(m[1])
    tag=f"{m[0]}->{h[0]}"; stat[tag]+=1
    who=H[0][k[0]]
    if m[0]!=h[0]: print('CHANGE',k,who,tag,'M:',m[2:3] if m[0]!='OK' else m[2:6],'H:',h[2:3] if h[0]!='OK' else h[2:6])
    if m[0]=='OK'==h[0]:
        if m[2:5]!=h[2:5]: print('TOPO',k,who,m[2:5],h[2:5])
        if float(h[1])>1.5*float(m[1]) and float(h[1])>1: print('SLOW',k,who,m[1],h[1],'spans',m[5],h[5])
        for i,(a,b) in enumerate(zip(vols(m),vols(h))):
            stat[f'res{i} {a[2]}->{b[2]}']+=1
            if a[2]=='met' and b[2]!='met': print('UNMET',k,who,i,a,b)
            if abs(a[0]-b[0])>a[1]+b[1]: print('DISJOINT',k,who,i,'%.3e'%(a[0]-b[0]),a[1],b[1])
            if b[3]>2*a[3]+.3: print('READSLOW',k,who,i,a[3],b[3]); 
for name,B in (('head',H),('main',M)):
    worst=[]
    for (s,op),o in B[2].items():
        if o[0]!='OK' or s not in B[1]: continue
        c,e,va,vb=B[1][s]; want={'union':va+vb-c,'inter':c,'aminb':va-c,'bmina':vb-c}[op]
        for i,v in enumerate(vols(o)):
            if not math.isnan(v[0]): worst.append((max(0,abs(v[0]-want)-v[1]),abs(v[0]-want),v[1],e,s,op,i,B[0][s]))
    worst.sort(key=lambda w: w[0],reverse=True)
    print(name,'ref readings',len(worst)); 
    for w in [w for w in worst if w[0]>1e-12][:12]: print('  excess %.2e off %.2e pad %.2e referr %.0e'%w[:4],w[4:])
print(dict(stat)); print('op time head %.1f main %.1f'%(th,tm))
