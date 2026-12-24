#!/usr/bin/env python3
"""hunt_table.py <dirs>: each pose's verdict and time with the rest ask against without."""
import glob, re, sys
rows, notes = {}, {}
for d in sys.argv[1:]:
    for f in sorted(glob.glob(d + "/*")):
        for l in open(f, errors="replace"):
            if l.startswith("ROW "):
                w, m, t, v = [x.strip() for x in l[4:].split(" | ", 3)]
                rows.setdefault(w, {})[m] = (float(t), v)
            elif not l.startswith("BUILT") and l.strip():
                notes.setdefault(f.rsplit("/", 1)[1], l.strip())
short = lambda v: re.sub(r"\s+", " ", v)[:int(420)]
same, off_too, slow, new, better = 0, [], [], [], []
for w, r in sorted(rows.items()):
    if len(r) < 2: continue
    (a, va), (b, vb) = r["on"], r["off"]
    ok, okb = va == "Embedded", vb == "Embedded"
    if okb and not ok: new.append((w, a, b, va))
    elif ok and not okb: better.append((w, a, b, vb))
    elif not okb: off_too.append((w, a, b, va, vb))
    else:
        same += 1
        if a > 10 * b and a > 1 or a > b + 20: slow.append((w, a, b))
print(f"asked both ways {same+len(off_too)+len(new)+len(better)}; embedded both ways {same}")
print("== refused or capped only with the ask")
for w, a, b, v in new: print(f"{w} | on {a:.1f} off {b:.1f} | {short(v)}")
print("== refused or capped without it too")
for w, a, b, v, u in off_too: print(f"{w} | on {a:.1f} off {b:.1f} | {short(v)[:130]} || {short(u)[:60]}")
print("== answered only with it", *better, sep="\n")
print("== slow (over ten times and 1 s, or over 20 s more)")
for w, a, b in slow: print(f"{w} | on {a:.1f} off {b:.1f}")
print("== not built, or died")
for k, n in sorted(notes.items()):
    if k.endswith("rest_off") or k.rsplit(".", 1)[0] + ".rest_off" not in notes: print(k, "|", n[:230])
