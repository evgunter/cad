//! **Which side of a new cut a ring is on is one question**: a member decides it
//! by the first path that says, and its box by a later one, past a path that it
//! leaves in band. The two hold one record (`topo`'s `chord_join`,
//! `path_ring_side`). A box where the ring reaches the cut at some members alone
//! is never sided with nothing left open.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session;
use geom_core::{
    Band, Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Sign, Sym, SymBudget, Tol, Vec3,
};
use sweep::test_support::{ball_poled_y, extruded, prism_at, sketch_from_axes};
use topo::test_support::finished;

type Exact = Sym<Interval>;

/// `by` boxed over `lo` to `hi`, `run` in a session of its own.
fn over<R>((lo, hi): (f64, f64), run: impl FnOnce(Exact) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, || {
        let by = ParamSymbol::new(test_utils::symbol_id("ring_side"));
        let range = Interval::from_bounds(lo, hi);
        run(Sym::param_over(by, range, lo, hi))
    })
    .0
}

/// A block over `[x0, x1]` by `[y0, y1]`, `h` high from `z0`.
fn block<T: topo::AtRestPolicy + Decide + Bounds>(
    [x0, x1]: [f64; 2],
    [y0, y1]: [f64; 2],
    (z0, h): (T, f64),
) -> T::Finished {
    let k = T::from_f64;
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let corners = corners.map(|(x, y)| (Point2::new(k(x), k(y)), k(0.0)));
    let body = prism_at::<T>(corners.to_vec(), z0, k(h), Tol::witness());
    finished("a block", body, Tol::witness())
}

/// Whether `log` holds the ring's side: the question was asked.
fn sided(log: &Recorded) -> bool {
    let asked = topo::RingPathRead::RingSide.key();
    (log.verdicts.iter()).any(|v| v.predicate.to_string().contains(asked))
}

/// The record of a block less a ball centred on the plane of its side, the ball
/// raised by `by`.
fn block_less_a_ball<T: topo::AtRestPolicy + Decide + Bounds>(by: T) -> Recorded {
    let (k, tol) = (T::from_f64, Tol::witness());
    let block = block::<T>([1.0, 2.0], [0.0, 2.0], (k(0.0), 2.0));
    let centre = Vec3::new(k(0.5), k(2.0), k(0.5) + by);
    let ball = ball_poled_y(k(1.0), centre, tol);
    let ball = finished("the ball", ball, tol);
    let bracket = Bracket::open();
    let built = topo::subtract(&block, &ball, tol);
    let log = bracket.finish();
    assert!(built.is_ok(), "{:?}", built.map(|_| ()));
    log
}

/// Red where the record keeps the paths that were passed over: 5,391 verdicts
/// over the box against 5,168.
#[test]
fn a_ring_sided_by_a_later_path_records_over_a_box_as_its_members_do() {
    let half = 3e-6 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    let boxed = over((-half, half), block_less_a_ball);
    assert!(boxed.escalations.is_empty(), "{:?}", boxed.escalations);
    assert!(sided(&boxed), "the ring's side is asked");
    for by in [-half, 0.0, half] {
        let member = block_less_a_ball(by);
        let parts = (member.verdicts.iter().zip(&boxed.verdicts)).position(|(a, b)| a != b);
        assert!(
            parts.is_none() && member.verdicts.len() == boxed.verdicts.len(),
            "raised by {by:e}: {} verdicts against {}, apart at {parts:?}",
            member.verdicts.len(),
            boxed.verdicts.len()
        );
    }
}

/// Which way a cut comes at the opening in the rod's wall.
#[derive(Clone, Copy, Debug)]
enum Cut {
    /// Across the rod, from above.
    Above,
    /// Along it, from the side.
    Beside,
}

/// A rod with a square opening in its wall, less what lies past a plane that
/// stands `off` beyond the opening's edge: whether it was built, and its record.
fn cut_past_an_opening<T: topo::AtRestPolicy + Decide + Bounds>(
    cut: Cut,
    off: T,
) -> (bool, Recorded) {
    let (k, tol) = (T::from_f64, Tol::witness());
    let r = core::f64::consts::FRAC_1_SQRT_2;
    let round = [(r, -r), (r, r), (-r, r), (-r, -r)];
    let bulge = (core::f64::consts::PI / 8.0).tan();
    let round = round.map(|(x, y)| (Point2::new(k(x), k(y)), k(bulge)));
    let rod = prism_at::<T>(round.to_vec(), k(0.0), k(2.0), tol);
    let rod = finished("the rod", rod, tol);
    let bar = block::<T>([0.5, 1.5], [-0.3, 0.3], (k(0.8), 0.4));
    let topo::BooleanResult::Body(holed) = topo::subtract(&rod, &bar, tol).unwrap() else {
        panic!("the holed rod holds material");
    };
    let holed = holed.body;
    let past = match cut {
        Cut::Above => block::<T>([-2.0, 2.0], [-2.0, 2.0], (k(1.2) + off, 2.0)),
        Cut::Beside => {
            let corners = [(-2.0, 0.3), (2.0, 0.3), (2.0, 2.0), (-2.0, 2.0)];
            let corners = corners.map(|(x, y)| {
                let y = if y < 1.0 { k(y) + off } else { k(y) };
                (Point2::new(k(x), y), k(0.0))
            });
            let body = prism_at::<T>(corners.to_vec(), k(-1.0), k(4.0), tol);
            finished("the cut", body, tol)
        }
    };
    let bracket = Bracket::open();
    let built = topo::subtract(&holed, &past, tol);
    (built.is_ok(), bracket.finish())
}

