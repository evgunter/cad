//! Review probe: opened shells of prisms and turned bodies held to a section
//! oracle that reads the drawing alone. `[filter]` picks rows by name.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use geom_core::{Point2, Point3, Tol, Vec3};
use std::f64::consts::PI;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{block, face_edges, finished, prism, revolved_about_y};
use topo::{AtRestBody, Body, FaceKey, Opening, OpeningMode, ShellError, Shelled};

fn tol() -> Tol {
    Tol::witness()
}
type P = [f64; 2];
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: P, b: P, k: f64) -> P {
    [a[0] + k * b[0], a[1] + k * b[1]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn unit(a: P) -> P {
    let l = a[0].hypot(a[1]);
    [a[0] / l, a[1] / l]
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Prism(f64),
    Turn,
}

/// A section, counterclockwise: each vertex with the bulge of the edge from it.
#[derive(Clone, Debug)]
struct Sec {
    kind: Kind,
    pts: Vec<(f64, f64, f64)>,
}

impl Sec {
    fn body(&self) -> AtRestBody<f64> {
        let v: Vec<_> = self
            .pts
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect();
        let b = match self.kind {
            Kind::Prism(l) => prism(v, l, tol()),
            Kind::Turn => revolved_about_y(v, sweep::Revolution::Full, tol()),
        };
        finished("the drawing", b, tol())
    }
    fn face(&self, body: &AtRestBody<f64>, e: usize) -> Vec<FaceKey> {
        let n = self.pts.len();
        let (a, b) = (self.pts[e], self.pts[(e + 1) % n]);
        let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
        let sec = |p: Point3<f64>| match self.kind {
            Kind::Prism(_) => [p.x, p.y],
            Kind::Turn => [p.x.hypot(p.z), p.y],
        };
        let near = |p: P, q: (f64, f64, f64)| (p[0] - q.0).hypot(p[1] - q.1) < 1e-7;
        body.faces()
            .map(|x| x.0)
            .filter(|&f| {
                let ps: Vec<P> = face_edges(body, f)
                    .into_iter()
                    .flat_map(|e| {
                        let (u, v) = body.edge_vertices(e).unwrap();
                        [sec(at(u)), sec(at(v))]
                    })
                    .collect();
                let has = |q: (f64, f64, f64)| {
                    (self.kind == Kind::Turn && q.0 < 1e-12) || ps.iter().any(|&p| near(p, q))
                };
                !ps.is_empty() && ps.iter().all(|&p| near(p, a) || near(p, b)) && has(a) && has(b)
            })
            .collect()
    }
    /// Flattened, each piece with the edge it is of.
    fn flat(&self) -> Vec<(P, usize)> {
        const N: usize = 400;
        let n = self.pts.len();
        let mut out = vec![];
        for i in 0..n {
            let (x, y, b) = self.pts[i];
            let (x1, y1, _) = self.pts[(i + 1) % n];
            out.push(([x, y], i));
            if b != 0.0 {
                let (p, q) = ([x, y], [x1, y1]);
                let ch = sub(q, p);
                let mid = add(p, ch, 0.5);
                // centre is left of the chord for a ccw arc under a half turn
                let left = [-ch[1], ch[0]];
                let k = (1.0 - b * b) / (4.0 * b);
                let c = add(mid, left, k);
                let sw = 4.0 * b.atan();
                let r0 = sub(p, c);
                for j in 1..N {
                    let a = sw * j as f64 / N as f64;
                    let (s, co) = a.sin_cos();
                    out.push((
                        [c[0] + r0[0] * co - r0[1] * s, c[1] + r0[0] * s + r0[1] * co],
                        i,
                    ));
                }
            }
        }
        out
    }
    /// The volume of the body and of the hollow, by the drawing.
    fn hollow(&self, open: &[usize], t: f64) -> f64 {
        let pl = self.flat();
        let n = pl.len();
        let e = |i: usize| {
            let i = i % n;
            (pl[i].0, pl[(i + 1) % n].0, pl[i].1)
        };
        let axis = |a: P, b: P| self.kind == Kind::Turn && a[0] < 1e-12 && b[0] < 1e-12;
        let mut shapes: Vec<Vec<P>> = vec![];
        let nrm = |i: usize| {
            let (a, b, _) = e(i);
            let d = unit(sub(b, a));
            [d[1], -d[0]]
        };
        for i in 0..n {
            let (a, b, of) = e(i);
            if open.contains(&of) || axis(a, b) {
                continue;
            }
            let m = nrm(i);
            shapes.push(vec![a, b, add(b, m, -t), add(a, m, -t)]);
            let j = (i + 1) % n;
            let (c, d, of2) = e(j);
            let m2 = nrm(j);
            let kept2 = !open.contains(&of2) && !axis(c, d);
            if kept2 && cross(sub(b, a), sub(d, c)) < -1e-14 {
                let k = -t / (1.0 + dot(m, m2));
                shapes.push(vec![
                    b,
                    add(b, m, -t),
                    [b[0] + k * (m[0] + m2[0]), b[1] + k * (m[1] + m2[1])],
                    add(b, m2, -t),
                ]);
            }
        }
        // flat ends past a re-entrant corner that the wall leans under
        for i in 0..n {
            for (w, o, at_end) in [(i, (i + 1) % n, true), ((i + 1) % n, i, false)] {
                let (a, b, ow) = e(w);
                let (c, d, oo) = e(o);
                if open.contains(&ow) || axis(a, b) || !open.contains(&oo) {
                    continue;
                }
                let turn = if at_end {
                    cross(sub(b, a), sub(d, c))
                } else {
                    cross(sub(d, c), sub(b, a))
                };
                let (mw, mo) = (nrm(w), nrm(o));
                let p = if at_end { b } else { a };
                if turn < -1e-14 && dot(mw, mo) < -1e-14 {
                    let dir = unit(sub(b, a));
                    let q0 = add(p, mw, -t);
                    let s = -dot(sub(q0, p), mo) / dot(dir, mo);
                    shapes.push(vec![p, q0, add(q0, dir, s)]);
                }
            }
        }
        let mut ys: Vec<f64> = pl
            .iter()
            .map(|p| p.0[1])
            .chain(shapes.iter().flatten().map(|p| p[1]))
            .collect();
        ys.sort_by(f64::total_cmp);
        let span = |poly: &[P], y: f64| -> Vec<f64> {
            let m = poly.len();
            let mut xs = vec![];
            for i in 0..m {
                let (a, b) = (poly[i], poly[(i + 1) % m]);
                if (a[1] > y) != (b[1] > y) {
                    xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            xs.sort_by(f64::total_cmp);
            xs
        };
        let poly: Vec<P> = pl.iter().map(|p| p.0).collect();
        let w = |a: f64, b: f64| {
            if self.kind == Kind::Turn {
                PI * (b * b - a * a)
            } else {
                b - a
            }
        };
        let line = |y: f64| -> f64 {
            let b = span(&poly, y);
            let mut iv: Vec<(f64, f64)> = shapes
                .iter()
                .filter_map(|s| {
                    let x = span(s, y);
                    (x.len() >= 2).then(|| (x[0], x[x.len() - 1]))
                })
                .collect();
            iv.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut got = 0.0;
            for c in b.chunks(2) {
                if c.len() < 2 {
                    continue;
                }
                let mut at = c[0];
                for &(p, q) in &iv {
                    if p > at {
                        got += w(at, p.min(c[1])).max(0.0);
                    }
                    at = at.max(q);
                    if at >= c[1] {
                        break;
                    }
                }
                if at < c[1] {
                    got += w(at, c[1]);
                }
            }
            got
        };
        // Gauss, two points, on many slices between stops.
        let mut sum = 0.0;
        let total = ys[ys.len() - 1] - ys[0];
        for s in ys.windows(2) {
            let h = s[1] - s[0];
            if h < 1e-13 {
                continue;
            }
            let k = ((h / total * 1500.0).ceil() as usize).max(6);
            let d = h / k as f64;
            for i in 0..k {
                let m = s[0] + d * (i as f64 + 0.5);
                let g = d / 2.0 / 3f64.sqrt();
                sum += d / 2.0 * (line(m - g) + line(m + g));
            }
        }
        match self.kind {
            Kind::Prism(l) => sum * (l - 2.0 * t),
            Kind::Turn => sum,
        }
    }
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .map(|m| m.enclosure.volume)
        .unwrap_or(f64::NAN)
}
fn open(
    body: &AtRestBody<f64>,
    f: &[FaceKey],
    t: f64,
    mode: OpeningMode,
) -> Result<Result<Shelled<f64>, ShellError<f64>>, String> {
    let o = Opening::of_list(f.to_vec(), mode).unwrap();
    catch_unwind(AssertUnwindSafe(|| {
        topo::shell_open(body, t, &o, tol(), geom_core::WorkAllowance::ONE)
    }))
    .map_err(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or(e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    })
}
fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// One line for each mode; `want` is the hollow's volume, where it is known.
fn crosses(body: &AtRestBody<f64>) -> String {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    topo::geometric(body, tol()).map_or("-".into(), |g| {
        let f: Vec<_> = body.faces().map(|x| x.0).collect();
        let b = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        match embedded(&g, f, geom_core::Band::linear(tol()).unwrap(), b).verdict {
            Embedding::Embedded => "EMBEDDED".into(),
            Embedding::Crosses(_) => "CROSSES".into(),
            _ => "undecided".into(),
        }
    })
}

fn row(name: &str, body: &AtRestBody<f64>, f: &[FaceKey], t: f64, want: Option<f64>) {
    let whole = volume(body);
    for mode in [OpeningMode::Flat, OpeningMode::Square] {
        let said = match open(body, f, t, mode) {
            Err(p) => format!("PANIC {p}"),
            Ok(Err(e)) => {
                let d = format!("{e:?}");
                format!("refuses [{}] {e}", cut(&d, 90))
            }
            Ok(Ok(s)) => {
                let got = whole - volume(&s.body);
                let t3 = topo::validate_geometric(&s.body, tol()).is_ok();
                let m = catch_unwind(AssertUnwindSafe(|| mesh::tessellate(&s.body, 1e-3, tol())))
                    .map(|m| {
                        m.map(|m| mesh::validate::check_mesh(&m).is_ok())
                            .unwrap_or(false)
                    })
                    .unwrap_or(false);
                let bad = mode == OpeningMode::Square
                    && want.is_some_and(|w| {
                        (got - w).abs() > 2e-5 * (whole.abs() + w.abs()).max(1e-9)
                    });
                format!(
                    "OPENS {} hollow {got:.7} want {} t3 {t3} mesh {m} shells {} solids {} ends {}{}",
                    if ["pocket", "sink", "void", "control"]
                        .iter()
                        .any(|k| name.contains(k))
                    {
                        crosses(&s.body)
                    } else {
                        String::new()
                    },
                    want.map_or("-".into(), |w| format!("{w:.7}")),
                    s.body.shells().count(),
                    s.body.solids().count(),
                    s.naming.ends.faces.len(),
                    if bad || !t3 || !m {
                        "   <<<<<< WRONG"
                    } else {
                        ""
                    }
                )
            }
        };
        println!("{name} | {} | {said}", mode.word());
    }
}
fn sec(name: &str, s: &Sec, opened: &[usize], t: f64) {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let b = s.body();
        let f: Vec<_> = opened.iter().flat_map(|&e| s.face(&b, e)).collect();
        (b, f)
    }));
    let Ok((b, f)) = r else {
        println!("{name} | no body");
        return;
    };
    if f.is_empty() {
        println!("{name} | no face");
        return;
    }
    row(name, &b, &f, t, Some(s.hollow(opened, t)));
}
fn poly(kind: Kind, p: &[(f64, f64)]) -> Sec {
    Sec {
        kind,
        pts: p.iter().map(|&(x, y)| (x, y, 0.0)).collect(),
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let filter = std::env::args().nth(1).unwrap_or_default();
    let on = |k: &str| filter.is_empty() || k.contains(&filter);
    let t = 0.2;
    println!("eps {:e}", tol().eps());
    if on("control") {
        sec(
            "control trapezoid",
            &poly(Kind::Prism(4.0), &[(0., 0.), (6., 0.), (5., 3.), (0.5, 3.)]),
            &[2],
            t,
        );
        sec(
            "control turned cup",
            &poly(Kind::Turn, &[(0., 0.), (3., 0.), (2., 3.), (0., 3.)]),
            &[2],
            t,
        );
        sec(
            "control ell",
            &poly(
                Kind::Prism(4.0),
                &[
                    (0., 0.),
                    (6., 0.),
                    (6., 1.5),
                    (2.5, 1.5),
                    (2., 3.),
                    (0., 3.),
                ],
            ),
            &[2],
            t,
        );
    }
    if on("boss") {
        // A conical boss on a tray h deep; the tray's top is opened.
        for h in [0.21, 0.25, 0.3, 0.33, 0.35, 0.4, 1.0] {
            for (r0, r1) in [(1.0, 0.5), (1.0, 0.8)] {
                sec(
                    &format!("boss h {h} cone {r0}->{r1}"),
                    &poly(
                        Kind::Turn,
                        &[
                            (0., 0.),
                            (3., 0.),
                            (3., h),
                            (r0, h),
                            (r1, h + 0.5),
                            (0., h + 0.5),
                        ],
                    ),
                    &[2],
                    t,
                );
            }
        }
        for h in [0.21, 0.25, 0.3, 0.4, 1.0] {
            sec(
                &format!("boss prism h {h}"),
                &poly(
                    Kind::Prism(4.0),
                    &[
                        (0., 0.),
                        (6., 0.),
                        (6., h),
                        (4., h),
                        (3.5, h + 0.5),
                        (0., h + 0.5),
                    ],
                ),
                &[2],
                t,
            );
        }
    }
    if on("void") {
        // A turned block with a conical void, the void's small end opened.
        for gap in [0.21, 0.25, 0.3, 0.33, 0.35, 0.4, 0.6] {
            let outer = Sec {
                kind: Kind::Turn,
                pts: vec![
                    (0., 0., 0.),
                    (3., 0., 0.),
                    (3., 2. + gap, 0.),
                    (0., 2. + gap, 0.),
                ],
            };
            let hole = poly(Kind::Turn, &[(0., 1.), (1.5, 1.), (0.5, 2.), (0., 2.)]);
            let (a, b) = (outer.body(), hole.body());
            let cutb = topo::subtract(&a, &b, tol()).expect("cut");
            let body = finished("voided", Body::clone(&cutb.body().unwrap().body), tol());
            let f = hole.face(&body, 2);
            // The hollow: the block's inside, less the void with its walls; the
            // void's opened end lets the space over it in.
            let mat = {
                // section with the void's outline taken backwards, joined along the axis
                let s = Sec {
                    kind: Kind::Turn,
                    pts: vec![
                        (0., 0., 0.),
                        (3., 0., 0.),
                        (3., 2. + gap, 0.),
                        (0., 2. + gap, 0.),
                        (0., 2., 0.),
                        (0.5, 2., 0.),
                        (1.5, 1., 0.),
                        (0., 1., 0.),
                    ],
                };
                s.hollow(&[4], t)
            };
            row(&format!("void roof {gap}"), &body, &f, t, Some(mat));
        }
    }
    if on("narrow") {
        // A mouth g wide between a wall smooth with it (a round) and a leaning one.
        for (a, name) in [(45f64, "45"), (30., "30"), (60., "60")] {
            for g in [0.05, 0.09, 0.1, 0.12, 0.13, 0.14, 0.15, 0.2, 0.3] {
                let k = a.to_radians().tan();
                let r = 0.5;
                let h = 2.0;
                // left: a quarter round from (-r, h-r) to (0,h)
                let s = Sec {
                    kind: Kind::Prism(4.0),
                    pts: vec![
                        (-r, 0., 0.),
                        (g + k * h, 0., 0.),
                        (g, h, 0.),
                        (0., h, (PI / 8.).tan()),
                        (-r, h - r, 0.),
                    ],
                };
                sec(&format!("narrow smooth/{name} g {g}"), &s, &[2], t);
            }
        }
        for g in [
            0.12, 0.16, 0.19, 0.2, 0.205, 0.21, 0.215, 0.22, 0.225, 0.23, 0.24, 0.26, 0.3, 0.35,
            0.5,
        ] {
            for (a, b) in [(60f64, 45f64), (45., 45.), (70., 30.), (75., 60.)] {
                let (k, l, h) = (a.to_radians().tan(), b.to_radians().tan(), 1.0);
                sec(
                    &format!("narrow {a}/{b} g {g}"),
                    &poly(
                        Kind::Prism(4.0),
                        &[(-k * h, 0.), (g + l * h, 0.), (g, h), (0., h)],
                    ),
                    &[2],
                    t,
                );
            }
        }
    }
    if on("chamfer") {
        for c in [0.02, 0.05, 0.08, 0.09, 0.12, 0.2, 0.4] {
            sec(
                &format!("chamfer {c} one side"),
                &poly(
                    Kind::Prism(4.0),
                    &[(0., 0.), (6., 0.), (6., 3. - c), (6. - c, 3.), (0., 3.)],
                ),
                &[3],
                t,
            );
            sec(
                &format!("chamfer {c} turned"),
                &poly(
                    Kind::Turn,
                    &[(0., 0.), (3., 0.), (3., 3. - c), (3. - c, 3.), (0., 3.)],
                ),
                &[3],
                t,
            );
        }
    }
    if on("shallow") {
        for h in [0.21, 0.25, 0.3, 0.35, 0.45] {
            for k in [0.3, 1.0] {
                sec(
                    &format!("shallow prism h {h} lean {k}"),
                    &poly(
                        Kind::Prism(4.0),
                        &[(0., 0.), (6., 0.), (6. - k * h, h), (k * h, h)],
                    ),
                    &[2],
                    t,
                );
                sec(
                    &format!("shallow turned h {h} lean {k}"),
                    &poly(Kind::Turn, &[(0., 0.), (3., 0.), (3. - k * h, h), (0., h)]),
                    &[2],
                    t,
                );
            }
        }
    }
    if on("sink") {
        // A countersunk through hole beside a rounded rim, turned: the mouth is a ring.
        for g in [0.06, 0.08, 0.09, 0.1, 0.12, 0.14, 0.16, 0.3] {
            let (r, b) = (0.5, (PI / 8.).tan());
            for (h, name) in [(2.0, "45")] {
                let s = Sec {
                    kind: Kind::Turn,
                    pts: vec![
                        (1., 0., 0.),
                        (3.5 + g, 0., 0.),
                        (3.5 + g, h - r, b),
                        (3.0 + g, h, 0.),
                        (3.0, h, 0.),
                        (1., h - 2., 0.),
                    ],
                };
                let _ = &s;
                let s = Sec {
                    kind: Kind::Turn,
                    pts: vec![
                        (1.5, 0., 0.),
                        (3.5 + g, 0., 0.),
                        (3.5 + g, h - r, b),
                        (3.0 + g, h, 0.),
                        (3.0, h, 0.),
                        (1.5, 0.5, 0.),
                    ],
                };
                sec(&format!("sink {name} g {g}"), &s, &[3], t);
            }
        }
    }
    if on("two") {
        for w in [0.3, 0.45, 1.0] {
            // both ends of a barrel section; and two mouths with a kept strip between
            sec(
                &format!("two both ends lean {w}"),
                &poly(
                    Kind::Prism(4.0),
                    &[
                        (0.3, 0.),
                        (2.7, 0.),
                        (3., 1.),
                        (2.7, 2.),
                        (0.3, 2.),
                        (0., 1.),
                    ],
                ),
                &[0, 3],
                t,
            );
            sec(
                &format!("two beside a groove {w}"),
                &poly(
                    Kind::Prism(4.0),
                    &[
                        (0., 0.),
                        (6., 0.),
                        (6., 3.),
                        (3. + w, 3.),
                        (3.2, 2.),
                        (2.8, 2.),
                        (3. - w, 3.),
                        (0., 3.),
                    ],
                ),
                &[2, 6],
                t,
            );
            sec(
                &format!("two beside a chamfer {w}"),
                &poly(
                    Kind::Prism(4.0),
                    &[(0., 0.), (6., 0.), (6., 3. - w), (6. - w, 3.), (0., 3.)],
                ),
                &[1, 3],
                t,
            );
            let b = (PI / 8.).tan();
            sec(
                &format!("two beside a round {w}"),
                &Sec {
                    kind: Kind::Prism(4.0),
                    pts: vec![
                        (0., 0., 0.),
                        (6., 0., 0.),
                        (6., 3. - w, b),
                        (6. - w, 3., 0.),
                        (0., 3., 0.),
                    ],
                },
                &[1, 3],
                t,
            );
        }
    }
    if on("under") {
        // A rounded block with a void in its middle, d under the opened top.
        for d in [0.21, 0.25, 0.35, 0.45] {
            for ball in [false, true] {
                let sharp = finished("b", block::<f64>(6., 4., 3., tol()), tol());
                let edges: Vec<_> = sharp.edges().map(|e| e.0).collect();
                let round = sweep::blend::fillet_edges(&sharp, &edges, 0.4, tol()).unwrap();
                let round = finished("r", Body::clone(&round.body), tol());
                let v = if ball {
                    let c = revolved_about_y(
                        vec![(Point2::new(0., -0.5), 1.0), (Point2::new(0., 0.5), 0.0)],
                        sweep::Revolution::Full,
                        tol(),
                    );
                    let c = topo::transform_rigid(
                        &c,
                        &geom_core::RigidMotion::translation(Vec3::new(3., 2., 3. - d - 0.5))
                            .unwrap(),
                    );
                    match c {
                        Ok(c) => finished("ball", c, tol()),
                        Err(e) => {
                            println!("ball: {e:?}");
                            continue;
                        }
                    }
                } else {
                    let c: Body<f64> = sweep::test_support::brick(
                        (2.5, 3.5),
                        (1.5, 2.5),
                        (3. - d - 1., 3. - d),
                        tol(),
                    );
                    finished("box", c, tol())
                };
                let Ok(c) = topo::subtract(&round, &v, tol()) else {
                    println!("under: no cut");
                    continue;
                };
                let body = finished("voided", Body::clone(&c.body().unwrap().body), tol());
                let top = body.faces().map(|f| f.0).filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame }) if (frame.origin().z - 3.).abs() < 1e-9 && frame.axis().z.abs() > 0.99)).collect::<Vec<_>>();
                row(
                    &format!("under {} {d} below", if ball { "a ball" } else { "a box" }),
                    &body,
                    &top,
                    t,
                    None,
                );
            }
        }
    }

    if on("pocket") {
        // A turned plate with a tapered blind pocket whose floor is opened: the
        // web under the floor is w thick, and the pocket's wall leans by the slope k.
        for k in [1.0f64, 0.5, 0.176] {
            for w in [0.205, 0.21, 0.23, 0.25, 0.28, 0.3, 0.33, 0.35, 0.5] {
                let s = poly(
                    Kind::Turn,
                    &[
                        (0., 0.),
                        (3., 0.),
                        (3., w + 1.),
                        (0.5 + k, w + 1.),
                        (0.5, w),
                        (0., w),
                    ],
                );
                let up = 0.2 * k.atan().cos() * 0. + 0.2 * (1. / (1. + k * k).sqrt()).acos().sin();
                sec(
                    &format!(
                        "pocket slope {k} web {w} (the end reaches {up:.3} in, the hollow is {:.3} deep)",
                        w - 0.2
                    ),
                    &s,
                    &[4],
                    t,
                );
            }
        }
    }
    if on("tray") {
        for h in [0.35, 0.5] {
            let sharp = finished("tray", block::<f64>(6., 4., h, tol()), tol());
            let at = |v| sharp.vertex_points().find(|(k, _)| *k == v).unwrap().1;
            let e: Vec<_> = sharp
                .edges()
                .map(|e| e.0)
                .filter(|&e| {
                    let (a, b) = sharp.edge_vertices(e).unwrap();
                    let (a, b) = (at(a), at(b));
                    a.z.min(b.z) > h - 1e-9 && a.x.max(b.x) < 1e-9
                })
                .collect();
            let r = sweep::blend::fillet_edges(&sharp, &e, 0.25, tol()).unwrap();
            let r = finished("t", Body::clone(&r.body), tol());
            let top: Vec<_> = r.faces().map(|f| f.0).filter(|&f| matches!(r.face_surface(f), Ok(geom::Surface::Plane { frame }) if (frame.origin().z - h).abs() < 1e-9 && frame.axis().z.abs() > 0.99)).collect();
            row(&format!("tray {h}"), &r, &top, t, None);
        }
    }
    if on("pairs") {
        let sharp = finished("b", block::<f64>(3., 2., 2., tol()), tol());
        let edges: Vec<_> = sharp.edges().map(|e| e.0).collect();
        let r = sweep::blend::fillet_edges(&sharp, &edges, 0.4, tol()).unwrap();
        let b = finished("r", Body::clone(&r.body), tol());
        let f: Vec<_> = b.faces().map(|x| x.0).collect();
        let what = |i: usize| match b.face_surface(f[i]) {
            Ok(geom::Surface::Plane { frame }) => {
                let n = b.get_face(f[i]).unwrap().sense.signed(frame.axis());
                format!("flat({:.0},{:.0},{:.0})", n.x, n.y, n.z)
            }
            Ok(geom::Surface::Cylinder { frame, .. }) => format!(
                "round at ({:.1},{:.1},{:.1})",
                frame.origin().x,
                frame.origin().y,
                frame.origin().z
            ),
            _ => "ball".into(),
        };
        let share = |i: usize, j: usize| {
            let a = face_edges(&b, f[i]);
            face_edges(&b, f[j]).iter().any(|e| a.contains(e))
        };
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for i in 0..f.len() {
            for j in i..f.len() {
                if i != j && share(i, j) {
                    continue;
                }
                let kind = |s: &str| {
                    s.split(|c: char| c == ' ' || c == '(')
                        .next()
                        .unwrap()
                        .to_string()
                };
                let mut ks = [kind(&what(i)), kind(&what(j))];
                ks.sort();
                let fs = if i == j { vec![f[i]] } else { vec![f[i], f[j]] };
                // One body in four of the balls' and rounds' pairs; every pair of flats.
                if ks != ["flat", "flat"] && (i * 7 + j) % 4 != 0 {
                    continue;
                }
                let said = match open(&b, &fs, 0.15, OpeningMode::Square) {
                    Err(p) => format!("PANIC {p}"),
                    Ok(Err(e)) => format!("{e}"),
                    Ok(Ok(c)) => format!(
                        "opens t3 {}",
                        topo::validate_geometric(&c.body, tol()).is_ok()
                    ),
                };
                let flat = match open(&b, &fs, 0.15, OpeningMode::Flat) {
                    Ok(Err(ShellError::NoFlatEnd { square, .. })) => {
                        format!("NoFlatEnd offers={square}")
                    }
                    Ok(Ok(_)) => "opens".into(),
                    Ok(Err(e)) => cut(&format!("{e:?}"), 30),
                    Err(p) => format!("PANIC {p}"),
                };
                let key = format!(
                    "{}{ks:?} flat {flat} | square {}",
                    if i == j { "one " } else { "two " },
                    cut(&said, 330)
                );
                if !seen.contains_key(&key) {
                    println!("{} + {}: {key}", what(i), what(j));
                }
                *seen.entry(key).or_default() += 1;
            }
        }
        for (k, v) in seen {
            println!("{v:5} {}", cut(&k, 150));
        }
    }
    if on("again") {
        // What a second shell, of 0.03, makes of an opened body, by the mode it was opened in.
        let b8 = (PI / 8.).tan();
        let pr = |p: Vec<(f64, f64, f64)>| Sec {
            kind: Kind::Prism(4.0),
            pts: p,
        };
        let rows: Vec<(&str, Sec, Vec<usize>)> = vec![
            (
                "one side leans",
                poly(Kind::Prism(4.0), &[(0., 0.), (6., 0.), (5.5, 3.), (0., 3.)]),
                vec![2],
            ),
            (
                "two sides lean alike",
                poly(
                    Kind::Prism(4.0),
                    &[(0., 0.), (6., 0.), (5.5, 3.), (0.5, 3.)],
                ),
                vec![2],
            ),
            (
                "a chamfer beside the mouth",
                poly(
                    Kind::Prism(4.0),
                    &[(0., 0.), (6., 0.), (6., 2.6), (5.6, 3.), (0., 3.)],
                ),
                vec![3],
            ),
            (
                "a round beside the mouth",
                pr(vec![
                    (0., 0., 0.),
                    (6., 0., 0.),
                    (6., 2.6, b8),
                    (5.6, 3., 0.),
                    (0., 3., 0.),
                ]),
                vec![3],
            ),
            (
                "rounds on both sides",
                pr(vec![
                    (0., 0., 0.),
                    (6., 0., 0.),
                    (6., 2.6, b8),
                    (5.6, 3., 0.),
                    (0.4, 3., b8),
                    (0., 2.6, 0.),
                ]),
                vec![3],
            ),
            (
                "at a round",
                pr(vec![
                    (0., 0., 0.),
                    (6., 0., 0.),
                    (6., 2.6, b8),
                    (5.6, 3., 0.),
                    (0., 3., 0.),
                ]),
                vec![2],
            ),
            (
                "a turned cup",
                poly(Kind::Turn, &[(0., 0.), (3., 0.), (2., 3.), (0., 3.)]),
                vec![2],
            ),
            (
                "a turned round rim",
                Sec {
                    kind: Kind::Turn,
                    pts: vec![
                        (0., 0., 0.),
                        (3., 0., 0.),
                        (3., 2.6, b8),
                        (2.6, 3., 0.),
                        (0., 3., 0.),
                    ],
                },
                vec![3],
            ),
            (
                "an upright box",
                poly(Kind::Prism(4.0), &[(0., 0.), (6., 0.), (6., 3.), (0., 3.)]),
                vec![2],
            ),
        ];
        for (name, s, o) in rows {
            let b = s.body();
            let f: Vec<_> = o.iter().flat_map(|&e| s.face(&b, e)).collect();
            for mode in [OpeningMode::Flat, OpeningMode::Square] {
                let said = match open(&b, &f, t, mode) {
                    Ok(Ok(c)) => {
                        match topo::shell(&c.body, 0.03, tol(), geom_core::WorkAllowance::ONE) {
                            Ok(_) => "shells again".to_string(),
                            Err(e) => format!("no second shell: {}", cut(&format!("{e:?}"), 120)),
                        }
                    }
                    Ok(Err(e)) => format!("not opened: {}", cut(&format!("{e:?}"), 40)),
                    Err(p) => format!("PANIC {p}"),
                };
                println!("{name} | {} | {said}", mode.word());
            }
        }
    }
    if on("touch") {
        // Two faces of a rounded block that meet at one vertex and share no edge.
        let sharp = finished("b", block::<f64>(3., 2., 2., tol()), tol());
        let edges: Vec<_> = sharp.edges().map(|e| e.0).collect();
        let r = sweep::blend::fillet_edges(&sharp, &edges, 0.4, tol()).unwrap();
        let b = finished("r", Body::clone(&r.body), tol());
        let f: Vec<_> = b.faces().map(|x| x.0).collect();
        let vs = |i: usize| -> Vec<_> {
            face_edges(&b, f[i])
                .into_iter()
                .flat_map(|e| {
                    let (u, v) = b.edge_vertices(e).unwrap();
                    [u, v]
                })
                .collect()
        };
        for t in [0.15, 0.05, 0.01, 0.002] {
            let mut seen = std::collections::BTreeMap::<String, usize>::new();
            for i in 0..f.len() {
                for j in i + 1..f.len() {
                    let (a, c) = (face_edges(&b, f[i]), face_edges(&b, f[j]));
                    if a.iter().any(|e| c.contains(e)) {
                        continue;
                    }
                    let at_vertex = {
                        let (p, q) = (vs(i), vs(j));
                        p.iter().any(|v| q.contains(v))
                    };
                    if !at_vertex && (i * 5 + j) % 6 != 0 {
                        continue;
                    }
                    let said = match open(&b, &[f[i], f[j]], t, OpeningMode::Square) {
                        Err(p) => format!("PANIC {p}"),
                        Ok(Err(e)) => cut(&format!("{e:?}"), 16),
                        Ok(Ok(_)) => "opens".into(),
                    };
                    *seen
                        .entry(format!("t {t} meet at a vertex {at_vertex}: {said}"))
                        .or_default() += 1;
                }
            }
            for (k, v) in seen {
                println!("{v:5} {k}");
            }
        }
    }
    if on("fuzz") {
        fuzz();
    }
    if on("sets") {
        sets();
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn n(&mut self, k: usize) -> usize {
        (self.f() * k as f64) as usize % k
    }
}

