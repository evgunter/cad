from p6_analysis import *
d, n = scene(); ev = evaluate(d); caps=[]
for f in ev.all_faces(n):
    try: caps.append((ev.face_frame(n, f).origin[1].meters, f))
    except Exception: pass
lo, hi = min(caps, key=lambda c: c[0])[1], max(caps, key=lambda c: c[0])[1]
m = d.insert(Node.measure(MeasurePrimitive.distance((n, lo), (n, hi)))); out = d.output(m, 0)
show("nominal", lambda: evaluate(d).value(m))
box = analyzed_box(d)
show("sensitivities", lambda: [str(s)[:500] for s in sensitivities(d, out)])
show("drive", lambda: drive(d, box, DriveConfig(max_leaves=2)))
