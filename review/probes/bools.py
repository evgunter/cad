import sys,random; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
import mpmath as mp, collections, re
mp.mp.dps=40
binp=sys.argv[1]; eps=float(sys.argv[2]); kind=sys.argv[3]; seed=int(sys.argv[4]); N=int(sys.argv[5]) if len(sys.argv)>5 else 10**9
random.seed(seed)
M=mp.mpf
def cap(a,c,h):  # volume above height h
    a,c,h=M(a),M(c),M(h)
    if h>=c: return M(0)
    if h<=-c: return 4*mp.pi*a*a*c/3
    return mp.pi*a*a*(c-h)**2*(2*c+h)/(3*c*c)
def zone(a,c,l,h): return cap(a,c,l)-cap(a,c,h)
none=[0]*7
def place(k):
    if k==0: return none
    ax=[random.gauss(0,1) for _ in range(3)]
    f={1:1,2:10,3:100}[k]
    return [random.uniform(-f,f) for _ in range(3)]+ax+[random.uniform(-3,3)]
rows=[];want=[]
def add(ops,a,c,pl,boxes,w,note): rows.append(f"{ops} {fr([a,c]+pl)} | "+' | '.join(fr(b) for b in boxes)); want.append((w,note,a,c,pl))
R=[(1,1.5),(1.5,1),(1,10),(10,1),(1,100),(100,1),(.01,1),(1,.01),(.03,.02),(1,1.001),(1,1)]
steps=[1,.5,2,5,9,11,12,15,20,100]
if kind=='slab':
    hs=[]
    for a,c in R:
        L_=[0,.3,.6,.9,.99,-.3,-.95]
        for s in steps:
            L_+= [s*eps/c,-s*eps/c,1-s*eps/c,1+s*eps/c,-1+s*eps/c,-1-s*eps/c]
        L_+=[1.0,-1.0,1-1e-4,1-1e-6]
        for t in L_:
            h=t*c; B=3*max(a,a); pl=place(random.choice([0,0,1,1]))
            up=random.random()<.5
            y=(h,3*c) if up else (-3*c,h)
            box=[-B,B+.01*a,y[0],y[1],-B,B]; Vb=M(box[1]-box[0])*M(y[1]-y[0])*M(box[5]-box[4])
            V=cap(a,c,-2*c); I=cap(a,c,h) if up else V-cap(a,c,h)
            hh=h if up else -h
            g=(c-abs(h))/eps
            st='refuse' if -10<=g<=10 else 'ok'
            for op,v in (('-',V-I),('&',I),('r',Vb-I),('+',V+Vb-I)):
                add(op,a,c,pl,[box],(st,v,V+Vb),f'h={t} {g:.3g} up{up}')
elif kind=='two':
    for a,c in R:
        for (l,h) in [(-.5,.5),(.2,.25),(-.9,-.1),(.3,.3+20*eps/c),(.3,.3+11*eps/c),(-20*eps/c,20*eps/c),(0,.7),(.9,.95)]:
            B=3*a; pl=place(random.choice([0,1])); V=cap(a,c,-2*c); z=zone(a,c,l*c,h*c)
            mid=[-B,B,l*c,h*c,-B,B]; top=[-B,B,h*c,3*c,-B,B]; bot=[-B,B,-3*c,l*c,-B,B]
            Vm=M(2*B)*2*B*(M(h*c)-M(l*c))
            add('&',a,c,pl,[mid],('ok',z,V+Vm),f'zone {l} {h}'); add('-',a,c,pl,[mid],('ok',V-z,V+Vm),f'lumps {l} {h}')
            add('r',a,c,pl,[mid],('ok',Vm-z,V+Vm),f'plate {l} {h}'); add('+',a,c,pl,[mid],('ok',V+Vm-z,V+Vm),f'un {l} {h}')
            add('--',a,c,pl,[top,bot],('ok',z,V+Vm*30),f'cuts {l} {h}')
            add('--',a,c,pl,[mid,top],('ok',cap(a,c,-2*c)-cap(a,c,l*c),V+Vm*30),f'cut mid then top {l} {h}')
            add('-+',a,c,pl,[mid,mid],('ok',V-z+Vm,V+Vm),f'fill {l} {h}')
