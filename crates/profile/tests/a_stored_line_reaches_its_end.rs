//! **Every stored line's stride reaches the line's own end**: on a
//! constructed loop and on the loop validation makes of it, the start
//! plus the recorded length along the recorded director is the stored
//! end: to rounding at `f64`, over programs whose fillets move the
//! chain's head off the point a side is measured from or retrim a side
//! already stored; enclosed at `Interval`; and as a form at the
//! symbolic scalar for a side along each of the four axis senses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session_rules;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Decide, Expression, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol,
};
use profile::{
    ConstructedLoop, ConstructedProfile, ConstructedSegment, Open, Profile, SegmentKind,
    SketchPlane, Start, ValidatedProfile, test_support::bulge_loop,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The largest miss of a recorded stride from its segment's stored end,
/// constructed and validated, with the segment it is on.
fn worst_miss(lp: &ConstructedLoop<f64>) -> (f64, String) {
    let (verts, segs) = (lp.vertices(), lp.segments());
    let n = verts.len();
    let mut worst = (0.0_f64, String::from("none"));
    for k in 0..n {
        if let ConstructedSegment::Line { stride: s } = segs[k] {
            let (a, b) = (verts[k], verts[(k + 1) % n]);
            let miss = (s.end_from(a) - b).norm();
            if miss > worst.0 {
                worst = (
                    miss,
                    format!("constructed segment {k}: {a:?} -> {b:?}, {s:?}"),
                );
            }
        }
    }
    let vp = ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()])
        .validate(tol())
        .expect("the loop validates");
    for (k, side) in vp.regions()[0].outer().segments().iter().enumerate() {
        if let SegmentKind::Line { stride } = side.kind {
            let miss = (stride.end_from(side.start) - side.end).norm();
            if miss > worst.0 {
                worst = (
                    miss,
                    format!(
                        "validated segment {k}: {:?} -> {:?}, {stride:?}",
                        side.start, side.end
                    ),
                );
            }
        }
    }
    worst
}

fn reaches(what: &str, lp: &ConstructedLoop<f64>) {
    let (miss, at) = worst_miss(lp);
    assert!(
        miss < 1e-12,
        "{what}: a recorded stride misses its own end by {miss:e} ({at})"
    );
}

