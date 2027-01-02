//! **Two edges with their ends paired are one segment where they are one
//! run** ([`super::one_run`]), on the curves alone: splines and their
//! copies run back, a spline that crosses itself, and ellipses. Each row
//! holds its answer in both orders. And [`super::one_segment`] on two
//! solids' edges, which asks it, and the solids' union.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::super::spline_join_fixtures::{on_splines, restate};
use super::super::{
    BooleanDecision, BooleanError, BooleanOp, GluedPairs, Locus, Operand, SideCode, join,
};
use super::{Along, GermSide, one_run, one_segment};
use geom::{Curve3, NurbsCurve3};
use geom_brep::curve_pair::Span;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// One cubic Bézier span on `[0, 1]`, at `weights`.
fn cubic(control: [[f64; 3]; 4], weights: [f64; 4]) -> Curve3<f64> {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let control = control.map(|[x, y, z]| Point3::new(x, y, z));
    let knots = KnotVector::clamped(knots, 3).unwrap();
    let net = NurbsCurve3::new(knots, control.to_vec(), weights.to_vec()).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(net))
}

/// An arc out of a plane, weighted unevenly.
const ARC: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [0.3, 0.6, 0.1],
    [1.1, 0.5, 0.4],
    [1.6, 0.0, 0.2],
];
const WEIGHTS: [f64; 4] = [1.0, 3.0, 0.5, 2.0];

/// `one_run` of `a` over `s` and `b` over `t`, held alike in both orders
/// and with `b` run back: one answer, or one refusal whose margin may
/// round otherwise.
fn read(
    (a, s): (&Curve3<f64>, (f64, f64)),
    (b, t): (&Curve3<f64>, (f64, f64)),
) -> Result<bool, BooleanError> {
    let back = b.reversed();
    let (a, b) = (Span::new(a, s), Span::new(b, t));
    let back = Span::new(&back, (-t.1, -t.0));
    let told = |got: &Result<bool, BooleanError>| match got {
        Err(BooleanError::Escalated(asked)) => {
            format!("{:?} on {:?}", asked.decision(), asked.predicate)
        }
        got => format!("{got:?}"),
    };
    let got = one_run(&a, &b, band());
    for again in [
        one_run(&b, &a, band()),
        one_run(&a, &back, band()),
        one_run(&back, &a, band()),
    ] {
        assert_eq!(told(&again), told(&got));
    }
    got
}

const WHOLE: (f64, f64) = (0.0, 1.0);

/// **A spline and its copy are one run**, whichever way the copy runs, and
/// over a part of the net as over all of it.
#[test]
fn a_spline_and_its_copy_are_one_run() {
    let (c, copy) = (cubic(ARC, WEIGHTS), cubic(ARC, WEIGHTS));
    for part in [WHOLE, (0.2, 0.9)] {
        assert!(read((&c, part), (&copy, part)).unwrap(), "{part:?}");
    }
}

/// **Two splines between one pair of points that leave alike are not one
/// run**: one leg of the net moved well off, which keeps both ends and the
/// tangent at the first.
#[test]
fn two_splines_with_one_pair_of_ends_are_not_one_run() {
    let mut other = ARC;
    other[2][1] += 0.7;
    let (a, b) = (cubic(ARC, WEIGHTS), cubic(other, WEIGHTS));
    assert!(!read((&a, WHOLE), (&b, WHOLE)).unwrap());
}

/// **A copy off by less than the band is one run, in the band's gap it
/// refuses, and past it it is another curve.**
#[test]
fn a_copy_near_the_band_is_one_run_or_refuses() {
    let b = band();
    let a = cubic(ARC, WEIGHTS);
    let gap = (b.zero() + b.escalate()) / 2.0;
    let moved = |by: f64| {
        let mut control = ARC;
        control[1][2] += by;
        read((&a, WHOLE), (&cubic(control, WEIGHTS), WHOLE))
    };
    assert!(moved(0.5 * b.zero()).unwrap(), "within the zero");
    let refused = moved(gap);
    assert!(
        matches!(
            refused,
            Err(BooleanError::Escalated(asked))
                if matches!(asked.decision(), BooleanDecision::CurveMeeting)
        ),
        "in the gap: {refused:?}"
    );
    // Past the band the walk reads two curves close along their length,
    // which it may refuse; it never calls them one.
    assert!(!matches!(moved(1.01 * b.escalate()), Ok(true)), "past it");
}

