import random,sys
seed,n=int(sys.argv[1]),int(sys.argv[2]); rnd=random.Random(seed)
f=lambda v:('%.3f'%v).rstrip('0').rstrip('.')
def span(lo,hi,step=.1):
    a=round(rnd.randrange(round(lo/step),round(hi/step))*step,3)
    b=round(a+rnd.randrange(1,max(2,round((hi-a)/step)+1))*step,3); return a,b
L3="R 0 0 2 0 2 1 1 1 1 2 0 2"
hosts={
 # name: (p, picks, r, trims per axis, placer)
 'ell':(L3+"; 0 1",["S 1 1 0 1 1 1"],.5),
 'step':("B -2 2 -2 2; 0 1 & B -2 0 -2 2; .5 2",["S 0 -2 1 0 2 1"],.2),
 'mixed':("B -2 2 -2 2; 0 1 & B -2 0 -2 2; .5 2",["S 0 -2 1 0 2 1","S 0 -2 2 0 2 2"],.2),
 'nook':("B 0 2 0 2; 0 1 & "+L3+"; .5 2",["S 1 1 1 1 1 2","S 1 1 1 2 1 1","S 1 1 1 1 2 1"],.2),
 'cube2':("B 0 1 0 1; 0 1",["S 1 0 1 1 1 1","S 0 1 1 1 1 1"],.2),
 'cube3':("B 0 1 0 1; 0 1",["S 1 0 1 1 1 1","S 0 1 1 1 1 1","S 1 1 0 1 1 1"],.2),
}
def box(x,y,z): return "B %s %s %s %s; %s %s"%tuple(map(f,(*x,*y,*z)))
def q(h):
    if h=='ell':
        k=rnd.random()
        x=(1,round(1+rnd.randrange(1,9)*.1,3)); y=span(1,2.2); z=span(-.2,1.2)
        if k<.2: z=(1,1.4); x=span(.5,1.6); y=span(.5,1.6)
        return box(x,y,z)
    if h in('step','mixed'):
        if rnd.random()<.5: return box(span(0,.6,.05),span(-2.4,-1.4),(1,round(1+rnd.randrange(1,24)*.05,3)))
        return box((0,round(rnd.randrange(1,10)*.05,3)),span(-2.4,2.4,.2),span(1,2.3,.05))
    if h=='nook':
        a,b=span(1,1.6,.05),span(1,1.6,.05); c=span(1,1.6,.05)
        w=rnd.randrange(3)
        if w==0:a=(1,a[1])
        if w==1:b=(1,b[1])
        if w==2:c=(1,c[1])
        return box(a,b,c)
    a,b=span(.4,1.3,.05),span(.4,1.3,.05)
    w=rnd.randrange(3)
    if w==0: return box(a,b,(1,1.3))
    if w==1: return box((1,1.3),a,b)
    return box(a,(1,1.3),b)
for i in range(n):
    h=rnd.choice(list(hosts)); p,e,r=hosts[h]
    qs=[q(h) for _ in range(1 if rnd.random()<.8 else 2)]
    print(f"{h}-{seed}-{i} [{' & '.join(qs)}] | {p} | {' & '.join(qs)} | {' & '.join(e)} | {r}")
