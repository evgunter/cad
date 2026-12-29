import bw
from lib import *
def go(k,op,res):
    kw=bw.scenes[k].__defaults__[0]; d=Doc(); b=bw.ball(d,a=kw['seam']); ys=kw.get('ys',(-1.5,1.5)); h=placed(d,*kw['hole']['mk'](d)); w=placed(d,*bw.prism(d,kw['polys'][0],*ys)); b=S(d,b,h)
    if kw.get('pose'): T=axes_at(*kw['pose']); b,w=placed(d,b,T),placed(d,w,T)
    n={'D':lambda:S(d,b,w),'U':lambda:U(d,b,w),'I':lambda:X(d,b,w)}[op](); ev=evaluate(d); q=ev.value(n).body().mass_properties(Settle.resolution(res*m).within(6553600.)).met(); return repr(q.volume)
bw.integ.__defaults__
for k,op in (('w5','U'),('w85','D'),('s49','I')): print(k,op,[go(k,op,r) for r in (1e-5,1e-6,1e-7)])
