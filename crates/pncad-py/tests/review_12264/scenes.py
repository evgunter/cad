import sys; sys.path.insert(0, sys.argv[1] if len(sys.argv) > 1 else ".")
from parts import *
OUT = sys.argv[2] if len(sys.argv) > 2 else "./"
def show(what, f):
    try:
        r = f(); print(f"[{what}] ok:", r if not isinstance(r, Mate) else "a mate"); return r
    except pncad.NoFinerMate as e:
        print(f"[{what}] NoFinerMate {e.variant} which={e.which} side={e.side} error={e.error} angle={e.angle} distance={e.distance} one={'yes' if e.one else None}\n    {e}"); return e.one
    except Exception as e:
        print(f"[{what}] {type(e).__name__}: {e}"); return None
def box(doc, node, by=None):
    r = solve_document(doc); f = r.fault(node)
    if f is not None: print("   FAULT", f); return
    b = evaluate(doc).value(node).body().bounding_box() if hasattr(evaluate(doc).value(node), "body") else None
    return b
def face_dir(doc, copy, body, f):
    ev = evaluate(doc)
    # the copy's own face, read on the copy
    for g in ev.all_faces(copy):
        if str(g).endswith(str(f)): return norm(ev, copy, g)
    return None

print("===== bolt in a counterbored plate with a ledge")
doc = Doc("rv-bolt")
low = ext(doc, poly([(-30,-25),(30,-25),(30,25),(-30,25)]), 14)
bore = ext(doc, Node.profile(circ(0,0,4)), 14)
sink_p = ext(doc, Node.profile(circ(0,0,8)), 6)
sink = lift(doc, sink_p, 8)
step_p = ext(doc, poly([(-40,12),(40,12),(40,40),(-40,40)]), 10)
step = lift(doc, step_p, 9)       # a ledge: its wall at y=12 looks to -y, from z=9 up
plate = doc.insert(Node.subtract(doc.place(low, doc.world), [doc.place(bore, doc.world), sink, step]))
# hex-ish head with one flat cut: a round head 14 across, flat 5 from the axis; shank under it
head_p = ext(doc, poly([(-6,-5),(6,-5),(6,5),(-6,5)]), 5)
shank_p = ext(doc, Node.profile(circ(0,0,3.9)), 20)
bolt = doc.insert(Node.union([lift(doc, head_p, 20), doc.place(shank_p, doc.world)]))
base = doc.place(plate, doc.world)
part = doc.place(bolt, doc.world, six(60))
doc.set_product(doc.insert(Node.assemble([base, part])))
ev = evaluate(doc)
for n, b in (("plate", plate), ("bolt", bolt)):
    print(n, [(norm(ev,b,f)) for f in ev.all_faces(b) if ev.face_carrier_kind(b,f)==SurfaceKind.Plane])
open(OUT+"bolt.pncad","w").write(doc.save())

R = RoleRead
def axis_of(b, f): return PoseDef.axis(b, f)
bev = evaluate(doc)
def flat_of(b, look, off): return flat(bev, b, look, off)
bw = [f for f in wall(bev, bolt)][0]
bore_w = min(wall(bev, plate), key=lambda f: sum(c*c for c in ()) or 0)
walls = wall(bev, plate)
print("plate walls", walls)
under = flat_of(bolt, (0,0,-1), -20)
seat_f = flat_of(plate, (0,0,1), 8)
head_flat = flat_of(bolt, (0,1,0), 5)
ledge = flat_of(plate, (0,1,0), 12)
print("underside", under, "seat", seat_f)
def bore_wall():
    for f in walls:
        try:
            one = doc.finer_mate(Mate(PoseDef.plane(bolt, under), PoseDef.plane(base, seat_f), sense=MateSense.Opposed),
                                 Mate(axis_of(bolt, bw), axis_of(base, f), sense=MateSense.Same))
            return f, one
        except Exception as e: print("  wall", f, type(e).__name__, getattr(e, "variant", ""), e)
