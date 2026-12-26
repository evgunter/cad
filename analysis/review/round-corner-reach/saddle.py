import sys; from run import *
def V_(c,b=-1.0,h=1.0,w=.7): return [(-w,-h,0),(w,-h,0),(c/2,.6,b),(-c/2,.6,0)]
def lim(V):
    r=.01
    while True:
        try: chain(V,r+.005); r+=.005
        except Exception: return r
T=[(.24,-1.0,1.,.7),(.3,-.8,1.,.9),(.4,-1.0,1.,.7)]
for q in T:
    V=V_(*q); l=lim(V)
    for v in('chamfer','fillet'):
        o=[]
        for k in(.3,.45,.6,.75,.9):
            try: w=blend(dict(V=V,r=l*k,verb=v),False); o.append('%.3f:%s'%(l*k,'ok' if w[0]=='OK' and w[2]=='ok' else re.sub(r'refused at .*?: ','',str(w[1]))[12:58]))
            except Exception as e: o.append(str(e)[:50])
        print(q,v,'limit %.3f'%l,o)
