import numpy as np, sys, os
from PIL import Image, ImageDraw, ImageFont
S=sys.argv[1]; OUT=sys.argv[2]; os.makedirs(OUT,exist_ok=True)
def load(n): return np.array(Image.open(f'{S}/{n}.png').convert('RGB')).astype(float)
def fit(xyz,uv):
    A=[]
    for (x,y,z),(u,v) in zip(xyz,uv):
        X=[x,y,z,1]
        A.append(X+[0]*4+[-u*c for c in X]); A.append([0]*4+X+[-v*c for c in X])
    P=np.linalg.svd(np.array(A,float))[2][-1].reshape(3,4)
    pr=proj(P,np.array(xyz,float)); e=np.abs(pr-np.array(uv)).max()
    print('worst residual px',round(float(e),2)); return P
def proj(P,X):
    h=np.c_[X,np.ones(len(X))]@P.T; return h[:,:2]/h[:,2:]
def circ(x,y,z,r):
    t=np.linspace(0,2*np.pi,65); return np.c_[x+r*np.cos(t),y+r*np.sin(t),np.full(65,z)]
C=[(10+20*i,10+20*j) for i in range(6) for j in range(6)]
Pp=fit([(0,0,8),(120,0,8),(120,120,8),(0,120,8),(0,0,0),(120,0,0),(120,120,0)],
       [(119.5,469),(526,619),(683,395),(363,322),(124,495),(525,648),(679.5,419)])
Pc=fit([(0,0,158),(120,0,158),(120,120,158),(0,120,158),(0,0,0),(120,0,0),(120,120,0),(0,0,150),(120,0,150)],
       [(177.5,268),(501,341),(638,232),(372,191),(229.5,628),(482,740),(597,563),(180,291),(501,367)])
BG=np.array([24,26,30.]); GREEN=(39,174,84); LINE=(255,176,64); K=3
F='/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
def scene(n,P,held,new,greens_at_new,labels,title,carry=(0,),how=None):
    a=load(n); h,w=a.shape[:2]
    r,g,b=a[...,0],a[...,1],a[...,2]
    green=(g>r+25)&(g>b+20)
    body=(np.abs(a-BG).max(2)>45)&~green
    body[:82]=False; body[:,845:]=False; body[710:,:100]=False; body[755:,730:]=False
    out=a.copy()
    if held: out[body]=BG+(a[body]-BG)*0.45
    if greens_at_new:      # the app redraws committed outlines at once: new diameter
        out[green&(np.arange(h)[:,None]>82)]=BG
    im=Image.fromarray(out.clip(0,255).astype('uint8')).resize((w*K,h*K),Image.LANCZOS)
    m=Image.fromarray((~body*255).astype('uint8')).resize((w*K,h*K))
    if greens_at_new:
        lay=im.copy(); d=ImageDraw.Draw(lay)
        L=[np.array([(0,0,0),(120,0,0),(120,120,0),(0,120,0),(0,0,0)],float)]
        L+=[circ(x,y,0,6 if i in new else 4) for i,(x,y) in enumerate(C)]
        for l in L: d.line([tuple(p*K) for p in proj(P,l)],fill=GREEN,width=2*K,joint='curve')
        im=Image.composite(lay,im,m)
    d=ImageDraw.Draw(im)
    if how:
        for dz in carry:
            for i in new:
                x,y=C[i]
                for z in ((0,20) if how=='tool' else (8,)):
                    d.line([tuple(p*K) for p in proj(P,circ(x,y,z+dz,6))],fill=LINE,width=int(1.6*K),joint='curve')
    f=ImageFont.truetype(F,13*K)
    if held:
        for (u,v),t in labels:
            box=d.textbbox((u*K,v*K),t,font=f); p=5*K
            d.rounded_rectangle((box[0]-p,box[1]-p,box[2]+p,box[3]+p),4*K,fill=(45,48,54),outline=(120,125,135),width=K)
            d.text((u*K,v*K),t,font=f,fill=(225,228,233))
    im=im.crop((90*K,175*K,720*K,750*K)); 
    c=Image.new('RGB',(im.width,im.height+34*K),(12,13,15)); c.paste(im,(0,34*K))
    ImageDraw.Draw(c).text((8*K,8*K),title,font=ImageFont.truetype(F,14*K),fill=(235,235,235)); return c.resize((c.width*2//K,c.height*2//K),Image.LANCZOS)
def grid(rows,name):
    w,h=rows[0][0].size; g=Image.new('RGB',(w*len(rows[0])+12*(len(rows[0])-1),h*len(rows)+12*(len(rows)-1)),(70,70,70))
    for j,r in enumerate(rows):
        for i,c in enumerate(r): g.paste(c,(i*(w+12),j*(h+12)))
    g.save(f'{OUT}/{name}.png'); print(name,g.size)
one={14}; al=set(range(36))
pl=[((330,300),'Subtract: working')]
cl=[((560,195),'copy 3: waiting for Subtract'),((545,322),'copy 2: waiting for Subtract'),((530,432),'copy 1: waiting for Subtract')]
cl=[((90+8,y),t) for y,t in ((330,'copy 3: waits for Subtract'),(462,'copy 2: waits for Subtract'),(575,'copy 1: waits for Subtract'))]
s=lambda *a,**k: scene('plate',Pp,*a,**k)
q=lambda *a,**k: scene('copies',Pc,*a,**k)
grid([[s(False,(),False,pl,'1  Finished, holes 8 mm (from the app)'),
       s(True,(),False,pl,'2  Held: faded and named, no lines'),
       s(True,one,False,pl,'3  One hole now 12 mm: its tool\'s edges',how='tool')],
      [s(True,al,False,pl,'4  All now 12 mm: the tools\' edges',how='tool'),
       s(True,one,False,pl,'5  One hole: a circle on the plate\'s face',how='face'),
       s(True,al,False,pl,'6  All: circles on the plate\'s face',how='face')]],'held-plate')
grid([[q(False,(),False,cl,'1  Finished, holes 8 mm (from the app)'),
       q(True,al,True,cl,'2  Held, all now 12 mm: no lines added')],
      [q(True,al,True,cl,'3  The tools\' edges, where the tools are',how='tool'),
       q(True,al,True,cl,'4  Circles carried to each copy',how='face',carry=(50,100,150))]],'held-copies')
