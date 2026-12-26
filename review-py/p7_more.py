from common import *
d = Doc(); w, n = spring(d, 2.0, 0.25); p = d.insert(Node.path(m6()))
show("old three-arg", lambda: Node.sweep(w, p, 0*deg))
show("path in the motion's seat", lambda: Node.sweep(w, p))
show("stance in the motion's seat", lambda: Node.sweep(w, ScrewStance.beside(Y)))
show("profile around", lambda: d.insert(Node.sweep(w, SweepMotion.screw(ScrewStance.around(Y), 1*mm, 1))))
show("path beside", lambda: d.insert(Node.sweep(p, SweepMotion.screw(ScrewStance.beside(Y), 1*mm, 1))))
show("path along path", lambda: d.insert(Node.sweep(p, SweepMotion.path(p, 0*deg))))
print(repr(SweepMotion.screw(ScrewStance.beside(Y), 1*mm, 1)), repr(SweepMotion.path(p, 0*deg)))
for word in ("climb", "turns", "axis_slide_x", "axis_spin", "profile", "outline", "axis_line", "across_x", "heading"):
    e = load(d.save())
    v = {"turns": 2, "axis_spin": 0.1*rad}.get(word, 1*mm)
    show(f"set {word}", lambda: e.apply(DocEdit.set_param(n, word, v)))
for t in (True, 2**53+1, 2**63-1, 2**63): 
    e = load(d.save()); e.apply(DocEdit.set_param(n, "turns", t)) if t is not True and t != 2**53+1 else show(f"set turns {t}", lambda: e.apply(DocEdit.set_param(n, "turns", t)))
    show(f"  reads back {t}", lambda: e.eval(e.slot(n, "turns")))
# one motion value read by two sweeps
m = SweepMotion.screw(ScrewStance.beside(Y), 2*mm, 0.25)
a, b = d.insert(Node.sweep(w, m)), d.insert(Node.sweep(w, m))
d.apply(DocEdit.set_param(a, "climb", 3*mm)); show("shared motion", lambda: (str(d.eval(d.slot(a,"climb"))), str(d.eval(d.slot(b,"climb")))))
