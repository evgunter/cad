import sys,re
from collections import Counter
def load(p):
    d={}
    for l in open(p):
        f=l.rstrip('\n').split('\t')
        if len(f)>=3 and f[2] in 'BERPWU' and f[2]: d[(f[0],f[1])]=(f[2], f[3] if len(f)>3 else '')
    return d
def vol(s):
    m=re.search(r'vol (\S+)',s); return float(m.group(1)) if m else None
b=load(sys.argv[1]); h=load(sys.argv[2])
c=Counter(); shown=0; worst=0.0
for k,bv in b.items():
    if k not in h: continue
    hv=h[k]
    c[(bv[0],hv[0])]+=1
    if bv[0]=='B' and hv[0]=='B':
        x,y=vol(bv[1]),vol(hv[1])
        if x is not None and y is not None:
            d=abs(x-y)/max(abs(x),1e-30); worst=max(worst,d)
            if d>1e-9 and shown<10: shown+=1; print('VOL', k, x, y)
        if bv[1]!=hv[1]: c['detail differs']+=1
    elif bv[0]!=hv[0] and (bv[0]!='R') and shown<25:
        shown+=1; print('CHANGED', k, bv[0], '->', hv[0], hv[1][:120])
print('base->head', dict(c)); print('worst rel volume difference among built', worst, 'common', sum(v for k,v in c.items() if isinstance(k,tuple)))
if len(sys.argv)>3:
    cc=Counter()
    for k,bv in b.items():
        if k in h and bv[0]=='R' and h[k][0]!='R':
            m=re.search(r' k(\S+) ',k[0]); cc[m.group(1) if m else k[0].split()[0]]+=1
    print('refused->decided by k', dict(cc))
    cc=Counter()
    for k,bv in b.items():
        if k in h and bv[0]=='R' and h[k][0]=='R':
            a=re.sub(r'[0-9.e+-]{5,}','#',bv[1][:70]); z=re.sub(r'[0-9.e+-]{5,}','#',h[k][1][:70])
            if a!=z: cc[(a,z)]+=1
    for k,v in cc.most_common(8): print(v,k)
