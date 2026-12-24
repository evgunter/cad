exec(open("p1.py").read().split('print("== pocket')[0])
print("== refusals from real geometry")
def tall(doc, pocket_z):
    base = slab(doc, (0,10), (0,3), 20)
    tool = slab(doc, (9.8, 9.9), (1,2), pocket_z[1]-pocket_z[0])
    return doc.insert(Node.subtract(base, against(doc, base, tool, Frame.translation((0*m,0*m,pocket_z[0]*m)))))
for name, zz in [("pocket", (19.0, 21.0)), ("void", (18.0, 19.0))]:
    doc = Doc(); part = tall(doc, zz); ev = evaluate(doc)
    wall = [f for f in upright(doc, part) if normal(ev, part, f)[0] > .9 and abs(ev.face_frame(part, f).origin[0].meters-10)<1e-9]
    n = draft(doc, part, wall, 0.0, math.degrees(math.atan(0.05))*deg)
    show(f"passes a whole {name}", lambda: evaluate(doc).value(n))
doc = Doc(); part = tall(doc, (19.0, 21.0)); ev = evaluate(doc)
wall = [f for f in upright(doc, part) if normal(ev, part, f)[0] > .9 and abs(ev.face_frame(part, f).origin[0].meters-10)<1e-9]
for t in (0.1/19, 0.1/20, 0.2/20, 0.1/19*(1+1e-9)):
    n = draft(doc, part, wall, 0.0, math.atan(t)*rad)
    show(f"touching tan={t:.6f}", lambda: evaluate(doc).value(n))
# sweeps past: narrow box to a ridge
doc = Doc(); b = slab(doc, (0,1),(0,3),20)
show("ridge", lambda: evaluate(doc).value(draft(doc, b, upright(doc,b), 0.0, 2*deg)))
show("89.9 deg", lambda: evaluate(doc).value(draft(doc, b, upright(doc,b), 0.0, 89.9*deg)))
# curved
doc = Doc(); b = block(doc)
circ = None
