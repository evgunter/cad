from lib import *
from s2 import col,az
import math
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
def stk(d,a,b,ri=0): return U(d,col(d,a,0,2,ri),col(d,b,2,2,ri))
SL=lambda d:box(d,(-2,-.5),(1.5,5),(-.2,.3))
for a,b in ((90,0),(0,0),(45,0),(180,0),(10,0),(180,90),(180,180),(0,180),(90,180)):
    sc(f'slotup_{a}_{b}',lambda d,a=a,b=b:S(d,stk(d,a,b),SL(d)))
    sc(f'slotdn_{a}_{b}',lambda d,a=a,b=b:S(d,stk(d,a,b),box(d,(-2,-.5),(-1,2.5),(-.2,.3))))
    sc(f'slotuptube_{a}_{b}',lambda d,a=a,b=b:S(d,stk(d,a,b,.6),SL(d)))
    sc(f'half_{a}_{b}',lambda d,a=a,b=b:S(d,stk(d,a,b),box(d,(-2,0),(2.5,5),(-2,2))))
    sc(f'halfat_{a}_{b}',lambda d,a=a,b=b:S(d,stk(d,a,b),box(d,(-2,0.1),(1.5,5),(-2,2))))
    sc(f'boss_{a}_{b}',lambda d,a=a,b=b:U(d,stk(d,a,b),box(d,(-2,-.5),(1.5,3),(-.2,.3))))
    sc(f'boss3_{a}_{b}',lambda d,a=a,b=b:U(d,col(d,a,0),col(d,b,2),box(d,(-2,-.5),(1.5,3),(-.2,.3))))
    sc(f'bossfirst_{a}_{b}',lambda d,a=a,b=b:U(d,box(d,(-2,-.5),(1.5,3),(-.2,.3)),col(d,a,0),col(d,b,2)))
    sc(f'bossup_{a}_{b}',lambda d,a=a,b=b:U(d,stk(d,a,b),box(d,(-2,-.5),(1.5,5),(-.2,.3))))
