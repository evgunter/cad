exec(open("p4.py").read().split('print("== plate')[0])
print("== a neutral plane that is not level: the wall x=4 turns about its own line on it")
t=0.2
for a in (2,-2):
    doc=Doc(); box=block(doc); ev=evaluate(doc); w=[f for f in upright(doc,box) if normal(ev,box,f)[0]>.5]
    top=PoseDef.plane(box,cap(ev,box,1)); up=RoleRead(top,"normal")
    # a tilted plane: a wedge's slope, unioned nowhere, read off the same body through a chamfered one
    edges=[e for e in ev.all_edges(box) if abs(ev.edge_frame(box,e).axis[0])>.5 and abs(ev.edge_frame(box,e).origin[2].meters-2)<1e-9]
    c=doc.insert(Node.chamfer(box,0.5*m,edges[:1])); ev=evaluate(doc)
    sl=[f for f in ev.all_faces(c) if .1<abs(normal(ev,c,f)[2])<.9][0]; fr=ev.face_frame(c,sl)
    wc=[f for f in ev.all_faces(c) if normal(ev,c,f)[0]>.5]
    tp=[f for f in ev.all_faces(c) if normal(ev,c,f)[2]>.99][0]
    n=doc.insert(Node.draft(c,wc,PoseDef.plane(c,sl),RoleRead(PoseDef.plane(c,tp),"normal"),a*deg)); ev=evaluate(doc)
    o=[x.meters for x in fr.origin]; N=fr.axis
    g=ev.face_frame(n,wc[0]); go=[x.meters for x in g.origin]; gn=normal(ev,n,wc[0])
    # points of x=4 on the slope plane: N.(p-o)=0
    pts=[]
    for y in (0.3,2.0):
        z=o[2]-(N[0]*(4-o[0])+N[1]*(y-o[1]))/N[2]; pts.append((4,y,z))
    print(a,"off the turned wall:",[abs(sum(gn[i]*(p[i]-go[i]) for i in range(3))) for p in pts],"angle with pull (deg):",math.degrees(math.asin(gn[2])),"ny",gn[1])
print("== recourse for a wall leaning out"); 
