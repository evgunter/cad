//! **What a face on a closed spline wall is read over by the embedding
//! question** (`window_once`), and by a clearance (`face_window`): the
//! window alone, off bodies whose question the whole-solid rows ask
//! (`tests/a_face_across_its_walls_seam_is_embedded.rs`).

use super::{EngineRefusal, Region, Which, Window};
use crate::test_support::{
    barrel, barrel_solid_at, barrel_solid_closed_in, barrel_solid_one_face,
    barrel_solid_split_on_the_seam, barrel_solid_with_a_pocket, barrel_solid_wrapped_once,
    barrel_weighted, read_from_another_edge,
};
use crate::{Body, FaceKey};
use geom::NurbsCurve2;
use geom_brep::ChartAxis;
use geom_brep::props::quad::KeepsTo;
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point2, Tol};

const AXES: [ChartAxis; 2] = [ChartAxis::U, ChartAxis::V];

/// `body`'s wall faces.
fn walls(body: &Body<f64>) -> Vec<FaceKey> {
    let on_a_net = |k: &FaceKey| {
        let surface = body.proven_face(*k).surface();
        surface.is_ok_and(|s| s.spline_chart().is_some())
    };
    body.faces().map(|(k, _)| k).filter(on_a_net).collect()
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("a band")
}

fn window(body: &Body<f64>, face: FaceKey) -> Result<Window<'_, f64>, EngineRefusal> {
    super::window_once(body, face, Which::First, band())
}

/// `face`'s range in its wall's closed channel `axis`.
fn lap(body: &Body<f64>, face: FaceKey, axis: ChartAxis) -> (f64, f64) {
    let window = window(body, face).expect("a window");
    let (u, v) = (window.u, window.v);
    let [along, across] = match axis {
        ChartAxis::U => [u, v],
        ChartAxis::V => [v, u],
    };
    assert_eq!(across, (0.0, 1.0), "the open channel is read whole");
    along
}

fn refusal(body: &Body<f64>, face: FaceKey) -> &'static str {
    match window(body, face) {
        Err(EngineRefusal::Unsupported { carrier, .. }) => carrier,
        other => panic!("{:?}", other.map(|w| (w.u, w.v))),
    }
}

fn near((a, b): (f64, f64), (c, d): (f64, f64)) -> bool {
    (a - c).abs() < 1e-12 && (b - d).abs() < 1e-12
}

/// **A face's window is the same whichever half-edge its loop is read from**,
/// for every half-edge of the loop: beside the seam, on either side of it.
///
/// *Breaks if* a face is classed by the lap its loop happens to be lifted
/// into: read from the generator on the seam, which is stored at `u = 0`, the
/// face over `[0.5, 1]` lifts to `[−0.5, 0]` and takes a lap about the seam.
#[test]
fn a_window_beside_the_seam_does_not_depend_on_where_its_loop_starts() {
    let windows = [(0.0, 0.75), (0.25, 1.0)];
    from_every_half_edge(ChartAxis::U, (0.0, 0.5), windows);
}

/// The same across the seam, and on a wall closed in `v`.
#[test]
fn a_window_does_not_depend_on_where_its_loop_starts() {
    from_every_half_edge(ChartAxis::V, (0.0, 0.5), [(0.0, 0.75), (0.25, 1.0)]);
    for axis in AXES {
        from_every_half_edge(axis, (0.3, 0.7), [(0.15, 0.85), (0.5, 1.5)]);
    }
}

/// The two faces of the barrel cut at `cuts` have the `windows`, from every
/// half-edge of each one's loop.
fn from_every_half_edge(axis: ChartAxis, cuts: (f64, f64), windows: [(f64, f64); 2]) {
    let body = barrel_solid_closed_in(&barrel(1.0, 0.0), axis, cuts, Tol::witness());
    for (face, want) in walls(&body).into_iter().zip(windows) {
        for n in 0..4 {
            let body = read_from_another_edge(body.clone(), face, 0, n);
            let got = lap(&body, face, axis);
            assert!(near(got, want), "{axis:?}, {cuts:?}, from {n}: {got:?}");
        }
    }
}

