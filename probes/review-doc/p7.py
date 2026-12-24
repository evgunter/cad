exec(open("p4.py").read().split('print("== plate')[0])
def rr(doc,node):
    r=evaluate(doc).coincidences(node)
    for x in sorted(set((x.relation,x.site,str(x.rung),(x.residual or "")[:260]) for x in r)): print("    ",x)
print("== two members of one family of heights 2 + j*s, s = 0: caps flush by value only")
def fam(kind,s=0.0):
    doc=Doc(); doc.apply(DocEdit.declare_var(VarName("s"),FreeVar.length(s*m)))
    out=doc.insert(Node.polygon([(Formula.length_in(a,m),Formula.length_in(b,m)) for a,b in [(0,0),(4,0),(4,3),(0,3)]]))
    with doc.each(2,name=VarName("j")) as j:
        x=doc.insert(Node.extrude(out, doc.parse_formula("2 m + scalar(j) * s")))
    parts=[]
    for i in (0,1):
        c=doc.place(x[i],doc.world,Placed.identity()); ev=evaluate(doc)
        if kind=="raw": parts.append(x[i]); continue
        nm=lambda ns: {n:normal(ev,c,n) for n in ns}
        fr=nm(ev.all_faces(c)); names=ev.select(x[i],Selector.of(FACES))
        if i==1 and kind=="draft": print("   ",names[:2],"\n   ",list(fr)[:2])
        und=lambda n: __import__("json").dumps(__import__("json").loads(n)["path"][0]["Member"]["of"],separators=(",",":"))
        fr={und(n):v for n,v in fr.items()}
        side=[n for n,nn in fr.items() if nn[0]>.5]; bt=[n for n,nn in fr.items() if nn[2]<-.5][0]
        pl=PoseDef.plane(x[i],bt)
        if kind=="draft": parts.append(doc.insert(Node.draft(x[i],side,pl,RoleRead(PoseDef.flip(pl),"normal"),2*deg)))
        if kind=="fillet":
            es=[und(e) for e in ev.all_edges(c) if abs(ev.edge_frame(c,e).axis[2])>.5 and abs(ev.edge_frame(c,e).origin[0].meters-4)<1e-9]
            parts.append(doc.insert(Node.fillet(x[i],0.2*m,es)))
        if kind=="shell": parts.append(doc.insert(Node.shell(x[i],0.2*m,[bt])))
        if kind=="split": 
            h=doc.insert(Node.split(x[i],PoseDef.slide(pl,RoleRead(pl,"normal"),-1*m))); parts.append([o for o in doc.outputs(h)][UP_I])
    u=doc.insert(Node.union(parts)) if DIRECT else doc.insert(Node.union([doc.place(p,doc.world,Placed.identity()) for p in parts]))
    return doc,u
UP_I=0
for DIRECT in (True,False):
  for k in ("raw","fillet","shell","draft"):
    print("DIRECT" if DIRECT else "PLACED",k)
    try:
        doc,u=fam(k); print("   vol",volume(doc,u)); rr(doc,u)
        print("   unproven:",sum("oincid" in str(f.check) for f in run_checks(doc,evaluate(doc)).findings))
        doc,u=fam(k,0.5); print("   s=0.5 vol",volume(doc,u))
    except Exception as e:
        print("   EXC",type(e).__name__,str(e)[:300])
