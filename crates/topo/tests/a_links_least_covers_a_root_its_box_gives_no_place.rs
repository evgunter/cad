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
/// The material on the far side of the origin from [`SQUARE`]'s.
const CORNER: [(f64, f64); 4] = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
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
    link_moved(profile, edge, |x, y| [T::from_f64(x), T::from_f64(y)])
}

/// [`link`], each corner of the profile where `corner` says.
fn link_moved<T>(profile: &[(f64, f64)], edge: bool, corner: impl Fn(f64, f64) -> [T; 2]) -> Link<T>
where
    T: Decide + AtRestPolicy + geom_brep::ScalarLanes,
{
    let mut body = Body::<T>::new();
    topo::test_support::prism_ops(
        &mut body,
        profile,
        (-10.0, 0.0),
        |x, y, z| {
            let [x, y] = corner(x, y);
            Point3::new(x, y, T::from_f64(z))
        },
        topo::test_support::FaceGeometry::Certified,
        Tol::witness(),
    );
    topo::test_support::describe_as_intersections(&mut body, Tol::witness());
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

/// What a reading of a least gave, and whether it left anything on the record.
struct Kept<T> {
    least: Option<T>,
    open: bool,
    empty: bool,
    /// Whether one of them has no margin at all.
    invalid: bool,
}

#[expect(
    clippy::disallowed_methods,
    reason = "a run read for what it records, and dropped"
)]
fn kept<T>(link: &Link<T>, on: (Point3<T>, Point3<T>)) -> Kept<T>
where
    T: Decide + geom::StoresFoot,
{
    let (least, run) = geom_core::k_stats::detached(|| link.lowest_on(on, band()));
    let kept = run.recorded();
    Kept {
        least: least.ok(),
        open: !kept.escalations.is_empty(),
        invalid: kept
            .escalations
            .iter()
            .any(|e| e.source.margin.is_invalid()),
        empty: kept.verdicts.is_empty() && kept.escalations.is_empty() && kept.marks.is_empty(),
    }
}

