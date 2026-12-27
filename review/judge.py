"""Judges `dump_bounds` and `dump_lines` (crates/sweep/tests/probe_w5_2.rs) at 50 digits."""
import sys,collections
from orc import truth, mp, f
eps=float(sys.argv[2]); K=10
B=collections.defaultdict(lambda:collections.Counter()); W=collections.defaultdict(lambda:[1,1,1,0])
L=collections.defaultdict(collections.Counter); LW=collections.defaultdict(float)
for l in open(sys.argv[1]):
    w=l.split()
    if w and w[0]=='B':
        a,c,r,h,lo,hi,wd,ll,lh,hl,hh=map(float,w[1:]); k=(a,c); M=max(a,c); t=truth(a,c,r,h); slack=1e-15*M*4
        B[k]['n']+=1
        if lo>t+slack: B[k]['BELOW over']+=1; W[k][3]=max(W[k][3],float((lo-t)/eps))
        if hi<t-slack: B[k]['ABOVE under']+=1; W[k][3]=max(W[k][3],float((t-hi)/eps))
        if hi>K*eps and t<K*eps: B[k]['off read, true<10eps']+=1; W[k][0]=min(W[k][0],float(t/eps))
        if hi>eps*1.0 and t<=eps*.97: B[k]['not on, true<.97eps']+=1; W[k][1]=min(W[k][1],float(t/eps))
        R=min(a,c)**2/M
        if slack*1e3<t<=R/2 : W[k][2]=max(W[k][2],float(hi/t))
        # boxes: the point is a member, so are the corners
        for (x,y) in ((r,h),(r-wd,h-wd),(r+wd,h+wd),(r-wd,h+wd),(r+wd,h-wd)):
            t=truth(a,c,x,y)
            if not (ll<=ll): B[k]['box low nan']+=1; break
            if ll>t+slack: B[k]['BOX BELOW over']+=1
        for (x,y) in ((r,h),):
            t=truth(a,c,x,y)
            if hh<t-slack: B[k]['BOX ABOVE under']+=1
    if w and w[0]=='L':
        a,c,*od=map(float,w[1:9]); o,d=od[:3],od[3:]; k=(a,c); M=max(a,c)
        o=[f(x) for x in o]; d=[f(x) for x in d]
        q=lambda u,v:(u[0]*v[0]+u[1]*v[1])/f(a)**2+u[2]*v[2]/f(c)**2
        A,BB,C=q(d,d),q(o,d),q(o,o)-1; D=BB*BB-A*C
        kind=w[9]; ts=[f(float(x)) for x in w[10:12]]; L[k]['n '+kind]+=1
        def depth(): # how deep / far the line reaches: least signed over its points, by the point nearest the centre in the metric, then sampled
            t=-BB/A; best=None
            r=mp.sqrt((o[0]+d[0]*t)**2+(o[1]+d[1]*t)**2); h=o[2]+d[2]*t
            return float(truth(a,c,r,h)/eps)
        if kind=='two':
            if D<0: L[k]['WRONG two, misses']+=1; LW[k]=max(LW[k],depth())
            else:
                rt=[(-BB-mp.sqrt(D))/A,(-BB+mp.sqrt(D))/A]
                e=max(abs(x-y) for x,y in zip(rt,ts)); LW[(k,'root err eps')]=max(LW[(k,'root err eps')],float(e/eps))
                dep=depth(); LW[(k,'min depth two')]=min(LW.get((k,'min depth two'),1e99),dep)
        if kind=='miss':
            if D>0: L[k]['WRONG miss, crosses']+=1; LW[k]=max(LW[k],depth())
        if kind in('tangent','band'):
            s='in' if D>0 else 'out'; key=(k,kind+' '+s+' to'); LW[key]=max(LW[key],depth())
        ik=w[12]; iv=[f(float(x)) for x in w[13:17]]; L[k]['i '+ik]+=1
        if ik=='two':
            if D<0: L[k]['WRONG i two']+=1
            else:
                rt=[(-BB-mp.sqrt(D))/A,(-BB+mp.sqrt(D))/A]
                if not(iv[0]<=rt[0]<=iv[1] and iv[2]<=rt[1]<=iv[3]): L[k]['WRONG i root outside']+=1
                LW[(k,'i width eps')]=max(LW[(k,'i width eps')],float(max(iv[1]-iv[0],iv[3]-iv[2])/eps))
        if ik=='miss' and D>0: L[k]['WRONG i miss']+=1
for k in B: print('BOUND',k,dict(B[k]),'least true read off %.3g eps; least true read not-on %.3g; above/true to R/2 %.5f; excess %.3g eps'%tuple(W[k]))
for k in L: print('LINE',k,dict(L[k]),'worst wrong %.3g'%LW[k],{x[1]:float('%.3g'%v) for x,v in LW.items() if isinstance(x[0],tuple) and x[0]==k})
