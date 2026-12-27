//! **A link's least along a segment covers a member whose least is at a root
//! that the box leaves without a place** (`topo::Link::lowest_on`): where two
//! planes' runs along the segment differ by an enclosure that holds zero, the
//! place where they stand equally far is unbounded, and some member's least is
//! there.
//!
//! Red on a least over the bounded roots alone: the poses by a third of the
//! box's half width, the search by up to a half.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/topo/src/link.rs"];

use geom_core::sym::{ParamSymbol, SymBudget};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual, Interval, Point3, Sym, Tol};
use topo::{AtRestPolicy, Body, Link};

type P = [f64; 3];
type Box3 = [(f64, f64); 3];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (-10.0, 0.0), (-10.0, -10.0), (0.0, -10.0)];
const OBTUSE: [(f64, f64); 4] = [(0.0, 0.0), (-10.0, 10.0), (-10.0, -10.0), (4.0, -10.0)];
const SHARP: [(f64, f64); 3] = [(0.0, 0.0), (-10.0, 3.0), (-10.0, -3.0)];
const REFLEX: [(f64, f64); 6] = [
    (0.0, 0.0),
    (0.0, 10.0),
    (-10.0, 10.0),
    (-10.0, -10.0),
    (10.0, -10.0),
    (10.0, 0.0),
];

/// The link of the prism over `profile`, `z` from −10 to 0, at the origin's
/// upright edge, about its middle, or at the vertex at the origin.
fn link<T>(profile: &[(f64, f64)], edge: bool) -> Link<T>
where
    T: Decide + AtRestPolicy + geom_brep::ScalarLanes,
{
    let body: Body<T> = topo::test_support::prism_z(profile, -10.0, 0.0, Tol::witness()).body;
    let at = |v, z: f64| {
        let p = topo::readback::vertex_point(&body, v).unwrap();
        [p.x, p.y, p.z - T::from_f64(z)]
            .into_iter()
            .all(|c| !geom_core::structure_nonzero(c))
    };
    if edge {
        let (e, _) = body
            .edges()
            .find(|&(e, _)| {
                let (a, b) = body.edge_vertices(e).unwrap();
                (at(a, 0.0) && at(b, -10.0)) || (at(b, 0.0) && at(a, -10.0))
            })
            .unwrap();
        let middle = Point3::new(T::zero(), T::zero(), T::from_f64(-5.0));
        Link::on_edge(&body, e, middle, band()).unwrap()
    } else {
        let (v, _) = body.vertices().find(|&(v, _)| at(v, 0.0)).unwrap();
        Link::at_point(&body, v, band()).unwrap()
    }
}

fn exact(p: P) -> Box3 {
    p.map(|x| (x, x))
}

fn boxed(b: Box3) -> Point3<Interval> {
    let [x, y, z] = b.map(|(lo, hi)| Interval::from_bounds(lo, hi));
    Point3::new(x, y, z)
}

fn member(p: P) -> Point3<f64> {
    Point3::new(p[0], p[1], p[2])
}

/// One end exact; of the other, one coordinate from `−h/2` to `3h/2`. The
/// member at its low end is deepest a third of the way along, `h/3` under the
/// ends.
fn one_end_moving(h: f64) -> ([Box3; 2], [P; 2]) {
    let start = [-0.1, -0.1 - h, -4.0];
    let end = [(-0.1 - 0.5 * h, -0.1 + 1.5 * h), (-0.1, -0.1), (-3.0, -3.0)];
    ([exact(start), end], [start, [-0.1 - 0.5 * h, -0.1, -3.0]])
}

