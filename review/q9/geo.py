"""Reviewer q9's own geometry: the spans as the kernel's sketch door builds them, in
numpy float64 (and mpmath for a second look). Nothing here is taken from the PR."""
import math, struct
import numpy as np

TAU = 2 * math.pi

def hx(x):
    return struct.pack('>d', float(x)).hex()

class Seg:
    """kind 'L': v=[x0,y0,x1,y1]; 'A': +[cx,cy,r,sweep]; 'E': +[cx,cy,tilt,su,sv,sweep]."""
    def __init__(self, kind, v):
        self.kind, self.v = kind, [float(x) for x in v]
        a = np.array(self.v[0:2]); self.a = a; self.b = np.array(self.v[2:4])
        if kind == 'L':
            d = self.b - a; self.len = float(np.hypot(*d)); self.dir = d / self.len
        elif kind == 'A':
            self.c = np.array(self.v[4:6]); self.r = self.v[6]; self.sw = self.v[7]
            u = a - self.c; self.u0 = u / np.hypot(*u)
            self.len = abs(self.sw) * self.r
        else:
            self.c = np.array(self.v[4:6]); t = self.v[6]
            self.su, self.sv, self.sw = self.v[7], self.v[8], self.v[9]
            self.U = np.array([math.cos(t), math.sin(t)]); self.V = np.array([-math.sin(t), math.cos(t)])
            la = a - self.c
            self.E0 = math.atan2(la @ self.V / self.sv, la @ self.U / self.su)
            self.len = abs(self.sw) * max(self.su, self.sv)
    def words(self):
        return self.kind + ' ' + ' '.join(hx(x) for x in self.v)
    def pts(self, s):
        """Carrier points at shares s in [0,1] of the parameter range."""
        s = np.asarray(s, dtype=float)[:, None]
        if self.kind == 'L':
            return self.a + s * self.len * self.dir
        if self.kind == 'A':
            th = s * self.sw
            n0 = np.array([-self.u0[1], self.u0[0]])
            return self.c + self.r * (np.cos(th) * self.u0 + np.sin(th) * n0)
        E = self.E0 + s * self.sw
        return self.c + self.su * np.cos(E) * self.U + self.sv * np.sin(E) * self.V
    def end(self, which):
        return self.pts([0.0 if which == 'S' else 1.0])[0]
    def dist(self, P):
        """Distance of each point of P (n,2) to the span."""
        P = np.asarray(P, dtype=float)
        if self.kind == 'L':
            t = np.clip((P - self.a) @ self.dir, 0.0, self.len)
            return np.hypot(*(P - (self.a + t[:, None] * self.dir)).T)
        ends = np.minimum(np.hypot(*(P - self.end('S')).T), np.hypot(*(P - self.end('E')).T))
        if self.kind == 'A':
            q = P - self.c
            n0 = np.array([-self.u0[1], self.u0[0]])
            ang = np.arctan2(q @ n0, q @ self.u0) * np.sign(self.sw)
            ang = np.mod(ang, TAU)
            on = np.abs(np.hypot(*q.T) - self.r)
            return np.where(ang <= abs(self.sw), np.minimum(on, ends), ends)
        out = np.empty(len(P))
        M = 4096
        s = np.linspace(0, 1, M + 1)
        C = self.pts(s)
        for i in range(0, len(P), 512):
            p = P[i:i + 512]
            d2 = ((p[:, None, :] - C[None, :, :]) ** 2).sum(-1)
            k = d2.argmin(1)
            lo, hi = s[np.maximum(k - 1, 0)], s[np.minimum(k + 1, M)]
            g = (math.sqrt(5) - 1) / 2
            f = lambda t: ((self._pt(t) - p) ** 2).sum(-1)
            x1, x2 = hi - g * (hi - lo), lo + g * (hi - lo)
            f1, f2 = f(x1), f(x2)
            for _ in range(70):
                m = f1 < f2
                hi = np.where(m, x2, hi); lo = np.where(m, lo, x1)
                nx1 = hi - g * (hi - lo); nx2 = lo + g * (hi - lo)
                x1, x2 = nx1, nx2
                f1, f2 = f(x1), f(x2)
            out[i:i + 512] = np.sqrt(np.minimum(np.minimum(f1, f2), d2.min(1)))
        return np.minimum(out, ends)
    def _pt(self, s):
        E = self.E0 + s * self.sw
        return self.c + (self.su * np.cos(E))[:, None] * self.U + (self.sv * np.sin(E))[:, None] * self.V
    def implicit(self, P):
        """A signed function of P that is zero on the carrier."""
        P = np.asarray(P, dtype=float)
        if self.kind == 'L':
            q = P - self.a
            return q[:, 0] * self.dir[1] - q[:, 1] * self.dir[0]
        if self.kind == 'A':
            return np.hypot(*(P - self.c).T) - self.r
        q = P - self.c
        return np.hypot(q @ self.U / self.su, q @ self.V / self.sv) - 1.0
    def reversed(self):
        if self.kind == 'L':
            return Seg('L', self.v[2:4] + self.v[0:2])
        v = list(self.v); v[0:2] = self.v[2:4]; v[2:4] = self.v[0:2]; v[-1] = -v[-1]
        return Seg(self.kind, v)
    def moved(self, rot=0.0, shift=(0.0, 0.0), mirror=False):
        def pt(x, y):
            if mirror: y = -y
            return [x * math.cos(rot) - y * math.sin(rot) + shift[0], x * math.sin(rot) + y * math.cos(rot) + shift[1]]
        v = list(self.v)
        v[0:2] = pt(*self.v[0:2]); v[2:4] = pt(*self.v[2:4])
        if self.kind != 'L':
            v[4:6] = pt(*self.v[4:6])
            if mirror: v[-1] = -v[-1]
        if self.kind == 'E':
            v[6] = (-self.v[6] if mirror else self.v[6]) + rot
        return Seg(self.kind, v)

