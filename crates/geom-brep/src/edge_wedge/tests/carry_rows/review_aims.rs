//! Review rows of PR 11328's fix pass: closed rims, a run's start, spans of a
//! few ε, a wedge that turns through flat or a half turn; and what leads the
//! record where a box halves a span.
use super::*;

/// Boxes `at ± half` of one parameter, each against its members.
fn against<O: PartialEq + core::fmt::Debug>(
    name: &str,
    boxes: impl IntoIterator<Item = (f64, f64)>,
    over: impl Fn(Boxed) -> Option<O>,
    member: impl Fn(f64) -> Option<O>,
) -> Tally {
    let tol = geom_core::Tol::witness();
    let mut tally = Tally::default();
    let (mut n, mut cuts) = (0, 0);
    for (at, half) in boxes {
        n += 1;
        trial(
            &mut tally,
            (half, tol),
            |x| {
                let (read, cut) = halved(|| boxed(at, half, x, &over));
                cuts += usize::from(cut > 0);
                read
            },
            |x| member(at + x),
            || format!("{name} at {at} ± {half:e}"),
        );
    }
    println!(
        "{name}: {n} boxes, {cuts} halved, {} clean, {} open, parted {} beside {} wrong {} refused {} certified {}",
        tally.answered,
        tally.open,
        tally.parted,
        tally.beside,
        tally.wrong,
        tally.refused,
        tally.certified
    );
    for s in &tally.shown {
        println!("   {}", s.chars().take(160).collect::<String>());
    }
    tally
}

/// The rim of [`teardrop`] over `[from, 0.4]`, run on before its seam on the
/// first piece's own parabola.
fn from_a_seam<T: Decide>(
    from: T,
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
) -> Option<Convexity> {
    let wall = teardrop((0.0, 1.0)).fixture_at(geom_core::lift::Stated(&lift));
    let ks = vec![-0.25, -0.25, -0.25, 0.5, 0.5, 0.5];
    let edge = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(ks, 2).unwrap(),
        [(-2.5, -1.5), (2.0, 1.5), (2.0, 0.0)]
            .map(|(x, y)| Point3::new(x, y, 0.0))
            .to_vec(),
        vec![1.0; 3],
    )
    .unwrap();
    let edge = geom::Curve3::Nurbs(std::sync::Arc::new(edge));
    let edge = edge.fixture_at(geom_core::lift::Stated(&lift));
    crease(walked(
        [&wall, &plane_at_zero()],
        1,
        &edge,
        [from, lift(0.4)],
        lane,
    ))
}

#[test]
fn a_run_that_starts_about_a_seam() {
    let eps = geom_core::Tol::witness().eps();
    let boxes = [2.0, 10.0, 30.0, 1e3]
        .into_iter()
        .flat_map(|n| [-0.5, 0.0, 0.5, 1.5].map(|k| (k * n * eps, n * eps)));
    against(
        "starts",
        boxes,
        |x| from_a_seam(x, over_boxes()),
        |x| from_a_seam(x, plain()),
    )
    .holds("starts", 0);
}

/// Walks a few ε long: a box of where they end.
#[test]
fn spans_of_a_few_eps() {
    let eps = geom_core::Tol::witness().eps();
    for of in [Crease::Round, Crease::Knotted] {
        for lean in [0.5, 0.05] {
            let boxes = [1.0, 5.0, 40.0, 200.0, 2e3, 1e5]
                .into_iter()
                .flat_map(|n| [0.01, 0.3, 0.9].map(|k| (n * eps, k * n * eps)));
            against(
                &format!("few eps {of:?} {lean}"),
                boxes,
                |to| turning_over(of, (Boxed::from_f64(lean), to), over_boxes()),
                |to| turning_over(of, (lean, to), plain()),
            )
            .holds("few eps", 0);
        }
    }
}

