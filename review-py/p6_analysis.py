from common import *
import sys
def scene(turns=0.25):
    d = Doc()
    d.apply(DocEdit.declare_var(VarName("c"), FreeVar.length(2*mm, Distribution.normal(0.01*mm))))
    w = poly(d, SQ)
    n = d.insert(Node.sweep(w, SweepMotion.screw(ScrewStance.beside(Y), d.parse_formula("c"), turns)))
    return d, n
which = sys.argv[1]
if which == "mc":
    d, n = scene()
    ev = evaluate(d); caps = []
    for f in ev.all_faces(n):
        try: caps.append((ev.face_frame(n, f).origin[1].meters, f))
        except Exception as e: print("face_frame:", type(e).__name__, str(e)[:200])
    print("frames", [c[0] for c in caps])
    lo, hi = min(caps, key=lambda c: c[0])[1], max(caps, key=lambda c: c[0])[1]
    show("measure", lambda: d.insert(Node.measure(MeasurePrimitive.distance((n, lo), (n, hi)))))
    show("mc", lambda: monte_carlo(d, analyzed_box(d), McConfig(samples=8)).render())
if which == "range":
    d, n = scene()
    show("admit", lambda: admit_range(d, RangeField.slot(n, "climb"), RangeSeed(-0.1*mm, 0.1*mm)))
    r = []
    show("range climb, 2 replays", lambda: r.append(certified_range(d, RangeField.slot(n, "climb"), RangeSeed(-1e-4*mm, 1e-4*mm), max_replays=2)))
    if r: print(r[0], getattr(r[0], "replays", None))
if which == "rangeturns":
    d, n = scene()
    r = []
    show("range turns, 2 replays", lambda: r.append(certified_range(d, RangeField.slot(n, "turns"), RangeSeed(-1e-6, 1e-6), max_replays=2)))
    if r: print(r[0])
if which == "checks":
    d = Doc()
    _, n = spring(d, 2.0, 3.0)
    b = poly(d, [(-8,-3),(8,-3),(8,0),(-8,0)])
    show("run_checks", lambda: [str(f)[:300] for f in run_checks(d, evaluate(d)).findings])
if which == "eps":
    d, n = scene()
    for e in (1e-6, 1e-8, 1e-10, 1e-12):
        x = load(d.save())
        show(f"tolerance {e}", lambda: x.apply(DocEdit.set_tolerance(e)))