elif kind=='brick':
    for a,c in R:
        for _ in range(12):
            pl=place(random.choice([0,1,1])); V=cap(a,c,-2*c)
            k=random.choice([1,1.1,2,5,9,11,12,15,20,-1,-.5,0,-11,-12,-20,.5,1e3,-2,-5,-9])
            what=random.choice(['corner','face','pole','clearface','clearcorner'])
            s=[random.uniform(.1,.5) for _ in range(6)]
            if what=='pole':  # face square to the axis, k eps under the pole
                hy=c-k*eps; t=random.uniform(.0005,.3); st=('?' )
                box=[-t*a*s[0],t*a*s[1],-s[2]*c,hy,-t*a*s[4],t*a*s[5]]
            elif what=='face':
                hx=a-k*eps; box=[-s[0]*a,hx,-s[1]*c,s[2]*c,-s[3]*a,s[4]*a]
                box[2:]=[-1e-3*c*s[1],1e-3*c*s[2],-1e-3*a*s[3],1e-3*a*s[4]]
            elif what=='corner':
                v=random.uniform(.1,1.4);ph=random.uniform(.1,1.4)
                p=[a*cos(v)*cos(ph),c*sin(v),a*cos(v)*sin(ph)]; n=[p[0]/a**2,p[1]/c**2,p[2]/a**2]; nn=sqrt(sum(x*x for x in n))
                q=[p[j]-n[j]/nn*k*eps for j in range(3)]
                box=[-s[0]*q[0],q[0],-s[1]*q[1],q[1],-s[2]*q[2],q[2]]
            elif what=='clearface':
                box=[a+k*eps,2*a,-s[0]*c,s[1]*c,-s[2]*a,s[3]*a] if random.random()<.5 else [-s[2]*a,s[3]*a,c+k*eps,2*c,-s[0]*a,s[1]*a]
            else:
                v=random.uniform(.1,1.4);ph=random.uniform(.1,1.4)
                p=[a*cos(v)*cos(ph),c*sin(v),a*cos(v)*sin(ph)]; n=[p[0]/a**2,p[1]/c**2,p[2]/a**2]; nn=sqrt(sum(x*x for x in n))
                q=[p[j]+n[j]/nn*k*eps for j in range(3)]
                box=[q[0],q[0]+a,q[1],q[1]+c,q[2],q[2]+a]
            Vb=M(box[1]-box[0])*M(box[3]-box[2])*M(box[5]-box[4])
            # signed clearances: corners in/out
            cs=[(x,y,z) for x in box[:2] for y in box[2:4] for z in box[4:]]
            sd=sdist([a]*8,[c]*8,[hypot(x,z) for x,_,z in cs],[y for _,y,_ in cs]); mx=float(max(sd))/eps
            # nearest pt of the box to centre in image norm decides clear
            cl=lambda lo,hi:max(lo,min(0,hi))
            near=(cl(*box[:2])/a)**2+(cl(*box[2:4])/c)**2+(cl(*box[4:])/a)**2
            inside=mx<0
            I=Vb if inside else (M(0) if near>=1 else None)
            for op in '-&r+':
                v=None if I is None else {'-':V-I,'&':I,'r':Vb-I,'+':V+Vb-I}[op]
                add(op,a,c,pl,[box],('any',v,V+Vb),f'{what} k={k} maxcorner {mx:.3g} near {near:.6g}')
if N<len(rows):
    ix=sorted(random.sample(range(len(rows)),N)); rows=[rows[i] for i in ix]; want=[want[i] for i in ix]
def hh_of(r,c):
    b=[float(x) for x in r.split('|')[1].split()]; return b[2] if b[3]>=2.9*c else b[3]
out=run(binp,'review_n4_bool::n4_bool',rows,eps,f'b{kind}{eps}{seed}')
tab=collections.Counter(); bad=[]
for r,o,(w,note,a,c,pl) in zip(rows,out,want):
    st,v,parts=w; ops=r.split()[0]; last=o.split(';')
    tail=[x.strip() for x in last if x.strip()][-1] if o.strip() else ''
    g=tail.split()[0] if tail else ''
    if ';' in o and g not in('OK',): 
        tail=o[o.rfind(' ;')+2:].strip() or tail; g=tail.split()[0]
    res=g
    if g=='ERR': res='ERR '+re.split(r'[_({]',tail.split()[1])[0]
    if kind=='slab' and st=='refuse': cls='inband'
    elif kind=='slab': cls='ok'
    else: cls=note.split()[0]
    tab[(cls,res)]+=1
    if g=='OK':
        f=tail.split(); 
        if f[2]=='NOVOL': bad.append(('novol',note,r[:150],tail[:200])); continue
        V=M(float(f[2])); pad=float(f[3])
        if v is None: bad.append(('built over a crossing',note,r,tail)); continue
        e=float(abs(V-v)); 
        if e>pad+1e-12*float(parts): bad.append((f'volume off {e:.3g} pad {pad:.2g} parts {float(parts):.3g}',note,r,tail,float(v)))
        if st=='refuse': bad.append(('built in band',note,r,tail,float(v)))
    elif g=='EMPTY':
        if v is None or v>max(1e-30, 0): bad.append(('empty',note,r,float(v) if v is not None else None))
    elif g=='ERR':
        if st=='ok' and kind=='slab' and g and 'Pcurve' in tail and 2*(c-abs(hh_of(r,c)))*a/c<=10.01*eps: tab['KNOWN cap near a long pole']+=1
        elif st=='ok': bad.append(('refused',note,r[:200],tail[:420]))
        if 'SAYS' in tail: tab['says '+tail.split('SAYS')[1].strip()[:90]]+=1
    else: bad.append((g,note,r,tail[:400]))
for k in sorted(tab,key=str): print(k,tab[k])
print(len(rows),'bad',len(bad),collections.Counter(' '.join(b[0].split()[:2]) for b in bad))
for b in bad[:int(sys.argv[6]) if len(sys.argv)>6 else 10]: print(b)
