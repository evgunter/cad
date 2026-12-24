"""Review probe: the selections a mould study wants, written against the
Python surface, to see what is awkward."""
import sys
from pncad import (Doc, EntityKind, Formula, GeomPred, Lean, NamePat, Node, SelectRefusal,
                   Selector, SurfaceKind, circle, evaluate, m, deg)

FACES = Selector.of(NamePat.of_kind(EntityKind.Face))
L = lambda v: Formula.length_in(v, m)

def kinds(ev, body, names):
    return sorted(str(ev.face_carrier_kind(body, f)) for f in names)

def ask(ev, body, rule):
    try:
        return kinds(ev, body, ev.select_where(body, FACES, rule))
    except SelectRefusal as e:
        return f"REFUSED reason={e.reason} read={getattr(e, 'read', None)}"

def study(title, ev, body, pull, pre=()):
    print(f"== {title}: faces {kinds(ev, body, ev.all_faces(body))}")
    for lean in (Lean.With, Lean.Against, Lean.Parallel, Lean.Both):
        print(f"   {str(lean):16} {ask(ev, body, [*pre, GeomPred.face_lean(pull, lean)])}")

def cap(ev, body, axis, at):
    return [f for f in ev.all_faces(body)
            if ev.face_carrier_kind(body, f) == SurfaceKind.Plane
            and abs(ev.face_frame(body, f).origin[axis].meters - at) < 1e-12]

# 1. A knob: a revolved outline with a drafted cone, a straight cylinder and
#    a groove (an undercut), pulled along its axis.
doc = Doc()
pts = [(0, 0), (1.0, 0), (1.0, 0.4), (0.8, 0.4), (0.8, 0.6), (1.0, 0.6), (0.7, 1.2), (0, 1.2)]
outline = doc.insert(Node.polygon([(L(x), L(y)) for x, y in pts]))
knob = doc.insert(Node.revolve(outline, (L(0), L(0)), Formula.turn_over(4), Formula.angle_in(360, deg)))
ev = evaluate(doc)
for f in ev.all_faces(knob):
    fr = ev.face_frame(knob, f)
    print("   face", ev.face_carrier_kind(knob, f), [round(c.meters, 3) for c in fr.origin])
planes = [f for f in ev.all_faces(knob) if ev.face_carrier_kind(knob, f) == SurfaceKind.Plane]
print("planar faces of the knob:", len(planes))
# Which of them is the top? Only by reading frames by hand.
tops = sorted(planes, key=lambda f: max(abs(c.meters) for c in ev.face_frame(knob, f).origin))
for p in planes:
    study("knob, pull = plane at " + str([round(c.meters, 3) for c in ev.face_frame(knob, p).origin]), ev, knob, p)

# 2. A ball on a stem has no planar face facing the pull once the stem's
#    foot is rounded: a full sphere has none at all.
doc = Doc()