/// `p` with the convex corners that `pick` takes rounded at `r`, where there is room.
fn filleted(p: &[P], r: f64, pick: impl Fn(usize) -> bool) -> Vec<(f64, f64, f64)> {
    let n = p.len();
    let mut out = vec![];
    for i in 0..n {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let (u, v) = (unit(sub(a, b)), unit(sub(c, b)));
        let ang = dot(u, v).clamp(-1., 1.).acos();
        let back = r / (ang / 2.).tan();
        let room = |q: P| (sub(q, b)[0].hypot(sub(q, b)[1])) * 0.45 > back;
        if pick(i) && cross(sub(b, a), sub(c, b)) > 0. && room(a) && room(c) {
            let (s, e) = (add(b, u, back), add(b, v, back));
            out.push((s[0], s[1], ((PI - ang) / 4.).tan()));
            out.push((e[0], e[1], 0.));
        } else {
            out.push((b[0], b[1], 0.));
        }
    }
    out
}

/// Random star-shaped outlines, one or two sides opened, held to the drawing.
fn fuzz() {
    let seed = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1u64);
    let count = std::env::var("COUNT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300usize);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for case in 0..count {
        let mut g = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15)
            ^ (case as u64 + 1).wrapping_mul(0xD1B54A32D192ED03));
        for _ in 0..5 {
            g.f();
        }
        let n = 4 + g.n(5);
        let star: Vec<P> = (0..n)
            .map(|i| {
                let a = 2. * PI * (i as f64 + g.r(-0.35, 0.35)) / n as f64;
                let r = g.r(0.5, 2.0);
                [r * a.cos(), r * a.sin()]
            })
            .collect();
        if (0..n).any(|i| cross(star[i], star[(i + 1) % n]) <= 0.05) {
            continue;
        }
        let t = [0.05, 0.12, 0.25][g.n(3)];
        let r = [0.08, 0.2, 0.4][g.n(3)];
        let mask = if g.f() < 0.5 { 0 } else { g.n(1 << n) };
        let s = Sec {
            kind: Kind::Prism(1.5),
            pts: filleted(&star, r, |i| mask >> i & 1 == 1),
        };
        let m = s.pts.len();
        let first = g.n(m);
        let mut opened = vec![first];
        if g.f() < 0.4 {
            let k = g.n(m);
            if k != first && (k + 1) % m != first && (first + 1) % m != k {
                opened.push(k);
            }
        }
        let Ok((b, f)) = catch_unwind(AssertUnwindSafe(|| {
            let b = s.body();
            let f: Vec<_> = opened.iter().flat_map(|&e| s.face(&b, e)).collect();
            (b, f)
        })) else {
            *tally.entry("no body".into()).or_default() += 1;
            continue;
        };
        if f.len() != opened.len() {
            *tally.entry("no face".into()).or_default() += 1;
            continue;
        }
        let closed = topo::shell(&b, t, tol(), geom_core::WorkAllowance::ONE).is_ok();
        let whole = volume(&b);
        let want = s.hollow(&opened, t);
        let flat = open(&b, &f, t, OpeningMode::Flat);
        let flat_said = match &flat {
            Ok(Ok(_)) => "opens".to_string(),
            Ok(Err(ShellError::NoFlatEnd { square, .. })) => format!("NoFlatEnd offers={square}"),
            Ok(Err(_)) => "refuses".into(),
            Err(p) => format!("PANIC {p}"),
        };
        let sq = match open(&b, &f, t, OpeningMode::Square) {
            Err(p) => format!("PANIC {p}"),
            Ok(Err(ShellError::NoSquareEnd { why, .. })) => format!("NoSquareEnd {why:?}"),
            Ok(Err(e)) => cut(&format!("{e:?}"), 34),
            Ok(Ok(c)) => {
                let got = whole - volume(&c.body);
                let t3 = topo::validate_geometric(&c.body, tol()).is_ok();
                let me = mesh::tessellate(&c.body, 1e-3, tol())
                    .map(|m| mesh::validate::check_mesh(&m).is_ok())
                    .unwrap_or(false);
                if !((got - want).abs() < 3e-4) || !t3 || !me {
                    println!(
                        "case {case} WRONG t {t} open {opened:?} got {got} want {want} t3 {t3} mesh {me} flat {flat_said} closed {closed} {:?}",
                        s.pts
                    );
                    "WRONG".into()
                } else {
                    "right".into()
                }
            }
        };
        if (sq != "right" && sq != "WRONG")
            && (flat_said == "opens"
                || closed
                || flat_said.contains("true")
                || sq.contains("PANIC"))
        {
            println!(
                "case {case} square: {sq}; flat {flat_said}; closed {closed}; t {t} open {opened:?} {:?}",
                s.pts
            );
        }
        *tally
            .entry(format!("flat {flat_said} | square {sq} | closed {closed}"))
            .or_default() += 1;
    }
    for (k, v) in tally {
        println!("{v:5} {k}");
    }
}