/// A wall ruled off the `x` axis from `0` to `1`, leaning `lean[0]` off the
/// floor at one end and `lean[1]` at the other, over it (`side` 1, about a
/// half turn) or beyond it (`side` −1, about flat).
fn twisted<T: Decide>(
    side: f64,
    lean: [T; 2],
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
) -> Option<Convexity> {
    let p = |x: f64| Point3::new(x, 0.0, 0.0);
    let flat = bilinear([p(0.0), p(1.0)], [p(0.0), p(1.0)]);
    let at = core::cell::Cell::new(0);
    let wall = ruled_from(flat.spline_chart().unwrap(), &lift, |q| {
        let k = at.replace(at.get() + 1);
        Point3::new(q.x, lift(side), lean[k])
    });
    let edge = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![p(0.0), p(1.0)],
        vec![1.0; 2],
    )
    .unwrap();
    let edge = geom::Curve3::Nurbs(std::sync::Arc::new(edge));
    let edge = edge.fixture_at(geom_core::lift::Stated(&lift));
    crease(walked(
        [&wall, &plane_at_zero()],
        1,
        &edge,
        [T::zero(), T::one()],
        lane,
    ))
}

#[test]
fn a_wedge_that_turns_through_flat_or_a_half_turn() {
    let eps = geom_core::Tol::witness().eps();
    for side in [1.0, -1.0] {
        for near in [0.3, 1e-3, 100.0 * eps] {
            for swap in [false, true] {
                let ends = |far| if swap { [far, near] } else { [near, far] };
                let bends = |far: Boxed| {
                    let near = Boxed::from_f64(near);
                    if swap { [far, near] } else { [near, far] }
                };
                let boxes = [-1e3, -20.0, 0.0, 5.0, 11.0, 20.0, 1e3, 1e5]
                    .into_iter()
                    .flat_map(|n| [0.6, 20.0].map(|h| (n * eps, h * eps)))
                    .chain([(1e-3, 9e-4), (0.05, 0.04), (0.05, 0.06), (-0.01, 0.005)]);
                against(
                    &format!("through flat, side {side}, near {near}, swap {swap}"),
                    boxes,
                    |far| twisted(side, bends(far), over_boxes()),
                    |far| twisted(side, ends(far), plain()),
                )
                .holds("through flat", 0);
            }
        }
    }
}

/// A flat spline floor in a unit circle, walked round at `n` phases, its own
/// edge's seam `seam` round: against a cylinder, or against a ring of tube
/// `tube` about its outer equator, which turns too fast to be carried whole.
fn rim<T: Decide>(
    (n, tube): (u32, Option<f64>),
    seam: T,
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
) -> Option<Convexity> {
    let floor = flat_square().fixture_at(geom_core::lift::Stated(&lift));
    let circle = |phase: T| {
        geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(T::one()),
            Vec3::new(phase.cos(), phase.sin(), T::zero()),
        )
    };
    let quarter = lift(0.25);
    let (c, s) = (seam.cos() * quarter, seam.sin() * quarter);
    let image = crate::Pcurve::free_harmonic(
        geom_core::Point2::new(lift(0.5), lift(0.5)),
        geom_core::Vec2::new(c, s),
        geom_core::Vec2::new(-s, c),
        geom_core::Vec2::new(T::zero(), T::zero()),
    );
    let image = SideImage::along(circle(seam), (T::zero(), T::pi() + T::pi()), image);
    let (frame, tol) = (
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Tol::witness(),
    );
    let cylinder = match tube {
        None => Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(T::one(), tol),
        },
        Some(r) => Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(lift(1.0 - r), lift(r), tol),
        },
    };
    let round = circle(T::zero());
    let [floor, cylinder] = [&floor, &cylinder].map(|surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    });
    let phases = core::num::NonZeroU32::new(n).unwrap();
    let walk = WedgeWalk::around_circle(floor, cylinder, &round, phases)
        .on_charts(Some(image), None)
        .bounded_by(Some(lane));
    let reach = crate::ReachBounds::exact(fixture_lever(T::one()));
    crease(edge_wedge_over(&walk, reach, band()))
}

