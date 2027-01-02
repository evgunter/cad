from fuzz import *
import os
def cmpi(ps,label,eps='1e-9',every=1):
    H,B=run('head',ps,'interval',every,eps),run('base',ps,'interval',every,eps)
    miss=0;n=0;ratio=[];ref_=[0,0]; un=0
    for p,h,b in zip(ps,H,B):
        fh,fb=h[-1][0]=='R',b[-1][0]=='R'; ref_[0]+=fh;ref_[1]+=fb
        rf=ref(p); hb={x[0]:x for x in b if x[0]!='R'}
        for x in h:
            if x[0] in('R','N'): continue
            n+=1; X,Y=rf[x[0]]
            if not(x[1]<=X<=x[2] and x[3]<=Y<=x[4]): miss+=1
            if x[0] in hb:
                y=hb[x[0]]; wh=max(x[2]-x[1],x[4]-x[3]);wb=max(y[2]-y[1],y[4]-y[3])
                if wb>0: ratio.append((wh/wb,wh,wb,x[0],p))
    ratio.sort(key=lambda t:t[0]); q=[ratio[int(f*(len(ratio)-1))][0] for f in(0,.01,.1,.5,.9,.99,1)]
    print(label,'corners',n,'missed',miss,'refused',ref_,'width head/base quantiles',' '.join('%.2g'%v for v in q)); t=ratio[-1]; print('   widest ratio: %.2e vs %.2e'%t[1:3],t[4][:5] if len(t[4])<8 else len(t[4]))
    wide=[t for t in ratio if t[1]>1e-10 and t[0]>1.5]; wide.sort(key=lambda t:-t[0]); 
    if wide: print('   head>1.5x and >1e-10 wide:',len(wide),['%.1e/%.1e'%t[1:3] for t in wide[:4]])
if __name__=='__main__':
    r=random.Random(11); ps=[gen(r,r.choice(['lines','mix'])) for _ in range(2000)]
    os.environ.pop('BOX',None); cmpi(ps,'points')
    for h in ('1e-9','1e-6','1e-4'): os.environ['BOX']=h; cmpi(ps,'boxed '+h)
    for h in ('1e-6','1e-3'):
        os.environ['BOX']=h
        for sw in (0.01,.5,1,math.pi/2,2,3,math.pi,4,5,6,6.27):
            p=[[ 'P 0 0','W 1 0',f'S 1.5 L {sw!r}']]; o={w:run(w,p,'interval')[0][-1] for w in('head','base')}
            print(h,'sweep %.3f'%sw,*['%s %s'%(w,('dx %.2e dy %.2e'%(v[2]-v[1],v[4]-v[3]) if v[0]!='R' else v)) for w,v in o.items()])
