from lib import *
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
for s in (0,10,20,30,90,180):
  for x in (.72,.8,.9,1.,1.1,1.25):
    sc(f'cap_s{s}_x{x}',lambda d,s=s,x=x:S(d,ring(d,seam=s),box(d,(-3,x),(-3,3),(-1,1))))
  for x in (.8,.9,1.1):
    sc(f'capU_s{s}_x{x}',lambda d,s=s,x=x:U(d,ring(d,seam=s),box(d,(-3,x),(-3,3),(-1,1))))
    sc(f'capX_s{s}_x{x}',lambda d,s=s,x=x:X(d,ring(d,seam=s),box(d,(x,3),(-3,3),(-1,1))))
    sc(f'lug_s{s}_x{x}',lambda d,s=s,x=x:U(d,ring(d,seam=s),box(d,(x-1,x),(-1.2,1.2),(-.5,.5))))