bw2, seat = bore_wall()
turn = Mate(R(PoseDef.plane(bolt, head_flat), "normal"), R(PoseDef.plane(base, ledge), "normal"), sense=MateSense.Opposed)
one = show("bolt seat+turn", lambda: doc.finer_mate(seat, turn))
show("first, faces as planes", lambda: doc.finer_mate(seat, Mate(PoseDef.plane(bolt, head_flat), PoseDef.plane(base, ledge), sense=MateSense.Opposed)))
show("flats first", lambda: doc.finer_mate(turn, seat))
show("axis + flats as planes", lambda: doc.finer_mate(Mate(axis_of(bolt, bw), axis_of(base, bw2), sense=MateSense.Same), Mate(PoseDef.plane(bolt, head_flat), PoseDef.plane(base, ledge), sense=MateSense.Opposed)))
show("flats as planes + axis", lambda: doc.finer_mate(Mate(PoseDef.plane(bolt, head_flat), PoseDef.plane(base, ledge), sense=MateSense.Opposed), Mate(axis_of(bolt, bw), axis_of(base, bw2), sense=MateSense.Same)))
show("top of head and ledge", lambda: doc.finer_mate(seat, Mate(R(PoseDef.plane(bolt, flat_of(bolt,(0,0,1),25)), "normal"), R(PoseDef.plane(base, ledge), "normal"), sense=MateSense.Same)))
if one:
    copy = doc.place(bolt, doc.world, [one]); r = solve_document(doc); print("fault", r.fault(copy))
    ev = evaluate(doc)
    print("bolt faces placed", [norm(ev, copy, f) for f in ev.all_faces(copy) if ev.face_carrier_kind(copy, f)==SurfaceKind.Plane])

print("===== a leaning flat: 3 degrees of draft on the bolt's head alone; accept with .one")
d2 = Doc("rv-lever")
post = ext(d2, Node.profile(circ(0,0,5)), 40)
plate2 = ext(d2, poly([(-30,-30),(30,-30),(30,30),(-30,30)]), 10)
stand = d2.insert(Node.union([d2.place(plate2, d2.world), lift(d2, post, 5)]))
t = math.tan(math.radians(3))
lever_p = d2.insert(Node.extrude(d2.insert(Node.polygon([(L(-10),L(-8)),(L(45),L(-8+0.0)),(L(45),L(8)),(L(-10),L(8))])), L(8)))
hole_p = ext(d2, Node.profile(circ(0,0,5.1)), 8)
lever = d2.insert(Node.subtract(d2.place(lever_p, d2.world), d2.place(hole_p, d2.world)))
b2 = d2.place(stand, d2.world); c2 = d2.place(lever, d2.world, six(70))
d2.set_product(d2.insert(Node.assemble([b2, c2])))
open(OUT+"lever.pncad","w").write(d2.save())
ev2 = evaluate(d2)
fl = lambda b, look, off: flat(ev2, b, look, off)
ax = Mate(PoseDef.axis(lever, wall(ev2, lever)[0]), PoseDef.axis(b2, wall(ev2, stand)[0]), sense=MateSense.Same)
lv = lambda s: Mate(R(PoseDef.plane(lever, fl(lever,(0,-1,0),8)),"normal"), R(PoseDef.plane(b2, fl(stand,(0,-1,0),30)),"normal"), sense=s)
f1 = show("lever axis+turn same", lambda: d2.finer_mate(ax, lv(MateSense.Same)))
f2 = show("lever axis+turn opposed", lambda: d2.finer_mate(ax, lv(MateSense.Opposed)))
rest = Mate(PoseDef.plane(lever, fl(lever,(0,0,-1),0)), PoseDef.plane(b2, fl(stand,(0,0,1),45)), sense=MateSense.Opposed)
g = show("flag + rest is a frame", lambda: d2.finer_mate(f1, rest))
g2 = show("pivot then turn", lambda: d2.finer_mate(d2.finer_mate(ax, rest), lv(MateSense.Same)))
edge = lambda ev,b,at: [e for e in ev.all_edges(b) if abs(abs(ev.edge_frame(b,e).axis[0])-1)<1e-9 and abs(ev.edge_frame(b,e).origin[1].meters*1e3-at[0])<1e-6 and abs(ev.edge_frame(b,e).origin[2].meters*1e3-at[1])<1e-6][0]
show("edges by direction", lambda: d2.finer_mate(ax, Mate(R(PoseDef.axis(lever, edge(ev2,lever,(-8,0))),"direction"), R(PoseDef.axis(b2, edge(ev2,stand,(-30,10))),"direction"), sense=MateSense.Same)))
show("edges plain", lambda: d2.finer_mate(ax, Mate(PoseDef.axis(lever, edge(ev2,lever,(-8,0))), PoseDef.axis(b2, edge(ev2,stand,(-30,10))), sense=MateSense.Same)))
show("two direction mates unread role", lambda: d2.finer_mate(ax, Mate(PoseDef.plane(lever, fl(lever,(0,-1,0),8)), R(PoseDef.plane(b2, fl(stand,(0,-1,0),30)),"normal"), sense=MateSense.Same)))
for nm, mt, vals in (("f1", f1, [MateValue(Coord.slide(), L(7))]), ("g", g, []), ("g2", g2, []), ("apart in one bundle", [ax, lv(MateSense.Same)], [])):
    if mt is None: continue
    def go():
        c = d2.place(lever, d2.world, [*(mt if isinstance(mt, list) else [mt]), *vals]); f = solve_document(d2).fault(c)
        ev = evaluate(d2); return f, [norm(ev, c, x) for x in ev.all_faces(c) if ev.face_carrier_kind(c, x)==SurfaceKind.Plane][:3]
    show(nm, go)

