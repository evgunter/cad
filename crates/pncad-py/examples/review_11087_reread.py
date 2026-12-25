exec(open('crates/pncad-py/examples/review_11087_user.py').read().split("# bolt\n")[0])
print("######## re-read")
circ = lambda b, z: [e for e in ev.all_edges(b) if abs(abs(ev.edge_frame(b,e).axis[2])-1)<1e-9 and abs(ev.edge_frame(b,e).origin[0].meters - (2 if b == holed else 0)) < 1e-9 and abs(ev.edge_frame(b,e).origin[1].meters - (1.5 if b == holed else 0)) < 1e-9 and abs(ev.edge_frame(b, e).origin[2].meters - z) < 1e-9][0]
S, O = MateSense.Same, MateSense.Opposed
def seat(what, b, one, *vals):
    if isinstance(one, Exception) or one is None: return
    c = tryit(what, lambda: place(b, [one, *vals]))
    if not isinstance(c, Exception): where(c)
bend, bax = face(bolt, (0,0,-1)), PoseDef.axis(bolt, circ(bolt, 0)); btop = face(bolt, (0,0,1))
hax = PoseDef.axis(base, circ(holed, 1)); pbot = face(holed, (0,0,-1))
for s in (S, O):
    coax, flush = Mate(bax, hax, sense=s), Mate(P(bolt, bend), P(base, pbot), sense=S)
    tryit(f"bolt two mates {s}", lambda: place(bolt, [coax, flush]))
    for n, (a, b) in (("axis held", (coax, flush)), ("plane held", (flush, coax))):
        one = tryit(f"finer {n} {s}", lambda: doc.finer_mate(a, b)); seat("  placed", bolt, one, MateValue(Coord.spin(), 0))
un = Mate(P(block, bbot), P(base, top))
for a, b in ((un, level), (level, un)): seat("  placed", block, tryit("unsensed", lambda: doc.finer_mate(a, b)), MateValue(Coord.slide(), 0.25*m))
seat(" placed", block, tryit("wrong sense: rest as same", lambda: doc.finer_mate(Mate(P(block, bbot), P(base, top), sense=S), level)), MateValue(Coord.slide(), 0.25*m))
badflag = Mate(PoseDef.cut(P(block, bbot), P(block, bfront)), PoseDef.cut(P(base, top), P(base, front)), sense=O)
tryit("flag with a sense", lambda: doc.finer_mate(badflag, Mate(P(block, face(block,(-1,0,0))), P(base, face(holed,(-1,0,0))), sense=S)))
# an even count of flips, the inner one through a role
even = PoseDef.flip(RoleRead(PoseDef.cut(PoseDef.flip(P(base, top)), P(base, front)), "plane"))
r = Mate(P(block, bbot), even, sense=O)
tryit("even flips alone", lambda: place(block, Placed.of(doc, [r], [])))
try: print("even flips in a pair", doc.finer_mate(r, level))
except BaseException as e: print("  !!", type(e).__name__, str(e)[:300])
try: print("even flips as by", doc.finer_mate(level, r))
except BaseException as e: print("  !!", type(e).__name__, str(e)[:300])
# two different bodies
try: print("two copies", doc.finer_mate(rest, Mate(P(bolt, bend), P(base, front), sense=S)))
except BaseException as e: print("  !!", type(e).__name__, str(e)[:400])
other = place(block, Placed.unmated([MateValue(Coord.slide("x"), 9*m)]))
sp = doc.new_space() if hasattr(doc, "new_space") else None
try:
    lone = doc.place(holed, sp)
    print("two spaces", doc.finer_mate(rest, Mate(P(block, bfront), P(lone, front), sense=S)))
except BaseException as e: print("  !!", type(e).__name__, str(e)[:400])
btopf = face(block, (0,0,1))
tryit("parallel, agreeing: bottom and top of one block on the same of another", lambda: doc.finer_mate(Mate(P(block, bbot), P(other, bbot), sense=S), Mate(P(block, btopf), P(other, btopf), sense=S)))
tryit("wrong order: point then axis", lambda: doc.finer_mate(Mate(PoseDef.point(block, ev.all_vertices(block)[0]), PoseDef.point(base, ev.all_vertices(holed)[0])), Mate(bax, hax, sense=S)))
# angle differs: a wedge's sides
wed = ext(Node.polygon([(L(x), L(y)) for x, y in [(0,0),(2,0),(1.6,1.5),(0,1.5)]]), 1)
ev = evaluate(doc); foot = face(wed, (0,-1,0))
sides = [f for f in ev.all_faces(wed) if abs(ev.face_frame(wed, f).axis[0]) > .1 and abs(ev.face_frame(wed, f).axis[1]) > .1]
tryit("two angles", lambda: doc.finer_mate(Mate(P(wed, foot), P(base, top), sense=O), Mate(P(wed, sides[0]), P(base, front), sense=O)))
sl = [e for e in ev.all_edges(wed) if abs(ev.edge_frame(wed, e).axis[0]) > .1 and abs(ev.edge_frame(wed, e).axis[1]) > .1][0]
w2 = place(wed, Placed.unmated([MateValue(Coord.slide("x"), 9*m)]))
tryit("leaning axis", lambda: doc.finer_mate(Mate(P(wed, foot), P(w2, foot), sense=S), Mate(PoseDef.axis(wed, sl), PoseDef.axis(w2, sl), sense=S)))
tryit("leaning axis, the two mates", lambda: place(wed, [Mate(P(wed, foot), P(w2, foot), sense=S), Mate(PoseDef.axis(wed, sl), PoseDef.axis(w2, sl), sense=S)]))
pt = [v for v in ev.all_vertices(wed)]
fr = lambda b: PoseDef.through(PoseDef.axis(b, sl), PoseDef.point(b, [v for v in pt if abs(ev.vertex_position(wed, v)[0].meters) < 1e-9][0]))
seat("  its advice", wed, Mate(fr(wed), fr(w2)))
