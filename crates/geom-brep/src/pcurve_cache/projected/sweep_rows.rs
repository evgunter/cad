//! **The swept box reads in parts only the pieces that reach its hull**
//! ([`ProjectedImage::sweep_box`]): against the hull of every part of
//! every piece, written out here, and against the image's own points.
//!
//! The nets are chosen for where their extremes lie, since the end pieces
//! are read in parts whatever the box asks: the second channel of each
//! rises and falls, and one net's azimuth goes out both ways and back, so
//! every side of its box is in a piece between the ends.

use core::f64::consts::TAU;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::{KnotVector, ParamRange, restrictions};
use geom_core::{Band, Decide, Interval, Point3, Real, Vec3};

use super::super::{Pcurve, PcurveCertifyError};
use super::{ChartWindow, FramedCarrier, ProjectedImage, Side, project, run_projected_checks};

const SPANS: usize = 60;

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

fn cylinder() -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: frame(),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    }
}

/// The clamped cubic whose controls are `at(0) … at(1)`, uniform knots.
fn net(at: impl Fn(f64) -> Point3<f64>) -> Curve3<f64> {
    #[allow(clippy::cast_precision_loss)]
    let share = |i: usize, n: usize| i as f64 / n as f64;
    let controls: Vec<_> = (0..SPANS + 3).map(|i| at(share(i, SPANS + 2))).collect();
    let knots = [0.0; 4]
        .into_iter()
        .chain((1..SPANS).map(|i| share(i, SPANS)))
        .chain([1.0; 4])
        .collect();
    let weights = vec![1.0; controls.len()];
    let knots = KnotVector::clamped(knots, 3).expect("a clamped vector");
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, controls, weights).expect("a net"),
    ))
}

/// A wave of two crests over `s ∈ [0, 1]`.
fn wave(s: f64) -> f64 {
    (2.0 * TAU * s + 0.4).sin()
}

/// A net round the cylinder through azimuth `turns(s)` at height
/// `height(s)`.
fn round(turns: impl Fn(f64) -> f64, height: impl Fn(f64) -> f64) -> Curve3<f64> {
    net(|s| {
        let a = TAU * turns(s);
        Point3::new(a.cos(), a.sin(), height(s))
    })
}

/// The torus's point at azimuth `a` and tube angle `b`.
fn on_torus(a: f64, b: f64) -> Point3<f64> {
    let rho = 2.0 + 0.5 * b.cos();
    Point3::new(rho * a.cos(), rho * a.sin(), 0.5 * b.sin())
}

/// An angle, in turns, that sweeps `turns`, half of it out one way and half
/// the other, and ends where it began.
fn out_and_back(turns: f64) -> impl Fn(f64) -> f64 {
    move |s| 0.5 * turns * (TAU * s).sin()
}

/// Per chart, nets on it with their second channel a [`wave`].
fn cases() -> Vec<(&'static str, Surface<f64>, Curve3<f64>)> {
    let low = |s| 0.3 * wave(s);
    let ring = net(|s| on_torus(0.8 * TAU * s, 0.9 * wave(s)));
    vec![
        ("cylinder", cylinder(), round(|s| 0.8 * s, low)),
        (
            "cylinder, past a turn",
            cylinder(),
            round(|s| 1.75 * s, low),
        ),
        (
            "cylinder, out and back",
            cylinder(),
            round(out_and_back(1.3), low),
        ),
        ("torus", torus(), ring),
    ]
}

/// The hull of every part's box, each read on its own piece's branch: what
/// [`ProjectedImage::sweep_box`] reads some of. The parts are the ones that
/// overlap `[t0, t1]`, whose ends lie inside parts.
fn every_part<T: Decide>(
    image: &ProjectedImage<T>,
    (t0, t1): (T, T),
    ends: (f64, f64),
) -> ChartWindow<T> {
    let knots = image.breaks.knots();
    let cuts = image.sweep_cuts();
    let windows: Vec<_> = cuts
        .windows(2)
        .filter(|w| ends.0 < w[1] && w[0] <= ends.1)
        .map(|w| {
            let k = (0..image.pieces())
                .find(|&k| w[1] <= knots[k + 2])
                .expect("a part lies in a piece");
            let part = ParamRange::new(w[0], w[1]).expect("ordered cuts");
            image.window(k, &image.frame_box_on(k, part, t0, t1))
        })
        .collect();
    image.placed_hull(windows[0], windows[1..].iter().copied())
}

