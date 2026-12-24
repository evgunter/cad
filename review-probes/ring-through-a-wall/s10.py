from lib import *
from s2 import col
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
# minimal regressions: solid bars with keyways, seams 90 apart; same bar made as one union; fused rim ties
KEY=lambda d:box(d,(.8,2),(1.5,2.6),(-.15,.15))
for a,b in ((0,0),(90,0),(0,90),(180,90),(90,180)):
    sc(f'keyway_{a}_{b}',lambda d,a=a,b=b:S(d,U(d,col(d,a,0),col(d,b,2)),KEY(d)))
    sc(f'keythru_{a}_{b}',lambda d,a=a,b=b:S(d,U(d,col(d,a,0),col(d,b,2)),box(d,(.8,2),(1.5,5),(-.15,.15))))
    sc(f'flat_{a}_{b}',lambda d,a=a,b=b:S(d,U(d,col(d,a,0),col(d,b,2)),box(d,(.8,2),(2.5,5),(-2,2))))
    sc(f'flatdown_{a}_{b}',lambda d,a=a,b=b:S(d,U(d,col(d,a,0),col(d,b,2)),box(d,(.8,2),(1.5,5),(-2,2))))