/// **A ring is read in its outer loop's lap from whichever half-edge of
/// either**, the face over `[0.7, 1.3]` with a mouth on either side of the
/// seam and across it.
///
/// *Breaks if* a ring is left in the lap its own loop lifts to, or moved there
/// and not on with the outer loop.
#[test]
fn a_ringed_faces_window_does_not_depend_on_where_its_loops_start() {
    let mouths = [(0.94, 0.98), (1.02, 1.06), (0.98, 1.02)];
    for (axis, mouth) in [AXES[0], AXES[1], AXES[0]].into_iter().zip(mouths) {
        let tol = Tol::witness();
        let body = barrel_solid_with_a_pocket(&barrel(1.0, 0.0), axis, (0.3, 0.7), mouth, tol);
        let ringed = |f: &FaceKey| !body.get_face(*f).expect("live").rings.is_empty();
        let face = walls(&body).into_iter().find(ringed).expect("the mouth's");
        for (ring, n) in (0..4).flat_map(|n| [(0, n), (1, n)]) {
            let body = read_from_another_edge(body.clone(), face, ring, n);
            let got = lap(&body, face, axis);
            assert!(near(got, (0.5, 1.5)), "{mouth:?}, {ring} from {n}: {got:?}");
            let reach = window(&body, face).expect("a window").boundary.reach();
            let reach = reach.expect("images")[usize::from(axis == ChartAxis::V)];
            assert!(near(reach, (0.7, 1.3)), "{ring} from {n}: {reach:?}");
        }
    }
}

/// **A face wrapped once round its wall has the lap its cut ends**: over
/// `[0.3, 1.3]`, from whichever half-edge.
#[test]
fn a_face_wrapped_once_is_read_between_its_cuts_two_sides() {
    for axis in AXES {
        let tol = Tol::witness();
        let body = barrel_solid_wrapped_once(&barrel(1.0, 0.0), axis, 0.3, false, tol);
        let face = walls(&body)[0];
        for n in 0..6 {
            let body = read_from_another_edge(body.clone(), face, 0, n);
            let got = lap(&body, face, axis);
            assert!(near(got, (0.3, 1.3)), "from {n}: {got:?}");
        }
    }
}

/// **A face that winds its wall with no edge along the seam is refused,
/// typed**: the knot domain holds the seam at both its ends, one place told as
/// two.
///
/// *Breaks if* such a face is read over the knot domain.
#[test]
fn a_seamless_wall_closed_in_u_is_refused_typed() {
    a_seamless_wall_is_refused(ChartAxis::U);
}

/// [`a_seamless_wall_closed_in_u_is_refused_typed`], the channels exchanged.
#[test]
fn a_seamless_wall_closed_in_v_is_refused_typed() {
    a_seamless_wall_is_refused(ChartAxis::V);
}

fn a_seamless_wall_is_refused(axis: ChartAxis) {
    let body = barrel_solid_wrapped_once(&barrel(1.0, 0.0), axis, 0.0, true, Tol::witness());
    let why = refusal(&body, walls(&body)[0]);
    assert!(why.starts_with("a face that winds a spline chart"), "{why}");
}

/// **A solid asked at a finer band than its wall closes in has its face across
/// the seam refused, typed**, and not read over the part of it in the domain.
///
/// *Breaks if* a face seen past an open chart's domain is read over the
/// domain: what lies past it is then asked of nothing.
#[test]
fn a_face_across_a_seam_open_at_a_finer_band_is_refused() {
    let eps = Tol::witness().eps();
    let wall = barrel(1.0, 0.25 * eps);
    let body = barrel_solid_split_on_the_seam(&wall, ChartAxis::U, (0.25, 0.5), Tol::witness());
    let finer = geom_core::Band::new(0.01 * eps, 0.1 * eps).expect("a band");
    let read = |face| super::window_once(&body, face, Which::First, finer);
    let [inside, across] = walls(&body)[..] else {
        panic!("two wall faces");
    };
    assert!(read(inside).is_ok());
    match read(across) {
        Err(EngineRefusal::Unsupported { carrier, .. }) => {
            assert!(
                carrier.starts_with("a face past the knot domain"),
                "{carrier}"
            );
        }
        other => panic!("{:?}", other.map(|w| (w.u, w.v))),
    }
}

/// **A face across the seam of a net that does not repeat is refused, typed,
/// and one beside it is not**, from whichever half-edge: weights that are not
/// equal, on knots that do not move a whole lap exactly.
#[test]
fn a_net_that_does_not_repeat_refuses_across_its_seam_alone() {
    let (wall, tol) = (barrel_weighted(1.1, 0.8), Tol::witness());
    for axis in AXES {
        let body = barrel_solid_closed_in(&wall, axis, (0.33, 0.77), tol);
        let why = refusal(&body, walls(&body)[1]);
        assert!(why.starts_with("a face across the seam"), "{why}");
        let body = barrel_solid_closed_in(&wall, axis, (0.0, 0.55), tol);
        for face in walls(&body) {
            for n in 0..4 {
                lap(
                    &read_from_another_edge(body.clone(), face, 0, n),
                    face,
                    axis,
                );
            }
        }
    }
}