/// `image`'s swept box over `ends` against every part's hull: no side past
/// it, and each side's least and most within rounding of its, or lost to
/// poison where it is. Answers the box, and how many channels each cut.
fn is_every_parts_hull<T: Decide>(
    image: &ProjectedImage<T>,
    at: fn(f64) -> T,
    ends: (f64, f64),
    what: &str,
) -> (ChartWindow<T>, (u64, u64)) {
    let (t0, t1) = (at(ends.0), at(ends.1));
    let (taken, swept) = restrictions::taken_by(|| image.sweep_box(t0, t1));
    let (all_taken, all) = restrictions::taken_by(|| every_part(image, (t0, t1), ends));
    for side in Side::ALL {
        let (got, want) = (side.reach(&swept), side.reach(&all));
        let (Some(g), Some(w)) = (got, want) else {
            assert_eq!(got, want, "{what}: {side:?} is lost on one alone");
            continue;
        };
        assert!(g.1 <= w.1, "{what}: {side:?} is past every part's");
        assert!(
            (g.0 - w.0).abs() <= 1e-12 && (g.1 - w.1).abs() <= 1e-12,
            "{what}: {side:?} reads {g:?}, every part {w:?}"
        );
    }
    (swept, (taken, all_taken))
}

/// The rows of [`the_swept_box_is_every_parts_hull_from_a_few_of_them`] at
/// one scalar. A point is inside end for end, its least within the box's
/// least and its most within its most, up to `slack`: none at `Interval`,
/// and at `f64` a rounding, since the point and the box are rounded apart.
fn holds_at<T: Decide>(at: fn(f64) -> T, slack: f64) {
    for (name, surface, carrier) in cases() {
        let (c, s) = (
            carrier.fixture_at(geom_core::lift::Stated(at)),
            surface.fixture_at(geom_core::lift::Stated(&at)),
        );
        let image = project(&c, None, &s, band()).expect("the net projects");
        for ends in [(0.0, 1.0), (0.137, 0.91), (0.31, 0.33)] {
            let what = format!("{name} on {ends:?}");
            let (swept, (taken, all_taken)) = is_every_parts_hull(&image, at, ends, &what);
            let boxed = image.chart_box(at(ends.0), at(ends.1));
            for side in Side::ALL {
                let read = |w| side.reach(w).expect("a number").1;
                let (swept, boxed) = (read(&swept), read(&boxed));
                assert!(
                    swept <= boxed + 1e-12,
                    "{what}: {side:?} sweeps {swept}, past the pieces' box at {boxed}"
                );
            }
            for i in 0..=400 {
                let t = ends.0 + (ends.1 - ends.0) * f64::from(i) / 400.0;
                let uv = image.eval(at(t));
                let point = ChartWindow {
                    u_min: uv.x,
                    u_max: uv.x,
                    v_min: uv.y,
                    v_max: uv.y,
                };
                for side in Side::ALL {
                    let read = |w| side.reach(w).expect("a number");
                    let (p, held) = (read(&point), read(&swept));
                    assert!(
                        p.0 <= held.0 + slack && p.1 <= held.1 + slack,
                        "{what} at {t}: {side:?} holds {held:?}, the point {p:?}"
                    );
                }
            }
            if ends.1 - ends.0 > 0.5 {
                assert!(
                    2 * taken < all_taken,
                    "{what}: {taken} channels cut of {all_taken}"
                );
            }
        }
    }
}

fn band() -> Band {
    Band::new(1e-9, 1e-8).expect("a band")
}

/// **The swept box is every part's hull, from fewer than half of the
/// parts**, at `f64` and at `Interval`: no side past the hull of all of
/// them, none short of it past rounding, every point of the image inside.
/// The pieces' own box ([`ProjectedImage::chart_box`]) holds it.
/// Red under a box that reads every piece in parts (the count), and under
/// either box passing over the pieces between the ends on any side.
#[test]
fn the_swept_box_is_every_parts_hull_from_a_few_of_them() {
    holds_at::<f64>(|x| x, 1e-12);
    holds_at::<Interval>(Interval::from_f64, 0.0);
}