/// The pose at an edge and at a vertex, at every scalar that encloses a box.
#[test]
fn a_lost_ties_member_is_in_the_least_at_every_scalar_that_holds_a_box() {
    for edge in [true, false] {
        let point = link::<f64>(&SQUARE, edge);
        let plain = link::<Interval>(&SQUARE, edge);
        let dual = link::<Dual<Interval>>(&SQUARE, edge);
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        for h in [1e-2, 1e-5] {
            let ([a, b], [p, q]) = one_end_moving(h);
            let want = point.lowest_on((member(p), member(q)), band()).unwrap();
            assert!(
                (want + 0.1 + h / 3.0).abs() < 1e-3 * h,
                "the member's least"
            );
            let check = |what: &str, got: Interval| {
                assert!(
                    got.lo() <= want && want <= got.hi() && want - got.lo() <= h,
                    "{what}, edge {edge}, h {h:e}: [{:e}, {:e}] and {want:e}",
                    got.lo(),
                    got.hi()
                );
            };
            check(
                "interval",
                plain.lowest_on((boxed(a), boxed(b)), band()).unwrap(),
            );
            // The start moved along y: neither end's nearest face reads it,
            // and the tie does.
            let along = |p: Point3<Interval>, y: f64| {
                let d = |v| Interval::from_bounds(v, v);
                Point3::new(
                    Dual::new(p.x, d(0.0)),
                    Dual::new(p.y, d(y)),
                    Dual::new(p.z, d(0.0)),
                )
            };
            let got = dual
                .lowest_on((along(boxed(a), 1.0), along(boxed(b), 0.0)), band())
                .unwrap();
            check("dual", got.value);
            let step = 1e-3 * h;
            let moved = point
                .lowest_on((member([p[0], p[1] + step, p[2]]), member(q)), band())
                .unwrap();
            let slope = (moved - want) / step;
            assert!(slope > 0.1, "the member's least moves: {slope}");
            assert!(
                got.deriv.lo() <= slope && slope <= got.deriv.hi() && got.deriv.hi() <= 1.01,
                "edge {edge}, h {h:e}: the derivative [{:e}, {:e}] and {slope:e}",
                got.deriv.lo(),
                got.deriv.hi()
            );
            if h < 1e-3 {
                // One width at `Sym`, whose link is built again in its session.
                continue;
            }
            let (got, _) = geom_core::sym::with_session(budget, || {
                let sym = link::<Sym<Interval>>(&SQUARE, edge);
                let of = |b: Box3, id: u64| {
                    let mut id = 3 * id;
                    let [x, y, z] = b.map(|(lo, hi)| {
                        id += 1;
                        if lo == hi {
                            geom_core::Real::from_f64(lo)
                        } else {
                            Sym::param_over(
                                ParamSymbol::new(id),
                                Interval::from_bounds(lo, hi),
                                lo,
                                hi,
                            )
                        }
                    });
                    Point3::new(x, y, z)
                };
                let got = sym.lowest_on((of(a, 0), of(b, 1)), band()).unwrap();
                Interval::from_bounds(got.lo(), got.hi())
            });
            check("sym", got);
        }
    }
}

