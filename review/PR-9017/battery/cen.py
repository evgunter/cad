import sys, json, struct
from mpmath import mp, mpf, sqrt, atan2
mp.dps=50
sys.path.insert(0,'.')
import gen
st,e,i=sys.argv[1],sys.argv[2],int(sys.argv[3])
f=lambda s: mpf(struct.unpack('>d', bytes.fromhex(s))[0])
j=json.loads(open('%s_%s.jsonl'%(st,e)).read().split('\n')[i]); b=open('%s_%s.bodies'%(st,e)).read().split('\n')[i].split()
h=open('%s_%s.head'%(st,e)).read().split('\n')[i]
# recompute the exact centre at full precision
d=j['d']; line,o=gen.design(d)
# exact centre again, as mp: reuse oracle internals
legs=[]
assert b[0]=='AA'
O1=(f(b[1]),f(b[2])); A1=(f(b[4]),f(b[5])); r=f(b[6]); O2=(f(b[7]),f(b[8])); A2=(f(b[10]),f(b[11]))
R1=sqrt((A1[0]-O1[0])**2+(A1[1]-O1[1])**2); R2=sqrt((A2[0]-O2[0])**2+(A2[1]-O2[1])**2)
q1=R1-r if d['tin']=='N' else R1+r; q2=R2-r if d['tout']=='N' else R2+r
dv=(O2[0]-O1[0],O2[1]-O1[1]); dd=sqrt(dv[0]**2+dv[1]**2); al=(dd*dd+q1*q1-q2*q2)/(2*dd); hh=sqrt(q1*q1-al*al); ex=(dv[0]/dd,dv[1]/dd)
c=[(O1[0]+ex[0]*al-s*ex[1]*hh, O1[1]+ex[1]*al+s*ex[0]*hh) for s in (1,-1)]
sg=h.split('|')[1].split(); k=0
eps=float(e)
print('rho1 %.6g eps  rho2 %.6g eps  d-|rho1-rho2| %.4g eps   rho1+rho2-d %.4g eps  half-chord %.4g eps'%(q1/eps,q2/eps,(dd-abs(q1-q2))/eps,(q1+q2-dd)/eps,hh/eps))
while k<len(sg):
    if sg[k]=='L': k+=1; continue
    cc=(f(sg[k+1]),f(sg[k+2])); rad=f(sg[k+3]); k+=4
    if rad==r:
        for P in c:
            off=sqrt((cc[0]-P[0])**2+(cc[1]-P[1])**2)
            print('stored centre vs exact candidate: off %.4g eps (%.3g u*s);'%(off/eps, off/(1.11e-16*max(abs(cc[0]),abs(cc[1])))),
                  ' stored centre misses offset circle 1 by %.4g eps, circle 2 by %.4g eps'%((sqrt((cc[0]-O1[0])**2+(cc[1]-O1[1])**2)-q1)/eps,(sqrt((cc[0]-O2[0])**2+(cc[1]-O2[1])**2)-q2)/eps))
