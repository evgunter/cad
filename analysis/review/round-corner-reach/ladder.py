"""ladder.py <out>: ordinary outlines, whole top rim, both verbs: which shares of the size the face closes at build"""
import sys,os; from run import *
from concurrent.futures import ProcessPoolExecutor as X
P=dict(
 plate=[(0,0,0),(2,0,0),(2,2,0),(0,2,0)], clip2=[(0,0,0),(1.8,0,0),(2,.2,0),(2,2,0),(0,2,0)], clip4=[(0,0,0),(1.6,0,0),(2,.4,0),(2,2,0),(0,2,0)],
 arch_clip2=[(0,0,0),(1.8,0,0),(2,.2,0),(2,2,.5),(0,2,0)], arch_clip4=[(0,0,0),(1.6,0,0),(2,.4,0),(2,2,.7),(0,2,0)], scoop_clip=[(0,0,0),(1.8,0,0),(2,.2,0),(2,2,-.4),(0,2,0)],
 octagon=[(math.cos(math.pi/4*k),math.sin(math.pi/4*k),0) for k in range(8)], hexagon=[(math.cos(math.pi/3*k),math.sin(math.pi/3*k),0) for k in range(6)],
 ell=[(0,0,0),(2,0,0),(2,1,0),(1,1,0),(1,2,0),(0,2,0)], ell_clip=[(.4,0,0),(2,0,0),(2,1,0),(1,1,0),(1,2,0),(0,2,0),(0,.4,0)], ell_in_clip=[(0,0,0),(2,0,0),(2,1,0),(1.2,1,0),(1,1.2,0),(1,2,0),(0,2,0)],
 tee=[(-.4,0,0),(.4,0,0),(.4,1.2,0),(1.2,1.2,0),(1.2,2,0),(-1.2,2,0),(-1.2,1.2,0),(-.4,1.2,0)], slot_arch=[(0,0,0),(2,0,0),(2,1,.8),(0,1,0)],
 saddle=[(-.7,-1,0),(.7,-1,0),(.12,.6,-1.0),(-.12,.6,0)], keyhole=[(.3,0,0),(.3,1,0),(.5,1.2,1.5),(-.5,1.2,0),(-.3,1,0),(-.3,0,0)], pie=[(0,0,0),(1,0,math.tan(math.pi/8*.9)),(math.cos(math.pi/2*.9),math.sin(math.pi/2*.9),0)],
 half=[(1,0,1.0),(-1,0,0)], house=[(0,0,0),(2,0,0),(2,1.4,0),(1,2,0),(0,1.4,0)], arch_house=[(0,0,0),(1.7,0,0),(2,.15,0),(2,2,.5),(0,2,0)], bite=[(-1,-1,0),(1,-1,0),(1,1,0),(.4,1,-.7),(-.4,1,0),(-1,1,0)])
SH=(.1,.2,.3,.4,.5,.6,.7,.8,.9,.97)
def lim(V):
    a,b=0.0,3.0
    for _ in range(14):
        c=(a+b)/2
        try: chain(V,c); a=c
        except (ValueError,ZeroDivisionError): b=c
    return a
def one(q):
    k,v=q; V=P[k]; l=lim(V); o=''
    for f in SH:
        try: w=blend(dict(V=V,r=l*f,verb=v),False); o+='+' if w[0]=='OK' and w[2]=='ok' and abs(abs(w[1])-taken(V,*chain(V,l*f),l*f,v))<1e-6 else '.' if w[0]=='REF' else 'X'
        except Exception: o+='E'
    return '%-12s %-8s closes at %.3f  %s  largest %s'%(k,v,l,o,'%.3f'%(l*SH[o.rfind('+')]) if '+' in o else '-')
if __name__=='__main__':
    with X(2) as x, open(sys.argv[1],'w') as f:
        for r in x.map(one,[(k,v) for k in P for v in('chamfer','fillet')]): f.write(r+'\n'); f.flush()
