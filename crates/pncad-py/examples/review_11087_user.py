import math, pncad
from pncad import *
doc = Doc("rv")
L = lambda x: Formula.length_in(x, m)
ext = lambda prof, h: doc.insert(Node.extrude(doc.insert(prof), L(h)))
box = lambda w, d, h: ext(Node.polygon([(L(x), L(y)) for x, y in [(0,0),(w,0),(w,d),(0,d)]]), h)
plate, block = box(4, 3, 1), box(1, 1, 1)
bolt = ext(Node.profile(circle((0*m, 0*m), 0.5*m)), 2)
rect = Open.at((0*m,0*m)).line_to((4*m,0*m)).line_to((4*m,3*m)).line_to((0*m,3*m)).line_to(Start)
holed = ext(Node.profile([rect, circle((2*m, 1.5*m), 0.5*m)]), 1)
ev = evaluate(doc)
def face(b, n, near=None):
    out = []
    for f in ev.all_faces(b):
        if ev.face_carrier_kind(b, f) != SurfaceKind.Plane: continue
        fr = ev.face_frame(b, f)
        s = 1 if fr.sense else -1
        if all(abs(float(a)*s - c) < 1e-9 for a, c in zip(fr.axis, n)): out.append(f)
    assert len(out) == 1, (b, n, out, [ (ev.face_frame(b,f).axis, ev.face_frame(b,f).sense) for f in ev.all_faces(b)])
    return out[0]
def tryit(what, f):
    print("==", what)
    try:
        r = f(); print("   ->", r); return r
    except Exception as e:
        print("   !!", type(e).__name__, getattr(e, "variant", None), "\n   ", e); return e
P = PoseDef.plane
base = doc.place(holed, doc.world)
top, front = face(holed, (0,0,1)), face(holed, (0,-1,0))
bbot, bfront = face(block, (0,0,-1)), face(block, (0,-1,0))
rest = Mate(P(block, bbot), P(base, top), sense=MateSense.Opposed)
level = Mate(P(block, bfront), P(base, front), sense=MateSense.Same)
place = lambda b, c: doc.place(b, doc.world, c)
e = tryit("block: two mates", lambda: place(block, [rest, level]))
print("   finer:", e.fault.finer_kind, e.fault.finer_order, e.fault.constraints)
# word for word: one flag mate, each side c1's plane cut by c2's plane, a pose of `to` flipped where its mate is opposed
flagm = Mate(PoseDef.cut(P(block, bbot), P(block, bfront)), PoseDef.cut(PoseDef.flip(P(base, top)), P(base, front)))
e = tryit("block: the one flag mate, word for word", lambda: place(block, [flagm]))
def where(c, b=None):
    f = solve_document(doc).fault(c); print("   fault", f)
    if f is not None: return
    ev2 = evaluate(doc); 
    vs = [tuple(round(float(x.meters if hasattr(x,'meters') else x),6) for x in ev2.vertex_position(c, v)) for v in ev2.all_vertices(c)]
    print("   box", [min(v[i] for v in vs) for i in range(3)], [max(v[i] for v in vs) for i in range(3)])
c = tryit("with slide", lambda: place(block, [flagm, MateValue(Coord.slide(), 0.25*m)])); where(c)
c = tryit("finer_mate", lambda: place(block, [doc.finer_mate(rest, level), MateValue(Coord.slide(), 0.25*m)])); where(c)
c = tryit("finer_mate with Placed.of", lambda: place(block, Placed.of(doc, [doc.finer_mate(rest, level)], [])));
c = tryit("alternative reading: flip the whole cut", lambda: place(block, [Mate(flagm.on, PoseDef.flip(PoseDef.cut(P(base, top), P(base, front)))), MateValue(Coord.slide(), 0.25*m)])); where(c)
# bolt
circ = lambda b, z, r=0.5: [e for e in ev.all_edges(b) if len(ev.all_edges(b)) and abs(abs(ev.edge_frame(b,e).axis[2])-1)<1e-9 and abs(ev.edge_frame(b,e).origin[0].meters - (2 if b == holed else 0)) < 1e-9 and abs(ev.edge_frame(b,e).origin[1].meters - (1.5 if b == holed else 0)) < 1e-9 and abs(ev.edge_frame(b, e).origin[2].meters - z) < 1e-9][0]
bend, bax = face(bolt, (0,0,-1)), PoseDef.axis(bolt, circ(bolt, 0))
hax = PoseDef.axis(base, circ(holed, 1)); pbot = face(holed, (0,0,-1))
print("axes", ev.edge_frame(bolt, circ(bolt,0)).axis, ev.edge_frame(holed, circ(holed,1)).axis)
for s in (MateSense.Same, MateSense.Opposed):
    coax = Mate(bax, hax, sense=s)
    flush = Mate(P(bolt, bend), P(base, pbot), sense=MateSense.Same)
    e = tryit(f"bolt two mates {s}", lambda: place(bolt, [coax, flush]))
    one = doc.finer_mate(coax, flush); two = doc.finer_mate(flush, coax)
    for n, o in (("axis held", one), ("plane held", two)):
        c = tryit(n, lambda: place(bolt, [o, MateValue(Coord.spin(), 0)]))
        if not isinstance(c, Exception): where(c)
