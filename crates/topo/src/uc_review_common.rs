// REVIEW PROBE for PR 8404 (`embed/one-unread-corner`), included inside
// `injective::posed_rows::uc_review`. Prints; asserts only its own fixtures.
// Run: cargo nextest run -p topo uc_review --no-capture

type V = [f64; 3];

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V, k: f64) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn unit(a: V) -> V {
    scale(a, 1.0 / dot(a, a).sqrt())
}
fn chart_of(p: V) -> (f64, f64) {
    (p[1].atan2(p[0]), p[2].clamp(-1.0, 1.0).asin())
}

/// The seam direction of the circle about `n`: the cyclic-next axis of
/// `n`'s dominant component, made perpendicular (x: y, y: z, z: x, as
/// `triangle()` has them).
fn u_ref_of(n: V) -> V {
    let a = [n[0].abs(), n[1].abs(), n[2].abs()];
    let k = if a[0] >= a[1] && a[0] >= a[2] {
        0
    } else if a[1] >= a[2] {
        1
    } else {
        2
    };
    let mut e = [0.0; 3];
    e[(k + 1) % 3] = 1.0;
    unit(add(e, scale(n, -dot(e, n))))
}

/// A convex spherical polygon on the unit sphere: the caps `n·p ≥ d`, in
/// the order its boundary runs them, each counter-clockwise about its own
/// axis. Vertex `i + 1` is where circle `i` ends and circle `i + 1`
/// begins; edge index `i` is circle `i`. Uses are what the mint stores
/// (`posed_use` on the stored chart).
fn polygon(planes: &[(V, f64)]) -> (Boundary, Vec<V>) {
    let k = planes.len();
    let ns: Vec<V> = planes.iter().map(|&(n, _)| unit(n)).collect();
    let ds: Vec<f64> = planes.iter().map(|&(_, d)| d).collect();
    let verts: Vec<V> = (0..k)
        .map(|i| {
            let j = (i + 1) % k;
            let g = dot(ns[i], ns[j]);
            let a = (ds[i] - g * ds[j]) / (1.0 - g * g);
            let b = (ds[j] - g * ds[i]) / (1.0 - g * g);
            let base = add(scale(ns[i], a), scale(ns[j], b));
            let c = cross(ns[i], ns[j]);
            let t = ((1.0 - dot(base, base)) / dot(c, c)).sqrt();
            assert!(t.is_finite(), "circles {i} and {j} meet");
            add(base, scale(c, t))
        })
        .collect();
    let s = sphere();
    let mut hull = [(f64::INFINITY, f64::NEG_INFINITY); 2];
    let mut edges = Vec::new();
    for i in 0..k {
        let (n, d) = (ns[i], ds[i]);
        let (start, end) = (verts[(i + k - 1) % k], verts[i]);
        let centre = scale(n, d);
        let r = (1.0 - d * d).sqrt();
        let u = u_ref_of(n);
        let w = cross(n, u);
        let ang = |p: V| {
            let q = add(p, scale(centre, -1.0));
            dot(q, w).atan2(dot(q, u))
        };
        let (t0, mut t1) = (ang(start), ang(end));
        if t1 <= t0 {
            t1 += core::f64::consts::TAU;
        }
        let (mut interior_lo, mut interior_hi) = ([false; 2], [false; 2]);
        for m in 0..=4000 {
            let t = t0 + (t1 - t0) * (m as f64) / 4000.0;
            let p = add(centre, add(scale(u, r * t.cos()), scale(w, r * t.sin())));
            let c = chart_of(p);
            for (ax, x) in [c.0, c.1].into_iter().enumerate() {
                let inner = m != 0 && m != 4000;
                if x < hull[ax].0 {
                    hull[ax].0 = x;
                    interior_lo[ax] = inner;
                }
                if x > hull[ax].1 {
                    hull[ax].1 = x;
                    interior_hi[ax] = inner;
                }
            }
        }
        let _ = (interior_lo, interior_hi);
        let placeholder = Use {
            plus: true,
            image: None,
            iso: None,
            curve: None,
        };
        let mut rim = circle_rim(
            (i + 1) as u64,
            [((i + k - 1) % k + 1) as u64, (i + 1) as u64],
            (
                pt(centre[0], centre[1], centre[2]),
                v3(n[0], n[1], n[2]),
                v3(u[0], u[1], u[2]),
                r,
            ),
            (t0, t1),
            placeholder,
        );
        let stored_use = posed_use(&s, &rim, &rim.uses[0], band());
        rim.uses[0] = stored_use;
        edges.push(rim);
    }
    // A superset of the hull holds the face: a hair past the samples.
    let pad = 1e-5;
    let b = Boundary {
        unmet: None,
        corners: Vec::new(),
        sense: true,
        edges,
        vertices: verts
            .iter()
            .enumerate()
            .map(|(i, p)| (vertex((i + 1) as u64), pt(p[0], p[1], p[2])))
            .collect(),
        extent: Some([
            (hull[0].0 - pad, hull[0].1 + pad),
            (hull[1].0 - pad, hull[1].1 + pad),
        ]),
        outer: Some((0..k).map(|i| (i, true)).collect()),
        facts: None,
        loops: [None; 2],
    }
    .with_runs();
    (b, verts)
}