/// Every set of one, two or three faces of a few bodies, for a panic or a body
/// that is not one.
fn sets() {
    let mut bodies: Vec<(&str, AtRestBody<f64>)> = vec![];
    let k = |p: &[(f64, f64)]| poly(Kind::Prism(2.0), p).body();
    bodies.push((
        "frustum bar",
        k(&[(0., 0.), (3., 0.), (2.5, 2.), (0.3, 2.)]),
    ));
    bodies.push((
        "ell",
        k(&[
            (0., 0.),
            (3., 0.),
            (3.2, 1.),
            (1.4, 1.),
            (1.2, 2.5),
            (0., 2.5),
        ]),
    ));
    let sharp = finished("b", block::<f64>(3., 2., 2., tol()), tol());
    let edges: Vec<_> = sharp.edges().map(|e| e.0).collect();
    if let Ok(r) = sweep::blend::fillet_edges(&sharp, &edges, 0.4, tol()) {
        bodies.push(("rounded", finished("r", Body::clone(&r.body), tol())));
    }
    bodies.push((
        "turned",
        poly(
            Kind::Turn,
            &[
                (0.5, 0.),
                (2., 0.),
                (1.7, 1.5),
                (1.2, 1.5),
                (0.9, 1.0),
                (0.7, 1.0),
            ],
        )
        .body(),
    ));
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for (name, b) in &bodies {
        let f: Vec<_> = b.faces().map(|x| x.0).collect();
        let n = f.len();
        let mut sets: Vec<Vec<usize>> = vec![];
        for i in 0..n {
            sets.push(vec![i]);
            for j in i + 1..n {
                sets.push(vec![i, j]);
                if n < 12 {
                    for l in j + 1..n {
                        sets.push(vec![i, j, l]);
                    }
                }
            }
        }
        for s in sets {
            let fs: Vec<_> = s.iter().map(|&i| f[i]).collect();
            let said =
                [OpeningMode::Flat, OpeningMode::Square].map(|m| match open(b, &fs, 0.15, m) {
                    Err(p) => format!("PANIC {}", cut(&p, 160)),
                    Ok(Err(ShellError::NoFlatEnd { square, .. })) => {
                        format!("NoFlatEnd offers={square}")
                    }
                    Ok(Err(ShellError::NoSquareEnd { why, .. })) => format!("NoSquareEnd {why:?}"),
                    Ok(Err(e)) => cut(&format!("{e:?}"), 24),
                    Ok(Ok(c)) => {
                        let t3 = topo::validate_geometric(&c.body, tol()).is_ok();
                        let me = mesh::tessellate(&c.body, 1e-3, tol())
                            .map(|m| mesh::validate::check_mesh(&m).is_ok())
                            .unwrap_or(false);
                        format!("opens t3 {t3} mesh {me}")
                    }
                });
            if said
                .iter()
                .any(|s| s.contains("PANIC") || s.contains("false") && s.contains("opens"))
                || (said[0].contains("true") && !said[1].starts_with("opens"))
            {
                println!("{name} {s:?}: {said:?}");
            }
            *tally
                .entry(format!("{name}: flat {} | square {}", said[0], said[1]))
                .or_default() += 1;
        }
    }
    for (k, v) in tally {
        println!("{v:5} {k}");
    }
}
