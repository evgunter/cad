from lib import *
import sys
H=30*EPS
UPL=lambda x=0,y=0,z=0: fmul(slid(x,y,z),UP)
S={}
# step: lower side view staircase; upper matching staircase with rounded plan corners -> several seats at different heights
low=[(-2,-1),(2,-1),(2,0),(0,0),(0,1),(-2,1)]      # tread at z=0 for x>0, at z=1 for x<0
def stair(gap,r=.4,dz=0,dx=0):
    # upper: L that sits on both treads; riser gap
    def b(doc):
        a=ext(doc,3,loop(low))
        u=ext(doc,2,loop([(gap,0),(1.5,0),(1.5,2),(-1.5,2),(-1.5,1),(gap,1)]))
        c=ext(doc,1.0,circ(.75,0,.5))
        return [(a,UPL()),(u,UPL(dx,-.5,dz))]
    return b
def stairround(gap,dz=0,dy=0):
    # upper: union of two posts joined by a bridge: post1 r=.3 on low tread straddling front edge (y=0), post2 on high tread straddling
    def b(doc):
        a=ext(doc,3,loop(low))
        p=ext(doc,2,circ(.3+gap,dy,.3)); q=ext(doc,1,circ(-.7,dy,.3)); k=ext(doc,.5,rect(-1.2,dy-.5,1.2,dy+.5))
        u=doc.insert(Node.union([k,against(doc,k,p,slid(0,0,-2)),against(doc,k,q,slid(0,0,-1))]))
        return [(a,UPL()),(u,slid(0,0,2+dz))]
    return b
for g in (.1,0,-.05): S[f'two posts on two treads, riser gap {g}']=stairround(g)
S['two posts on two treads, hair in']=stairround(.1,-H)
S['two posts on two treads, hair above']=stairround(.1,H)
# table whose one leg stands low (short by .3): only one seat; and one leg too long -> overlap at the other tread
def legs(l1,l2,dz=0):
    def b(doc):
        a=ext(doc,3,loop(low))
        p=ext(doc,l1,circ(.6,0,.3)); q=ext(doc,l2,circ(-.7,0,.3)); k=ext(doc,.5,rect(-1.2,-.5,1.2,.5))
        u=doc.insert(Node.union([k,against(doc,k,p,slid(0,0,-l1)),against(doc,k,q,slid(0,0,-l2))]))
        return [(a,UPL()),(u,slid(0,0,2+dz))]
    return b
S['low leg seated, high leg short']=legs(2,.7)
S['low leg seated, high leg long (in tread)']=legs(2,1.3)
S['low leg seated, high leg hair long']=legs(2,1+H)
S['high leg seated, low leg through']=legs(2.5,1)
# groove: round tenon in groove, flush top
def groove(w,z0,l,top):
    def b(doc):
        a=ext(doc,3,loop([(-2,-1),(2,-1),(2,1),(.5,1),(.5,0),(-.5,0),(-.5,1),(-2,1)]))
        t=ext(doc,top-z0,loop([(-w,0,0),(w,0,0),(w,l,1),(-w,l,0)]))
        return [(a,UPL()),(t,slid(0,-1,z0))]
    return b
S['tenon in groove, clear, flush top']=groove(.4,0,1.2,1)
S['tenon in groove, clear, proud']=groove(.4,0,1.2,1.5)
S['tenon in groove, tight, flush']=groove(.5,0,1.2,1)
S['tenon in groove, wide, flush']=groove(.6,0,1.2,1)
S['T cap over groove, disc on both lips']=lambda doc:[(ext(doc,3,loop([(-2,-1),(2,-1),(2,1),(.5,1),(.5,0),(-.5,0),(-.5,1),(-2,1)])),UPL()),(ext(doc,.5,circ(0,-1.5,1)),slid(0,0,1))]
S['disc over groove end, crossing front']=lambda doc:[(ext(doc,3,loop([(-2,-1),(2,-1),(2,1),(.5,1),(.5,0),(-.5,0),(-.5,1),(-2,1)])),UPL()),(ext(doc,.5,circ(0,0,1)),slid(0,0,1))]
def mush(stem,z,rh=1,rs=.4,hole=.5):
    def b(doc):
        a=ext(doc,1,rect(-2,-2,2,2),circ(0,0,hole))
        u=rev(doc,loop([(0,-stem),(rs,-stem),(rs,0),(rh,0),(rh,.5),(0,.5)]))
        return [(a,ID),(u,UPL(.05,0,z))]
    return b
