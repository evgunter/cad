from rods import *
A=[0,15,45,90,180]
import random
R=random.Random(3); u=lambda a,b:round(R.uniform(a,b),3)
S={'r2sweep':[v(r2=round(.3+.01*i,2)) for i in range(30)],'zsweep':[v(z=round(-.5+.1*i,2)) for i in range(31)],
 'lens':[v(b1=(1-h,1+h)) for h in(.7,1,1.5,1.9,2,2.1,2.5,3,4,5)]+[v(b1=(0,h)) for h in(2,3,4,6)],
 'near':[v(rl1=a) for a in(1e-3,.01,.1,1,5)]+[v(rl2=a) for a in(1e-3,.01,.1,1,5)]+[v(r2=.4+t) for t in(1e-6,1e-4,1e-3)]+[v(z=1+t) for t in(1e-6,1e-4,1e-3,.01)],
 'rand0':[(lambda r,h,z:v(r1=r,r2=round(r*u(.2,.98),3),z=z,b1=(0,h),b2=(-3,u(1,3))))(u(.2,1),u(2.5,6),u(1.1,1.4)) for _ in range(60)],
 'randt':[(lambda r,h,z:v(rl1=u(3,87),rl2=u(3,87),r1=r,r2=round(r*u(.2,.98),3),z=z,b1=(0,h),b2=(-3,u(1,3))))(u(.2,1),u(2.5,6),u(1.1,1.4)) for _ in range(60)],
 'randz':[(lambda r,h,z:v(rl2=u(3,87),r1=r,r2=round(r*u(.2,.98),3),z=z,b1=(0,h),b2=(-3,u(1,3))))(u(.2,1),u(2.5,6),u(1.1,1.4)) for _ in range(40)],
 'round0':[v(r1=a,r2=b,z=h/2,b1=(0,h),b2=(-l/2,l/2)) for a,b in((1,.5),(1,.8),(.5,.25),(.5,.4),(.02,.01),(.01,.008),(.025,.02),(2,1)) for h,l in((6*a,6*a),(8*a,10*a),(10*a,10*a))],
 'rolls':[v(rl1=a,rl2=b) for a in A for b in A],
 'place':[v(z=z) for z in(.2,.5,.9,1.3,1.7,2.4)]+[v(b2=(-3+t,3+t)) for t in(.3,1,2)]+[v(b1=(-1-t,3+t)) for t in(.5,2)]+[v(b2=(0,3))]+[v(b2=(0,3),rl1=a) for a in(45,90)],
 'radii':[v(r2=r) for r in(.599,.59,.55,.5,.45,.4,.35,.3,.2,.1,.05,.02)]+[v(r1=.4,r2=.6),v(r1=.4,r2=.5),v(r2=.6)],
 'radii45':[v(r2=r,rl1=45,rl2=45) for r in(.59,.5,.4,.3,.1,.02)],
 'off':[v(off=x) for x in(1e-3,.01,.05,.1,.19,.2,.21,.3,-.05,-.2)]+[v(off=x,r2=.1) for x in(.05,.2,.4)]+[v(off=x,rl1=45,rl2=45) for x in(.05,.2)],
 'scale':[v(r1=.6*k,r2=.4*k,z=k,b1=(-k,3*k),b2=(-3*k,3*k)) for k in(.01,.05,.1,.5,2,10,50)]}
if __name__=='__main__':
    import collections
    from concurrent.futures.process import BrokenProcessPool
    for s in sys.argv[1:]:
        print('##',s)
        with cf.ProcessPoolExecutor(int(os.environ.get('J','3'))) as ex:
            for k,r in zip(S[s],ex.map(one,S[s])): print(' '.join(map(str,k[1:7])),k[7],k[8],'|',re.sub(r'There is no way.*','',r)[:200],flush=True)
