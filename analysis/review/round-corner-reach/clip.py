import sys; from run import *
P=dict(arch_clip=[(0,0,0),(1.8,0,0),(2,.2,0),(2,2,.5),(0,2,0)], arch_clip_half=[(0,0,0),(1.6,0,0),(2,.4,0),(2,2,.7),(0,2,0)], plain_clip=[(0,0,0),(1.8,0,0),(2,.2,0),(2,2,0),(0,2,0)],
 arch_house=[(0,0,0),(1.7,0,0),(2,.15,0),(2,2,.5),(0,2,0)], scoop_clip=[(0,0,0),(1.8,0,0),(2,.2,0),(2,2,-.4),(0,2,0)])
for k,V in P.items():
    l=.02
    while True:
        try: chain(V,l+.005); l+=.005
        except Exception: break
    for v in('chamfer','fillet'):
        o=[]
        for r in(.05,.08,.1,.12,.15,.2,.25,.3):
            if r>l: break
            try: w=blend(dict(V=V,r=r,verb=v),False); o.append('%g:%s'%(r,'ok' if w[0]=='OK' and w[2]=='ok' and 1 else re.sub(r'refused at .*?: ','',str(w[1]))[12:52]))
            except Exception as e: o.append(str(e)[:50])
        print(k,v,'limit %.3f'%l,o)
