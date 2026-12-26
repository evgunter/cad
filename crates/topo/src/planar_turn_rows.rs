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

/// A scalar that the rows run at.
trait Scalar: AtRestPolicy {
    /// Every finding of tier 3 on `body`, its volume not asked, and the
    /// touches it hands on.
    fn tier_3(body: &Body<Self>) -> (Vec<ValidationError>, Vec<CensusContact>);
}

macro_rules! scalars {
    ($($scalar:ty),*) => {$(
        impl Scalar for $scalar {
            fn tier_3(body: &Body<Self>) -> (Vec<ValidationError>, Vec<CensusContact>) {
                let mut handed = Coincidences::default();
                let (errors, _) = crate::validate::tier3_local_checks_marked(
                    body,
                    &mut slotmap::SecondaryMap::new(),
                    &mut crate::Tier3Facts::default(),
                    &mut handed,
                    tol(),
                    crate::validate::PlusVCheck::NotMade,
                    <Self as AtRestPolicy>::offset_fit_lane(),
                );
                let touches = handed.into_touches().into_iter();
                (errors, touches.map(|t: SelfTouch| t.contact).collect())
            }
        }
    )*};
}

scalars!(f64, Interval, Dual64);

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
    a_slit_on_an_arc_is_the_gates => arc_slit_f64, arc_slit_interval, arc_slit_dual;
    a_loop_along_itself_in_part_is_no_slit => part_f64, part_interval, part_dual;
    an_enclosed_edge_is_read => enclosed_f64, enclosed_interval, enclosed_dual;
    a_slit_may_run_along_several_edges => several_f64, several_interval, several_dual;
    a_slit_parts_from_itself_by_less_than_a_movement => parts_f64, parts_interval, parts_dual;
    a_slit_on_an_ellipse_is_the_gates => ellipse_slit_f64, ellipse_slit_interval, ellipse_slit_dual;
    a_slit_on_a_spline_is_refused_at_its_tips_too => spline_slit_f64, spline_slit_interval, spline_slit_dual;
    a_slit_with_a_strut_is_the_gates => strut_f64, strut_interval, strut_dual;
    two_edges_that_run_one_way_are_no_slit => one_way_f64, one_way_interval, one_way_dual;
    a_run_covers_an_edge_in_every_place => covers_f64, covers_interval, covers_dual;
    a_loop_that_encloses_nothing_refuses => nothing_f64, nothing_interval, nothing_dual;
}