/// **A face reaches as far as its images, and not as far as their control
/// nets**: an image that bulges to `u = 0.15` with a control point at −0.1.
///
/// *Breaks if* the reach is a stated image's whole control box: beside the
/// seam of a closed wall, the face is then read as one across it.
#[test]
fn a_faces_reach_is_its_images() {
    let bulge = [(0.4, 0.2), (-0.1, 0.5), (0.4, 0.8)];
    let reach = parabola(bulge, (0.0, 1.0), 0.0).reach();
    let [(lo, hi), across] = reach.expect("the image certifies");
    assert!(
        0.12 < lo && lo <= 0.15 && near((hi, 0.0), (0.4, 0.0)),
        "{lo}, {hi}"
    );
    assert!(near(across, (0.2, 0.8)), "{across:?}");
}

/// A face's boundary of one image: the parabola with `control`, over `span`,
/// each coordinate read as an enclosure `wide` to either side.
fn parabola(control: [(f64, f64); 3], span: (f64, f64), wide: f64) -> crate::injective::Boundary {
    use crate::injective::{Boundary, ChartCurve, Rim, Use};
    let about = |x: f64| Interval::from_bounds(x - wide, x + wide);
    // The knots and the weights are 0 and 1, and stay so.
    let held = |x: f64| {
        if x == 0.0 || x == 1.0 {
            Interval::from_bounds(x, x)
        } else {
            about(x)
        }
    };
    let at = |(u, v)| Point2::new(about(u), about(v));
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("knots");
    let net = control.map(|(u, v)| Point2::new(u, v)).to_vec();
    let curve = NurbsCurve2::new(knots, net, vec![1.0; 3]).expect("a parabola");
    let curve = geom_brep::Pcurve::General(std::sync::Arc::new(curve.fixture_at(held)));
    let mut rim = Rim::bare();
    rim.uses.push(Use {
        plus: true,
        image: Some([at(control[0]), at(control[2])]),
        iso: None,
        curve: ChartCurve::of(curve, span, false),
    });
    Boundary {
        edges: vec![rim],
        ..Boundary::default()
    }
}

/// **Whether a face's loops keep to an open chart's domain is read off its
/// images as finely as it takes**: one that turns back past the domain's end
/// between two of the pieces it is first read in is past it, and one that turns
/// as far short of it keeps to it, as one does whose span hangs over its knots
/// by a rounding. One whose own enclosure is wider than the run asked of is
/// neither, and that is told in a bounded number of readings.
///
/// *Breaks if* an image is asked of at sampled places alone (a strip of the
/// face past the domain is then left out in silence), or at a place where it
/// is not (a good face is then refused).
#[test]
fn a_faces_loops_keep_to_an_open_domain_or_are_said_not_to() {
    let nothing = |run: f64| run <= 1e-6;
    let keeps = |control, span, wide| {
        parabola(control, span, wide).keeps_to(ChartAxis::U, (0.0, 1.0), &nothing)
    };
    // `least + 1.6 (t − apex)²`, its apex between two of the first pieces' ends.
    let apex = 0.5 + 1.0 / 128.0;
    let turning = |least: f64| {
        let u = |t: f64| least + 1.6 * (t - apex) * (t - apex);
        let middle = u(0.0) - 1.6 * apex;
        [(u(0.0), 0.2), (middle, 0.5), (u(1.0), 0.8)]
    };
    assert_eq!(keeps(turning(-5e-5), (0.0, 1.0), 0.0), KeepsTo::Past);
    assert_eq!(keeps(turning(5e-5), (0.0, 1.0), 0.0), KeepsTo::Domain);
    let bulge = [(0.4, 0.2), (-0.1, 0.5), (0.4, 0.8)];
    assert_eq!(keeps(bulge, (-1e-16, 1.0), 0.0), KeepsTo::Domain);
    let along_the_end = [(1e-9, 0.2), (1e-9, 0.5), (1e-9, 0.8)];
    assert_eq!(keeps(along_the_end, (0.0, 1.0), 0.0), KeepsTo::Domain);
    assert_eq!(keeps(along_the_end, (0.0, 1.0), 1e-3), KeepsTo::Unshown);
}

