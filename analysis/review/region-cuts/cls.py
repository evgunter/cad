# cls.py <set> <eps>[.iv]: volumes outside their pad, by side; verdict words; wider pads and what they were asked
import sys; from orac import exact,mpf; import collections
f,e=sys.argv[1:3]; D=__import__('os').environ['D']+'/'
def rd(w):
    d={}
    for l in open(f'{D}{f}.pad.{w}p.{e}.out'):
        n,r=l.rstrip('\n').split(' ',1); d[n]={int(p.split(':',2)[0]):p.split(':',2)[1:] for p in r[3:].split()} if r.startswith('OK') else r
    return d
H,B=rd('h'),rd('b'); C=collections.Counter(); W=collections.Counter(); S=[]; only=collections.Counter(); mx=0; X=collections.Counter(); zero=0; big=[]
for l in open(f'{D}{f}.pad.txt'):
    n=l.split(';')[0]
    if n not in H or n not in B or isinstance(H[n],str) or isinstance(B[n],str): C['not built']+=1; X[str(H.get(n))[:70]]+=isinstance(H.get(n),str); continue
    E=exact(l)
    for k in H[n].keys()&B[n].keys():
        h,b=H[n][k][1],B[n][k][1]
        if h.startswith('ERR') or b.startswith('ERR'): C['err '+('h' if h.startswith('ERR') else '')+('b' if b.startswith('ERR') else '')]+=1; continue
        h,b=h.split(','),b.split(','); W[b[4],h[4]]+=1
        o=[abs(mpf(float(x[0]))-E)>float(x[1]) for x in(h,b)]; C[('outside' if o[0] else 'inside')+' here, '+('outside' if o[1] else 'inside')+' on main']+=1
        if o[0] and not o[1]: only[n]+=1; S.append((n,k,'%.2e'%float(abs(mpf(float(h[0]))-E)),h[1],b[1]))
        if float(h[1])>1.05*float(b[1]): big.append((float(h[1])/float(b[1]),n,k,b[1],h[1],'area',b[3],h[3],h[2]))
        mx+=int(H[n][k][0].split('/')[0])>0
print(f,e,dict(C),'cut or carried',mx,'\n  stops main,head',dict(W)); print('  outside here only',dict(only),S[:3]); big.sort(reverse=True); print('  wider',len(big),'of bodies',len({b[1] for b in big}),big[:2])
