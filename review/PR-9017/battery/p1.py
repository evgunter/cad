import json, struct, math, collections, sys
from mpmath import mp, mpf, sqrt
mp.dps=40
f=lambda s: mpf(struct.unpack('>d', bytes.fromhex(s))[0])
U=1.11e-16
for e in ('1e-6','1e-9','1e-12'):
  for st in ('A','R'):
    J=[json.loads(l) for l in open('%s_%s.jsonl'%(st,e))]; Bd=open('%s_%s.bodies'%(st,e)).read().split('\n')
    for w in ('head','base'):
        V=open('%s_%s.%s'%(st,e,w)).read().split('\n')
        worst=collections.defaultdict(lambda:(0,None)); n=0
        for i,j in enumerate(J):
            if not V[i].startswith('OK') or not Bd[i].startswith('AA'): continue
            d,o=j['d'],j['o']
            if not o.get('centre'): continue
            # decided crossings only: both tangency gaps past the band
            if min(o.get('gap_ext',1),o.get('gap_int',1)) < 10*float(e): continue
            t=Bd[i].split(); O1=(f(t[1]),f(t[2])); O2=(f(t[7]),f(t[8])); A1=(f(t[4]),f(t[5])); A2=(f(t[10]),f(t[11])); r=f(t[6])
            R1=sqrt((A1[0]-O1[0])**2+(A1[1]-O1[1])**2); R2=sqrt((A2[0]-O2[0])**2+(A2[1]-O2[1])**2)
            q1=R1-r if d['tin']=='N' else R1+r; q2=R2-r if d['tout']=='N' else R2+r
            sg=V[i].split('|')[1].split(); k=0
            while k<len(sg):
                if sg[k]=='L': k+=1; continue
                c=(f(sg[k+1]),f(sg[k+2])); rad=f(sg[k+3]); k+=4
                if rad==r and math.hypot(float(c[0])-o['centre'][0],float(c[1])-o['centre'][1])<1e-3*float(r):
                    s=max(abs(float(c[0])),abs(float(c[1])),float(R1),float(R2))
                    m=max(abs(sqrt((c[0]-O1[0])**2+(c[1]-O1[1])**2)-q1),abs(sqrt((c[0]-O2[0])**2+(c[1]-O2[1])**2)-q2))/(U*s)
                    rmin=min(float(q1),float(q2))/float(r); dec='rho/r>=1e-2' if rmin>=1e-2 else ('1e-5<=rho/r<1e-2' if rmin>=1e-5 else 'rho/r<1e-5')
                    n+=1
                    if m>worst[dec][0]: worst[dec]=(float(m),i)
        print(e,st,w,'built arc x arc designed fillets:',n,' worst miss of an offset circle (u*s):',{k:('%.3g'%v[0],v[1]) for k,v in sorted(worst.items())})
