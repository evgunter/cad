import random, sys, mpmath as mp, math
mp.mp.dps=60
random.seed(7)
def truth(t):
    i=0;x=y=mp.mpf(0);hx=hy=None;ans=None
    F=lambda k: mp.mpf(float(t[k]))
    while i<len(t):
        o=t[i]
        if o=='at': x,y=F(i+1),F(i+2);i+=3
        elif o=='tw':
            a,b=F(i+1),F(i+2);n=mp.sqrt(a*a+b*b);hx,hy=a/n,b/n;i+=3
        elif o=='an': hx,hy=mp.cos(F(i+1)),mp.sin(F(i+1));i+=2
        elif o=='as':
            m=int(t[i+1]);a=sum((F(i+2+q) for q in range(m)),mp.mpf(0));hx,hy=mp.cos(a),mp.sin(a);i+=2+m
        elif o=='tu':
            c,s=mp.cos(F(i+1)),mp.sin(F(i+1));hx,hy=hx*c-hy*s,hx*s+hy*c;i+=2
        elif o=='ln': x+=hx*F(i+1);y+=hy*F(i+1);i+=2
        elif o=='ay':
            g=(F(i+1)-y)/hy;x+=hx*g;y=F(i+1);ans=(x,y,g);i+=2
        else: i+= 3 if o=='to' else 1
    return ans
cases=[]
def add(n,t):
    t=[str(v) for v in t]; a=truth(t); cases.append((n,t,a))
R=lambda v:repr(float(v))
def close(x): return ['to',R(x),'-990','to','-950','-990','hm']
def trav(n,y0,fall,spread,legs=20,L=(40,90),deflect=False,last=60,tag=''):
    for k in range(n):
        t=['at','-900',R(y0)];x,y=-900.,y0; prev=None;ds=[]
        for j in range(legs):
            b=round(random.uniform(-spread,spread),4 if spread>1 else 5) # degrees
            if spread<1: b=-abs(b)
            l=round(random.uniform(*L),3)
            r=math.radians(b)
            ds.append(R(r-prev) if prev is not None else R(r))
            if deflect==2: t+=['as',len(ds)]+ds
            elif deflect and prev is not None: t+=['tu',R(r-prev)]
            else: t+=['an',R(r)]
            prev=r
            t+=['ln',R(l)]; x+=l*math.cos(r);y+=l*math.sin(r)
        tgt=round(y-last/fall,3)
        if abs(tgt-y)<1e-4: continue
        t+=['tw',str(fall),'-1','ay',R(tgt)]
        t+=close(x+last+5)
        add(f"{tag}#{k}",t)
trav(40,0,200,45,tag='trav20_bearing_1:200')
trav(40,0,5000,45,tag='trav20_bearing_1:5000')
trav(40,0,5000,45,legs=8,L=(90,200),tag='trav8_bearing_1:5000')
trav(40,0,10000,45,tag='trav20_bearing_1:10000')
trav(40,500,5000,45,L=(40,80),deflect=True,tag='trav20_deflect_1:5000_at500')
trav(40,500,5000,45,L=(40,80),deflect=2,tag='trav20_deflect_SUMMED_1:5000_at500')
trav(40,0,1000,45,L=(40,80),deflect=True,tag='trav20_deflect_1:1000')
trav(40,0,200,45,L=(40,80),deflect=True,tag='trav20_deflect_1:200')
trav(40,0,1000,45,legs=6,L=(100,200),deflect=True,tag='trav6_deflect_1:1000')
trav(40,600,5000,.03,legs=8,L=(90,110),tag='canal8_1:5000_at600')
trav(40,600,10000,.012,legs=8,L=(90,110),tag='canal8_1:10000_at600')
trav(40,0,5000,45,legs=20,L=(.04,.09),last=.06*50,tag='part_mm_1:5000')
trav(40,0,1000,45,legs=20,L=(40,90),tag='trav20_bearing_1:1000')
# B's: 40 turns of 45 then a steep leg (zig-zag staircase: 45 and -45 alternately, and an all-one-way coil can't close simply)
for m in (10,20,40):
    t=['at','-900','0','tw','1','0','ln','5']
    for j in range(m): t+=['tu',R((1 if j%2==0 else -1)*math.pi/4),'ln','5']
    t+=['tu',R(-math.pi/4),'ay','-20']+close(500); add(f'zigzag{m}_45deg_steep',t)
# diag 900 then 1:5000
for fall in (1000,5000,10000):
    x=540;y=720
    add(f'diag900_1:{fall}',['at','0','0','tw','.6','.8','ln','900','tw',str(fall),'1','ay',R(720+200/fall)]+close(745))
# 30 eps
add('spike_len_1e-5',['at','0','0','tw','.6','.8','ln','913.7','tw','.3','-1.0','ln',R(.8*913.7*math.sqrt(1.09)-1e-3),'tw','1','1e-5','ay',R(2e-3)]+['to','900','-990','to','0','-990','hm'])
if __name__=='__main__':
    if sys.argv[1]=='gen':
        open('cases.txt','w').write('\n'.join(n+' '+' '.join(t) for n,t,_ in cases))
    else:
        T={n:a for n,_,a in cases}; agg={}
        for l in open(sys.argv[2]):
            if 'OUT ' not in l: continue
            n,f,i=l[l.index('OUT ')+4:].strip().split(' | '); 
            g=agg.setdefault(n.split('#')[0],[])
            tx=T[n][0]
            if f.startswith('ERR') or i.startswith('ERR'): g.append((f[:150] if f.startswith('ERR') else 'ok', i[:200])); continue
            f=float(f);lo,hi=map(float,i.split()); assert lo<=tx<=hi
            g.append((float(abs(mp.mpf(f)-tx))*1e9,max(hi-f,f-lo)*1e9))
        for k,g in agg.items():
            ok=[x for x in g if not isinstance(x[1],str)]; bad=[x for x in g if isinstance(x[1],str)]
            if ok:
                e=sorted(x[0] for x in ok);w=sorted(x[1] for x in ok)
                print(f"{k:32s} n={len(ok):3d} err med {e[len(e)//2]:.2g} max {e[-1]:.2g} | encl med {w[len(w)//2]:.3g} min {w[0]:.3g} max {w[-1]:.3g} | >1e: {sum(v>1 for v in w)} >9e: {sum(v>9 for v in w)}")
            if bad: print(k,'bad',len(bad),bad[0])