tryit("unsensed", lambda: Mate(P(block, bbot), P(base, top)))
un = Mate(P(block, bbot), P(base, top)); un2 = Mate(P(block, bfront), P(base, front))
tryit("unsensed alone", lambda: place(block, Placed.of(doc, [un], [])))
r = tryit("finer_mate of unsensed mates", lambda: doc.finer_mate(un, un2))
c = tryit("placed", lambda: place(block, [r, MateValue(Coord.slide(), 0.25*m)]))
if not isinstance(c, Exception): where(c)
tryit("axis by axis", lambda: place(bolt, [Mate(PoseDef.cut(bax, bax), PoseDef.cut(hax, hax), sense=MateSense.Same), MateValue(Coord.spin(), 0)]))
tryit("flag by axis", lambda: place(bolt, [Mate(PoseDef.cut(flagm.on, bax), PoseDef.cut(flagm.to, hax))]))
tryit("meet", lambda: PoseDef.meet(P(base, top), P(base, front)))
tryit("two plane mates + values", lambda: place(block, [rest, level, MateValue(Coord.slide("x"), 0.25*m)]))
tryit("two plane mates + all values", lambda: place(block, Placed.of(doc, [rest, level], [])))
tryit("parallel", lambda: evaluate(doc).value(place(block, [Mate(PoseDef.cut(P(block,bbot), P(block, face(block,(0,0,1)))), PoseDef.cut(P(base,top), P(base,pbot))), MateValue(Coord.slide(), 0*m)])))
line = PoseDef.cut(PoseDef.flip(P(base, top)), P(base, front))
own = PoseDef.cut(P(block, bbot), P(block, bfront))
tryit("axis on flipped cut's line", lambda: place(block, Placed.of(doc, [Mate(RoleRead(own, "line"), RoleRead(line, "line"), sense=MateSense.Same)], [])))
print(repr(flagm)); print(repr(PoseDef.cut(P(base, top), P(base, front))))
# a plane and an axis oblique to it: a wedge on a wedge
wed = ext(Node.polygon([(L(x), L(y)) for x, y in [(0,0),(2,0),(1.6,1.5),(0,1.5)]]), 1)
ev = evaluate(doc)
foot = face(wed, (0,-1,0))
sl = [e for e in ev.all_edges(wed) if abs(ev.edge_frame(wed, e).axis[0]) > .1 and abs(ev.edge_frame(wed, e).axis[1]) > .1][0]
other = place(wed, Placed.unmated([MateValue(Coord.slide("x"), 9*m)]))
a, b = Mate(P(wed, foot), P(other, foot), sense=MateSense.Same), Mate(PoseDef.axis(wed, sl), PoseDef.axis(other, sl), sense=MateSense.Same)
tryit("oblique: two mates", lambda: place(wed, [a, b]))
c = tryit("oblique: finer at spin 0.5", lambda: place(wed, [doc.finer_mate(a, b), MateValue(Coord.spin(), 0.5*rad)]))
where(c); print("slanted edge now runs", evaluate(doc).edge_frame(c, sl).axis, "wanted", evaluate(doc).edge_frame(other, sl).axis)
print("######## unsensed pair")
e = tryit("two unsensed", lambda: place(block, [un, un2]))
e = tryit("Placed.of two unsensed", lambda: place(block, Placed.of(doc, [un, un2], [])))
half = Mate(P(block, bbot), P(base, top))
r = doc.finer_mate(half, level)
c = tryit("one unsensed (the rest), one sensed", lambda: place(block, [r, MateValue(Coord.slide(), 0.25*m)])); where(c)
r = doc.finer_mate(un, Mate(bax, hax, sense=MateSense.Same)); print(r)
tryit("pivot of an unsensed", lambda: place(block, [doc.finer_mate(un, Mate(PoseDef.axis(block, [e for e in ev.all_edges(block)][0]), hax, sense=MateSense.Same)), MateValue(Coord.spin(), 0)]))
bad = Mate(PoseDef.cut(P(block, bbot), P(block, bfront)), PoseDef.cut(P(base, top), P(base, front)), sense=MateSense.Opposed)
r = tryit("a flag mate given an opposed sense, cut by a plane", lambda: doc.finer_mate(bad, Mate(P(block, face(block,(-1,0,0))), P(base, face(holed,(-1,0,0))), sense=MateSense.Same)))
tryit(" .. placed", lambda: place(block, [r]))
other_copy = place(block, Placed.unmated([]))
r = tryit("mates of kinds that differ", lambda: doc.finer_mate(Mate(P(block,bbot), hax, sense=MateSense.Same), level))
r = tryit("point by point", lambda: doc.finer_mate(rest, Mate(PoseDef.point(block, ev.all_vertices(block)[0]), PoseDef.point(base, ev.all_vertices(holed)[0]))))
