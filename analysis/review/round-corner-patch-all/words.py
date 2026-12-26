from rp import *
def sel(doc,b,pick):
    ev=evaluate(doc); E=[]
    for e in ev.all_edges(b):
        f=ev.edge_frame(b,e); o=[num(c) for c in f.origin]; a=[float(q) for q in f.axis]; k=pick(o,a,f.u_ref is not None)
        if k: E.append((k,e))
    return E
def tryb(doc,b,E,r,kind=Node.fillet,q=''):
    n=doc.insert(kind(b,L(r),E)); ev=evaluate(doc)
    try: O=ev.value(n).body(); O.validate_geometric(); print('  ',q,'builds, volume moved %.6f'%(vol(O)-vol(ev.value(b).body())),meshcheck(O,.02,'')[1:])
    except Exception as e: print('  ',q,'REF',re.sub(r'^\w+ \w+ failed: ','',str(e))[:520])
H=[(1,0,1.0),(-1,0,0)]
def boss():
    doc=Doc(); h=poly(doc,[(-4,-4),(4,-4),(4,4),(-4,4)],1.0); b=doc.insert(Node.union([h,at(doc,doc.insert(Node.extrude(prof(doc,H),L(1.5))),h,z=.5)])); return doc,b
print('1 boss foot, flat-sided'); doc,b=boss(); E=sel(doc,b,lambda o,a,c:('up' if not c and abs(a[2])>.9 and abs(abs(o[0])-1)<1e-9 and abs(o[1])<1e-9 else 'foot' if abs(o[2]-1)<1e-9 and (c or abs(o[1])<1e-9) else None))
print('  ',collections.Counter(k for k,_ in E)); U=[e for k,e in E if k=='up']; F=[e for k,e in E if k=='foot']
tryb(doc,b,U+F,.1,q='all'); tryb(doc,b,F+U[:1],.1,q='foot and one upright'); tryb(doc,b,F,.1,q='the uprights left out'); tryb(doc,b,U,.1,q='uprights alone'); tryb(doc,b,F+U,.1,Node.chamfer,'all, chamfer')
print('1b half disc bulging from a block'); doc=Doc(); h=poly(doc,[(-3,-3),(3,-3),(3,0),(-3,0)],1.0); b=doc.insert(Node.union([h,at(doc,doc.insert(Node.extrude(prof(doc,[(.98,-.5,0),(1,0,1.0),(-1,0,0),(-.98,-.5,0)]),L(1.0))),h)]))
E=sel(doc,b,lambda o,a,c:('up' if not c and abs(a[2])>.9 and abs(abs(o[0])-1)<1e-9 and abs(o[1])<1e-9 else 'arc' if abs(o[2]-1)<1e-9 and c else 'line' if abs(o[2]-1)<1e-9 and abs(o[1])<1e-9 and abs(a[0])>.9 else None)); print('  ',collections.Counter(k for k,_ in E)); U=[e for k,e in E if k=='up']; F=[e for k,e in E if k!='up']
tryb(doc,b,U+F,.1,q='all'); tryb(doc,b,F,.1,q='left out')
print('2 chamfer of all'); doc=Doc(); b=doc.insert(Node.extrude(prof(doc,H),L(1.0))); E=sel(doc,b,lambda o,a,c:'up' if not c and abs(a[2])>.9 else 'top' if abs(o[2]-1)<1e-9 else None); U=[e for k,e in E if k=='up']; T_=[e for k,e in E if k=='top']; tryb(doc,b,U+T_,.1,Node.chamfer,'all'); tryb(doc,b,T_,.1,Node.chamfer,'top alone')
print('3 near the largest'); 
for r in(.46,.47,.49): tryb(doc,b,U+T_,r,q='r %g'%r)
print('4 hole through the round wall'); c=cyl(doc,.12,4); fr=placing.axes_at((0,-2,.5),(1,0,0),(0,0,1)); b2=sub(doc,b,doc.place(c,doc.space(b),Placed.unmated(placing.moves(doc,placing.axes_at((0,3,.5),(1,0,0),(0,0,1)))))); 
E=sel(doc,b2,lambda o,a,c:'up' if not c and abs(a[2])>.9 else 'top' if abs(o[2]-1)<1e-9 and (not c or abs(a[2])>.9) else None); print('  ',collections.Counter(k for k,_ in E)); U=[e for k,e in E if k=='up']; T_=[e for k,e in E if k=='top']; tryb(doc,b2,U+T_,.1,q='all'); tryb(doc,b2,T_,.1,q='top alone')
