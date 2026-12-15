"""Independent check: every pair of planar faces of a body meets only on
the cells they share. 50-digit arithmetic on the stored f64 values;
a vertex within TOL of the planes' common line counts as on it."""
import json, sys, itertools
from mpmath import mp, mpf, matrix, sqrt
mp.dps = 50
import os
TOL = mpf(os.environ.get('TOL','1e-12'))

def V(a): return [mpf(x) for x in a]
def sub(a,b): return [a[i]-b[i] for i in range(3)]
def add(a,b): return [a[i]+b[i] for i in range(3)]
def mul(a,s): return [x*s for x in a]
def dot(a,b): return sum(a[i]*b[i] for i in range(3))
def cross(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def norm(a): return sqrt(dot(a,a))
def unit(a): n=norm(a); return [x/n for x in a]

def segdist_pt(p, a, b):
    ab=sub(b,a); t=dot(sub(p,a),ab)/dot(ab,ab); t=max(mpf(0),min(mpf(1),t))
    return norm(sub(p, add(a, mul(ab,t))))

def line_hits(face, q, d, nf):
    """Closed face ∩ line q + t d (d unit, in the face's plane to rounding):
    a list of (t0, t1) intervals (t0 == t1 an isolated point)."""
    # the in-plane normal to the line
    w = unit(cross(nf, d))
    ts = []
    edges = []
    for loop in face['loops']:
        pts = [V(v['p']) for v in loop]
        n = len(pts)
        for i in range(n):
            a, b = pts[i], pts[(i+1)%n]
            edges.append((a,b))
            sa, sb = dot(sub(a,q),w), dot(sub(b,q),w)
            za, zb = abs(sa) < TOL, abs(sb) < TOL
            if za: ts.append(dot(sub(a,q),d))
            if zb: ts.append(dot(sub(b,q),d))
            if not za and not zb and (sa > 0) != (sb > 0):
                x = add(a, mul(sub(b,a), sa/(sa-sb)))
                ts.append(dot(sub(x,q),d))
    ts = sorted(set(ts))
    def inside(t):
        p = add(q, mul(d,t))
        if any(segdist_pt(p,a,b) < TOL for a,b in edges): return True
        # even-odd in the plane, by a ray along w's perpendicular in-plane (d)
        # use a ray along an off-axis in-plane direction
        r = unit(add(mul(d, mpf('0.6180339887')), mul(w, mpf('0.7861513777'))))
        c = 0
        for a,b in edges:
            # 2D coords in (d, w) about p
            ax, ay = dot(sub(a,p),r), dot(sub(a,p),cross(nf,r))
            bx, by = dot(sub(b,p),r), dot(sub(b,p),cross(nf,r))
            if (ay > 0) != (by > 0):
                x = ax + (bx-ax)*(0-ay)/(by-ay)
                if x > 0: c += 1
        return c % 2 == 1
    out = []
    for i,t in enumerate(ts):
        out.append((t,t))
        if i+1 < len(ts) and inside((t+ts[i+1])/2):
            out.append((t, ts[i+1]))
    return out

def face_edges(face): return {v['e'] for loop in face['loops'] for v in loop}
def face_verts(face): return {v['v']: V(v['p']) for loop in face['loops'] for v in loop}

def check(body):
    faces = body['faces']
    worst = []
    for A, B in itertools.combinations(faces, 2):
        na, nb = unit(V(A['normal'])), unit(V(B['normal']))
        c = cross(na, nb)
        shared_e = face_edges(A) & face_edges(B)
        va, vb = face_verts(A), face_verts(B)
        shared_v = set(va) & set(vb)
        if norm(c) < mpf('1e-12'):
            dpl = abs(dot(sub(V(B['origin']), V(A['origin'])), na))
            worst.append((A['key'], B['key'], 'PARALLEL', float(dpl), len(shared_e)))
            continue
        d = unit(c)
        # a point on both planes
        oa, ob = V(A['origin']), V(B['origin'])
        M = matrix([na, nb, d]); rhs = matrix([dot(na,oa), dot(nb,ob), mpf(0)])
        q = list(mp.lu_solve(M, rhs))
        ia, ib = line_hits(A, q, d, na), line_hits(B, q, d, nb)
        # shared cells' spans on the line
        excl = []
        for vk in shared_v:
            t = dot(sub(va[vk], q), d); excl.append((t,t))
        for loop in A['loops']:
            n=len(loop)
            for i in range(n):
                if loop[i]['e'] in shared_e:
                    t0 = dot(sub(V(loop[i]['p']),q),d); t1 = dot(sub(V(loop[(i+1)%n]['p']),q),d)
                    excl.append((min(t0,t1), max(t0,t1)))
        # meet = ia ∩ ib, then less excl
        meets = []
        for (a0,a1) in ia:
            for (b0,b1) in ib:
                lo, hi = max(a0,b0), min(a1,b1)
                if lo <= hi + TOL: meets.append((lo,hi))
        bad = []
        for lo,hi in meets:
            # covered by an excluded span (within TOL)?
            if any(e0 - TOL <= lo and hi <= e1 + TOL for e0,e1 in excl): continue
            bad.append((float(lo), float(hi)))
        # least gap between the parts off the shared cell: distance from
        # the ends of A's spans to B's, among spans not inside excl
        def off(iv): return [s for s in iv if not any(e0-TOL <= s[0] and s[1] <= e1+TOL for e0,e1 in excl)]
        gap = None
        for (a0,a1) in off(ia):
            for (b0,b1) in ib:
                g = max(b0-a1, a0-b1)
                gap = g if gap is None else min(gap,g)
        for (b0,b1) in off(ib):
            for (a0,a1) in ia:
                g = max(a0-b1, b0-a1)
                gap = g if gap is None else min(gap,g)
        if bad or shared_e:
            worst.append((A['key'], B['key'], 'BAD' if bad else 'ok', bad, len(shared_e), None if gap is None else float(gap)))
    return worst

for line in sys.stdin:
    if not line.startswith('FACES '): continue
    body = json.loads(line[6:])
    res = check(body)
    bads = [r for r in res if r[2] == 'BAD']
    par = [r for r in res if r[2] == 'PARALLEL' and r[3] < 1e-9]
    print(body['tag'], '| faces', len(body['faces']), '| BAD', bads, '| coplanar-close', par)
