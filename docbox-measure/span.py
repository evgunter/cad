import pickle,re,sys,itertools
class I:
    def __init__(s,lo,hi=None): s.lo=lo; s.hi=lo if hi is None else hi
    def __add__(a,b): b=b if isinstance(b,I) else I(b); return I(a.lo+b.lo,a.hi+b.hi)
    __radd__=__add__
    def __sub__(a,b): b=b if isinstance(b,I) else I(b); return I(a.lo-b.hi,a.hi-b.lo)
    def __rsub__(a,b): return I(b)-a
    def __mul__(a,b):
        b=b if isinstance(b,I) else I(b); p=[a.lo*b.lo,a.lo*b.hi,a.hi*b.lo,a.hi*b.hi]; return I(min(p),max(p))
    __rmul__=__mul__
    def __truediv__(a,b):
        b=b if isinstance(b,I) else I(b); assert b.lo>0 or b.hi<0; return a*I(1/b.hi,1/b.lo)
    def sqrt(a): return I(max(a.lo,0)**.5,a.hi**.5)
    def sq(a):
        if a.lo>=0: return I(a.lo**2,a.hi**2)
        if a.hi<=0: return I(a.hi**2,a.lo**2)
        return I(0,max(a.lo**2,a.hi**2))
    def min(a,b): return I(min(a.lo,b.lo),min(a.hi,b.hi))
    def __repr__(s): return f'[{s.lo:.4g},{s.hi:.4g}]'
num=r'(-?[\d.e+-]+)'
def ivs(txt): return [I(float(a),float(b)) for a,b in re.findall(r'lo: '+num+r', hi: '+num,txt)]
def tup(txt): return tuple(float(x) for x in re.findall(num,txt))
