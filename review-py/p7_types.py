from common import *
def turns(t):
    d = Doc(); _, n = spring(d, turns=t); return d.slot(n, "turns") if hasattr(d, "slot") else "built"
for t in (1, True, False, 0, 2**53, 2**53+1, 2**63-1, 2**63, 10**19+1, 10**400, 1.5, "2", None, float("nan"), float("inf")):
    show(f"turns={str(t)[:24]!r}", lambda: turns(t))
def climb(c):
    d = Doc(); w = poly(d, SQ); return d.insert(Node.sweep(w, SweepMotion.screw(ScrewStance.beside(Y), c, 1)))
for c in (0, 0.0, True, 2, 2*mm, 2*deg): show(f"climb={c!r}", lambda: climb(c))
print(repr(ScrewStance.beside(Y)), repr(ScrewStance.around(Y)), repr(ScrewStance.across((1*mm, 2*mm))))
show("stance ==", lambda: ScrewStance.beside(Y) == ScrewStance.beside(Y))
show("stance hash", lambda: hash(ScrewStance.beside(Y)))
d = Doc(); w, n = spring(d)
show("node repr", lambda: d.node(n))
show("slots", lambda: d.slots(n))
for word in ("climb", "turns", "axis_slide_x", "axis_slide_y", "axis_spin", "profile", "outline", "axis_line", "across_x", "heading"):
    show(f"set {word}", lambda: d.copy().apply(DocEdit.set_param(n, word, {"turns": 2, "axis_spin": 0.1*rad}.get(word, 1*mm))) if hasattr(d, "copy") else None)
# whole numbers at other plain numbers
show("var float decl int", lambda: d.apply(DocEdit.declare_var("s", 3)))
show("Formula int*len", lambda: Formula.length_in(1, mm) * 2)
