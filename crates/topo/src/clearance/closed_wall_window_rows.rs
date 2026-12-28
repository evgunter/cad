//! **What a face on a closed spline wall is read over** (`window_of`): the
//! window alone, off bodies whose question the whole-solid rows ask
//! (`tests/a_face_across_its_walls_seam_is_embedded.rs`).

use super::{EngineRefusal, Side, Which, Window, WindowRect, witness_band};
use crate::test_support::{
    barrel, barrel_solid_closed_in, barrel_solid_with_a_pocket, barrel_solid_wrapped_once,
    barrel_weighted, read_from_another_edge,
};
use crate::{Body, FaceKey};
use geom::NurbsCurve2;
use geom_brep::ChartAxis;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point2, RigidMotion, Tol, Vec3};

const AXES: [ChartAxis; 2] = [ChartAxis::U, ChartAxis::V];

/// `body`'s wall faces.
fn walls(body: &Body<f64>) -> Vec<FaceKey> {
    let on_a_net = |k: &FaceKey| {
        let surface = body.proven_face(*k).surface();
        surface.is_ok_and(|s| s.spline_chart().is_some())
    };
    body.faces().map(|(k, _)| k).filter(on_a_net).collect()
}

fn window<'b>(
    body: &'b Body<f64>,
    face: FaceKey,
    at: Option<&RigidMotion<f64>>,
) -> Result<Window<'b, f64>, EngineRefusal> {
    super::window_of(body, face, Which::First, at, witness_band())
}

/// `face`'s range in its wall's closed channel `axis`.
fn lap(body: &Body<f64>, face: FaceKey, axis: ChartAxis) -> (f64, f64) {
    let side = Side {
        body,
        faces: vec![face],
    };
    let windows = side.windows(Which::First, witness_band());
    let rects: Vec<WindowRect> = windows.expect("a window").rects();
    let [(_, u, v)] = rects[..] else {
        panic!("one face, one window");
    };
    let [along, across] = match axis {
        ChartAxis::U => [u, v],
        ChartAxis::V => [v, u],
    };
    assert_eq!(across, (0.0, 1.0), "the open channel is read whole");
    along
}

fn refusal(body: &Body<f64>, face: FaceKey) -> &'static str {
    match window(body, face, None) {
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
        from_every_half_edge(axis, (0.3, 0.7), [(0.0, 1.0), (0.5, 1.5)]);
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
            let reach = window(&body, face, None)
                .expect("a window")
                .boundary
                .reach();
            let reach = reach.expect("images").within[usize::from(axis == ChartAxis::V)];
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
    let body = barrel_solid_wrapped_once(&barrel(1.0, 0.0), axis, 0.3, true, Tol::witness());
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
    let body = barrel_solid_closed_in(&wall, ChartAxis::U, (0.3, 0.95), Tol::witness());
    let finer = geom_core::Band::new(0.01 * eps, 0.1 * eps).expect("a band");
    let read = |face| super::window_of(&body, face, Which::First, None, finer);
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

/// **A face across the seam read through a motion has the moved wall**, over
/// the window it has at home, on a net whose knots round among them.
///
/// *Breaks if* the net past the seam is the stored wall's, or the moved
/// chart's own, which ends at it.
#[test]
fn a_face_across_the_seam_is_read_through_a_motion() {
    let by = Vec3::new(0.3, -0.7, 5.0);
    let motion = RigidMotion::translation(by).expect("a motion");
    for axis in AXES {
        for period in [1.0, 1.1] {
            let cuts = (0.3 * period, 0.7 * period);
            let wall = barrel(period, 0.0);
            let body = barrel_solid_closed_in(&wall, axis, cuts, Tol::witness());
            let face = walls(&body)[1];
            let home = window(&body, face, None).expect("at home");
            let moved = window(&body, face, Some(&motion)).expect("moved");
            assert_eq!((home.u, home.v), (moved.u, moved.v));
            let stored = body.proven_face(face).surface().expect("a wall");
            for k in 0..=40 {
                let at = |(lo, hi): (f64, f64), k: i32| lo + (hi - lo) * f64::from(k) / 40.0;
                let uv = (at(home.u, k), at(home.v, (7 * k) % 41));
                let want = geom_brep::eval_at_in_cover(stored, uv, witness_band()) + by;
                let got = moved.surface.eval_at(uv.0, uv.1);
                for (got, want) in [(got.x, want.x), (got.y, want.y), (got.z, want.z)] {
                    let (lo, hi) = (certified_lo(got), certified_hi(got));
                    assert!(lo - 1e-13 <= want && want <= hi + 1e-13, "{uv:?}");
                    assert!(hi - lo < 1e-11, "{uv:?}: {got:?}");
                }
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
    use crate::injective::{Boundary, ChartCurve, Rim, Use};
    let point = |x: f64| Interval::from_bounds(x, x);
    let at = |(u, v)| Point2::new(point(u), point(v));
    let control = [(0.4, 0.2), (-0.1, 0.5), (0.4, 0.8)];
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("knots");
    let net = control.map(|(u, v)| Point2::new(u, v)).to_vec();
    let bulge = NurbsCurve2::new(knots, net, vec![1.0; 3]).expect("a parabola");
    let row = geom_brep::Pcurve::General(std::sync::Arc::new(bulge.fixture_at(point)));
    let mut rim = Rim::bare();
    rim.uses.push(Use {
        plus: true,
        image: Some([at(control[0]), at(control[2])]),
        iso: None,
        curve: ChartCurve::of(row, (0.0, 1.0), false),
    });
    let boundary = Boundary {
        edges: vec![rim],
        ..Boundary::default()
    };
    let reach = boundary.reach().expect("the image certifies");
    let ([(lo, hi), across], seen) = (reach.within, reach.seen[0]);
    assert!(
        0.12 < lo && lo <= 0.15 && near((hi, 0.0), (0.4, 0.0)),
        "{lo}, {hi}"
    );
    assert!(near(across, (0.2, 0.8)), "{across:?}");
    assert!(0.15 - 1e-12 < seen.0 && seen.0 < 0.16, "{seen:?}");
}