print("===== a D shaft in a hub")
d3 = Doc("rv-dshaft")
def dee(r, off):
    h = math.sqrt(r*r-off*off)
    return start((off*mm, h*mm)).arc_to(Center((0*mm, 0*mm), "ccw", (off*mm, -h*mm))).line_to(Start) if False else None
rod = ext(d3, Node.profile(circ(0,0,10)), 40)
cutp = ext(d3, poly([(7,-20),(20,-20),(20,20),(7,20)]), 40)
shaft = d3.insert(Node.subtract(d3.place(rod, d3.world), d3.place(cutp, d3.world)))
hubb = ext(d3, Node.profile(circ(0,0,20)), 15)
bor = ext(d3, Node.profile(circ(0,0,10.1)), 15)
key = ext(d3, poly([(-20,7.1),(20,7.1),(20,20),(-20,20)]), 15)
dbore = d3.insert(Node.subtract(d3.place(bor, d3.world), d3.place(key, d3.world)))
hub = d3.insert(Node.subtract(d3.place(hubb, d3.world), dbore))
b3 = d3.place(hub, d3.world); c3 = d3.place(shaft, d3.world, six(60))
d3.set_product(d3.insert(Node.assemble([b3, c3])))
open(OUT+"dshaft.pncad","w").write(d3.save())
ev3 = evaluate(d3)
sf = flat(ev3, shaft, (1,0,0), 7)
hf = flat(ev3, hub, (0,-1,0), -7.1)
for w in wall(ev3, hub):
    ax3 = Mate(PoseDef.axis(shaft, wall(ev3, shaft)[0]), PoseDef.axis(b3, w), sense=MateSense.Same)
    m3 = show("shaft", lambda: d3.finer_mate(ax3, Mate(R(PoseDef.plane(shaft, sf),"normal"), R(PoseDef.plane(b3, hf),"normal"), sense=MateSense.Opposed)))
    if m3:
        c = d3.place(shaft, d3.world, [m3]); ev = evaluate(d3); print("slide defaults?", solve_document(d3).fault(c))
        print([norm(ev, c, f) for f in ev.all_faces(c) if ev.face_carrier_kind(c, f)==SurfaceKind.Plane])
    break