S['mushroom through hole']=mush(1.5,1)
S['mushroom head smaller than hole+tight']=mush(1.5,1,1,.45,.5)   # stem tangent to hole (offset .05)
S['mushroom stem too fat']=mush(1.5,1,1,.6,.5)
S['mushroom stem flush with underside']=mush(1,1)
# cone foot, sphere foot truncated
def cone(top,bot,x,z=1,h=1,flip=False):
    def b(doc):
        a=ext(doc,1,rect(-2,-2,2,2))
        u=rev(doc,loop([(0,0),(bot,0),(top,h),(0,h)])) if top>0 else rev(doc,loop([(0,0),(bot,0),(0,h)]))
        return [(a,ID),(u,UPL(x,0,z))]
    return b
S['cone foot over edge, narrowing up']=cone(.3,.8,2)
S['cone foot over edge, widening up']=cone(.8,.3,2)
S['cone foot over edge, near flat']=cone(5,.3,2,1,.01)
S['pointed cone over edge']=cone(0,.8,2)
S['cone hair in']=cone(.8,.3,2,1-H)
def sph(cut,x,up=True):
    def b(doc):
        a=ext(doc,1,rect(-2,-2,2,2)); r=math.sqrt(1-cut*cut); 
        ang=math.pi/2-math.asin(cut) if up else math.pi/2+math.asin(cut)
        pts=[(0,0),(r,0,math.tan(ang/4)),(0,1-cut if up else 1+cut)]
        u=rev(doc,loop(pts)); return [(a,ID),(u,UPL(x,0,1))]
    return b
S['dome (hemisphere-) over edge']=sph(.2,2)
S['truncated ball bulging over edge']=sph(.6,2.3,False)
S['cone on cone rims crossing']=lambda doc:[(rev(doc,loop([(0,0),(1.3,0),(1,1),(0,1)])),UPL()),(rev(doc,loop([(0,0),(1,0),(1.6,1),(0,1)])),UPL(.7,0,1))]
S['cone on cone overhanging past']=lambda doc:[(rev(doc,loop([(0,0),(1.3,0),(1,1),(0,1)])),UPL()),(rev(doc,loop([(0,0),(1,0),(1.6,1),(0,1)])),UPL(.7,0,.9))]
def lean(s,x):
    return lambda doc:[(ext(doc,1,rect(-2,-2,2,2)),ID),(doc.insert(Node.extrude(prof(doc,circ(0,0,.5)),L(1*m),(L(s*m),L(0*m)))),slid(x,0,1))]
S['leaning cylinder over edge']=lean(.7,2)
S['leaning cylinder over edge in']=lean(-.7,2)
def loft(a1,x,z=1):
    def b(doc):
        p=prof(doc,circle(P((0,0)),.5*m)); q=prof(doc,circle(P((.2,0)),a1*m))
        u=doc.insert(Node.loft(p,[(q,[StationMove.slide('z',L(1*m))])],LoftMatch.in_order(),Formula.count(1)))
        return [(ext(doc,1,rect(-2,-2,2,2)),ID),(u,slid(x,0,z))]
    return b
S['loft foot over edge']=loft(.8,2)
S['loft foot over edge hair in']=loft(.8,2,1-H)
if __name__=='__main__':
    pat=sys.argv[1] if len(sys.argv)>1 else ''
    for k,v in S.items():
        if pat in k:
            try: show(k,v,turns=(True,))
            except Exception as e: print(k,'EXC',repr(e)[:300])