#[test]
fn closed_rims_about_their_own_seam() {
    let eps = geom_core::Tol::witness().eps();
    let mut refused = 0;
    for (n, tube) in [
        (3, None),
        (5, None),
        (9, None),
        (9, Some(0.2)),
        (9, Some(0.4)),
    ] {
        let step = core::f64::consts::TAU / f64::from(n);
        // On a phase, at a middle that a halving reads, and off both.
        let boxes = [1.0, 1.5, 1.3, 1.7]
            .into_iter()
            .flat_map(|k| [0.5, 20.0, 1e4, 1e6].map(|h| (k * step, h * eps)));
        let tally = against(
            &format!("rim of {n}, tube {tube:?}"),
            boxes,
            |seam| rim((n, tube), seam, over_boxes()),
            |seam| rim((n, tube), seam, plain()),
        );
        assert_eq!((tally.wrong, tally.parted, tally.beside), (0, 0, 0));
        refused += tally.refused;
    }
    assert_eq!(refused, 0, "boxes with a member that refuses");
}

/// What a halved span leaves is led by the span's own reading, which no
/// smaller box is refused on for good.
#[test]
fn a_refused_box_is_never_led_by_a_final_reading() {
    let tol = geom_core::Tol::witness();
    let mut seen = 0;
    for of in [Crease::Round, Crease::Knotted] {
        for lean in [0.3, 0.05, 0.02, 0.004, 1e-7, 1.2e-8] {
            for half in [1e-3, 0.3] {
                let half = half * lean;
                let scope = geom_core::k_stats::Bracket::open();
                let (read, cuts) = halved(|| {
                    boxed(lean, half, Interval::from_bounds(-half, half), |lean| {
                        turning_over(of, (lean, Boxed::from_f64(0.9)), over_boxes())
                    })
                });
                let left = scope.finish().escalations;
                println!(
                    "{of:?} {lean} ± {half:e}: {read:?} cut {cuts}, {} open, first {:?} final {:?}",
                    left.len(),
                    left.first().map(|e| e.predicate()),
                    left.iter()
                        .map(|e| e.source.terminal_sliver)
                        .collect::<Vec<_>>()
                );
                assert!(read.is_some() || !left.is_empty());
                if cuts > 0 {
                    if let Some(first) = left.first() {
                        seen += 1;
                        assert!(!first.source.terminal_sliver, "{of:?} {lean} {tol:?}");
                    }
                }
            }
        }
    }
    assert!(seen > 0);
}

/// Which seams a rim's members refuse at, and on what.
#[test]
fn where_a_rims_members_refuse() {
    for (n, tube) in [
        (5, None),
        (8, None),
        (9, None),
        (9, Some(0.2)),
        (9, Some(0.4)),
        (32, None),
    ] {
        let step = core::f64::consts::TAU / f64::from(n);
        let mut bad = 0;
        for k in 0..400 {
            let seam = 1.3 * step + 1.7e-3 * f64::from(k);
            let scope = geom_core::k_stats::Bracket::open();
            let (read, cuts) = halved(|| rim((n, tube), seam, plain()));
            let log = scope.finish();
            if read.is_none() {
                bad += 1;
                if bad <= 2 {
                    println!("rim {n} seam {seam:?} cut {cuts}: {:?}", log.escalations);
                }
            }
        }
        println!("rim {n} tube {tube:?}: {bad} of 400 refuse");
    }
}

/// The boxes of a rim's spans at a seam its `f64` walk refuses at: a point's
/// box that is empty by a rounding has no bound of a turn.
#[test]
fn the_boxes_of_a_rims_span_are_boxes() {
    let mut empty = 0;
    for (n, seam) in [
        (8_u32, 1.0805176124166826),
        (5, 1.6421281798666925),
        (32, 0.28415440310417067),
    ] {
        let image = SideImage::along(
            circle_from(seam),
            (0.0, core::f64::consts::TAU),
            circle_on_square(seam),
        );
        let rim = circle_from(0.0);
        let step = core::f64::consts::TAU / f64::from(n);
        for k in 0..n {
            let ends = [k, k + 1].map(|k| Station::on(&rim, step * f64::from(k)));
            let span = WalkSpanEnds {
                ends,
                read: [None, None],
            };
            for (j, w) in image.windows(&span).unwrap().iter().enumerate() {
                if w.u_min > w.u_max || w.v_min > w.v_max {
                    empty += 1;
                    println!("rim {n} seam {seam} span {k} window {j}: {w:?}");
                }
            }
        }
    }
    assert_eq!(empty, 0);
}
