# rounds.py <eps[.tag]> <set>... : the area's pad does not read the point, so equal area pads are equal rounds
D=__import__('os').environ['D']
import sys,collections
e=sys.argv[1]; C=collections.Counter(); w=[]; ex=[]; mx=0; bod=set(); lost=[]; eqw=[]; tail=[]
for f in sys.argv[2:]:
    def rd(s):
        d={}
        for l in open(f'{D}/{f}.pad.{s}p.{e}.out'):
            n,r=l.rstrip('\n').split(' ',1); d[n]={int(p.split(':',2)[0]):p.split(':',2)[2].split(',') for p in r[3:].split()} if r.startswith('OK') else r
        return d
    H,B=rd('h'),rd('b')
    for n in H.keys()|B.keys():
        h0,b0=H.get(n),B.get(n)
        if not isinstance(h0,dict) or not isinstance(b0,dict): C['unbuilt both' if isinstance(h0,str) and isinstance(b0,str) else 'ONE SIDE ONLY']+=1; continue
        for k in h0.keys()&b0.keys():
            h,b=h0[k],b0[k]
            if len(h)<5 or len(b)<5: C['err head %s main %s'%(h[0][:12],b[0][:12])]+=1; continue
            C['volumes']+=1; hv,bv,ha,ba=float(h[1]),float(b[1]),float(h[3]),float(b[3]); r=hv/bv if bv else (1 if hv==0 else 9e9)
            if b[4]=='met' and h[4]!='met': lost.append((n,k,b[4],h[4]))
            if b[4]!='met' and h[4]=='met': C['gains its resolution']+=1
            if b[4]!='met' and h[4]!='met': C['neither meets']+=1
            C['equal area pad' if abs(ha-ba)<=1e-6*ba else 'area pad wider' if ha>ba else 'area pad narrower']+=1
            if abs(ha-ba)<=1e-6*ba and r>1.0001: eqw.append((n,k,r,b[1],h[1]))
            if r<.5: C['below half']+=1
            if r>1.05: C['wider than 1.05']+=1; w.append((r,n,k,b[1],h[1],b[3],h[3])); bod.add(n)
print(e,dict(C)); print('  lost',lost[:4],len(lost),'| wider here at an equal area pad:',len(eqw),sorted(eqw,key=lambda x:-x[2])[:3]); w.sort(reverse=True); print('  widest',w[:2],'bodies',sorted(bod),'| of the wider, area pad not wider:',sum(float(x[6])<=float(x[5])*1.000001 for x in w))
