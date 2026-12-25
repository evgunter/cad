import random,sys
from oracle import *
def f(x): return ('%g'%round(x,3))
def B(b): return '(b '+' '.join(f(x) for x in b)+')'
class G:
    def __init__(s,seed,mode): s.r=random.Random(seed); s.m=mode
    def iv(s,lo,hi,mn=0):
        r=s.r
        while 1:
            if s.m=='lat': a,b=r.randint(int(lo),int(hi)),r.randint(int(lo),int(hi))
            elif s.m=='mix': a,b=[r.randint(int(lo),int(hi)) if r.random()<.5 else r.uniform(lo,hi) for _ in'ab']
            else: a,b=r.uniform(lo,hi),r.uniform(lo,hi)
            a,b=min(a,b),max(a,b)
            if b-a>=max(mn,.25): return [a,b]
    def box(s,lo=0,hi=4,mn=0): return sum((s.iv(lo,hi,mn) for _ in range(3)),[])
    def inner(s,b):
        o=[]
        for k in range(3):
            l,h=b[2*k],b[2*k+1]; w=h-l
            if s.m=='lat' and w>=3: a=s.r.randint(int(l)+1,int(h)-2); c=s.r.randint(a+1,int(h)-1)
            else: a=l+w*s.r.uniform(.1,.4); c=h-w*s.r.uniform(.1,.4)
            o+=[a,c]
        return o
    def notch(s,b):
        o=[]
        for k in range(3):
            l,h=b[2*k],b[2*k+1]; w=h-l; q=s.r.random()
            if q<.4: o+=[l-1,h+1]
            elif q<.7: o+=[l-1,l+w*s.r.uniform(.3,.7)]
            else: o+=[l+w*s.r.uniform(.3,.7),h+1]
        return o
    def piece(s,shape=True):
        b=s.box(0,6 if s.m=='lat' else 4,1.2 if shape else 0); q=s.r.random()
        if not shape or q<.35: return B(b)
        if q<.65: return '(- %s %s)'%(B(b),B(s.inner(b)))
        if q<.85: return '(- %s %s)'%(B(b),B(s.notch(b)))
        i=s.inner(b); k=s.r.randrange(3); i[2*k]=b[2*k]-1; i[2*k+1]=b[2*k+1]+1
        return '(- %s %s)'%(B(b),B(i))
    def side(s,n,shape):
        ps=[s.piece(shape) for _ in range(n)]
        return ps
def asm(ps): return ps[0] if len(ps)==1 else '(+ %s)'%' '.join(ps)
def scenes(seed,n,mode,shape,sizes,ops):
    out=[]; g=G(seed,mode)
    while len(out)<n:
        na,nb=g.r.choice(sizes); A=g.side(na,shape); Bb=g.side(nb,shape); op=g.r.choice(ops)
        e='(%s %s %s)'%(op,asm(A),asm(Bb))
        try: r=Grid(parse(toks(e)))
        except Exception: continue
        out.append(e)
    return out
if __name__=='__main__':
    seed,n,mode,shape,sizes,ops=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],sys.argv[4]=='1',eval(sys.argv[5]),sys.argv[6].split(',')
    for i,e in enumerate(scenes(seed,n,mode,shape,sizes,ops)): print('%s%s%d-%d\t%s'%(mode,'S' if shape else '',seed,i,e))
