from mut import *
import glob,collections
seen=collections.Counter(); o=open('bend/list.tsv','w')
for g in sorted(glob.glob('g9/[0-9]*.step')+['hyp/a20-spl-lab-z0.step','hyp/a7-spl-lab-z0.step']):
    if 'back' in g: continue
    f=F(g); A=f.adj()
    for e in f.edges():
        s=[("N" if "B_SPLINE_SURFACE" in f.r[x] else f.kind(x)) for _,x in A[e]]
        if len(s)<2 or 'N' in s: continue
        a=args(f.r[e]); k=f.curve3(ref(a[3])); ck=f.kind(k)
        if f.spline(k) is not None and ck!='': pass
        pa,pb=f.vert(ref(a[1])),f.vert(ref(a[2]))
        t=np.linspace(0,1,41)
        if ck=='LINE': X=pa+(pb-pa)*t[:,None]; n=np.cross(pb-pa,[.3,.5,.8])
        elif ck=='CIRCLE':
            q=args(f.r[k]); ax=args(f.r[ref(q[1])]); c=f.pt(ref(ax[1])); z=f.pt(ref(ax[2])); z/=np.linalg.norm(z); r=float(q[2])
            x=(pa-c)/np.linalg.norm(pa-c); y=np.cross(z,x); sg=1 if '.T.' in a[4] else -1; y=y*sg
            th=np.arctan2((pb-c)@y,(pb-c)@x)%(2*np.pi) or 2*np.pi
            if th<1e-6: th=2*np.pi
            t=np.linspace(0,1,161); X=c+r*(np.cos(th*t)[:,None]*x+np.sin(th*t)[:,None]*y); n=z
        else: continue
        key=(ck,)+tuple(sorted(s))
        if seen[key]>=3: continue
        seen[key]+=1; n=n/np.linalg.norm(n)
        for h in(3e-9,5e-8,1e-3):
            f=F(g); B=X+h*(np.sin(np.pi*t)**2)[:,None]*n; putcurve(f,e,fitc(B)); p='bend/%s-%d-%g.step'%(os.path.basename(g)[:-5],e,h); save(f,p); o.write('%s\t%s\t%g\n'%(p,'/'.join(key),h))
print(seen)
