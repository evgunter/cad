from more_base import *
def slot(doc,q=1.0):
    p=box(doc,3,2,1)
    o=Open.at((L(-1),L(-.5))).line_to((L(1),L(-.5))).tangent().arc_to(End((L(1),L(.5)))).tangent().line(L(2)).tangent().arc_to(End(Start.arrives_tangent()))
    s=doc.insert(Node.extrude(doc.insert(Node.profile(o)),L(3))); return sub(doc,p,at(doc,s,p,z=-1))
def conebore(doc):
    p=box(doc,2,2,1); return sub(doc,p,stand(doc,rev(doc,[(0,-2),(1.25,-2),(0.25,2),(0,2)]),p))
for psi in(.4,1.2,-.3):
    run(f'slot on an arc {psi}',slot,(1,0),.5,0,psi,.4); run(f'slot at a tangent joint {psi}',slot,(1,0),.5,0,psi,math.pi/2); run(f'cone bore {psi}',conebore,(0,0),.75,0,psi,.4)
# names with the seam elsewhere, and through a mirror
def names(ph,n=2,psi=.3,phi=.4,mir=False,e=0.0):
    doc=Doc(); b=PARTS['bore'][0](doc,n,ph); f=b
    if mir: f=doc.insert(Node.mirror(b,knife(doc,b,(0,0),1,.3,.0,.0)))
    t=doc.insert(Node.split(b,knife(doc,b,(0,0),1-e,0,psi,phi))); ev=evaluate(doc); out=[]
    for k in(0,1):
        o=doc.output(t,k); out.append(sorted(re.sub(r'"\d+:[0-9a-f]+"','#',str(v)) for v in ev.all_vertices(o) if 'CrossingVertex' in str(v)[:110]))
    return out
A=names(1.4); 
for ph in(1.0,2.5,.6): print('seam at',ph,'crossing names alike',names(ph)==A)
print('further in: pinched half alike',names(1.4,e=.01)[1]==A[1],'| other half',len(names(1.4,e=.01)[0]),'vs',len(A[0]))
# split the pinched half again: through the touch, and beside it
doc=Doc(); b=PARTS['bore'][0](doc,2,1.4); t=doc.insert(Node.split(b,knife(doc,b,(0,0),1,0,.3,.4))); o=doc.output(t,1)
for tag,k in(('through the touch, upright radial',None),('beside it',.2)):
    fr=placing.axes_at((0,0,0),(math.cos(.4),math.sin(.4),0),(0,0,1)) if k is None else placing.axes_at((0,0,k),(1,0,0),(0,1,0))
    d=doc.insert(Node.datum(doc.space(b),Placed.unmated(placing.moves(doc,fr)))); t2=doc.insert(Node.split(o,RoleRead(doc.output(d,0),"xy"))); ev=evaluate(doc)
    try:
        for h in ev.value(t2).split(): h.validate(); print('  again,',tag,meshcheck(h,.05,'')[1:])
    except Exception as e: print('  again,',tag,'REF',str(e)[:300])