/// A square's corner filleted, the arrival side bound position first
/// and then direction, a stated leg after it.
#[test]
fn a_stated_leg_after_a_fillet_bound_position_first_reaches_its_end() {
    let t = tol();
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let lp = Open
        .at(Point2::new(-1.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .angle(north, t)
        .unwrap()
        .line(0.5, t)
        .unwrap()
        .line_to(Point2::new(-1.0, 0.5), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    reaches("position first", &lp.loop_);
}

/// The same corner, the arrival side bound direction first and then
/// position: the fillet resolves at `.at`, and the stated leg follows.
#[test]
fn a_stated_leg_after_a_fillet_bound_direction_first_reaches_its_end() {
    let t = tol();
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let lp = Open
        .at(Point2::new(-1.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .angle(north, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .line(0.5, t)
        .unwrap()
        .line_to(Point2::new(-1.0, 0.5), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    reaches("direction first", &lp.loop_);
}

/// A corner filleted, then a hop to a point: the fillet trims the hop's
/// start to its far tangent point. Red when the trimmed hop keeps the
/// stride of the whole hop.
#[test]
fn a_hop_a_fillet_trimmed_reaches_its_end() {
    let t = tol();
    let lp = Open
        .at(Point2::new(-1.0, -1.0))
        .angle(0.0_f64, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .line_to(Point2::new(1.0, 0.5), t)
        .unwrap()
        .line_to(Point2::new(-1.0, 0.5), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    reaches("a hop after a fillet", &lp.loop_);
}

/// The last corner filleted, then the closing hop to the start. Red
/// when the trimmed closing hop keeps the stride of the whole hop.
#[test]
fn a_closing_hop_a_fillet_trimmed_reaches_its_end() {
    let t = tol();
    let lp = Open
        .at(Point2::new(-1.0, -1.0))
        .angle(0.0_f64, t)
        .unwrap()
        .line(2.0, t)
        .unwrap()
        .line_to(Point2::new(1.0, 0.5), t)
        .unwrap()
        .angle(core::f64::consts::PI, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(-1.0, 0.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    reaches("a closing hop after a fillet", &lp.loop_);
}

/// A fillet at the seam: its arc closes the loop and the first side,
/// stored long before, is retrimmed to start at the arc's end. Red when
/// the retrimmed side keeps the stride it was stored with.
#[test]
fn a_first_side_a_seam_fillet_retrimmed_reaches_its_end() {
    let t = tol();
    let (east, south) = (0.0_f64, -core::f64::consts::FRAC_PI_2);
    let lp = Open
        .at(Point2::new(0.0, -1.0))
        .angle(east, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .line_to(Point2::new(1.0, 1.0), t)
        .unwrap()
        .line_to(Point2::new(-1.0, 1.0), t)
        .unwrap()
        .angle(south, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .to(Start, t)
        .unwrap();
    reaches("a seam fillet", &lp.loop_);
}

type Lane = Sym<Interval>;

fn in_session<R>(rules: SymRules, f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, rules, f).0
}

/// The rectangle `(x, 0) (x + w, 0) (x + w, h) (x, h)` as a table,
/// wound counterclockwise or clockwise.
fn table<T: Decide>(x: T, w: T, h: T, clockwise: bool) -> ValidatedProfile<T> {
    let z = T::zero;
    let mut corners = vec![
        (Point2::new(x, z()), z()),
        (Point2::new(x + w, z()), z()),
        (Point2::new(x + w, h), z()),
        (Point2::new(x, h), z()),
    ];
    if clockwise {
        corners.reverse();
    }
    Profile::new(SketchPlane::xy(), vec![bulge_loop(corners)])
        .validate(tol())
        .expect("the table validates")
}

/// **A table's side along each axis sense reaches its end as a form**:
/// validation mints `+x̂`, `+ŷ`, `−x̂` and `−ŷ` on a rectangle's four
/// sides, each with the other component signed by its sense, and
/// `start + length·director − end` is proved zero in each component,
/// whichever way the table is wound. Red when either axis arm takes its
/// length from the chord's norm, or signs it against its sense.
#[test]
fn a_tables_side_along_each_axis_sense_reaches_its_end_as_a_form() {
    in_session(SymRules::shipped(), || {
        let h = tol().eps() / 64.0;
        let param = |name: &str, c: f64| {
            Lane::param(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_bounds(c - h, c + h),
            )
        };
        for clockwise in [false, true] {
            let vp = table(
                param("x", 0.25),
                param("w", 2.0),
                param("h", 1.0),
                clockwise,
            );
            let sides = vp.regions()[0].outer().segments();
            let mut senses = Vec::new();
            for (k, side) in sides.iter().enumerate() {
                let SegmentKind::Line { stride } = side.kind else {
                    panic!("a table of lines")
                };
                let d = stride.director().get();
                senses.push((
                    d.x.expression().and_then(Expression::proves_zero).is_some(),
                    d.y.expression().and_then(Expression::proves_zero).is_some(),
                ));
                let reached = stride.end_from(side.start);
                for (axis, miss) in [("x", reached.x - side.end.x), ("y", reached.y - side.end.y)] {
                    assert!(
                        miss.expression()
                            .and_then(Expression::proves_zero)
                            .is_some(),
                        "clockwise {clockwise}, side {k}: start + length·director is the end in \
                         {axis} as a form: {stride:?}"
                    );
                }
            }
            assert_eq!(
                senses.iter().filter(|s| s.0).count(),
                2,
                "two sides along y: {senses:?}"
            );
            assert_eq!(
                senses.iter().filter(|s| s.1).count(),
                2,
                "two sides along x: {senses:?}"
            );
        }
    });
}

/// **At `Interval` a minted stride encloses its end**: an axis side and
/// a sloped side of a table whose vertices carry boxes, each
/// `start + length·director − end` holding zero in both components.
#[test]
fn a_minted_stride_encloses_its_end_at_interval() {
    let h = tol().eps() / 64.0;
    let at = |c: f64| Interval::from_bounds(c - h, c + h);
    let z = Interval::from_bounds(0.0, 0.0);
    let lp = bulge_loop(vec![
        (Point2::new(z, z), z),
        (Point2::new(at(2.0), z), z),
        (Point2::new(at(2.5), at(1.0)), z),
        (Point2::new(z, at(1.0)), z),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the table validates");
    for (k, side) in vp.regions()[0].outer().segments().iter().enumerate() {
        let SegmentKind::Line { stride } = side.kind else {
            panic!("a table of lines")
        };
        let reached = stride.end_from(side.start);
        for (axis, miss) in [("x", reached.x - side.end.x), ("y", reached.y - side.end.y)] {
            assert!(
                miss.lo() <= 0.0 && 0.0 <= miss.hi(),
                "side {k}: start + length·director − end holds zero in {axis}: [{}, {}]",
                miss.lo(),
                miss.hi()
            );
            assert!(
                miss.hi() - miss.lo() < 64.0 * h,
                "side {k}: and is no wider than its boxes in {axis}: [{}, {}]",
                miss.lo(),
                miss.hi()
            );
        }
    }
}

/// **A fillet's run in and a seam-retrimmed first side reach their ends
/// as forms**: each records a held unit beside its own length along it,
/// and on a rounded quadrilateral whose anchors and radius are
/// parameters, `start + length·director − end` is proved zero in each
/// component of every line with no rule. Red when that length is the
/// chord's norm (a root beside the held unit).
#[test]
fn a_run_in_along_its_ray_reaches_its_end_as_a_form() {
    let t = tol();
    let h = t.eps() / 64.0;
    let quarter = core::f64::consts::FRAC_PI_2;
    let lines = in_session(SymRules::none(), || {
        let p = |name: &str, c: f64| {
            Lane::param(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_bounds(c - h, c + h),
            )
        };
        let l = Lane::from_f64;
        let r = p("r", 0.25);
        let lp = Open
            .at(Point2::new(p("ax", 0.1), l(-1.0)))
            .angle(l(0.0), t)
            .unwrap()
            .fillet(r, t)
            .unwrap()
            .at(Point2::new(l(1.0), p("by", 0.1)), t)
            .unwrap()
            .angle(l(quarter), t)
            .unwrap()
            .fillet(r, t)
            .unwrap()
            .at(Point2::new(l(0.0), l(1.0)), t)
            .unwrap()
            .angle(l(2.0 * quarter), t)
            .unwrap()
            .fillet(r, t)
            .unwrap()
            .at(Point2::new(l(-1.0), l(0.0)), t)
            .unwrap()
            .angle(l(-quarter), t)
            .unwrap()
            .fillet(r, t)
            .unwrap()
            .to(Start, t)
            .unwrap()
            .loop_;
        let (verts, segs) = (lp.vertices(), lp.segments());
        let mut lines = 0;
        for k in 0..verts.len() {
            if let ConstructedSegment::Line { stride } = segs[k] {
                lines += 1;
                let miss = stride.end_from(verts[k]) - verts[(k + 1) % verts.len()];
                for (axis, m) in [("x", miss.x), ("y", miss.y)] {
                    assert!(
                        m.expression().and_then(Expression::proves_zero).is_some(),
                        "side {k}: start + length·director is the end in {axis} as a form: \
                         {stride:?}"
                    );
                }
            }
        }
        lines
    });
    assert_eq!(
        lines, 4,
        "four straight sides, the first retrimmed at the seam"
    );
}
