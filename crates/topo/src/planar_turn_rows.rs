//! **Tier 3 reads which way each loop of a planar face turns** (check 6's
//! planar arm): what each answer of [`Body::planar_loop_winding`] refuses
//! as, and the loops that pass to another check. The reader's own rows are
//! `loop_winding`'s.
//!
//! Lengths are multiples of the run's ε, so each row says the same thing
//! at every ε the suite is run at.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_core::lift::Embed;
use geom_core::{Dual64, Interval, Point3, Tol, Vec3};

use crate::euler::FaceSurface;
use crate::loop_crossing_rows::outlined_at;
use crate::props::AtRestPolicy;
use crate::rest_facts::{Coincidences, SelfTouch};
use crate::{
    Body, CensusContact, EdgeKey, FaceKey, LoopTurnEdge, LoopTurnWhy, ValidationError, VertexKey,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The plane `z = 0`, its axis along `+z`.
fn flat<T: AtRestPolicy>() -> Surface<T> {
    let f = T::from_f64;
    let unit = |x, y, z| Vec3::new(f(x), f(y), f(z));
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(f(0.0), f(0.0), f(0.0)),
            unit(0.0, 0.0, 1.0),
            unit(1.0, 0.0, 0.0),
        ),
    }
}

/// The two faces around `outline`, which runs counter-clockwise seen from
/// `+z`: the one whose loop runs so, out along `+z`, and the other, out
/// along `−z`, or along `+z` as well where it is `turned` over.
struct Sheet<T: geom_core::Real> {
    body: Body<T>,
    /// The first of the two faces, then the other.
    faces: [FaceKey; 2],
    corners: Vec<VertexKey>,
    /// Edge `i` runs from corner `i` to the next.
    edges: Vec<EdgeKey>,
}

fn sheet<T: AtRestPolicy>(outline: &[(f64, f64)], turned: bool) -> Sheet<T> {
    let (mut body, corners, edges) = outlined_at::<T>(outline);
    let half = |he| body.face_of_half_edge(he).unwrap();
    let last = body.get_edge(*edges.last().unwrap()).unwrap();
    // The closing edge starts at the last corner, so its plus half runs as
    // the outline does.
    assert_eq!(
        body.get_half_edge(last.he_plus).unwrap().start,
        *corners.last().unwrap()
    );
    let faces = [half(last.he_plus), half(last.he_minus)];
    let over = if turned {
        FaceSense::ALONG
    } else {
        FaceSense::AGAINST
    };
    for (face, sense) in faces.into_iter().zip([FaceSense::ALONG, over]) {
        let surface = flat();
        body.set_face_surface(face, FaceSurface::New { surface, sense })
            .unwrap();
    }
    Sheet {
        body,
        faces,
        corners,
        edges,
    }
}

/// Every finding of tier 3 on `body`, its volume not asked, and the touches
/// it hands on.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn tier_3<T: geom_core::Bounds + AtRestPolicy>(
    body: &Body<T>,
) -> (Vec<ValidationError>, Vec<CensusContact>) {
    let mut handed = Coincidences::default();
    let (errors, _) = crate::validate::tier3_local_checks_marked(
        body,
        &mut slotmap::SecondaryMap::new(),
        &mut crate::Tier3Facts::default(),
        &mut handed,
        tol(),
        crate::validate::PlusVCheck::NotMade,
        <T as AtRestPolicy>::offset_fit_lane(),
    );
    let touches = handed.into_touches().into_iter();
    (errors, touches.map(|t: SelfTouch| t.contact).collect())
}

/// Check 6's planar findings among `errors`.
fn of_the_turn(errors: Vec<ValidationError>) -> Vec<ValidationError> {
    let turn = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::LoopRoleInverted { .. }
                | ValidationError::LoopTurnUndecided { .. }
                | ValidationError::LoopTurnUncertified { .. }
                | ValidationError::LoopEnclosesNothing { .. }
        )
    };
    errors.into_iter().filter(turn).collect()
}

/// A triangle `high` ε high on a base of 2 m.
fn thin(high: f64) -> [(f64, f64); 3] {
    [(0.0, 0.0), (2.0, 0.0), (1.0, high * tol().eps())]
}

/// Runs a row's generic body at `f64`, `Interval` and a dual.
macro_rules! at_each_scalar {
    ($($name:ident => $f64:ident, $interval:ident, $dual:ident;)*) => {$(
        #[test]
        fn $f64() {
            $name::<f64>();
        }
        #[test]
        fn $interval() {
            $name::<Interval>();
        }
        #[test]
        fn $dual() {
            $name::<Dual64>();
        }
    )*};
}