/// **Two edges of one self-crossing spline with their ends paired, one
/// running round the loop first, are not one run**: they share the stretch
/// past the crossing, and the longer one's end stands beside it. Red where
/// a shared run alone makes them one.
#[test]
fn a_run_that_is_a_part_of_one_edge_is_not_one_run() {
    let control = [
        [0.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [-2.0, 2.0, 0.0],
        [1.0, 0.0, 0.0],
    ];
    let (c, copy) = (cubic(control, [1.0; 4]), cubic(control, [1.0; 4]));
    let r = 0.1875_f64.sqrt();
    let (early, late) = (0.5 - r, 0.5 + r);
    let apart = (c.eval(early) - c.eval(late)).norm();
    assert!(apart < 1e-14, "the crossing's two parameters: {apart:e}");
    for (long, short) in [((early, 1.0), (late, 1.0)), ((0.0, late), (0.0, early))] {
        let met =
            geom_brep::curve_pair::meet(&Span::new(&c, long), &Span::new(&copy, short), band());
        assert!(met.unwrap().shares_a_run(), "{long:?} {short:?}: a run");
        assert!(
            !read((&c, long), (&copy, short)).unwrap(),
            "{long:?} {short:?}"
        );
        assert!(
            read((&c, long), (&copy, long)).unwrap(),
            "the loop is itself"
        );
    }
}

/// **Two spans of one spline whose ends are apart are not one run**, though
/// they share a part of it and meet nowhere beside it: each goes on past
/// the other, one lies inside the other, and, on a spline that crosses
/// itself, one ends where the other starts and stops. Red where a shared run
/// with nothing beside it is enough.
#[test]
fn a_run_short_of_an_end_is_not_one_run() {
    let looped = [
        [0.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [-2.0, 2.0, 0.0],
        [1.0, 0.0, 0.0],
    ];
    let r = 0.1875_f64.sqrt();
    let (early, late) = (0.5 - r, 0.5 + r);
    for (net, weights, s, t) in [
        (ARC, WEIGHTS, (0.0, 0.7), (0.3, 1.0)),
        (ARC, WEIGHTS, WHOLE, (0.3, 0.7)),
        (looped, [1.0; 4], (0.0, late), (early, late)),
    ] {
        let (c, copy) = (cubic(net, weights), cubic(net, weights));
        let met = geom_brep::curve_pair::meet(&Span::new(&c, s), &Span::new(&copy, t), band());
        let met = met.unwrap();
        assert!(met.shares_a_run(), "{s:?} {t:?}: a run");
        assert!(
            met.every().count() == met.points.len(),
            "{s:?} {t:?}: nothing beside it"
        );
        assert!(!read((&c, s), (&copy, t)).unwrap(), "{s:?} {t:?}");
    }
}

/// **An end that is apart answers whatever the other end reads**: a span
/// and one of the same spline that stops well short at one end, and in the
/// band's gap at the other, in both orders and run back. Red where the end
/// in the gap refuses before the other is read. With the other ends
/// together the end in the gap refuses.
#[test]
fn an_end_apart_answers_past_one_in_the_gap() {
    let (c, copy) = (cubic(ARC, WEIGHTS), cubic(ARC, WEIGHTS));
    let gap = f64::midpoint(band().zero(), band().escalate());
    let pace = |t: f64| c.ders1(t).1.norm();
    let (start, stop) = (0.2 + gap / pace(0.2), 0.8 - gap / pace(0.8));
    for t in [(start, 0.5), (0.5, stop)] {
        assert!(!read((&c, (0.2, 0.8)), (&copy, t)).unwrap(), "{t:?}");
    }
    for t in [(start, 0.8), (0.2, stop)] {
        let got = read((&c, (0.2, 0.8)), (&copy, t));
        assert!(
            matches!(
                got,
                Err(BooleanError::Escalated(asked))
                    if matches!(asked.decision(), BooleanDecision::CurveMeeting)
            ),
            "{t:?}: {got:?}"
        );
    }
}

/// **An ellipse's arc is one run with itself, and not with the rest of
/// its ellipse**, which has the same two ends.
#[test]
fn an_ellipses_arc_is_one_run_with_itself_and_not_with_the_rest() {
    let size = |r: f64| geom_core::Size::fixture(r);
    let e = Curve3::ellipse(
        Point3::origin(),
        Vec3::unit_z(),
        size(2.0),
        size(1.0),
        Vec3::unit_x(),
    )
    .unwrap();
    let (t0, t1) = (0.4, 2.3);
    assert!(read((&e, (t0, t1)), (&e, (t0, t1))).unwrap());
    let rest = (t1, t0 + core::f64::consts::TAU);
    assert!(!read((&e, (t0, t1)), (&e, rest)).unwrap());
}

/// **Two solids' spline edges are one segment where they are one run, and
/// refuse where nothing says so**: the rims of two stacked triangles, on
/// one spline each. Then with the lower rims' weights uneven, the same
/// points at another pace, which is not read as one curve: refused, naming
/// A's edge. And with either rim on splines and the other on its lines:
/// refused, naming the spline. Red where [`one_segment`] does not ask
/// [`one_run`], takes its `false` for a segment, or takes a line's say for
/// the pair's.
#[test]
fn two_solids_spline_edges_are_one_segment_where_they_are_one_run() {
    let tol = Tol::witness();
    let at = |z: f64| {
        let corners = [(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)];
        crate::test_support_fixtures::prism_z::<f64>(&corners, z, z + 1.0, tol).body
    };
    let (below, above) = (at(0.0), at(1.0));
    // The rims' edges on lines, then each solid's on splines of its skew.
    let reduced = |[skew_a, skew_b]: [Option<f64>; 2]| {
        let (mut red, met) = on_splines(BooleanOp::Union, &below, &above, None, tol).unwrap();
        assert_eq!(met, [3, 3], "the rims' edges");
        let [on_a, on_b] = join::edges_of_both(&red).unwrap();
        red.enter_join_surgery();
        if let Some(skew) = skew_a {
            restate(&mut red.a, &on_a, skew, tol);
        }
        if let Some(skew) = skew_b {
            restate(&mut red.b, &on_b, skew, tol);
        }
        red.leave_join_surgery(true);
        red
    };
    let red = reduced([None; 2]);
    let [on_a, on_b] = join::edges_of_both(&red).unwrap();
    let middle = |body: &crate::Body<f64>, e| body.proven_edge(e).certified().unwrap().mid_point();
    let pairs: Vec<_> = on_a
        .iter()
        .map(|&ea| {
            let there =
                |&&eb: &&crate::EdgeKey| (middle(&red.a, ea) - middle(&red.b, eb)).norm() < 1e-3;
            (ea, *on_b.iter().find(there).unwrap())
        })
        .collect();
    let read = |red: &super::super::BooleanReduction<f64>, (ea, eb)| {
        let sector = super::tests::sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let side = |body, operand, edge| {
            let (site, far) = crate::Body::edge_vertices(body, edge).unwrap();
            let side = GermSide {
                body,
                operand,
                site,
                sector: &sector,
                read: (SideCode::On, SideCode::In),
            };
            (side, Along { edge, far })
        };
        let ((a, ea), (b, eb)) = (side(&red.a, Operand::A, ea), side(&red.b, Operand::B, eb));
        one_segment(a, ea, b, eb, &GluedPairs::default(), band())
    };
    let even = reduced([Some(1.0); 2]);
    for &(ea, eb) in &pairs {
        let got = read(&even, (ea, eb)).unwrap();
        assert_eq!(got, (Locus::OnEdge(ea), Locus::OnEdge(eb)));
    }
    for (skews, on) in [
        ([Some(30.0), Some(1.0)], Operand::A),
        ([Some(30.0), None], Operand::A),
        ([None, Some(30.0)], Operand::B),
    ] {
        let red = reduced(skews);
        for &(ea, eb) in &pairs {
            let got = read(&red, (ea, eb));
            let named = if on == Operand::A { ea } else { eb };
            assert!(
                matches!(
                    got,
                    Err(BooleanError::GermEdgeCarrierUnsupported {
                        operand,
                        edge,
                        closed: false,
                    }) if (operand, edge) == (on, named)
                ),
                "{skews:?}: {got:?}"
            );
        }
    }
}

/// **Two solids unite along the spline edges they share**: a triangular
/// prism and a leaning one on it, the rim between them on splines of one
/// pace, in either order. No wall is level with another, so every edge
/// stays. The union is the one along lines, but that the rim's edges are
/// splines, and holds both volumes. With the lower rim at another pace the
/// two are not read as one curve, and the union refuses.
///
/// Red where [`one_segment`] refuses a pair [`one_run`] reads as one, and
/// where the join has no germ at the edge's other end.
#[test]
fn two_solids_unite_along_the_spline_edges_they_share() {
    use crate::test_support_fixtures as fixtures;
    let tol = Tol::witness();
    let solid = |(z, lean): (f64, f64), skew: Option<f64>| {
        let mut body = crate::Body::<f64>::new();
        let map = |x: f64, y: f64, z: f64| {
            Point3::new(x + lean * (z - 1.0), y + 0.5 * lean * (z - 1.0), z)
        };
        let corners = [(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)];
        let faces = fixtures::FaceGeometry::Certified;
        fixtures::prism_ops(&mut body, &corners, (z, z + 1.0), map, faces, tol);
        fixtures::describe_as_intersections(&mut body, tol);
        if let Some(skew) = skew {
            let level = |v| {
                let at = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                (at.z - 1.0).abs() < 1e-9
            };
            let rim: Vec<_> = body
                .edges()
                .map(|(e, _)| e)
                .filter(|&e| {
                    let (p, q) = body.edge_vertices(e).unwrap();
                    level(p) && level(q)
                })
                .collect();
            assert_eq!(rim.len(), 3);
            restate(&mut body, &rim, skew, tol);
        }
        crate::test_support::finished("a prism", body, tol)
    };
    let of = |skews: Option<[f64; 2]>| {
        [((0.0, 0.0), 0), ((1.0, 0.3), 1)].map(|(at, k)| solid(at, skews.map(|s| s[k])))
    };
    for (skews, splines) in [(None, 0), (Some([1.0, 1.0]), 3)] {
        let [below, above] = of(skews);
        for (order, a, b) in [("ab", &below, &above), ("ba", &above, &below)] {
            let what = format!("{skews:?} {order}");
            let one = match crate::union(a, b, tol) {
                Ok(crate::BooleanResult::Body(one)) => one.body,
                other => panic!("{what}: {other:?}"),
            };
            assert_eq!(
                (one.faces().count(), one.edges().count()),
                (8, 15),
                "{what}"
            );
            let on_splines = one
                .edges()
                .map(|(e, _)| one.proven_edge(e).certified().unwrap())
                .filter(|e| matches!(e.carrier(), Curve3::Nurbs(_)))
                .count();
            assert_eq!(on_splines, splines, "{what}");
            let resolution = crate::test_support::pinned_resolution(tol);
            let read = crate::mass_properties(&one, tol, resolution).unwrap();
            let volume = read.enclosure.volume;
            assert!((volume - 12.0).abs() < 1e-9, "{what}: {volume}");
        }
    }
    let [below, above] = of(Some([30.0, 1.0]));
    for (a, b) in [(&below, &above), (&above, &below)] {
        let got = crate::union(a, b, tol);
        assert!(
            matches!(
                got,
                Err(BooleanError::GermEdgeCarrierUnsupported { closed: false, .. })
            ),
            "{got:?}"
        );
    }
}

/// **Whether two paired ends are apart, a box against its members**
/// ([`super::ends_apart`]): two pairs of points about each other.
#[test]
fn ends_apart_records_what_every_member_records() {
    use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
    fn read<T: geom_core::Decide>(p: T, pairs: &[[Off; 2]; 2]) -> Option<bool> {
        let at = |x, y| Point3::new(x, y, T::zero());
        let ends = pairs.map(|[x, y]| (at(off(p, x), off(p, y)), at(T::zero(), T::one())));
        super::ends_apart(ends, band()).ok()
    }
    let tol = Tol::witness();
    let mut draw = Draw(0x1105_2003);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..6_000 {
        let pairs = [(); 2].map(|()| [draw.moved(0.0, tol), draw.held_or_moved(1.0, tol)]);
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read(p, &pairs);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, &pairs),
            || format!("{pairs:?} ±{half:e}"),
        );
    }
    eprintln!("ends apart: {said:?} {tally:?}");
    tally.holds("ends_apart", 1000);
}
