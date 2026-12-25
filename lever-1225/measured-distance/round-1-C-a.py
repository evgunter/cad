import numpy as np
eps=1e-9;K=10
def say(h): return 'reads' if h<=eps else ('not parallel' if h>K*eps else 'undecided')
def circ(r,phase=0,n=7200): 
    t=np.arange(n)/n*2*np.pi+phase; return np.c_[r*np.cos(t),r*np.sin(t)]
def sq(h,cx=0,cy=0,hy=None): 
    hy=hy or h; return np.array([[cx+a*h,cy+b*hy] for a in(-1,1) for b in(-1,1)])
def rng(S,u): v=S@u; return v.min(),v.max()
def half(S,g): lo,hi=rng(S,np.array(g)); return (hi-lo)/2
u=np.array([1.,0])
print('disc rate x, turned/extruded (mm/rad)',[tuple(1e3*x for x in rng(np.r_[circ(.05,p),sq(.05)],u)) for p in(0,1.1)])
h,c=.05,1e-4
ch=np.array([(-h,-h),(h,-h),(h,h-c),(h-c,h),(-h,h)])
print('chamfer',rng(np.r_[sq(h),ch],u), 'chamfered face alone, diagonal lean',rng(ch,np.array([1,1])/2**.5),rng(sq(h),np.array([1,1])/2**.5))
for t in(8e-9,1.4e-8,2.1e-8,1e-6): 
    print('flange lean',t,'ball .1:',say(t*.1),'| distance both',say(half(np.r_[circ(.05),sq(.0005)],[t,0])),'| gap over plate',say(half(sq(.0005),[t,0])),'| gap over flange',say(half(circ(.05),[t,0])))
print('cap 10mm 4.1e-8',half(sq(.005),[4.1e-8,0])/eps, say(half(sq(.005),[4.1e-8,0])),'at .3 m on main',say(4.1e-8*.3))
print('cap over 100 mm wall, both',half(sq(.05),[4.1e-8,0])/eps)
t=1.75e-8 # 1e-6 deg
beam=sq(1.0,0,0,.01); boss=sq(.005,.99,0)
print('beam: both',half(np.r_[beam,boss],[t,0])/eps,'boss',half(boss,[t,0])/eps,'roll about long axis',half(beam,[0,t])/eps,'ball',t*1.0/eps)
# pins
for L in(.02,.03):
  print('pins L',L,'half var/eps',1e-6*L/2/eps, say(1e-6*L/2))
a0,da=np.zeros(3),np.array([0,0,1.]); b0=np.array([.01,0,0]); th=1e-6; db=np.array([-np.sin(th),0,np.cos(th)])
n=np.cross(da,db); print('common perp',abs((b0-a0)@n)/np.linalg.norm(n),'meets at m',.01/np.tan(th))
# two pads 10mm, 2 m apart, lean 1e-7
t=1e-7;P=sq(.005);Q=sq(.005,2.0)
print('pads: own',half(Q,[t,0])/eps,'the two gaps differ by eps x',t*2.0/eps,'both',half(np.r_[P,Q],[t,0])/eps)
# 100 mm plate, 0.001 deg
t=np.radians(.001); print('0.001deg over 100mm varies +- um',t*.05*1e6)
# rim cylinder 1 mm tall r=50: ball vs window, lean 5e-8
t=5e-8;print('rim ball',t*.05/eps,'window',t*.0005/eps)
# lean range -> chamber
print('lean at which 100mm disc stops reading',eps/.05,'rad; at 50mm/rad moves',.05*eps/.05)