at_each_scalar! {
    a_face_thinner_than_a_movement_refuses => thin_refuses_f64, thin_refuses_interval, thin_refuses_dual;
    a_face_wider_than_a_movement_is_read => wide_reads_f64, wide_reads_interval, wide_reads_dual;
    a_figure_of_eight_crosses_itself => eight_f64, eight_interval, eight_dual;
    a_touch_is_the_gates => touch_f64, touch_interval, touch_dual;
    a_slit_is_the_gates => slit_f64, slit_interval, slit_dual;
    an_enclosed_edge_is_read => enclosed_f64, enclosed_interval, enclosed_dual;
    a_loop_that_encloses_nothing_refuses => nothing_f64, nothing_interval, nothing_dual;
}

/// **A face 1.5 ε wide refuses, naming the two edges that come together**,
/// whichever way its sense says: a movement of its corners by less than ε
/// turns it over. Red where an unread turn passes.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn a_face_thinner_than_a_movement_refuses<T: geom_core::Bounds + AtRestPolicy>() {
    for turned in [false, true] {
        let Sheet {
            body, faces, edges, ..
        } = sheet::<T>(&thin(1.5), turned);
        let found = of_the_turn(tier_3(&body).0);
        let refused: Vec<_> = found
            .iter()
            .map(|e| match e {
                ValidationError::LoopTurnUndecided { face, unread, .. } => {
                    let LoopTurnWhy::Together([LoopTurnEdge::Edge(a), LoopTurnEdge::Edge(b)]) =
                        unread.why
                    else {
                        panic!("it names no two edges: {e:?}");
                    };
                    assert!(a != b && edges.contains(&a) && edges.contains(&b), "{e:?}");
                    *face
                }
                _ => panic!("turned {turned}: {e:?}"),
            })
            .collect();
        assert_eq!(refused.len(), 2, "turned {turned}: {found:?}");
        assert!(faces.iter().all(|f| refused.contains(f)), "{found:?}");
    }
}

/// **A face 2.5 ε wide is read**: it passes, and turned over it is
/// inverted. Red where a sound thin face is refused, and where one that is
/// inside-out passes.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn a_face_wider_than_a_movement_is_read<T: geom_core::Bounds + AtRestPolicy>() {
    let sound = sheet::<T>(&thin(2.5), false).body;
    assert_eq!(of_the_turn(tier_3(&sound).0), []);
    let Sheet { body, faces, .. } = sheet::<T>(&thin(2.5), true);
    let found = of_the_turn(tier_3(&body).0);
    assert!(
        matches!(found[..], [ValidationError::LoopRoleInverted { face, .. }] if face == faces[1]),
        "{found:?}"
    );
}

/// **A figure of eight refuses as crossing itself**, on both its faces. Red
/// where the finding loses its reason.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn a_figure_of_eight_crosses_itself<T: geom_core::Bounds + AtRestPolicy>() {
    let eight = [(-1.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0)];
    let found = of_the_turn(tier_3(&sheet::<T>(&eight, false).body).0);
    let crosses = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::LoopTurnUndecided { unread, .. } if unread.why == LoopTurnWhy::Crosses
        )
    };
    assert!(found.len() == 2 && found.iter().all(crosses), "{found:?}");
}

/// **A loop that touches itself and is deep elsewhere is read**, and its
/// touch goes to the gate: a slab with an arm whose tip stands on the
/// slab's top. Red where a loop that touches itself is unread.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn a_touch_is_the_gates<T: geom_core::Bounds + AtRestPolicy>() {
    let arm = [
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 6.0),
        (2.0, 6.0),
        (3.0, 2.0),
        (4.0, 5.0),
        (7.0, 5.0),
        (7.0, 2.0),
        (0.0, 2.0),
    ];
    let Sheet {
        body,
        corners,
        edges,
        ..
    } = sheet::<T>(&arm, false);
    let (errors, touches) = tier_3(&body);
    assert_eq!(of_the_turn(errors), []);
    let (vertex, edge) = (corners[4], edges[7]);
    assert!(
        touches.contains(&CensusContact::VertexOnEdge { vertex, edge }),
        "{touches:?}"
    );
}

/// **A slit is the gate's**: a loop that runs back along itself on other
/// edges in the same place, in two edges and in four, has no turn, and
/// tier 3 hands every one of its runs on instead; a loop that is thin with
/// a slit for a tail is not one, and refuses. Red where a slit refuses
/// here, where it passes with nothing handed on, and where one touch takes
/// the whole loop for a slit.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn a_slit_is_the_gates<T: geom_core::Bounds + AtRestPolicy>() {
    let bent = [(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (2.0, 0.0)];
    for (outline, runs) in [(&bent[..2], vec![[0, 1]]), (&bent, vec![[0, 3], [1, 2]])] {
        let Sheet { body, edges, .. } = sheet::<T>(outline, false);
        let (errors, touches) = tier_3(&body);
        assert_eq!(of_the_turn(errors), [], "{} edges", outline.len());
        for run in runs {
            let [a, b] = run.map(|i: usize| edges[i]);
            let (a, b) = (a.min(b), a.max(b));
            assert!(
                touches.contains(&CensusContact::EdgeEdgeOverlap { a, b }),
                "{run:?}: {touches:?}"
            );
        }
    }
    let [a, b, apex] = thin(1.5);
    let tailed = sheet::<T>(&[a, b, (3.0, 0.0), b, apex], false).body;
    let found = of_the_turn(tier_3(&tailed).0);
    let undecided = |e: &ValidationError| matches!(e, ValidationError::LoopTurnUndecided { .. });
    assert!(found.len() == 2 && found.iter().all(undecided), "{found:?}");
}