fn x() -> V {
    [1.0, 0.0, 0.0]
}
fn y() -> V {
    [0.0, 1.0, 0.0]
}
fn z() -> V {
    [0.0, 0.0, 1.0]
}
/// The normal of the great circle through the `x` axis at angle `a` from
/// the equator, its cap toward increasing angle.
fn tilt(a: f64) -> V {
    [0.0, -a.sin(), a.cos()]
}

fn piece_of<'a>(
    s: &'a Surface<Interval>,
    b: &'a Boundary,
    cell: ((f64, f64), (f64, f64)),
    local: &'a Local,
    ball: Ball,
) -> Piece<'a> {
    Piece {
        face: face(1),
        surface: s,
        whole: false,
        boundary: b,
        u: cell.0,
        v: cell.1,
        local,
        ball,
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Got {
    Vacuous,
    Read,
    Local,
    Collapsed,
    Stuck(Stuck),
}

fn present_at(
    s: &Surface<Interval>,
    b: &Boundary,
    cell: ((f64, f64), (f64, f64)),
    near: (&[usize], &[VertexKey]),
) -> (Got, Local) {
    let (local, ball) = reach(s, b, cell);
    let piece = piece_of(s, b, cell, &local, ball);
    let face_poses = FacePoses::default();
    let poses = Poses::of(&face_poses);
    let got = match present(&piece, near.0, near.1, band(), &poses) {
        Ok(Presentation::Vacuous) => Got::Vacuous,
        Ok(_) => Got::Read,
        Err(Unpresented::Local) => Got::Local,
        Err(Unpresented::Collapsed(_)) => Got::Collapsed,
        Err(Unpresented::Structural(at)) => Got::Stuck(at),
    };
    (got, local)
}


fn fixtures() -> Vec<(&'static str, Vec<(V, f64)>)> {
    let neg = |v: V| scale(v, -1.0);
    vec![
        ("triangle x,y,equator", vec![(x(), A), (y(), A), (z(), 0.0)]),
        (
            "three small circles",
            vec![(x(), A), (y(), A), ([0.1, 0.2, 1.0], 0.15)],
        ),
        (
            "pie at the x pole: cap x>=.6, great circles tilt 1.1 and 0.3",
            vec![(x(), 0.6), (neg(tilt(1.1)), 0.0), (tilt(0.3), 0.0)],
        ),
        (
            "pie at the x pole, one wall the equator",
            vec![(x(), 0.6), (neg(tilt(0.9)), 0.0), (tilt(0.0), 0.0)],
        ),
        (
            "pie at the x pole, perpendicular walls",
            vec![
                (x(), 0.6),
                (neg(tilt(0.3 + core::f64::consts::FRAC_PI_2)), 0.0),
                (tilt(0.3), 0.0),
            ],
        ),
        (
            "x,y and a great circle through the x axis (tilt .2)",
            vec![(x(), A), (y(), A), (tilt(0.2), 0.0)],
        ),
        (
            "x,y and a great circle through the x axis (tilt -.3)",
            vec![(x(), A), (y(), A), (tilt(-0.3), 0.0)],
        ),
        (
            "x, y(.4) and a small circle about the tilted axis",
            vec![(x(), A), (y(), 0.4), (tilt(0.2), 0.1)],
        ),
        (
            "x, the parallel z<=.8, y, equator",
            vec![(x(), A), (neg(z()), -0.8), (y(), A), (z(), 0.0)],
        ),
        (
            "the meridian x>=0, cap y>=.25, great circle tilt .35",
            vec![(x(), 0.0), (y(), A), (tilt(0.35), 0.0)],
        ),
        (
            "great circles: x>=0 meridian, tilt .35, and a great circle about (1,1,0)",
            vec![(x(), 0.0), ([-1.0, 1.0, 0.0], 0.0), (tilt(0.35), 0.0)],
        ),
    ]
}

