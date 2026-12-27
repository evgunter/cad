# ends_by, ported, against angles: arcs from s through w about m; the plane's normal at angle n0 of the arc's plane.
import math
def side(a,n0):
    c=round(math.cos(math.radians(a-n0)),12); return (c>0)-(c<0)
def ends_by(o,b,sw,over):
    R=lambda way,on,ot:(on,ot) if way=='F' else (ot,on)
    into={'F':-1,'R':1}
    if (o,b)==(1,-1): return R('F','In','Off')
    if (o,b)==(-1,1): return R('R','In','Off')
    if o==b and o: v='In' if over else 'Off'; return (v,v)
    if o==0 and b: w=sw(0); return R(w,'Out','In' if b!=into[w] else 'Off')
    if b==0 and o: w=sw(1); return R(w,'Back','In' if o==into[w] else 'Off')
    x,y=sw(0),sw(1)
    return R(x,'Ends','In' if over else 'Off') if x==y else R(x,'Out','Back')
n=bad=0; seen=set()
for n0 in range(0,360,15):
    falls,rises=(n0+90)%360,(n0-90)%360
    for s in range(0,360,15):
        for w in range(0,361,15):
            e=(s+w)%360
            sw=lambda k:'F' if side((s if k==0 else e)+90,n0)<0 else 'R'
            got=ends_by(side(s,n0),side(e,n0),sw,w>180)
            def st(r):
                p=(r-s)%360
                if r==s and r==e: return 'Ends'
                if r==s: return 'Out'
                if r==e: return 'Back'
                return 'In' if p<w else 'Off'
            want=(st(falls),st(rises)); n+=1; seen|={(side(s,n0),side(e,n0),got)}
            if got!=want: bad+=1; print(n0,s,w,got,want) if bad<9 else 0
print(n,'arcs',bad,'bad',len(seen),'entries reached')
