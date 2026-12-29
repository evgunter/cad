# leaning rods (sheared extrude) and lofted feet by the notch: at azimuth 0 the wall leaves the rim along a line of slope z = x/s
from near5 import *
import time,collections
def rod(s,g,dz,kind):
    def f(doc):
        n=ext(doc,1,loop([(-2,-2),(3,-2),(3,2),(g,2),(g,-.8),(-2,-.8)]))
        if kind=='rod': u=doc.insert(Node.extrude(prof(doc,circ(0,0,1)),L(.3*m),(L(.3*s*m),L(0*m))))
        elif kind=='halves': u=doc.insert(Node.extrude(prof(doc,circle_split(P((0,0)),1*m,2,.5*rad)),L(.3*m),(L(.3*s*m),L(0*m))))
        else:
            p=prof(doc,circle(P((0,0)),1*m)); q=prof(doc,circle(P((0,0)),(1+.3*s)*m))
            if kind=='loft-off': q=prof(doc,circle(P((.15*s,0)),(1+.15*s)*m))
            u=doc.insert(Node.loft(p,[(q,[StationMove.slide('z',L(.3*m))])],LoftMatch.in_order(),Formula.count(1)))
        return [(n,ID),(u,slid(-1,0,1+dz))]
    return f
if __name__=='__main__':
    r=random.Random(int(sys.argv[1])); t0=time.time(); c=collections.Counter()
    while time.time()-t0<float(sys.argv[2]):
        kind=r.choice(['rod','halves','loft','loft-off']); s=r.choice([.5,1,1.9,2.01,2.03,2.2,4,20,200,2000,1e4])
        dz=r.choice([0,.5,-.5])*EPS; tt=r.choice([.1,.5,.9,3,30,1e4]); g=s*tt*EPS
        t=r.random()<.5
        try: st,x,n=check(rod(s,g,dz,kind),t)
        except Exception as e: st='EXC'; x=[repr(e)]
        h=tt+dz/EPS; k='touch' if h/math.hypot(1,1/s)*1<=1 else 'band' if h<=10 else 'clear'
        sl=1/math.hypot(1,s)
        c[k,kind,'steep' if sl>4/9 else 'level',st]+=1
        if st in('EXC','REFUSED'): print(x[0][:160],flush=True)
        if st=='QUIET' and k!='clear': print('!!',kind,k,n,'s',s,'tt',tt,'dz',dz/EPS,'t',t,flush=True)
    print(sys.argv,EPS); [print('  ',v,k) for k,v in sorted(c.items())]