def shares(n=3000, floor=1e-12):
    """Shares of a span, close together toward both ends."""
    g = np.logspace(math.log10(floor), math.log10(0.5), n // 3)
    return np.unique(np.concatenate([[0.0], g, 1 - g, np.linspace(0, 1, n // 3), [1.0]]))

def judge(a, b, shared, eps, n=3000, edge=9.9):
    """Whether a and b, read as meeting at `shared` alone, do: a list of what is wrong.
    shared: list of (end of a, end of b), each 'S' or 'E'."""
    E = 10 * eps
    wrong = []
    info = {}
    for (one, other, mine) in [(a, b, [x for x, _ in shared]), (b, a, [y for _, y in shared])]:
        s = shares(n)
        P = one.pts(s)
        g = other.dist(P)
        lo, hi = 0, len(s) - 1
        if 'S' in mine:
            while lo < len(s) and g[lo] <= E: lo += 1
        if 'E' in mine:
            while hi >= 0 and g[hi] <= E: hi -= 1
        if lo > hi:
            wrong.append(('never-leaves', float(g.max() / eps)))
            continue
        mid = g[lo:hi + 1]
        k = int(mid.argmin())
        info.setdefault('least', []).append(float(mid[k] / eps))
        if mid[k] < edge * eps:
            where = float(np.hypot(*(P[lo + k] - P[0]).T) / eps), float(np.hypot(*(P[lo + k] - P[-1]).T) / eps)
            wrong.append(('in-band-past-corner', float(mid[k] / eps), where))
        # a crossing inside the stretch that the corner is excused: a change of side
        # of the other's carrier where the foot is on the other span.
        F = other.implicit(P)
        scale = float(np.abs(P).max())
        thr = max(0.05 * eps, 256 * 2.2e-16 * scale)
        sd = np.sign(F) * g
        for (i0, i1, endname) in [(0, lo, 'S'), (hi + 1, len(s), 'E')]:
            if i1 - i0 < 2: continue
            seg = sd[i0:i1]
            if endname == 'E': seg = seg[::-1]
            big = np.nonzero(np.abs(seg) > thr)[0]
            if len(big) < 2: continue
            sg = np.sign(seg[big])
            ch = np.nonzero(sg[1:] != sg[:-1])[0]
            if len(ch):
                k = big[ch[0] + 1]
                idx = (i1 - 1 - k) if endname == 'E' else (i0 + k)
                far = float(np.hypot(*(P[idx] - one.end(endname))) / eps)
                if far > 10.0:
                    wrong.append(('crosses-in-stretch', far, float(abs(seg[big]).max() / eps)))
    return wrong, info



def crossings(a, b, shared, eps, n=4000):
    """Where one span changes side of the other, anywhere along it: for samples of one
    whose nearest point of the other is inside it, a change of the sign of the other's
    carrier between two samples that both stand clear of rounding. Each as (how far
    from the nearest shared corner, the most the one stood off the other between that
    corner and the change), in eps; a change within ten eps of a shared corner is the
    corner. `judge` alone looks for a change of side only beside a corner."""
    out = []
    for (one, other, mine) in [(a, b, [x for x, _ in shared]), (b, a, [y for _, y in shared])]:
        s = shares(n)
        P = one.pts(s)
        g = other.dist(P)
        e0, e1 = other.end('S'), other.end('E')
        ends = np.minimum(np.hypot(*(P - e0).T), np.hypot(*(P - e1).T))
        on = g < ends * (1 - 1e-9)
        F = np.sign(other.implicit(P))
        scale = float(max(np.abs(P).max(), max(abs(x) for x in other.v[:-1] if other.kind != 'L') if other.kind != 'L' else 0.0, 1e-300))
        thr = max(0.02 * eps, 64 * 2.2e-16 * scale)
        big = np.nonzero(on & (g > thr))[0]
        corners = [one.end(x) for x in mine]
        for i, j in zip(big[:-1], big[1:]):
            if F[i] == F[j] or not on[i:j + 1].all():
                continue
            # the change is across the span itself, and not across its carrier elsewhere:
            # the span is then no further from either sample than the two are apart
            step = float(np.hypot(*(P[j] - P[i])))
            if max(g[i], g[j]) > 1.01 * step + thr:
                continue
            # halve between the two samples: a crossing of the span brings the one onto
            # it; a pass round the span's end, or noise, does not
            lo_s, hi_s, f_lo = s[i], s[j], F[i]
            met = False
            for _ in range(60):
                mid = 0.5 * (lo_s + hi_s)
                p = one.pts([mid])
                gm = float(other.dist(p)[0])
                em = min(float(np.hypot(*(p[0] - e0))), float(np.hypot(*(p[0] - e1))))
                if gm <= max(thr, 0.25 * eps):
                    met = gm < em * (1 - 1e-9) or em > 10 * eps
                    break
                if not gm < em * (1 - 1e-9):
                    break
                if np.sign(other.implicit(p))[0] == f_lo: lo_s = mid
                else: hi_s = mid
            if not met:
                continue
            x = P[j]
            if corners:
                d = [float(np.hypot(*(x - c))) for c in corners]
                k = int(np.argmin(d)); far = d[k] / eps
                c = corners[k]
                # the samples between that corner and the change
                idx = np.arange(0, i + 1) if np.hypot(*(P[0] - c)) <= np.hypot(*(P[-1] - c)) else np.arange(j, len(s))
                depth = float(g[idx].max() / eps) if len(idx) else 0.0
            else:
                far, depth = float('inf'), float('inf')
            if far > 10.0:
                out.append((far, depth))
    return out
