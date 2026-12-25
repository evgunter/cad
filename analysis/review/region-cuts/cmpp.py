"""cmpp.py <shapes> <base out|-> <head out> : does each volume bracket hold the exact one, and how do the pads compare"""
import sys; from orac import exact,mpf
S={l.split(';')[0]:l for l in open(sys.argv[1]) if l.strip()}
def rd(f):
    d={}
    for l in open(f):
        n,rest=l.rstrip('\n').split(' ',1)
        d[n]=rest if not rest.startswith('OK') else {int(k):(c,v) for k,c,v in (p.split(':',2) for p in rest[3:].split())}
    return d
H=rd(sys.argv[3]); B=rd(sys.argv[2]) if sys.argv[2]!='-' else {}
ST={}; tot=out=cut=0; wr=[]; tb=0; rat=[]; bad=[]; sc=0; margin=[]
for n,l in S.items():
    h=H.get(n); b=B.get(n)
    if h is None: continue
    if isinstance(h,str):
        if not isinstance(b,str) and b is not None: bad.append((n,'head',h[:90]))
        else: sc+=1
        continue
    E=exact(l)
    for k,(c,v) in h.items():
        if v.startswith('ERR'):
            bv=b[k][1] if isinstance(b,dict) and k in b else '-'
            if not bv.startswith('ERR'): bad.append((n,k,v[:80],'base',bv[:40]))
            continue
        q=[float(x) for x in v.split(',')[:4]]; tot+=1; e=abs(mpf(q[0])-E); used=int(c.split('/')[0]); cut+=used>0
        w=v.split(',')[4]; bw=b[k][1].split(',')[4] if isinstance(b,dict) and k in b and not b[k][1].startswith('ERR') else '-'; ST[bw,w]=ST.get((bw,w),0)+1
        if bw=='met' and w!='met': bad.append((n,k,'NO LONGER MET'))
        ulp=2.3e-16*abs(q[0])*8; margin.append(float(e/(q[1]+ulp)))
        if e>q[1]+ulp:
            bb=''
            if isinstance(b,dict) and k in b and not b[k][1].startswith('ERR'): p=[float(x) for x in b[k][1].split(',')[:4]]; bb=f'base err {float(abs(mpf(p[0])-E)):.2e} pad {p[1]:.2e}'
            out+=1; wr.append((n,k,c,f'err {float(e):.3e} pad {q[1]:.3e} V {q[0]:.6g}',bb))
        if isinstance(b,dict) and k in b and not b[k][1].startswith('ERR'):
            p=[float(x) for x in b[k][1].split(',')[:4]]; rat.append(((q[1]+1e-15)/(p[1]+1e-15),n,k,c,p[1],q[1]))
            if abs(p[2]-q[2])>p[3]+q[3]+1e-12*q[2]: bad.append((n,k,'AREA APART',p[2:],q[2:]))
            if q[3]>p[3]*1.05: bad.append((n,k,'AREA PAD WIDER',p[3],q[3])) if len(bad)<12 else None
print('bodies not built',sc,'| volumes',tot,'with carries',cut,'| outside the pad',out,'| worst error/pad %.3f'%max(margin or [0]))
print('stops main,head:',ST)
if rat: rat.sort(); m=len(rat); print('pad head/main: min %.3g median %.3g max %.3g'%(rat[0][0],rat[m//2][0],rat[-1][0]),'wider than 1.05x:',sum(x[0]>1.05 for x in rat)); print(' widest ratios',rat[-3:])
for w in wr[:8]: print('OUT',w)
for w in bad[:10]: print('BAD',w)