/// **A wall of one face cut on its seam is the whole patch from every half-edge
/// of its loop**, in either channel, with either use of the seam first, and
/// with a period that rounds.
///
/// *Breaks if* whether a face is its whole patch is read off a lift of its loop
/// that is not the one its window is: read from the seam's low side, the loop
/// lifts to the lap below the domain.
#[test]
fn a_whole_wall_is_read_whole_wherever_its_loop_starts() {
    for axis in AXES {
        for (period, last) in [(1.0, false), (1.1, true)] {
            let body = barrel_solid_one_face(&barrel(period, 0.0), axis, last, Tol::witness());
            let body = body.expect("the body builds");
            let face = walls(&body)[0];
            for n in 0..4 {
                let body = read_from_another_edge(body.clone(), face, 0, n);
                let read = window(&body, face).expect("a window");
                assert_eq!(read.region, Region::Whole, "{axis:?}, {period}, from {n}");
                assert_eq!(lap(&body, face, axis), (0.0, period), "from {n}");
            }
        }
    }
}

/// **A face cut on a seam that is a gap at a finer band is read over its part
/// of the domain there**, from whichever half-edge.
///
/// *Breaks if* its loop is left in the lap below the domain, where a lift at
/// the solid's band may put it: the face is then refused, as past the domain.
#[test]
fn a_face_beside_a_seam_open_at_a_finer_band_keeps_its_domain() {
    let eps = Tol::witness().eps();
    let wall = barrel(1.0, 0.25 * eps);
    let body = barrel_solid_closed_in(&wall, ChartAxis::U, (0.0, 0.5), Tol::witness());
    let finer = Band::new(0.01 * eps, 0.1 * eps).expect("a band");
    for face in walls(&body) {
        for n in 0..4 {
            let body = read_from_another_edge(body.clone(), face, 0, n);
            let read = super::window_once(&body, face, Which::First, finer);
            let read = read.unwrap_or_else(|e| panic!("from {n}: {e:?}"));
            assert_eq!((read.u, read.v), ((0.0, 1.0), (0.0, 1.0)), "from {n}");
        }
    }
}

/// **A clearance reads every face over its chart's knot domain**, whatever the
/// embedding question makes of it: a wall with no edge along its seam, and a
/// face across the seam of a net that does not repeat, which that question
/// refuses.
#[test]
fn a_clearance_reads_a_closed_wall_over_its_domain() {
    let tol = Tol::witness();
    let seamless = barrel_solid_wrapped_once(&barrel(1.0, 0.0), ChartAxis::U, 0.0, true, tol);
    let (wall, cuts) = (barrel_weighted(1.1, 0.8), (0.275, 0.55));
    let uneven = barrel_solid_split_on_the_seam(&wall, ChartAxis::U, cuts, tol);
    for (body, period) in [(&seamless, 1.0), (&uneven, 1.1)] {
        let face = *walls(body).last().expect("a wall");
        assert!(window(body, face).is_err());
        let read = super::window_of(body, face, Which::First, None).expect("a window");
        assert_eq!((read.u, read.v), ((0.0, period), (0.0, 1.0)));
    }
}

/// **At the interval scalar a face across the seam has the window that its `f64`
/// build has**, and so does one clear of it.
#[test]
fn a_boxed_body_has_the_windows_of_its_build() {
    let (wall, tol) = (barrel(1.0, 0.0), Tol::witness());
    let build = barrel_solid_closed_in(&wall, ChartAxis::U, (0.3, 0.7), tol);
    let boxed: Body<Interval> = barrel_solid_at(&wall, ChartAxis::U, (0.3, 0.7), tol);
    let on_a_net = |k: &FaceKey| {
        let surface = boxed.proven_face(*k).surface();
        surface.is_ok_and(|s| s.spline_chart().is_some())
    };
    let boxed_walls = boxed.faces().map(|(k, _)| k).filter(on_a_net);
    for (own, face) in walls(&build).into_iter().zip(boxed_walls) {
        let own = window(&build, own).expect("the build's window");
        let read = super::window_once(&boxed, face, Which::First, band()).expect("a window");
        assert_eq!(read.region, own.region);
        assert!(near(read.u, own.u), "{:?} for {:?}", read.u, own.u);
        assert_eq!((read.v, own.v), ((0.0, 1.0), (0.0, 1.0)));
    }
}
