"""draft.py: a 2 by 2 plate with one clipped corner, its walls drafted: which shares of the closing size build"""
import sys; from hull import *
from concurrent.futures import ProcessPoolExecutor as X
c=lambda d:cmath.rect(1,math.radians(d))
def sh(clip_,Ks): return dict(N=[c(-90),c(-45),c(0),c(90),c(180)],H=[1,(2-clip_)/math.sqrt(2),1,1,1],K=Ks,site='plate',pose=False,seed=1)
C=[('all upright',.4,[0]*5),('all .1',.4,[.1]*5),('sides .1, clip upright',.4,[.1,0,.1,.1,.1]),('sides .02, clip upright',.4,[.02,0,.02,.02,.02]),('one side .1',.4,[0,0,.1,0,0]),('sides upright, clip .1',.4,[0,.1,0,0,0]),('sides upright, clip -.1',.4,[0,-.1,0,0,0]),('no clip, one side .1',None,[0,.1,0,0])]
def one(q):
    (nm,cl,K),v=q; s=sh(cl,K) if cl else dict(N=[c(-90),c(0),c(90),c(180)],H=[1]*4,K=K,site='plate',pose=False,seed=1); s['verb']=v; s['r']=.1; l=closes(s); o=''; why=''
    for f in(.05,.1,.2,.3,.4,.5,.6,.7,.8,.9,.97):
        s['r']=l*f
        try: w=go(s); o+='+' if w[0]=='OK' and abs(w[1]+want(s))<1e-6 and w[2]=='ok' else 'X' if w[0]=='OK' else '.'
        except Exception as e: o+='E'; w=('E',str(e))
        if w[0]=='REF' and not why: why=re.sub(r'refused at .*?: ','',w[1])[:70]
    return '%-26s %-8s closes %.3f %s %s'%(nm,v,l,o,why)
if __name__=='__main__':
    with X(1) as x:
        for r in x.map(one,[(q,v) for q in C for v in('chamfer','fillet')]): print(r,flush=True)