/// **The least is every member's where its record is empty**, which nothing on
/// the record says ([`Link::lowest_on`]): each member's least is in the box's,
/// read at whatever places of its own.
///
/// An edge of a prism, right but for up to a thousandth, sharp, obtuse or
/// reflex, and a segment inside or outside it, both ends boxed by `1e-9` to
/// `1e-3`: along the edge or across it, the two planes' tie inside it for some
/// members only or for none, or in contact with a face. At `Interval`, and at `Sym` with one corner of the
/// prism moving as well.
///
/// A member that refuses, or leaves a reading open, under a box that is closed
/// is counted by itself: the witness of a leaf that does so has a record that
/// the box has not.
///
/// Red where a box answers with the places it read alone (`past_lost_roots`
/// handing back `least`).
#[test]
fn a_least_with_nothing_on_the_record_is_every_members() {
    let mut r = test_utils::fuzz::start("link_closed_leasts");
    let mut bad = Vec::new();
    let mut seen = [[0usize; 6]; 2];
    for round in 0..test_utils::fuzz::scaled(120) {
        let sym = round % 4 == 0;
        let near = 10f64.powf(r.range(-9.0, -3.0));
        let right = core::f64::consts::FRAC_PI_2;
        let turn = match round % 5 {
            0 | 1 => right + if r.unit() < 0.5 { near } else { -near },
            2 => r.range(0.4, 1.3),
            3 => r.range(1.8, 3.0),
            _ => r.range(3.3, 5.5),
        };
        let start = r.range(0.0, core::f64::consts::TAU);
        let way = |a: f64| [(start + a).cos(), (start + a).sin()];
        let mut profile = vec![(0.0, 0.0)];
        let steps = (turn / 1.2).ceil();
        let mut k = 0.0;
        while k <= steps {
            let [c, s] = way(turn * k / steps);
            profile.push((10.0 * c, 10.0 * s));
            k += 1.0;
        }
        let touches = round % 6 == 5;
        let h = if touches {
            band().zero() * 10f64.powf(r.range(-3.0, -1.0))
        } else {
            10f64.powf(r.range(-9.0, -3.0))
        };
        // The point at depth `p` under the first face and `q` under the last.
        let ([a, b], [c, d]) = (way(0.0), way(turn));
        let (n, m) = ([b, -a], [-d, c]);
        let det = n[0] * m[1] - n[1] * m[0];
        let under = |p: f64, q: f64| [(q * n[1] - p * m[1]) / det, (p * m[0] - q * n[0]) / det];
        let deep = if r.unit() < 0.7 {
            r.range(0.05, 1.0)
        } else {
            r.range(-1.0, -0.05)
        };
        let (x0, x1) = match round % 3 {
            // About the tie, along the edge: off it one way, then the other.
            0 | 1 => (
                under(deep, deep + h),
                under(deep + r.range(-0.6, 0.4) * h, deep),
            ),
            // In contact with the first face, or with both, along it: a member
            // joins places there that a box may lose.
            _ if touches => {
                let far = if r.unit() < 0.5 { 0.0 } else { deep };
                let mut near = || r.range(-0.3, 0.3) * band().zero();
                (under(near(), far + near()), under(near(), far + near()))
            }
            // Anywhere.
            _ => (
                under(deep, deep + r.range(-0.5, 0.5)),
                under(deep + r.range(-0.5, 0.5), deep),
            ),
        };
        let z = r.range(-7.0, -3.0);
        let run = if r.unit() < 0.2 {
            0.0
        } else {
            2.0 * 10f64.powf(r.range(-3.0, 0.0))
        };
        // An exact segment where the corner alone moves.
        let exact = sym && round % 8 == 0;
        let mut wide = |[x, y]: [f64; 2], z: f64, still: bool| {
            [x, y, z].map(|c| {
                let w = [0.0, r.unit(), 1.0][(r.unit() * 3.0) as usize % 3] * h;
                if still { (c, c) } else { (c - w, c + w) }
            })
        };
        let (x0, x1) = (
            wide(x0, z, exact || round % 3 == 0),
            wide(x1, z + run, exact),
        );
        // At `Sym` the profile's second corner moves along y by `[-h, h]`.
        let corner = |u: f64| {
            let (cx, cy) = profile[1];
            move |x: f64, y: f64| [x, if (x, y) == (cx, cy) { y + u } else { y }]
        };
        let (got, moves) = if sym {
            let budget = SymBudget {
                max_terms: 4096,
                max_degree: 128,
            };
            let (got, _) = geom_core::sym::with_session(budget, || {
                let param = |id: u64, lo: f64, hi: f64| -> Sym<Interval> {
                    if lo == hi {
                        geom_core::Real::from_f64(lo)
                    } else {
                        Sym::param_over(ParamSymbol::new(id), Interval::from_bounds(lo, hi), lo, hi)
                    }
                };
                let u = param(7, -h, h);
                let second = profile[1];
                let over = link_moved::<Sym<Interval>>(&profile, true, |x, y| {
                    let c = |v| geom_core::Real::from_f64(v);
                    [c(x), if (x, y) == second { c(y) + u } else { c(y) }]
                });
                let of = |b: Box3, at: u64| {
                    Point3::new(
                        param(at, b[0].0, b[0].1),
                        param(at + 1, b[1].0, b[1].1),
                        param(at + 2, b[2].0, b[2].1),
                    )
                };
                let got = kept(&over, (of(x0, 1), of(x1, 4)));
                Kept {
                    least: got.least.map(|v| Interval::from_bounds(v.lo(), v.hi())),
                    open: got.open,
                    empty: got.empty,
                    invalid: got.invalid,
                }
            });
            (got, h)
        } else {
            let over = link::<Interval>(&profile, true);
            (kept(&over, (boxed(x0), boxed(x1))), 0.0)
        };
        let mut r = test_utils::fuzz::Rng::from_seed(r.next_u64());
        let count = &mut seen[usize::from(sym)];
        count[0] += 1;
        let Some(least) = got.least.filter(|_| !got.open) else {
            count[1] += 1;
            continue;
        };
        assert!(got.empty, "a least that settles leaves nothing");
        let mut members = 0;
        let still = (moves == 0.0).then(|| link::<f64>(&profile, true));
        while members < if sym { 3 } else { 16 } {
            members += 1;
            let ends = r.unit() < 0.6;
            let mut pick = |(lo, hi): (f64, f64)| {
                let u = r.unit();
                (lo + if ends { u.round() } else { u } * (hi - lo)).clamp(lo, hi)
            };
            let u = pick((-moves, moves));
            let (p, q) = (x0.map(&mut pick), x1.map(&mut pick));
            let turned;
            let point = match &still {
                Some(link) => link,
                None => {
                    turned = link_moved::<f64>(&profile, true, corner(u));
                    &turned
                }
            };
            let one = kept(point, (member(p), member(q)));
            count[2] += 1;
            let Some(want) = one.least else {
                count[3] += 1;
                continue;
            };
            if one.open {
                count[4] += 1;
            } else {
                assert!(one.empty, "a member's record is the box's, empty");
            }
            if want < least.lo() + 1e-3 * h && want < -0.01 {
                count[5] += 1;
            }
            if !(least.lo() - 1e-14 <= want && want <= least.hi() + 1e-14) {
                bad.push(format!(
                    "sym {sym}, turn {turn}, h {h:e}: {x0:?} to {x1:?}, corner {u:e}: [{:e}, {:e}] misses {want:e} at {p:?} to {q:?}",
                    least.lo(),
                    least.hi()
                ));
            }
        }
    }
    println!("[boxes, open or refused, members, refused, open, at the low end]: {seen:?}");
    assert!(
        bad.is_empty(),
        "{} missed:\n{}",
        bad.len(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **A box that loses a place settles, and leaves the record that its members
/// leave.** Two poses inside the prism, in boxes `h` wide:
/// - one end moving, where the two planes' tie, the least of some members, has
///   no place over the box, and a member that has it reads it. Red where the
///   places read are recorded.
/// - a segment along the edge, both ends moving, where no piece has a nearest
///   place. Red where a distance is measured at the place that the box loses.
#[test]
fn a_box_that_loses_a_place_leaves_its_members_record() {
    let over = link::<Interval>(&SQUARE, true);
    let point = link::<f64>(&SQUARE, true);
    for h in [1e-2, 1e-3] {
        let about = |p: P| p.map(|c| (c - h, c + h));
        let along = [about([-0.1, -0.2, -3.0]), about([-0.1, -0.2, -1.0])];
        for (what, [a, b]) in [("a tie", one_end_moving(h).0), ("along the edge", along)] {
            let whole = kept(&over, (boxed(a), boxed(b)));
            let least = whole.least.unwrap();
            assert!(whole.empty, "{what}, h {h:e}: the box settles");
            for at in [0.0, 0.5, 1.0] {
                let pick = |(lo, hi): (f64, f64)| (lo + at * (hi - lo)).clamp(lo, hi);
                let one = kept(&point, (member(a.map(pick)), member(b.map(pick))));
                let want = one.least.unwrap();
                assert!(one.empty, "{what}, h {h:e}, the member at {at}");
                assert!(
                    least.lo() - 1e-14 <= want && want <= least.hi() + 1e-14,
                    "{what}, h {h:e}: [{:e}, {:e}] and {want:e} at {at}",
                    least.lo(),
                    least.hi()
                );
            }
        }
    }
}

/// **An exact segment at an edge that moves**: one face turns by `h` over the
/// box, so its offset along the segment has no lowest place, which prunes no
/// tie. The least settles, and is every member's.
#[test]
fn an_exact_segment_at_a_moving_edge_keeps_its_ties() {
    let second = SQUARE[1];
    let moved = |u: f64| {
        link_moved::<f64>(&SQUARE, true, |x, y| {
            [x, if (x, y) == second { y + u } else { y }]
        })
    };
    // Beside the turning face, along it: under the edge's tie at one end.
    let on = [[-0.1, -0.1, -4.0], [-0.3, -0.1, -4.0]];
    for h in [1e-3, 1e-6] {
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (got, _) = geom_core::sym::with_session(budget, || {
            let u: Sym<Interval> =
                Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-h, h), -h, h);
            let c = |v: f64| -> Sym<Interval> { geom_core::Real::from_f64(v) };
            let over = link_moved::<Sym<Interval>>(&SQUARE, true, |x, y| {
                [c(x), if (x, y) == second { c(y) + u } else { c(y) }]
            });
            let [a, b] = on.map(|p| Point3::new(c(p[0]), c(p[1]), c(p[2])));
            let got = kept(&over, (a, b));
            assert!(got.empty, "h {h:e}: the box settles");
            let least = got.least.unwrap();
            Interval::from_bounds(least.lo(), least.hi())
        });
        for u in [-h, 0.0, h] {
            let one = kept(&moved(u), (member(on[0]), member(on[1])));
            let want = one.least.unwrap();
            assert!(one.empty, "h {h:e}, the member at {u:e}");
            assert!(
                got.lo() - 1e-14 <= want && want <= got.hi() + 1e-14,
                "h {h:e}: [{:e}, {:e}] and {want:e} at {u:e}",
                got.lo(),
                got.hi()
            );
        }
    }
}

/// **A lost nearest point's member, pinned**: the ends' boxes make an L about
/// the corner away from the edge, and the member from one arm's tip to the
/// other's passes the edge at `1.5·√2`, nearer than any point of either box,
/// which is at `√5` or more.
#[test]
fn a_member_that_cuts_the_corner_of_its_boxes_is_in_the_least() {
    let u = 1e-3;
    let (near, far) = ((-4.0 * u, -u), (-4.0 * u, -2.0 * u));
    let z = (-6.0, -6.0);
    let over = link::<Interval>(&CORNER, true);
    let got = kept(&over, (boxed([far, near, z]), boxed([near, far, z])));
    let least = got.least.unwrap();
    assert!(got.empty, "the box settles");
    let point = link::<f64>(&CORNER, true);
    let one = kept(
        &point,
        (member([-2.0 * u, -u, -6.0]), member([-u, -2.0 * u, -6.0])),
    );
    let want = one.least.unwrap();
    assert!(one.empty, "and so does the member");
    assert!((want - 1.5 * 2f64.sqrt() * u).abs() < 1e-12, "{want:e}");
    assert!(
        least.lo() <= want && want <= least.hi(),
        "[{:e}, {:e}] and {want:e}",
        least.lo(),
        least.hi()
    );
}

/// **A segment level with a piece is read at a point too, at its own least.** A
/// piece that runs level with the segment stands as far from all of it, and has
/// no nearest place on it: its distance is read at the ends. Drawn exactly along
/// the edge, where the least is every point's offset, and level with one face
/// alone, where no sampled point is nearer and the nearest sample is as near as
/// the samples are close.
///
/// Where a point's place over a face is read in band, its offset is the face's
/// plane's or the edge's, which stand apart by the band at the most
/// (`Link::wedge`): two points of one segment can differ by that, and so can the
/// least and its samples. For the same reason a pose can refuse.
///
/// A tie may stand in band, and no reading is open for want of a margin. Red
/// where a distance is measured at the place that is none.
#[test]
fn a_segment_level_with_a_piece_reads_its_least() {
    let mut r = test_utils::fuzz::start("link_level_segments");
    let (mut along, mut beside, mut refused) = (0, 0, 0);
    for (name, profile) in [
        ("square", &SQUARE[..]),
        ("obtuse", &OBTUSE[..]),
        ("sharp", &SHARP[..]),
        ("reflex", &REFLEX[..]),
    ] {
        let link = link::<f64>(profile, true);
        for k in 0..test_utils::fuzz::scaled(60) {
            // On a face's plane or the edge itself, or clear of the band.
            let mut at = || {
                let scale = band().escalate() * 10f64.powf(r.range(0.7, 5.0));
                [0.0, scale, -scale][(r.unit() * 3.0) as usize % 3]
            };
            let (x, y, to) = (at(), at(), at());
            let (z0, z1) = (r.range(-9.0, -1.0), r.range(-9.0, -1.0));
            // The square's and the reflex prism's faces at the edge are `x = 0`
            // and `y = 0`.
            let turned = k % 3 == 0 && (name == "square" || name == "reflex") && to != y;
            let on = [[x, y, z0], [x, if turned { to } else { y }, z1]];
            let one = kept(&link, (member(on[0]), member(on[1])));
            let step = (on[1][1] - on[0][1]).hypot(z1 - z0) / 64.0;
            let offset = |t: f64| {
                let p = |k: usize| on[0][k] + t * (on[1][k] - on[0][k]);
                link.offset(member([p(0), p(1), p(2)]), band())
            };
            let Some(sampled) = (0..=64)
                .map(|t| offset(f64::from(t) / 64.0).ok())
                .try_fold(f64::INFINITY, |least, d| Some(least.min(d?)))
            else {
                refused += 1;
                continue;
            };
            let Some(least) = one.least else {
                refused += 1;
                continue;
            };
            assert!(!one.invalid, "{name}: {on:?} is read at a place");
            let near = band().escalate();
            let slack = if turned { step } else { 0.0 };
            assert!(
                least <= sampled + near && sampled <= least + slack + near,
                "{name}: {on:?} reads {least:e}, and its samples {sampled:e}"
            );
            *(if turned { &mut beside } else { &mut along }) += 1;
        }
    }
    println!("{along} along the edge, {beside} beside a face, {refused} refuse");
}

/// **A search aimed at the nearest points that a box loses**: a segment beside
/// a convex edge, its ends in two boxes that overlap in an L about the corner
/// away from the edge. The two may stand on one line along the edge, so the
/// edge's nearest point has no place, and of a member from one arm's tip to the
/// other's the middle is nearer than any point of either box.
///
/// Red where `past_lost_roots` forgets a lost nearest point.
#[test]
fn no_member_is_outside_the_least_about_a_lost_nearest_point() {
    let mut r = test_utils::fuzz::start("link_lost_nearest_points");
    let mut bad = Vec::new();
    let (mut open, mut nearer) = (0, 0);
    let draws = test_utils::fuzz::scaled(24);
    for _ in 0..draws {
        // The material about the direction (1, 1), near a quarter turn, so
        // that no member crosses a face's plane and the edge is nearest.
        let turn = r.range(1.45, 1.6);
        let mut profile = vec![(0.0, 0.0)];
        for k in [-0.5, 0.0, 0.5] {
            let a = core::f64::consts::FRAC_PI_4 + turn * k;
            profile.push((10.0 * a.cos(), 10.0 * a.sin()));
        }
        // Each arm of the L is one wide and `long` long, and ends `off` short
        // of the edge.
        let unit = 10f64.powf(r.range(-5.0, -2.0));
        let (long, off) = (r.range(2.0, 4.0), r.range(2.0, 6.0));
        let from = -(long + off);
        // Across the edge in half of them, where every other piece's nearest
        // point is lost with the edge's.
        let run = if r.unit() < 0.5 {
            0.0
        } else {
            r.range(0.0, 2.0)
        };
        let z = r.range(-7.0, -5.0);
        let span = |to: f64| (unit * from, unit * (from + to));
        let (x0, x1) = (
            [span(1.0), span(long), (z, z)],
            [span(long), span(1.0), (z + run, z + run)],
        );
        let got = kept(&link::<Interval>(&profile, true), (boxed(x0), boxed(x1)));
        let Some(over) = got.least.filter(|_| !got.open) else {
            open += 1;
            continue;
        };
        assert!(got.empty, "a least that settles leaves nothing");
        let point = link::<f64>(&profile, true);
        for k in 0..8 {
            let mut pick = |(lo, hi): (f64, f64)| {
                if k == 0 {
                    hi
                } else {
                    r.range(lo, hi).clamp(lo, hi)
                }
            };
            let (p, q) = (x0.map(&mut pick), x1.map(&mut pick));
            let one = kept(&point, (member(p), member(q)));
            assert!(one.empty, "a member's record is the box's, empty");
            let want = one.least.unwrap();
            let ends = p[0].hypot(p[1]).min(q[0].hypot(q[1]));
            nearer += usize::from(want < 0.999 * ends);
            if !(over.lo() - 1e-14 <= want && want <= over.hi() + 1e-14) {
                bad.push(format!(
                    "turn {turn}, {x0:?} to {x1:?}: [{:e}, {:e}] misses {want:e} at {p:?} to {q:?}",
                    over.lo(),
                    over.hi()
                ));
            }
        }
    }
    println!("{draws} boxes, {open} open; {nearer} members nearer than both ends");
    assert!(
        bad.is_empty(),
        "{} missed:\n{}",
        bad.len(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **A least that rests on a reading in band keeps its record**: a segment whose
/// end stands three times the band's zero off a face, outside it, reads a value,
/// and says that a side was not decided. So at a point as over a box. Red where
/// the step drops whatever was read.
#[test]
fn a_least_read_in_band_leaves_what_was_open() {
    let off = 3.0 * band().zero();
    assert!(off < band().escalate(), "the pose stands in band");
    let on = [[-1.0, off, -6.0], [-1.0, 0.5, -4.0]];
    let point = kept(&link::<f64>(&SQUARE, true), (member(on[0]), member(on[1])));
    let over = kept(
        &link::<Interval>(&SQUARE, true),
        (boxed(exact(on[0])), boxed(exact(on[1]))),
    );
    assert!(point.least.is_some(), "it reads at a point");
    assert!(point.open && !point.empty, "and keeps the reading in band");
    assert!(over.open && !over.empty, "and over a box");
}
