# The truths framed.rs::projected_integrals_hold_high_precision_truths
# holds (framed_truths.in, this script's output): a NURBS evaluated by de
# Boor in mpmath at 40 digits, u' = (x y' - y x')/(x^2+y^2) from the
# curve's own derivative, integrated by tanh-sinh per knot span.
import mpmath as mp

mp.mp.dps = 40
F = mp.mpf


def polar(d, rho, z):
    a = mp.radians(d)
    rho = F(float(rho))
    return [rho * mp.cos(a), rho * mp.sin(a), F(z)]


chords = [
    (
        [0, 0, 0, 0, 1, 1, 1, 1],
        3,
        [[1, 0, 0], [1, 1.2, 0.3], [-0.5, 1.3, 0.9], [-1.1, 0.2, 1.4]],
        [1, 0.7, 1.3, 1],
    ),
    (
        [0, 0, 0, 0, 1, 1, 1, 1],
        3,
        [
            polar(150, 1.0, 0),
            polar(200, "1.5620499", 0.3),
            polar(260, "1.3928388", 0.9),
            polar(320, "1.1180340", 1.4),
        ],
        [1, 0.7, 1.3, 1],
    ),
    (
        [0, 0, 0, F(1) / 3, F(2) / 3, 1, 1, 1],
        2,
        [
            polar(0, 1.0, 0),
            polar(100, 1.3, 0.4),
            polar(220, 1.2, 0.8),
            polar(340, 1.25, 1.2),
            polar(470, 1.0, 1.6),
        ],
        [1, 0.8, 1.1, 0.9, 1],
    ),
]


def basis(knots, p, i, t):
    if p == 0:
        inside = knots[i] <= t < knots[i + 1]
        last = t == knots[-1] and knots[i] < t <= knots[i + 1]
        return F(1) if inside or last else F(0)
    a = F(0)
    b = F(0)
    if knots[i + p] != knots[i]:
        a = (t - knots[i]) / (knots[i + p] - knots[i]) * basis(knots, p - 1, i, t)
    if knots[i + p + 1] != knots[i + 1]:
        b = (
            (knots[i + p + 1] - t)
            / (knots[i + p + 1] - knots[i + 1])
            * basis(knots, p - 1, i + 1, t)
        )
    return a + b


def hom(c, t):
    """The carrier's homogeneous point (B, w) at t, from the f64 control
    values the Rust row passes."""
    knots, p, points, w = c
    out = [F(0)] * 4
    for i in range(len(points)):
        n = basis(knots, p, i, t)
        for k in range(3):
            out[k] += n * F(float(points[i][k])) * F(float(w[i]))
        out[3] += n * F(float(w[i]))
    return out


r, voff, vsign, anc = F(0.8), F(0.3), -1, F(0.25)


def integrand(cc, t, k):
    b = hom(cc, t)
    db = (
        mp.diff(lambda s: hom(cc, s)[0], t),
        mp.diff(lambda s: hom(cc, s)[1], t),
    )
    du = (b[0] * db[1] - b[1] * db[0]) / (b[0] ** 2 + b[1] ** 2)
    v = voff + vsign * b[2] / b[3]
    rho2 = (b[0] ** 2 + b[1] ** 2) / b[3] ** 2
    return [-(3 * r * r - rho2) / 2 * (v - anc) * du, -r * (v - anc) * du, du][k]


res = []
for c in chords:
    knots = [F(float(k)) for k in c[0]]
    cc = (knots, c[1], c[2], c[3])
    brk = sorted({F(0), F(1), F(0.37)} | {k for k in knots if 0 < k < 1})
    row = []
    for k in range(3):
        row.append(
            sum(
                mp.quad(lambda t, cc=cc, k=k: integrand(cc, t, k), [brk[i], brk[i + 1]])
                for i in range(len(brk) - 1)
            )
        )
    res.append(row)
print(
    "["
    + ", ".join("[" + ", ".join(mp.nstr(x, 20) for x in row) + "]" for row in res)
    + "]"
)