/// **A loop on an edge read by its enclosure alone is read at every
/// scalar**, at a dual on the values it holds: a quarter disc on a rational
/// arc passes, and turned over is inverted. Red where a dual has no turn
/// for it.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn an_enclosed_edge_is_read<T: geom_core::Bounds + AtRestPolicy>() {
    let quarter = |turned| {
        let Sheet {
            mut body,
            faces,
            edges,
            ..
        } = sheet::<T>(&[(2.0, 0.0), (0.0, 2.0), (0.0, 0.0)], turned);
        let chart = body.get_face(faces[0]).unwrap().surface;
        let arc: Curve3<T> = crate::loop_winding::quarter_arc(2.0).fixture_at(Embed);
        body.set_edge_curve(
            edges[0],
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(chart),
                carrier: arc,
                param_start: T::from_f64(0.0),
                param_end: T::from_f64(1.0),
            },
            tol(),
        )
        .unwrap();
        (of_the_turn(tier_3(&body).0), faces[1])
    };
    assert_eq!(quarter(false).0, []);
    let (found, over) = quarter(true);
    assert!(
        matches!(found[..], [ValidationError::LoopRoleInverted { face, .. }] if face == over),
        "{found:?}"
    );
}

/// **A loop that runs every edge both ways refuses**: a face bounded by one
/// strut, out and back. Red where it passes.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64, Interval and a dual, calling the arm at its own bound
fn a_loop_that_encloses_nothing_refuses<T: geom_core::Bounds + AtRestPolicy>() {
    let f = T::from_f64;
    let mut body = Body::<T>::new();
    let at = |x| Point3::new(f(x), f(0.0), f(0.0));
    let seed = body.mvfs(at(0.0), FaceSense::ALONG).unwrap();
    let (surface, sense) = (flat(), FaceSense::ALONG);
    body.set_face_surface(seed.face, FaceSurface::New { surface, sense })
        .unwrap();
    // One point: tier 2's.
    assert_eq!(of_the_turn(tier_3(&body).0), []);
    let r#loop = seed.r#loop;
    body.mev_line(crate::euler::MevSite::Lone { r#loop }, at(1.0), tol())
        .unwrap();
    let found = of_the_turn(tier_3(&body).0);
    let face = seed.face;
    assert_eq!(
        found,
        [ValidationError::LoopEnclosesNothing { face, r#loop }]
    );
}

/// **An edge whose area has no certified enclosure is said to be so**: the
/// spiric arc of a cap, stored with its span descending. Red where the arm
/// passes the answer.
#[test]
fn an_edge_with_no_enclosure_is_not_yet_read() {
    let (mut body, arc) =
        crate::test_support_fixtures::spiric_cap(2.0, 0.5, 0.3, (0.2, 0.9), tol());
    // Both its faces are out along `+x`, so one of them is turned over.
    let read = of_the_turn(tier_3(&body).0);
    assert!(
        matches!(read[..], [ValidationError::LoopRoleInverted { .. }]),
        "{read:?}"
    );
    let key = body.get_edge(arc).unwrap().curve;
    let stored = body.get_curve_geom(key).unwrap().certified().unwrap();
    let (carrier, (t0, t1)) = (stored.carrier(), stored.params());
    let (start, end) = (carrier.eval(t1), carrier.eval(t0));
    let spec = geom_brep::EdgeCurveSpec {
        param_start: t1,
        param_end: t0,
        ..stored.restated_spec()
    };
    let planted = geom_brep::EdgeCurve::certify(
        spec,
        start,
        end,
        |k| {
            body.get_surface(k)
                .cloned()
                .map_err(|_| crate::SurfaceMiss::Stale)
        },
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        geom_core::Band::linear(tol()).unwrap(),
        geom_brep::NurbsLane::certified(),
    )
    .unwrap();
    *body.curves.get_mut(key).unwrap() = crate::null::CurveGeom::Certified(planted);
    let found = of_the_turn(tier_3(&body).0);
    let uncertified =
        |e: &ValidationError| matches!(e, ValidationError::LoopTurnUncertified { .. });
    assert!(
        found.len() == 2 && found.iter().all(uncertified),
        "{found:?}"
    );
}
