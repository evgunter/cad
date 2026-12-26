import math
P=math.pi
def rod(r,half,segs=2,spin=0,add=1,lo=None,hi=None,tilt=0,turn=0,s=(0,0,0),ml=1,mh=1,poly=0,slope=0):
    lo=-half if lo is None else lo; hi=half if hi is None else hi
    return ",".join(repr(float(x)) for x in (r,slope,lo,hi,segs,spin,tilt,turn,*s,add,ml,mh,poly))
def hole(r,segs=2,spin=0,tilt=P/2,turn=0,s=(0,0,0),half=.09,**k): return rod(r,half,segs,spin,0,tilt=tilt,turn=turn,s=s,ml=0,mh=0,**k)
def branch(r,segs=2,spin=0,turn=0,s=(0,0,0),reach=.03): return rod(r,0,segs,spin,1,lo=0,hi=reach,tilt=P/2,turn=turn,s=s,ml=0,mh=1)
def line(i,st,t,*p): return f"{i}|{st}|{t!r}|"+";".join(p)