/// **A search aimed at the ties that a box loses**, at an edge and at a vertex
/// of a square, an obtuse, a sharp and a reflex prism: one end stands `h` off
/// two planes' tie on one side and the other about `h` off it on the other,
/// its box as wide, the segment running along the edge by up to 2 m from
/// anywhere in it. No member is outside its enclosure.
#[test]
fn no_member_is_outside_the_least_about_a_lost_tie() {
    let label = "link_lost_ties";
    let mut r = test_utils::fuzz::start(label);
    let mut bad = Vec::new();
    let (mut read, mut refused) = (0, 0);
    for (name, profile) in [
        ("square", &SQUARE[..]),
        ("obtuse", &OBTUSE[..]),
        ("sharp", &SHARP[..]),
        ("reflex", &REFLEX[..]),
    ] {
        // The outward normals of the two faces at the origin's edge.
        let normal = |(ax, ay): (f64, f64), (bx, by): (f64, f64)| {
            let l = (bx - ax).hypot(by - ay);
            [(by - ay) / l, (ax - bx) / l]
        };
        let (n, m) = (
            normal(profile[profile.len() - 1], profile[0]),
            normal(profile[0], profile[1]),
        );
        let det = n[0] * m[1] - n[1] * m[0];
        // The point at depth `p` under the first plane and `q` under the second.
        let under = |p: f64, q: f64| [(q * n[1] - p * m[1]) / det, (p * m[0] - q * n[0]) / det];
        for edge in [true, false] {
            let (over, point) = (link::<Interval>(profile, edge), link::<f64>(profile, edge));
            for _ in 0..test_utils::fuzz::scaled(150) {
                let d = r.range(0.05, 1.0);
                let h = 10f64.powf(r.range(-6.0, -1.0));
                let (a, b) = (under(d, d + h), under(d + r.range(-0.6, 0.4) * h, d));
                let z = r.range(-7.0, -3.0);
                let run = 2.0 * 10f64.powf(r.range(-3.0, 0.0));
                let (w, v) = (r.range(0.0, 2.0) * h, r.range(-1.0, 2.0).max(0.0) * h);
                let (w, v) = if r.unit() < 0.5 { (w, v) } else { (v, w) };
                let still = exact([a[0], a[1], z]);
                let moving = [
                    (b[0] - w, b[0] + w),
                    (b[1] - v, b[1] + v),
                    (z + run, z + run),
                ];
                let (x0, x1) = if r.unit() < 0.3 {
                    (moving, still)
                } else {
                    (still, moving)
                };
                let Ok(got) = over.lowest_on((boxed(x0), boxed(x1)), band()) else {
                    refused += 1;
                    continue;
                };
                read += 1;
                for k in 0..12 {
                    let mut pick = |b: Box3| {
                        b.map(|(lo, hi)| {
                            let u = r.unit();
                            let u = if k < 6 { u.round() } else { u };
                            (lo + u * (hi - lo)).clamp(lo, hi)
                        })
                    };
                    let (p, q) = (pick(x0), pick(x1));
                    if let Ok(want) = point.lowest_on((member(p), member(q)), band())
                        && !(got.lo() - 1e-14 <= want && want <= got.hi() + 1e-14)
                    {
                        bad.push(format!(
                            "{name}, edge {edge}: {x0:?} to {x1:?}: [{:e}, {:e}] misses {want:e}",
                            got.lo(),
                            got.hi()
                        ));
                    }
                }
            }
        }
    }
    assert!(refused * 10 <= read, "{refused} refuse, {read} read");
    assert!(
        bad.is_empty(),
        "{} missed:\n{}",
        bad.len(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **An everyday pose is read as near as its box is wide**, and its derivative
/// keeps a bound: a long edge parallel to a block's, the block turned so that
/// no divisor is zero but for rounding, at its edge and at its vertex. Red where
/// a seam, a ray that parts one face's wedges, ties as an edge does, by the
/// width of that tie's place, and where one is counted as a lost root.
#[test]
fn a_long_edge_beside_a_long_edge_keeps_its_least_and_its_derivative() {
    let turned = |[x, y, z]: P| [0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y, z];
    let profile: Vec<(f64, f64)> = SQUARE
        .iter()
        .map(|&(x, y)| {
            let [x, y, _] = turned([x, y, 0.0]);
            (x, y)
        })
        .collect();
    // Each pose, and what its derivative along x is between: the nearest
    // face's normal's, or of two faces or the edge that tie, theirs. In a face
    // at an edge it has no bound.
    let poses: [(&str, P, [f64; 2]); 5] = [
        ("inside", [-0.1, -0.2, -9.0], [0.8, 0.8]),
        ("in the bisector plane", [-0.1, -0.1, -9.0], [-0.6, 0.8]),
        ("over a face", [-0.5, 0.01, -9.0], [-0.6, -0.6]),
        ("in a face", [-0.5, 0.0, -9.0], [-0.6, 0.6]),
        ("past the edge", [0.01, 0.02, -9.0], [-0.18, 0.0]),
    ];
    for edge in [true, false] {
        let over = link::<Dual<Interval>>(&profile, edge);
        let point = link::<f64>(&profile, edge);
        for (what, a, [least, most]) in poses {
            let (a, b) = (turned(a), turned([a[0], a[1], -1.0]));
            let want = point.lowest_on((member(a), member(b)), band()).unwrap();
            for w in [0.0, 1e-9, 1e-6] {
                // The whole edge moved along x.
                let of = |p: P| {
                    let p = boxed(p.map(|c| (c - w, c + w)));
                    let d = |v: f64| Interval::from_bounds(v, v);
                    Point3::new(
                        Dual::new(p.x, d(1.0)),
                        Dual::new(p.y, d(0.0)),
                        Dual::new(p.z, d(0.0)),
                    )
                };
                let got = over.lowest_on((of(a), of(b)), band()).unwrap();
                let (value, slope) = (got.value, got.deriv);
                assert!(
                    value.lo() <= want
                        && want <= value.hi()
                        && value.hi() - value.lo() <= 32.0 * w + 1e-12,
                    "{what}, edge {edge}, {w:e}: [{:e}, {:e}] and {want:e}",
                    value.lo(),
                    value.hi()
                );
                assert!(
                    (edge && what == "in a face")
                        || slope.lo() >= least - 0.01 && slope.hi() <= most + 0.01,
                    "{what}, edge {edge}, {w:e}: the derivative [{:e}, {:e}]",
                    slope.lo(),
                    slope.hi()
                );
            }
        }
    }
}

/// **A seam costs nothing**: an edge's faces are held as two wedges each, and
/// the ray between them is no edge. A segment in a face, along that ray, its
/// divisors zero but for the box.
#[test]
fn a_segment_along_a_seam_keeps_its_least() {
    let over = link::<Interval>(&SQUARE, true);
    for w in [1e-9, 1e-6] {
        let of = |p: P| boxed(p.map(|c| (c - w, c + w)));
        let got = over
            .lowest_on((of([-4.0, 0.0, -5.0]), of([-2.0, 0.0, -5.0])), band())
            .unwrap();
        assert!(
            got.lo() >= -16.0 * w && got.lo() <= 0.0 && got.hi() >= w,
            "{w:e}: [{:e}, {:e}]",
            got.lo(),
            got.hi()
        );
    }
}
