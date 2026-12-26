# as stepform.py, but tangent arcs written Sweep{r, side, angle}: the turn is a literal of the step; last arc of a loop is End{Start}
import sys;N=int(sys.argv[1]);sys.argv[1]='0'
exec(open('stepform.py').read().split("rng=np.random")[0])
def sw(p,h,R,a):c=p+R*np.array([-np.sin(h),np.cos(h)]);h2=h+a;return c-R*np.array([-np.sin(h2),np.cos(h2)]),h2   # R>0 left; right uses R<0,a<0
def slotS(x): # p1,h,l0,r,a,l
    p1,h,l0,r,a,l=x[:2],x[2],x[3],x[4],x[5],x[6];p2=p1+l0*rot(h);p3,h2=sw(p2,h,r,a);p4=p3+l*rot(h2);h3,f,c=arc(p4,h2,p1)
    n=np.array([-np.sin(h),np.cos(h)]);return [h,h2,h3-h],[p1[0],p1[1],np.dot(p3-p1,n),l0],[f],[l0,r,a,l]
def rrS(x):
    p=x[:2];h=x[2];cur=p+x[3]*rot(h);A=[h];hh=h;ls=[x[3]]
    for i in range(3):
        R,a,l=x[4+3*i:7+3*i];cur,hh=sw(cur,hh,R,a);A.append(hh);cur=cur+l*rot(hh);ls+=[R,a,l]
    he,f,c=arc(cur,hh,p);A.append(he-h);return A,[p[0],p[1],x[3],x[6],x[4],x[7],x[10]],[f],ls,[(f,c)]
def chS(x):
    p0,h,l0,R1,a1,l1,R2,a2,l2=x[:2],x[2],*x[3:]
    return [h,a1,a2],[p0[0],p0[1],l0,l1,l2,R1,R2],[],[l0,R1,a1,l1,R2,a2,l2]
# rounded corners by the unknown common radius: width fixed, straight runs fixed
SK={'slot':(slotS,np.array([0,0,0,60,6,pi,60.]),None),'rrect':(rrS,np.array([0,0,0,80,10,pi/2,40,10,pi/2,80,10,pi/2,40.]),'r'),'chain':(chS,np.array([0,0,0,30,20,1.,25,15,.8,20.]),None)}
ISA={'slot':[2,5],'rrect':[2,5,8,11],'chain':[2,5,8]}
rng=np.random.default_rng(1)
for name in SK:
    xs=SK[name][1]
    for share in(.05,.10,.20):
        res=dict(meant=0,other=0,wall=0);bw=0;bo=0;keep=0;mend=0
        for _ in range(N):
            while 1:
                s=np.full(len(xs),share*EXT[name]);s[ISA[name]]=share*pi
                x0=xs+rng.uniform(-1,1,len(xs))*s
                if min(measures(name,x0)[4])>0:break
            y,t=follow(name,x0,True);bad=any(np.sign(measures(name,x0)[3])!=np.sign(measures(name,xs)[3]))
            if y is None:res['wall']+=1;bw+=bad
            elif np.abs(y-xs).max()<1e-4*EXT[name]:res['meant']+=1;mend+=bad
            else:res['other']+=1;bo+=bad;keep+=all(np.sign(measures(name,x0)[3])==np.sign(measures(name,y)[3]))
        print(name,f'{share:.0%}',res,'of other, closing arc drawn the wrong way',bo,'; of walls',bw,'; other keeps drawn turn',keep,'; mended',mend,flush=True)
