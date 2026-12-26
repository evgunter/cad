import re
src=open('arc.py').read().split("for deg in (90")[0]; exec(src)
for n in (2,3,4,6,8):
    sp,c=spans(2*math.pi,n); s=2*(1-c)
    report(f"360 quartic n={n}",[mulb(q,np.array([1,1+s/2,1])[:,None]) for q in sp],True)
# quintic full: z=(1-2t)+2i t(1-t); x+iy=z^2, w=|z|^2, times degree-1 one
a=np.array([1,0,-1.])[:,None]; b=np.array([0,1,0.])[:,None]
aa,bb,ab=mulb(a,a),mulb(b,b),mulb(a,b)
q=np.concatenate([aa-bb,2*ab,aa+bb],1); print("quartic single-span weights",q[:,2])
report("360 quintic one span",[mulb(q,np.array([1,1.])[:,None])],True)