/// **A ring that the cut reaches at some members alone is refused or left open,
/// never sided**; one that every member has clear of the cut is sided, with
/// nothing open. The first is the division's to say, before the ring is asked
/// about.
#[test]
fn a_ring_the_cut_reaches_at_some_members_is_never_sided_whole() {
    let eps = Tol::witness().eps();
    let narrow = 1e-7 * (eps / 1e-9).min(1.0);
    let clear = (1e-3 - narrow, 1e-3 + narrow);
    let (built, log) = over(clear, |off| cut_past_an_opening(Cut::Above, off));
    assert!(
        built && log.escalations.is_empty() && sided(&log),
        "clear of the cut"
    );
    for cut in [Cut::Above, Cut::Beside] {
        // From the opening's edge on, and either way of it.
        for (lo, hi) in [(0.0, 1e3), (-1e3, 1e3)] {
            let (built, log) = over((lo * eps, hi * eps), |off| cut_past_an_opening(cut, off));
            let open = !log.escalations.is_empty();
            assert!(
                open && !sided(&log),
                "{cut:?}, {lo} to {hi}: built {built}, open {open}"
            );
        }
    }
}

/// The record of a ball with a flat cap's rim beside its seam, less the half
/// space up to `off` short of the seam's plane. The cap has radius `r` about the
/// direction `(1, y, z)`; the seam lies in `z = 0`.
fn a_capped_ball_cut_by_its_seam([y, z, r]: [f64; 3], off: f64) -> Recorded {
    let tol = Tol::witness();
    let ball = ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol);
    let ball = finished("the ball", ball, tol);
    let out = Vec3::new(1.0, y, z);
    let out = out * (1.0 / out.norm());
    let across = Vec3::new(-out.y, out.x, 0.0);
    let across = across * (1.0 / across.norm());
    let at = Point3::origin() + out * (1.0 - r * r).sqrt();
    let plane = sketch_from_axes(at, across, out.cross(across), tol);
    let corners = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let corners = corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let outline = profile::test_support::bulge_loop(corners);
    let past = finished("the cap", extruded(plane, vec![outline], 2.0, tol), tol);
    let topo::BooleanResult::Body(capped) = topo::subtract(&ball, &past, tol).unwrap() else {
        panic!("the capped ball holds material");
    };
    let half = block::<f64>([-4.0, 4.0], [-4.0, 4.0], (-4.0 - off, 4.0));
    let bracket = Bracket::open();
    let built = topo::subtract(&capped.body, &half, tol);
    let log = bracket.finish();
    assert!(built.is_ok(), "{:?}", built.map(|_| ()));
    log
}

/// **No path says a side between two pieces of no width, however aslant it
/// comes**: a cut along a ball's seam leaves two, and a ring beside the seam is
/// tied between them at every member. Its paths cross the edge beside the one
/// they end on up to a thousand times farther back than the two lie apart.
///
/// What those paths left undecided stays beside the tie. *Breaks if* an
/// answer's undecided readings are dropped.
#[test]
fn a_ring_beside_a_seam_is_tied_and_keeps_what_its_paths_left_open() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    let tied = topo::RingPathRead::RingTied.erased();
    let aslant = [0.95, 0.07, 0.03];
    // A cap as narrow as stands clear of the ball at this tolerance.
    let narrow = 3e-4 * (Tol::witness().eps() / 1e-9).sqrt().max(1.0);
    for ring in [aslant, [0.2, 2.0 * narrow, narrow]] {
        for share in [-0.9, -0.45, 0.0, 0.05, 0.45, 0.9] {
            let log = a_capped_ball_cut_by_its_seam(ring, share * zero);
            let said = log.verdicts.iter().find(|v| v.predicate == tied);
            assert_eq!(
                said.map(|v| v.sign),
                Some(Sign::Positive),
                "{ring:?}, {share} of the zero off the seam"
            );
        }
    }
    let log = a_capped_ball_cut_by_its_seam(aslant, 0.45 * zero);
    let chord = geom_brep::SpanRead::EndChord.erased();
    let open = log
        .escalations
        .iter()
        .filter(|e| e.source.predicate == chord);
    assert!(open.count() > 0, "the paths' ends stay open");
}
