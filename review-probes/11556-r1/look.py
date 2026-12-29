from fuzz import *
seed,i=int(sys.argv[1]),int(sys.argv[2]); rnd.seed(seed*1000003+i)
a,b,mv,ang=scene()
lv=sorted(set(a.levels())|{z+mv[2] for z in b.levels()})
for z in lv:
    d=1e-7
    A0,A1=a.sec(z-d),a.sec(z+d); B0,B1=[place(b.sec(z-mv[2]+s*d),mv,ang) for s in (-1,1)]
    for w,x,y in (('A below B',A0,B1),('A above B',A1,B0)):
        if x.is_empty or y.is_empty: continue
        g=x.buffer(1.2e-3).intersection(y.buffer(1.2e-3)); r=x.intersection(y).buffer(-1e-5)
        for q in getattr(g,'geoms',[g]):
            if q.area>0: print(z,w,'area',q.area,'real' if q.intersects(r) else 'TOUCH dist %.3g'%(x.intersection(q.buffer(.01)).distance(y.intersection(q.buffer(.01)))),q.centroid)
