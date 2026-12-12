#!/usr/bin/env python3
"""Reviewer's body generator: my own grid (no gaps on eps / K eps), generic frames,
statement distances 1..1e6, levers 1e-3..1e3. Writes hex-bit bodies."""
import math, random, struct, sys

def hx(x): return "%016x" % struct.unpack("<Q", struct.pack("<d", float(x)))[0]
def norm(v): 
    l = math.sqrt(sum(c*c for c in v)); return [c/l for c in v]
def cross(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def add(a,b,s=1.0): return [x+s*y for x,y in zip(a,b)]
def rdir(r): return norm([r.gauss(0,1) for _ in range(3)])
def perp(r, a):
    w = rdir(r); d = dot(w,a); return norm([w[i]-d*a[i] for i in range(3)])
def logu(r, lo, hi): return math.exp(r.uniform(math.log(lo), math.log(hi)))

def main(seed, n_cone, n_other, out):
    r = random.Random(seed)
    lines = []
    def emit(kind, eps, nums):
        lines.append("b%06d %s %s" % (len(lines), kind, " ".join(hx(x) for x in [eps]+nums)))
    EPS = [1e-6, 1e-9, 1e-12]
    for i in range(n_cone):
        eps = r.choice(EPS)
        axis = rdir(r); radial = perp(r, axis)
        apex = [0.0,0.0,0.0] if r.random() < 0.3 else [r.uniform(-1,1)*logu(r,1e-2,1e4) for _ in range(3)]
        acls = r.random()
        if acls < 0.75: alpha = logu(r, 1e-4, 1.2)
        elif acls < 0.9: alpha = math.pi/2 - logu(r, 1e-4, 0.3)
        else: alpha = logu(r, 1e-7, 1e-4)
        # plane normal: leaning alpha+tau off a radial toward -axis
        rad2 = perp(r, axis)
        pcls = r.random()
        if pcls < 0.3: tau = 0.0
        elif pcls < 0.6: tau = alpha * logu(r, 1e-12, 0.9) * r.choice([-1,1])
        elif pcls < 0.75: tau = logu(r, 1e-17, 1e-9) * r.choice([-1,1])
        elif pcls < 0.85: tau = None   # generic normal
        elif pcls < 0.93: tau = "axis" # axis-normal, slightly tilted
        else: tau = "inaxis"           # plane holding the axis direction nearly (c ~ rounding)
        if tau is None: n = rdir(r)
        elif tau == "axis": n = norm(add(axis, rad2, r.choice([0.0, logu(r,1e-17,1e-6)])))
        elif tau == "inaxis": n = norm(add(rad2, axis, r.choice([0.0, 1e-17, -1e-17, logu(r,1e-18,1e-14)*r.choice([-1,1])])))
        else:
            ang = alpha + tau
            n = norm(add([c*math.cos(ang) for c in rad2], axis, -math.sin(ang)))
        if r.random() < 0.5: n = [-c for c in n]
        ocls = r.random()
        if ocls < 0.35: off = 0.0
        elif ocls < 0.9: off = logu(r, 1e-18, 1e-4) * r.choice([-1,1])
        else: off = eps * logu(r, 1e-3, 1e3) * r.choice([-1,1])
        scls = r.random()
        T = 0.0 if scls < 0.15 else logu(r, 1.0, 1e6)
        w = perp(r, n)
        q = [apex[k] - n[k]*off + T*w[k] for k in range(3)]
        if r.random() < 0.15 and T > 0:   # a "decimal" statement: rounded to 6 decimals
            q = [round(c, 6) for c in q]
        lever = logu(r, 1e-3, 1e3)
        hcls = r.random()
        if hcls < 0.6: at = apex
        else:
            h = lever * logu(r, 0.1, 30) * r.choice([-1,1])
            at = add(apex, axis, h)
        emit("cone", eps, q + n + apex + axis + radial + [alpha] + at + [lever])
    for i in range(n_other):
        eps = r.choice(EPS)
        axis = rdir(r); radial = perp(r, axis)
        c0 = [0.0,0.0,0.0] if r.random() < 0.3 else [r.uniform(-1,1)*logu(r,1e-2,1e3) for _ in range(3)]
        T = 0.0 if r.random() < 0.15 else logu(r, 1.0, 1e6)
        g = r.choice([0.0, 1.0]) * logu(r, 1e-17, 1e-3) * r.choice([-1,1])
        if r.random() < 0.3: g = eps * logu(r, 1e-2, 1e2) * r.choice([-1,1])
        kind = r.choice(["sphere", "cyl-ruled", "cyl-rim", "cyl-tilt", "torus-cap", "torus-inner", "torus-outer", "torus-axis", "torus-spiric", "pp"])
        def state(n, d):
            w = perp(r, n)
            return [c0[k] + n[k]*d + T*w[k] for k in range(3)]
        if kind == "sphere":
            rad = logu(r, 0.1, 10)
            n = rdir(r)
            emit("sphere", eps, state(n, (rad - g)*r.choice([-1,1])) + n + c0 + axis + radial + [rad])
        elif kind.startswith("cyl"):
            rad = logu(r, 0.1, 10); lever = logu(r, 1e-1, 1e2)
            if kind == "cyl-ruled":
                n = norm(add(radial, axis, r.choice([0.0, logu(r,1e-16,1e-6)])))
                d = (rad - g) * r.choice([-1,1])
            elif kind == "cyl-rim":
                n = norm(add(axis, radial, r.choice([0.0, logu(r,1e-16,1e-6)])))
                d = r.uniform(-2,2)
            else:
                n = rdir(r); d = r.uniform(-2,2)
            emit("cyl", eps, state(n, d) + n + c0 + axis + radial + [rad] + c0 + [lever])
        elif kind.startswith("torus"):
            R = logu(r, 1, 5); rr = R * r.uniform(0.05, 0.6); lever = R + rr + logu(r, 0.1, 10)
            tilt = r.choice([0.0, logu(r,1e-16,1e-7)])
            if kind == "torus-cap": n = norm(add(axis, radial, tilt)); d = (rr - g)*r.choice([-1,1])
            elif kind == "torus-inner": n = norm(add(radial, axis, tilt)); d = (R - rr - g)*r.choice([-1,1])
            elif kind == "torus-outer": n = norm(add(radial, axis, tilt)); d = (R + rr - g)*r.choice([-1,1])
            elif kind == "torus-axis": n = norm(add(radial, axis, tilt)); d = g
            else: n = norm(add(radial, axis, tilt)); d = r.uniform(0.05, 0.95)*(R - rr)
            emit("torus", eps, state(n, d) + n + c0 + axis + radial + [R, rr, lever])
        else:
            n1 = rdir(r); u1 = perp(r, n1)
            theta = r.choice([0.0, logu(r, 1e-16, 1e-2), logu(r, 1e-2, 1.5)])
            n2 = norm(add(n1, u1, math.tan(theta))); u2 = perp(r, n2)
            q1 = state(n1, 0.0)
            w = perp(r, n2); T2 = logu(r, 1.0, 1e6)
            q2 = [c0[k] + n1[k]*g + T2*w[k] for k in range(3)]
            at = add(c0, rdir(r), logu(r, 1e-2, 10))
            emit("pp", eps, q1 + n1 + u1 + q2 + n2 + u2 + at + [logu(r, 1e-1, 1e2)])
    open(out, "w").write("\n".join(lines) + "\n")

if __name__ == "__main__":
    main(int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