/// **A net that goes out past a turn and comes back is refused as past a
/// turn**, by check 2 itself, though its ends are at one angle: round a
/// cylinder and round a torus's tube, at `f64` and at `Interval`. The same
/// nets short of a turn are not. The other channel climbs, so that its
/// extremes ask for no piece between the ends. Red under a box that reads
/// the angle off the end pieces, which certifies the first.
#[test]
fn a_net_out_past_a_turn_and_back_exceeds_the_period() {
    fn refusal<T: Decide>(
        at: fn(f64) -> T,
        carrier: &Curve3<f64>,
        surface: &Surface<f64>,
    ) -> Option<PcurveCertifyError> {
        let c = carrier.fixture_at(geom_core::lift::Stated(at));
        let s = surface.fixture_at(geom_core::lift::Stated(&at));
        let image = project(&c, None, &s, band()).expect("the net projects");
        let image = Pcurve::Projected(Box::new(image));
        let lane = None::<geom_core::NoLane>;
        run_projected_checks(&image, at(0.0), at(1.0), &c, &s, band(), lane).err()
    }
    let azimuth = |turns: f64| round(out_and_back(turns), |s| 4.0 * s);
    let tube = |turns: f64| {
        let angle = out_and_back(turns);
        net(move |s| on_torus(s, TAU * angle(s)))
    };
    for turns in [1.3, 0.9] {
        let past = turns > 1.0;
        let (c, t) = (azimuth(turns), tube(turns));
        for (scalar, on_cylinder, on_tube) in [
            (
                "f64",
                refusal::<f64>(|x| x, &c, &cylinder()),
                refusal::<f64>(|x| x, &t, &torus()),
            ),
            (
                "Interval",
                refusal::<Interval>(Interval::from_f64, &c, &cylinder()),
                refusal::<Interval>(Interval::from_f64, &t, &torus()),
            ),
        ] {
            assert_eq!(
                matches!(on_cylinder, Some(PcurveCertifyError::AzimuthPeriodExceeded)),
                past,
                "{turns} turns of azimuth at {scalar}: {on_cylinder:?}"
            );
            assert_eq!(
                matches!(on_tube, Some(PcurveCertifyError::TubePeriodExceeded)),
                past,
                "{turns} turns of the tube at {scalar}: {on_tube:?}"
            );
        }
    }
}

/// **A width or a refusal hides no piece from the box**, at `Interval`, on
/// the out-and-back net with its height's controls replaced: each side is
/// still every part's, its least as well as its most. The heights are
/// replaced in the image, where a walk to another scalar can put them:
/// `project` itself refuses a net with a refused number.
///
/// | the heights | red under |
/// |---|---|
/// | an end's wide, a crest inside its width | a piece passed over at the hull's most |
/// | the ends' points, a crest's wide about them | a piece passed over at its own least |
/// | an end's refused | a hull poisoned on one side read as done on all |
/// | a middle one's refused | a piece with no bracket dropped |
#[test]
fn no_width_or_refusal_hides_a_piece_from_the_swept_box() {
    let point = Interval::from_f64;
    let (wide, refused) = (Interval::from_bounds(-0.2, 0.2), point(f64::NAN));
    // The heights are zero but at the controls named.
    let mid = SPANS / 2;
    let crest = mid - 3..=mid + 3;
    let cases = [
        (
            "a crest inside an end's width",
            vec![(0..=0, wide), (crest.clone(), point(0.1))],
        ),
        ("a wide crest", vec![(crest, wide)]),
        ("a refused end", vec![(0..=0, refused)]),
        ("a refused middle", vec![(mid..=mid, refused)]),
    ];
    let carrier = round(out_and_back(1.3), |_| 0.0).fixture_at(geom_core::lift::Stated(point));
    let surface = cylinder().fixture_at(geom_core::lift::Stated(&point));
    let mut image = project(&carrier, None, &surface, band()).expect("the net projects");
    let FramedCarrier::Net(net) = image.carrier.clone() else {
        unreachable!("a net's image")
    };
    for (what, heights) in cases {
        let height = |i: usize| {
            let at = heights.iter().find(|(at, _)| at.contains(&i));
            at.map_or(point(0.0), |&(_, height)| height)
        };
        let controls = net.control().iter().enumerate();
        let controls = controls.map(|(i, c)| Point3::new(c.x, c.y, height(i)));
        let net = NurbsCurve3::new(
            net.knot_values().clone(),
            controls.collect(),
            net.weights().to_vec(),
        );
        image.carrier = FramedCarrier::Net(Arc::new(net.expect("a net")));
        let (swept, _) = is_every_parts_hull(&image, point, (0.0, 1.0), what);
        let (lost, u) = (Side::VMax.reach(&swept).is_none(), Side::UMax.reach(&swept));
        assert_eq!(lost, what.contains("refused"), "{what}: the height");
        assert!(
            u.is_some_and(|u| u.0 > 0.6 * TAU),
            "{what}: the azimuth {u:?}"
        );
    }
}
