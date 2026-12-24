exec(open("p4.py").read().split('print("== plate')[0])
def rr(doc,node):
    r=evaluate(doc).coincidences(node)
    for x in sorted(set((x.relation,x.site,str(x.rung),(x.residual or "")[:300]) for x in r)): print("    ",x)
    print("    unproven:",sum("oincid" in str(f.check) for f in run_checks(doc,evaluate(doc)).findings))
def mk(op, tilt, foot_on):
    doc=Doc(); bolt=block(doc); plate=slab(doc,(10,12),(0,1),1)
    ca=doc.place(bolt,doc.world,Placed.identity()); cb=doc.place(plate,doc.world,Placed.identity())
    pair=doc.insert(Node.assemble([ca,cb]))
    ang=[MateValue(Coord.spin("x"),0.3*rad),MateValue(Coord.slide("z"),0.7*m)] if tilt else [MateValue(Coord.slide("x"),1*m)]
    copy=doc.place(pair,doc.world,Placed.unmated(ang))
    ev=evaluate(doc)
    P=lambda: doc.pick(copy,[doc.output(ca)])
    bn=ev.all_faces(bolt); nn={n:normal(ev,bolt,n) for n in bn}
    base=[n for n in bn if nn[n][2]<-.5][0]; side=[n for n in bn if nn[n][0]>.5]
    es=[e for e in ev.all_edges(bolt) if abs(ev.edge_frame(bolt,e).axis[2])>.5 and abs(ev.edge_frame(bolt,e).origin[0].meters-4)<1e-9]
    pl=PoseDef.plane(P(),base)
    if op=="draft": part=doc.insert(Node.draft(P(),side,pl,RoleRead(PoseDef.flip(pl),"normal"),2*deg))
    if op=="fillet": part=doc.insert(Node.fillet(P(),0.2*m,es))
    if op=="chamfer": part=doc.insert(Node.chamfer(P(),0.2*m,es))
    foot=slab(doc,(1,3),(1,2),0.5); ev=evaluate(doc)
    # the foot is mated either to the part's base, or to the copy's own base
    on = PoseDef.plane(part,[n for n in ev.all_faces(part) if '"Cap":"Start"' in n][0]) if foot_on=="part" else pl
    mate=Mate(PoseDef.plane(foot,cap(ev,foot,1)),on,sense=MateSense.Opposed)
    fc=doc.place(foot,doc.space(part),Placed.of(doc,[mate],[MateValue(Coord.slide("x"),0*m),MateValue(Coord.slide("y"),0*m)]))
    return doc,doc.insert(Node.union([part,fc]))
for tilt in (False,True):
  for on in ("part","copy"):
    for op in ("fillet","draft"):
      print("tilt" if tilt else "slide",on,op)
      try:
        doc,u=mk(op,tilt,on); print("   vol",volume(doc,u)); rr(doc,u)
      except Exception as e: print("   EXC",type(e).__name__,str(e)[:400])