/// **A face 1.5 ε wide refuses, naming the two edges that come together**,
/// whichever way its sense says: a movement of its corners by less than ε
/// turns it over. Red where an unread turn passes.
fn a_face_thinner_than_a_movement_refuses<T: Scalar>() {
    for turned in [false, true] {
        let Sheet {
            body, faces, edges, ..
        } = sheet::<T>(&thin(1.5), turned);
        let found = of_the_turn(T::tier_3(&body).0);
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
fn a_face_wider_than_a_movement_is_read<T: Scalar>() {
    let sound = sheet::<T>(&thin(2.5), false).body;
    assert_eq!(of_the_turn(T::tier_3(&sound).0), []);
    let Sheet { body, faces, .. } = sheet::<T>(&thin(2.5), true);
    let found = of_the_turn(T::tier_3(&body).0);
    assert!(
        matches!(found[..], [ValidationError::LoopRoleInverted { face, .. }] if face == faces[1]),
        "{found:?}"
    );
}

/// **A figure of eight refuses as crossing itself**, on both its faces. Red
/// where the finding loses its reason.
fn a_figure_of_eight_crosses_itself<T: Scalar>() {
    let eight = [(-1.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0)];
    let found = of_the_turn(T::tier_3(&sheet::<T>(&eight, false).body).0);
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
/// middle of the slab's top. Red where two edges in one place are enough
/// to refuse.
fn a_touch_is_the_gates<T: Scalar>() {
    let arm = [
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 6.0),
        (2.0, 6.0),
        (3.5, 2.0),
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
    let (errors, touches) = T::tier_3(&body);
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
fn a_slit_is_the_gates<T: Scalar>() {
    let bent = [(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (2.0, 0.0)];
    for (outline, runs) in [(&bent[..2], vec![[0, 1]]), (&bent, vec![[0, 3], [1, 2]])] {
        let Sheet { body, edges, .. } = sheet::<T>(outline, false);
        let (errors, touches) = T::tier_3(&body);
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
    let found = of_the_turn(T::tier_3(&tailed).0);
    let undecided = |e: &ValidationError| matches!(e, ValidationError::LoopTurnUndecided { .. });
    assert!(found.len() == 2 && found.iter().all(undecided), "{found:?}");
}

/// **A slit on an arc is the gate's as a straight one is**: two edges on
/// one quarter circle, out and back, on one edge and on two on the way
/// back. Red where a curved run is not handed on, and where its whole
/// length is not read as run along.
fn a_slit_on_an_arc_is_the_gates<T: Scalar>() {
    use core::f64::consts::FRAC_PI_4;
    let at = |k: u32| {
        let (y, x) = (f64::from(k) * FRAC_PI_4).sin_cos();
        (2.0 * x, 2.0 * y)
    };
    for stops in [&[0, 2][..], &[0, 2, 1]] {
        let outline: Vec<_> = stops.iter().map(|&k| at(k)).collect();
        let Sheet {
            mut body,
            faces,
            edges,
            ..
        } = sheet::<T>(&outline, false);
        let chart = body.get_face(faces[0]).unwrap().surface;
        for (i, &edge) in edges.iter().enumerate() {
            // Each edge's carrier climbs, so one that runs back turns
            // about the other way.
            let (from, to) = (stops[i], stops[(i + 1) % stops.len()]);
            let up = if from < to { 1.0 } else { -1.0 };
            let f = T::from_f64;
            let unit = |x, y, z| Vec3::new(f(x), f(y), f(z));
            let angle = |k: u32| f(up * f64::from(k) * FRAC_PI_4);
            let arc = Curve3::circle(
                Point3::new(f(0.0), f(0.0), f(0.0)),
                unit(0.0, 0.0, up),
                geom_core::Size::fixture(f(2.0)),
                unit(1.0, 0.0, 0.0),
            );
            body.set_edge_curve(
                edge,
                geom_brep::EdgeCurveSpec {
                    description: geom_brep::EdgeDescriptionSpec::chart(chart),
                    carrier: geom_brep::StatedCurve::new(arc),
                    param_start: angle(from),
                    param_end: angle(to),
                },
                tol(),
            )
            .unwrap();
        }
        let (errors, touches) = T::tier_3(&body);
        assert_eq!(of_the_turn(errors), [], "{stops:?}");
        for &back in &edges[1..] {
            let (a, b) = (edges[0].min(back), edges[0].max(back));
            assert!(
                touches.contains(&CensusContact::EdgeEdgeOverlap { a, b }),
                "{stops:?}: {touches:?}"
            );
        }
    }
}

/// **A loop whose every edge overlaps another of its own along a part is no
/// slit**, and refuses: a wedge 1.9 ε thick at one end, which is folded in
/// there from two edges 60 ε long, each within ε of a long side. Nor is a
/// loop whose edges overlap edges of other loops. Red where a touch along
/// any length exempts an edge, and where whose edge it touches is not
/// asked.
fn a_loop_along_itself_in_part_is_no_slit<T: Scalar>() {
    let eps = tol().eps();
    let wedge = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0 - 60.0 * eps, 0.95 * eps),
        (2.0, 1.9 * eps),
    ];
    let Sheet { body, edges, .. } = sheet::<T>(&wedge, false);
    let (errors, touches) = T::tier_3(&body);
    for run in [[0, 1], [2, 3]] {
        let [a, b] = run.map(|i: usize| edges[i]);
        let (a, b) = (a.min(b), a.max(b));
        assert!(
            touches.contains(&CensusContact::EdgeEdgeOverlap { a, b }),
            "{run:?}: {touches:?}"
        );
    }
    let found = of_the_turn(errors);
    let undecided = |e: &ValidationError| matches!(e, ValidationError::LoopTurnUndecided { .. });
    assert!(found.len() == 2 && found.iter().all(undecided), "{found:?}");

    let Sheet {
        body, faces, edges, ..
    } = sheet::<T>(&[(0.0, 0.0), (2.0, 0.0)], false);
    let elsewhere = EdgeKey::default();
    assert!(!edges.contains(&elsewhere));
    let mut handed = Coincidences::default();
    for &edge in &edges {
        let (a, b) = (edge.min(elsewhere), edge.max(elsewhere));
        handed.hand_on(SelfTouch {
            contact: CensusContact::EdgeEdgeOverlap { a, b },
            witness: String::new(),
        });
    }
    let r#loop = body.get_face(faces[0]).unwrap().outer;
    let band = geom_core::Band::linear(tol()).unwrap();
    assert!(!crate::validate::is_slit(&body, r#loop, &handed, band));
}

/// **A loop on an edge read by its enclosure alone is read at every
/// scalar**, at a dual on the values it holds. A quarter disc on a rational
/// arc passes, and turned over is inverted. A corner that the same arc
/// hollows, run clockwise, is inverted on both its faces: its chords turn
/// one way and the arc's bulge the other. Red where a dual has no turn for
/// such a loop, and where it reads the bulge without the chords.
fn an_enclosed_edge_is_read<T: Scalar>() {
    let on_the_arc = |apex, turned| {
        let Sheet {
            mut body,
            faces,
            edges,
            ..
        } = sheet::<T>(&[(2.0, 0.0), (0.0, 2.0), apex], turned);
        let chart = body.get_face(faces[0]).unwrap().surface;
        let arc: Curve3<T> = crate::loop_winding::quarter_arc(2.0).fixture_at(Embed);
        body.set_edge_curve(
            edges[0],
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(chart),
                carrier: geom_brep::StatedCurve::new(arc),
                param_start: T::from_f64(0.0),
                param_end: T::from_f64(1.0),
            },
            tol(),
        )
        .unwrap();
        let found = of_the_turn(T::tier_3(&body).0);
        let over = |e: &ValidationError| match e {
            ValidationError::LoopRoleInverted { face, .. } => {
                faces.iter().position(|f| f == face).unwrap()
            }
            _ => panic!("{e:?}"),
        };
        found.iter().map(over).collect::<Vec<_>>()
    };
    let (disc, hollow) = ((0.0, 0.0), (3.0, 3.0));
    assert_eq!(on_the_arc(disc, false), []);
    assert_eq!(on_the_arc(disc, true), [1]);
    let mut both = on_the_arc(hollow, false);
    both.sort_unstable();
    assert_eq!(both, [0, 1]);
}

/// **A loop that runs every edge both ways refuses**: a face bounded by one
/// strut, out and back. Red where it passes.
fn a_loop_that_encloses_nothing_refuses<T: Scalar>() {
    let f = T::from_f64;
    let mut body = Body::<T>::new();
    let at = |x| Point3::new(f(x), f(0.0), f(0.0));
    let seed = body.mvfs(at(0.0), FaceSense::ALONG).unwrap();
    let (surface, sense) = (flat(), FaceSense::ALONG);
    body.set_face_surface(seed.face, FaceSurface::New { surface, sense })
        .unwrap();
    // One point: tier 2's.
    assert_eq!(of_the_turn(T::tier_3(&body).0), []);
    let r#loop = seed.r#loop;
    body.mev_line(crate::euler::MevSite::Lone { r#loop }, at(1.0), tol())
        .unwrap();
    let found = of_the_turn(T::tier_3(&body).0);
    let face = seed.face;
    assert_eq!(
        found,
        [ValidationError::LoopEnclosesNothing { face, r#loop }]
    );
}

/// **An edge whose area has no certified enclosure is said to be so**, and
/// a loop with no curve yet is left to tier 2. Asked of the reader's answer
/// and not of a body: a spiric's descending span has none
/// (`loop_winding::spiric_rows`), and no door mints one. Red where the
/// answer passes.
#[test]
fn an_edge_with_no_enclosure_is_not_yet_read() {
    use crate::loop_winding::{LoopWinding, Unwound};
    use crate::validate::{SaidOfTurn, said_of_turn};
    let Sheet { body, faces, .. } = sheet::<f64>(&thin(2.5), false);
    let (face, r#loop) = (faces[0], body.get_face(faces[0]).unwrap().outer);
    let said = |why| {
        let read = LoopWinding::Unsupported(why);
        let wrong = geom_core::NonzeroSign::Negative;
        said_of_turn(&body, (face, r#loop), read, wrong)
    };
    let refused = ValidationError::LoopTurnUncertified { face, r#loop };
    assert_eq!(said(Unwound::Uncertified), SaidOfTurn::Refused(refused));
    assert_eq!(said(Unwound::Undescribed), SaidOfTurn::Passes);
}

/// Edge `i` of `sheet` set on `carrier` over its span.
fn set_on<T: AtRestPolicy>(
    sheet: &mut Sheet<T>,
    i: usize,
    carrier: &Curve3<f64>,
    span: (f64, f64),
) {
    let chart = sheet.body.get_face(sheet.faces[0]).unwrap().surface;
    let spec = geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::chart(chart),
        carrier: geom_brep::StatedCurve::new(carrier.fixture_at(Embed)),
        param_start: T::from_f64(span.0),
        param_end: T::from_f64(span.1),
    };
    sheet
        .body
        .set_edge_curve(sheet.edges[i], spec, tol())
        .unwrap();
}

/// How many of `sheet`'s two faces refuse as undecided, and how many
/// overlaps are handed on.
fn undecided_and_overlaps<T: Scalar>(sheet: &Sheet<T>) -> (usize, usize) {
    let (errors, touches) = T::tier_3(&sheet.body);
    let found = of_the_turn(errors);
    let undecided = |e: &ValidationError| matches!(e, ValidationError::LoopTurnUndecided { .. });
    assert!(found.iter().all(undecided), "{found:?}");
    let overlap = |t: &&CensusContact| matches!(t, CensusContact::EdgeEdgeOverlap { .. });
    (found.len(), touches.iter().filter(overlap).count())
}

/// **One long edge may run along three short ones**, the middle one meeting
/// neither of its ends. Red where the partners are asked one at a time to
/// cover the whole.
fn a_slit_may_run_along_several_edges<T: Scalar>() {
    let outline = [(0.0, 0.0), (4.0, 0.0), (3.0, 0.0), (1.5, 0.0)];
    let found = undecided_and_overlaps(&sheet::<T>(&outline, false));
    assert_eq!(found, (0, 3));
}

/// **Two runs that part and meet again are a slit while they stand within
/// ε**: each parts from the other twice, by 0.9 ε, and meets it between. At
/// 1.5 ε no stretch between two meetings is covered, and it refuses. Red
/// where the meetings are taken for the whole.
fn a_slit_parts_from_itself_by_less_than_a_movement<T: Scalar>() {
    for (apart, refused) in [(0.9, 0), (1.5, 2)] {
        let y = 0.5 * apart * tol().eps();
        let outline = [
            (0.0, 0.0),
            (1.0, -y),
            (2.0, 0.0),
            (3.0, -y),
            (4.0, 0.0),
            (3.0, y),
            (2.0, 0.0),
            (1.0, y),
        ];
        let (undecided, _) = undecided_and_overlaps(&sheet::<T>(&outline, false));
        assert_eq!(undecided, refused, "{apart} ε apart");
    }
}

/// **A slit on an ellipse is the gate's**, over a quarter of it and over
/// more than half.
fn a_slit_on_an_ellipse_is_the_gates<T: Scalar>() {
    let at = |t: f64| (3.0 * t.cos(), 2.0 * t.sin());
    for stop in [1.4, 4.4] {
        let mut slit = sheet::<T>(&[at(0.2), at(stop)], false);
        for (i, up) in [(0, 1.0), (1, -1.0)] {
            let ellipse = Curve3::ellipse(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, up),
                geom_core::Size::fixture(3.0),
                geom_core::Size::fixture(2.0),
                Vec3::new(1.0, 0.0, 0.0),
            )
            .unwrap();
            let span = if i == 0 { (0.2, stop) } else { (-stop, -0.2) };
            set_on(&mut slit, i, &ellipse, span);
        }
        assert_eq!(undecided_and_overlaps(&slit), (0, 1), "to {stop}");
    }
}

/// **A slit on a spline refuses as undecided, and is refused at its tips
/// beside that**: the two edges leave one vertex along carriers that
/// [`ValidationError::TiedVertexUnread`] does not tell apart. Red where
/// either is lost; the second is what refuses such a face with check 6
/// aside.
fn a_slit_on_a_spline_is_refused_at_its_tips_too<T: Scalar>() {
    use geom_core::spline::{KnotVector, Knots};
    let mut slit = sheet::<T>(&[(0.0, 0.0), (2.0, 0.0)], false);
    for (i, ends) in [(0, [0.0, 2.0]), (1, [2.0, 0.0])] {
        let points = [(ends[0], 0.0), (1.0, 0.8), (ends[1], 0.0)];
        let points = points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let curve = geom::NurbsCurve3::new(Knots::from(knots), points, vec![1.0; 3]).unwrap();
        let curve = Curve3::Nurbs(std::sync::Arc::new(curve));
        set_on(&mut slit, i, &curve, (0.0, 1.0));
    }
    assert_eq!(undecided_and_overlaps(&slit), (2, 0));
    let (errors, _) = T::tier_3(&slit.body);
    let tips = |e: &ValidationError| matches!(e, ValidationError::TiedVertexUnread { .. });
    assert!(errors.iter().any(tips), "{errors:?}");
}

/// **A slit whose edges bend back by less than ε is the gate's**: one edge
/// out, and two back that meet over its middle, on splines of one basis
/// along one line. One of the three runs back over 0.8 ε where the two meet,
/// so its slope there is against its way. Red where the way a run leaves its
/// end is read off the two slopes: the long edge's place there is carried by
/// neither of the two, and the slit's turn is refused as undecided.
///
/// At `Interval` a slit on a spline is refused at its tips whether it is bent
/// back or not ([`a_slit_on_a_spline_is_refused_at_its_tips_too`]).
fn a_slit_on_a_spline_bent_back_is_the_gates<T: Scalar>() {
    use geom_core::spline::KnotVector;
    let h = 0.4 * tol().eps();
    let on = |bent: bool| {
        let g = if bent { -h } else { h };
        let x = [0.0, 0.25, 0.5 - g, 0.5, 0.5 + g, 0.75, 1.0];
        let y = [0.0, 0.0, 0.0, h, 0.0, 0.0, 0.0];
        let points = std::iter::zip(x, y).map(|(x, y)| Point3::new(x, y, 0.0));
        let inner = [-1.5, -0.5, 0.5, 1.5].map(|k| 0.5 + k * h);
        let knots = [&[0.0; 3][..], &inner, &[1.0; 3]].concat();
        let knots = KnotVector::clamped(knots, 2).unwrap();
        let curve = geom::NurbsCurve3::new(knots, points.collect(), vec![1.0; 7]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(curve))
    };
    for bent in [[false; 3], [false, true, false], [true, false, true]] {
        let mut slit = there_and_back_by_two();
        let spans = [(0.0, 0.5), (0.5, 1.0), (0.0, 1.0)];
        for (i, (bent, span)) in std::iter::zip(bent, spans).enumerate() {
            set_on(&mut slit, i, &on(bent), span);
        }
        let (errors, touches) = T::tier_3(&slit.body);
        assert_eq!(of_the_turn(errors), [], "{bent:?}");
        assert_eq!(touches.len(), 2, "{bent:?}: {touches:?}");
    }
}

#[test]
fn bent_slit_f64() {
    a_slit_on_a_spline_bent_back_is_the_gates::<f64>();
}

#[test]
fn bent_slit_dual() {
    a_slit_on_a_spline_bent_back_is_the_gates::<Dual64>();
}

/// A flat sheet of two faces and no width between three edges along `x`:
/// one from end to end and its two halves.
fn there_and_back_by_two<T: Scalar>() -> Sheet<T> {
    use crate::euler::{MefSite, MevSite};
    let f = T::from_f64;
    let at = |x: f64| Point3::new(f(x), f(0.0), f(0.0));
    let mut body = Body::<T>::new();
    let seed = body.mvfs(at(0.0), FaceSense::ALONG).unwrap();
    let r#loop = seed.r#loop;
    let first = (body.mev_line(MevSite::Lone { r#loop }, at(0.5), tol())).unwrap();
    let (he1, he2) = (first.he_minus, first.he_minus);
    let second = (body.mev_line(MevSite::Fan { he1, he2 }, at(1.0), tol())).unwrap();
    let (he1, he2) = (first.he_plus, second.he_minus);
    let whole = (body.mef_chord(MefSite::Chords { he1, he2 }, tol())).unwrap();
    let faces: Vec<_> = body.faces().map(|(face, _)| face).collect();
    for &face in &faces {
        let (surface, sense) = (flat(), FaceSense::ALONG);
        body.set_face_surface(face, FaceSurface::New { surface, sense })
            .unwrap();
    }
    Sheet {
        body,
        faces: [faces[0], faces[1]],
        corners: vec![seed.vertex, first.vertex, second.vertex],
        edges: vec![first.edge, second.edge, whole.edge],
    }
}

/// The half-edges of `l`, in order.
fn cycle<T: Scalar>(body: &Body<T>, l: crate::LoopKey) -> Vec<crate::HalfEdgeKey> {
    body.area_cycle(l).unwrap().cycle_loop().cycle()
}

/// The half-edge on `face`'s outer loop that starts at `vertex`.
fn leaving<T: Scalar>(body: &Body<T>, face: FaceKey, vertex: VertexKey) -> crate::HalfEdgeKey {
    let outer = body.get_face(face).unwrap().outer;
    let start = |&he: &crate::HalfEdgeKey| body.get_half_edge(he).unwrap().start == vertex;
    cycle(body, outer).into_iter().find(start).unwrap()
}

/// **A slit with a strut on it is still a slit**: the strut, run out and
/// back, bounds nothing. Red where an edge run both ways is asked for an
/// overlap.
fn a_slit_with_a_strut_is_the_gates<T: Scalar>() {
    let Sheet {
        mut body,
        faces,
        corners,
        ..
    } = sheet::<T>(&[(0.0, 0.0), (2.0, 0.0)], false);
    let he = leaving(&body, faces[0], corners[1]);
    let f = T::from_f64;
    let tip = Point3::new(f(2.0), f(-1.0), f(0.0));
    let site = crate::euler::MevSite::Fan { he1: he, he2: he };
    body.mev_line(site, tip, tol()).unwrap();
    assert_eq!(of_the_turn(T::tier_3(&body).0), []);
}

/// **Two edges in one place that run one way are no slit**: a loop round
/// one thin triangle twice, from one corner, each edge handed on as
/// overlapping its own of the other round. The first edges of the two rounds share that corner,
/// where nothing but the slit's own reading asks which way they run. Red
/// where it does not.
fn two_edges_that_run_one_way_are_no_slit<T: Scalar>() {
    let [a, b, apex] = thin(1.5);
    let Sheet {
        mut body,
        faces,
        corners,
        ..
    } = sheet::<T>(&[a, b, apex], false);
    let f = T::from_f64;
    let p = |(x, y): (f64, f64)| Point3::new(f(x), f(y), f(0.0));
    // Round the outside of the first triangle, so that both lie in one loop.
    let he = leaving(&body, faces[1], corners[0]);
    let site = crate::euler::MevSite::Fan { he1: he, he2: he };
    let first = body.mev_line(site, p(b), tol()).unwrap();
    let he = first.he_minus;
    let site = crate::euler::MevSite::Fan { he1: he, he2: he };
    let second = body.mev_line(site, p(apex), tol()).unwrap();
    let site = crate::euler::MefSite::Chords {
        he1: second.he_minus,
        he2: first.he_plus,
    };
    body.mef_chord(site, tol()).unwrap();
    let twice = body
        .loops
        .keys()
        .find(|&l| cycle(&body, l).len() == 6)
        .unwrap();
    let edge = |he| body.get_half_edge(he).unwrap().edge;
    let edges: Vec<_> = (cycle(&body, twice).into_iter()).map(edge).collect();
    let band = geom_core::Band::linear(tol()).unwrap();
    // Each edge lies along the other round's own, and along no other.
    let mut handed = Coincidences::default();
    for (i, &e) in edges.iter().enumerate() {
        let o = edges[(i + 3) % 6];
        assert!(crate::census::runs_along_whole(&body, e, &[o], band));
        let (a, b) = (e.min(o), e.max(o));
        handed.hand_on(SelfTouch {
            contact: CensusContact::EdgeEdgeOverlap { a, b },
            witness: String::new(),
        });
    }
    assert!(!crate::validate::is_slit(&body, twice, &handed, band));
}

/// **An edge is run along where it is in every place**, of a comb whose
/// long edge has three short ones on it, at its ends and its middle, with
/// two gaps between, the long one is not covered, and a short one is by it.
/// Nor is an edge covered beside another whose run stops on it in band, nor
/// one that another leans off, from 0.5 ε to 1.4 ε.
/// Red where a run's stop is not asked for, and where an end left in the
/// band's gap is passed over.
fn a_run_covers_an_edge_in_every_place<T: Scalar>() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let eps = tol().eps();
    let covered = |outline: &[(f64, f64)], edge: usize, others: &[usize]| {
        let Sheet { body, edges, .. } = sheet::<T>(outline, false);
        let others: Vec<_> = others.iter().map(|&i| edges[i]).collect();
        crate::census::runs_along_whole(&body, edges[edge], &others, band)
    };
    let comb = [
        (0.0, 0.0),
        (8.0, 0.0),
        (7.0, 0.0),
        (7.0, 1.0),
        (5.0, 1.0),
        (5.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (1.0, 0.0),
    ];
    assert!(!covered(&comb, 0, &[1, 5, 9]));
    assert!(covered(&comb, 5, &[0]));
    // One gap, between two runs of which each lies on the edge.
    let gap = [
        (0.0, 0.0),
        (8.0, 0.0),
        (6.5, 0.0),
        (6.5, 1.0),
        (5.0, 1.0),
        (5.0, 0.0),
    ];
    assert!(!covered(&gap, 0, &[1, 5]));
    assert!(!covered(&gap, 0, &[5, 1]));
    let folded = [
        (0.0, 0.0),
        (4.0, 0.0),
        (0.0, 0.0),
        (3.0, 5.0 * eps),
        (1.0, 0.0),
    ];
    assert!(covered(&folded, 0, &[1]));
    assert!(!covered(&folded, 0, &[1, 3]));
    let leaning = |from: f64, to: f64| {
        [
            (0.0, 0.0),
            (2.0, 0.0),
            (3.0, 1.0),
            (2.0, to * eps),
            (0.0, from * eps),
            (-1.0, 1.0),
        ]
    };
    assert!(covered(&leaning(0.5, 0.9), 0, &[3]));
    assert!(!covered(&leaning(0.5, 1.4), 0, &[3]));
}

/// Review probe. Each lobe is a closed carrier over `0..end` from the one
/// vertex P at the origin: A runs P..x, C runs P back to y, B is the spur x..y,
/// y < x, so the loop goes once round the lobe. Returns the body, the loop of
/// all lobes, and its edges.
fn lobes(of: &[(Curve3<f64>, f64, f64, f64)]) -> (Body<f64>, crate::LoopKey, Vec<EdgeKey>) {
    use crate::euler::{MefSite, MevSite};
    let origin = of[0].0.eval(0.0);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(origin, FaceSense::ALONG).unwrap();
    let mut at: Option<crate::HalfEdgeKey> = None;
    let mut arms = Vec::new();
    for (c, end, x, y) in of {
        assert!((c.eval(0.0) - origin).norm() < 1e-12 && (c.eval(*end) - origin).norm() < 1e-12);
        let mut arm = |t: f64| {
            let site = match at {
                None => MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Some(he) => MevSite::Fan { he1: he, he2: he },
            };
            let made = body.mev_line(site, c.eval(t), tol()).unwrap();
            at.get_or_insert(made.he_plus);
            made
        };
        arms.push((arm(*x), arm(*y)));
    }
    let mut spurs = Vec::new();
    for (a, c) in &arms {
        let site = MefSite::Chords {
            he1: a.he_minus,
            he2: c.he_minus,
        };
        spurs.push(body.mef_chord(site, tol()).unwrap());
    }
    let faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
    for &face in &faces {
        body.set_face_surface(
            face,
            FaceSurface::New {
                surface: flat(),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    }
    let chart = body.get_face(faces[0]).unwrap().surface;
    let mut edges = Vec::new();
    for (k, (c, end, x, y)) in of.iter().enumerate() {
        let back = c.reversed();
        for (edge, carrier, span) in [
            (arms[k].0.edge, c, (0.0, *x)),
            (spurs[k].edge, &back, (-*x, -*y)),
            (arms[k].1.edge, &back, (-*end, -*y)),
        ] {
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(chart),
                carrier: geom_brep::StatedCurve::new(carrier.clone()),
                param_start: span.0,
                param_end: span.1,
            };
            body.set_edge_curve(edge, spec, tol()).unwrap();
            edges.push(edge);
        }
    }
    let n = 3 * of.len();
    let all = body
        .loops
        .keys()
        .find(|&l| {
            cycle(&body, l).len() == n
                && cycle(&body, l)
                    .iter()
                    .all(|&h| edges.contains(&body.get_half_edge(h).unwrap().edge))
        })
        .unwrap();
    (body, all, edges)
}

fn probe(name: &str, of: &[(Curve3<f64>, f64, f64, f64)]) {
    let (body, all, edges) = lobes(of);
    let band = geom_core::Band::linear(tol()).unwrap();
    let is_slit = |set: &[CensusContact]| {
        let mut handed = Coincidences::default();
        for c in set {
            handed.hand_on(SelfTouch {
                contact: c.clone(),
                witness: String::new(),
            });
        }
        crate::validate::is_slit(&body, all, &handed, band)
    };
    let covered: Vec<_> = edges
        .iter()
        .map(|&e| {
            let others: Vec<_> = edges.iter().copied().filter(|&o| o != e).collect();
            // only those of its own lobe overlap it
            let k = edges.iter().position(|&x| x == e).unwrap() / 3;
            let own: Vec<_> = others
                .into_iter()
                .filter(|o| edges.iter().position(|x| x == o).unwrap() / 3 == k)
                .collect();
            crate::census::runs_along_whole(&body, e, &own, band)
        })
        .collect();
    println!("{name}: covered [A,B,C].. {covered:?} (truth: only B)");
    let normal = Vec3::new(0.0, 0.0, 1.0);
    println!(
        "  turn {}",
        format!("{:?}", body.planar_loop_winding(all, normal, band))
            .chars()
            .take(160)
            .collect::<String>()
    );
    let (errors, touches) = f64::tier_3(&body);
    println!(
        "  touches {touches:?}; is_slit by them {}",
        is_slit(&touches)
    );
    let mut every = Vec::new();
    for k in 0..of.len() {
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            let (a, b) = (edges[3 * k + i], edges[3 * k + j]);
            every.push(CensusContact::EdgeEdgeOverlap {
                a: a.min(b),
                b: a.max(b),
            });
        }
    }
    println!(
        "  is_slit were each true overlap handed on: {}",
        is_slit(&every)
    );
    let face = body.faces().find(|(_, f)| f.outer == all).map(|(k, _)| k);
    println!("  the loop {all:?} on face {face:?}");
    for e in &errors {
        println!(
            "  ERR {}",
            format!("{e:?}").chars().take(200).collect::<String>()
        );
    }
}

#[test]
fn review_probe_bodies() {
    use core::f64::consts::{PI, TAU};
    // Ellipse lobe, from its vertex nearest the origin.
    let ellipse = |side: f64, b: f64, up: f64| {
        Curve3::ellipse(
            Point3::new(side, 0.0, 0.0),
            Vec3::new(0.0, 0.0, up),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(b),
            Vec3::new(-side, 0.0, 0.0),
        )
        .unwrap()
    };
    let drop = |side: f64, up: f64| {
        let points = [(0.0, 0.0), (2.4 * side, -up), (2.4 * side, up), (0.0, 0.0)]
            .map(|(x, y)| Point3::new(x, y, 0.0))
            .to_vec();
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, points, vec![1.0; 4]).unwrap(),
        ))
    };
    let e = |c| (c, TAU, PI + 0.3, PI - 0.3);
    let d = |c| (c, 1.0, 0.55, 0.45);
    probe("one ellipse", &[e(ellipse(1.0, 0.5, 1.0))]);
    probe(
        "eight of ellipses",
        &[e(ellipse(1.0, 0.5, 1.0)), e(ellipse(-1.0, 0.5, -1.0))],
    );
    probe(
        "two ellipses one way",
        &[e(ellipse(1.0, 0.5, 1.0)), e(ellipse(-1.0, 0.5, 1.0))],
    );
    probe("one drop", &[d(drop(1.0, 1.0))]);
    probe("eight of drops", &[d(drop(1.0, 1.0)), d(drop(-1.0, 1.0))]);
    probe(
        "two drops one way",
        &[d(drop(1.0, 1.0)), d(drop(-1.0, -1.0))],
    );
    for k in [20.0, 40.0] {
        probe(
            &format!("ellipse {k} eps half thick"),
            &[e(ellipse(1.0, k * tol().eps(), 1.0))],
        );
    }
    panic!("above");
}

/// A ring of no width once round an ellipse: out by A and G, back by B and H,
/// split at P on both ways, at X on the way out and at Y on the way back.
#[test]
fn review_probe_ring() {
    use core::f64::consts::{PI, TAU};
    for b in [1.0, 0.95, 0.9, 0.8, 0.5] {
        for d in [0.05, 0.1, 0.3] {
            let (x, y) = (PI + d, PI - d);
            // Each edge is held from P where it has an end there.
            let ways = [(0.0, x), (x, TAU), (TAU, y), (y, 0.0)];
            let at = |t: f64| ((t).cos(), b * t.sin());
            let outline: Vec<_> = ways.iter().map(|w| at(w.0)).collect();
            let mut s = sheet::<f64>(&outline, false);
            for (i, (from, to)) in ways.into_iter().enumerate() {
                let up = if to > from { 1.0 } else { -1.0 };
                let e = Curve3::ellipse(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, up),
                    geom_core::Size::fixture(1.0),
                    geom_core::Size::fixture(b),
                    Vec3::new(1.0, 0.0, 0.0),
                )
                .unwrap();
                set_on(&mut s, i, &e, (up * from, up * to));
            }
            for base in [true, false] {
                crate::census::probe_base(base);
                let (errors, touches) = f64::tier_3(&s.body);
                let mut kinds: Vec<_> = errors
                    .iter()
                    .map(|e| {
                        format!("{e:?}")
                            .split([' ', '{'])
                            .next()
                            .unwrap()
                            .to_string()
                    })
                    .collect();
                kinds.sort();
                kinds.dedup();
                println!(
                    "ring b {b} past {d} {}: {} of the turn, {} touches; all: {kinds:?}",
                    if base { "slopes" } else { "places" },
                    of_the_turn(errors).len(),
                    touches.len()
                );
            }
            crate::census::probe_base(false);
        }
    }
    panic!("above");
}
