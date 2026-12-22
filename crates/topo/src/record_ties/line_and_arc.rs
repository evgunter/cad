//! **A line edge crossing a rim circle at a tied point, and the bodies
//! beside it**: probe rows for the two rows
//! `work/embedgate/the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc.md`
//! and
//! `work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`.
//! Each asserts what the gate answers today. Ignored: they take seconds
//! to a minute each. Run them with
//! `cargo test -p topo --lib record_ties::line_and_arc -- --ignored`.

use super::*;
use crate::clearance::{CertificateArm, EngineRefusal, SharedCell};

/// The tied point, on the rim of the drum and of the bore alike.
const AT: [f64; 3] = [0.0, -1.0, 1.0];

/// **A plate, `z ∈ [0, 1]`, with a round bore of radius 1 about `z`**: a
/// rim circle that bends away from its top face's material at every point,
/// where the drum's bends toward it. Built by hand as the drum is: the rim
/// planted in the top, its disc made the wall, and the wall's far end
/// opened into the bottom. Its front side runs from `y = front` at the
/// top to `y = -2.25` at the bottom.
fn bored_plate_to(front: f64, right: f64) -> Body<f64> {
    use crate::euler::{FaceSurface, MefSite, MevSite};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
    use geom_core::Vec3;
    let mut body = crate::test_support_fixtures::mapped_cube::<f64>(
        move |u, v, w| {
            let y0 = front * w - 2.25 * (1.0 - w);
            Point3::new((right + 2.0) * u - 2.0, y0 + (2.0 - y0) * v, w)
        },
        tol(),
    );
    let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let bottom = crate::test_support_fixtures::face_facing(&body, -1.0);
    let plane = |body: &Body<f64>, f| body.get_face(f).expect("a face").surface;
    let (top_plane, bottom_plane) = (plane(&body, top), plane(&body, bottom));
    let outer = body.get_face(top).expect("the top").outer;
    let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).expect("a loop").boundary
    else {
        panic!("the top's outer loop is a cycle");
    };
    let circle = |wall, plane, h: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(wall, plane),
            selector: geom_brep::CurveSelector::Witness(Point3::new(-1.0, 0.0, h)),
        },
        carrier: geom::Curve3::circle(
            Point3::new(0.0, 0.0, h),
            -z,
            geom_core::Size::fixture(1.0),
            x,
        ),
        param_start: 0.0,
        param_end: core::f64::consts::TAU,
    };
    let ring = |body: &mut Body<f64>, at: crate::HalfEdgeKey, h: f64| {
        let strut = body
            .mev_line(
                MevSite::Fan { he1: at, he2: at },
                Point3::new(1.0, 0.0, h),
                tol(),
            )
            .expect("a strut to the rim");
        let kill = body
            .kemr(strut.he_plus, strut.he_minus)
            .expect("the strut dies");
        MefSite::Lone { r#loop: kill.ring }
    };
    let at = ring(&mut body, first, 1.0);
    // Added just before the op that gives it a face.
    let wall = body.add_surface(geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z, x),
        radius: geom::Radius::fixture(1.0, tol()),
    });
    let on = |key, sense| FaceSurface::Shared { key, sense };
    let mouth = body
        .mef(
            at,
            circle(wall, top_plane, 1.0),
            on(wall, FaceSense::AGAINST),
            tol(),
        )
        .expect("the mouth closes");
    let at = ring(&mut body, mouth.he_minus, 0.0);
    let floor = body
        .mef(
            at,
            circle(wall, bottom_plane, 0.0),
            on(bottom_plane, FaceSense::ALONG),
            tol(),
        )
        .expect("the floor closes");
    body.kfmrh(bottom, floor.face).expect("the bore opens");
    crate::pcurves::mint_pcurves(&mut body, tol()).expect("the bore's rows");
    body
}

/// The edges holding `at` strictly inside.
fn through(body: &Body<f64>, at: Point3<f64>) -> Vec<(crate::EdgeKey, f64)> {
    body.edges()
        .filter_map(|(e, _)| {
            let c = body.edge(e)?.certified()?;
            let (t0, t1) = c.params();
            let t = c.carrier().param_near(at, 0.5 * (t0 + t1))?;
            let on = (c.carrier().eval(t) - at).norm() < 1e-9;
            (on && t > t0 + 1e-6 && t < t1 - 1e-6).then_some((e, t))
        })
        .collect()
}

/// What the question answers of `body` with `part` grafted on, the one
/// meeting of two edges at [`AT`] tied; and tier 3′'s own reading of the
/// solid's sides there.
fn asked(mut body: Body<f64>, part: Part) -> (Embedding, Vec<crate::ValidationError>) {
    graft_parts(&mut body, &[part]);
    let at = Point3::from_array(AT);
    let met = through(&body, at);
    let &[(a, ta), (b, tb)] = met.as_slice() else {
        panic!("two edges pass the point: {met:?}");
    };
    let read = crate::census::self_ties(
        &body,
        &decided(&[(crate::Cell::Edge(a), crate::Cell::Edge(b))]),
        false,
        band(),
    );
    assert!(read.unread.is_empty(), "the meeting ties: {read:?}");
    let ties = RecordTies {
        meetings: vec![crate::rest_facts::MeetingTie {
            edges: [a, b],
            at,
            params: [ta, tb],
        }],
        ..RecordTies::default()
    };
    (verdict_tied(&body, ties), read.sides)
}

/// Refused for want of the reading: at the depth floor at the shared
/// vertex, or, at a coarse ε, on the pair budget the splits there spend
/// first.
fn departure(got: &Embedding) -> bool {
    matches!(
        got,
        Embedding::Refused(
            EngineRefusal::Uncertified {
                shared: SharedCell::Vertex(_),
                arm: CertificateArm::Departure,
                ..
            } | EngineRefusal::Budget { .. }
        )
    )
}

fn drum() -> Body<f64> {
    crate::test_support_fixtures::seamless_drum::<f64>(1.0, 1.0, tol())
}

fn bored_plate() -> Body<f64> {
    bored_plate_to(-2.25, 2.0)
}

/// The side of the plane through the line and the rim's tangent the part
/// lies on: off the drum's material, and off the bored plate's.
const OFF_DRUM: [f64; 3] = [0.0, -1.0, 1.0];
const OFF_BORE: [f64; 3] = [0.0, 1.0, 1.0];

/// A slab whose edge crosses the rim square to it, one face through that
/// edge in the plane of the edge and the rim's tangent but for a lean of
/// `theta` toward `up`.
fn slab(theta: f64, up: [f64; 3]) -> Part {
    let d = [0.0, up[2], -up[1]];
    (
        [0.0, AT[1] - 0.5 * d[1], AT[2] - 0.5 * d[2]],
        d,
        [-0.5, theta * up[1], theta * up[2]],
        up.map(|c| 0.3 * c),
    )
}

/// A valid body the question refuses today: its sides rest at tier 3′.
fn valid_and_refused(body: Body<f64>, part: Part) {
    let (got, sides) = asked(body, part);
    assert!(sides.is_empty(), "the sides rest: {sides:?}");
    assert!(departure(&got), "{got:?}");
}

/// **A wedge whose edge crosses the drum's rim at `1e-2` rad** is valid
/// and refused.
#[test]
#[ignore = "probe: seconds, minutes at 1e-6"]
fn a_line_crossing_a_drums_rim_at_a_shallow_angle_refuses() {
    let phi = 1e-2_f64;
    let d = [phi.cos(), phi.sin(), phi.sin()];
    let part = (
        [0, 1, 2].map(|i| AT[i] - 0.3 * d[i]),
        d.map(|c| 0.6 * c),
        [0.0, -0.2, 0.4],
        [0.0, -0.4, 0.2],
    );
    valid_and_refused(drum(), part);
}

/// **A slab leaning `1e-2` off the plane of its edge and the rim's
/// tangent** is valid and refused.
#[test]
#[ignore = "probe: seconds"]
fn a_slab_leaning_off_a_drums_rim_refuses() {
    valid_and_refused(drum(), slab(1e-2, OFF_DRUM));
}

/// **A wedge over a bore's rim** is valid and refused: the rim bends to
/// the wedge's side of the plane of the edge and the rim's tangent, so no
/// plane parts the two
/// (`work/embedgate/a-line-crossing-a-bores-rim-at-a-tied-point-has-no-plane-that-parts-it.md`).
#[test]
#[ignore = "probe: seconds"]
fn a_wedge_over_a_bores_rim_refuses() {
    let part = (
        [0.0, -0.5, 0.5],
        [0.0, -1.0, 1.0],
        [0.3, 0.2, 0.2],
        [-0.3, 0.2, 0.2],
    );
    valid_and_refused(bored_plate(), part);
}

/// **The slab's face in the plane of its edge and the rim's tangent**: the
/// rim leaves the point along a ray inside the face's corner, the body's
/// tangency, which tier 3 has not read, so the question must refuse it.
/// Tier 3′'s own reading of the sides rests, so nothing else here does.
#[test]
#[ignore = "probe: most of a minute, minutes at 1e-6"]
fn a_rim_tangent_to_a_face_inside_its_corner_is_never_certified() {
    let (got, sides) = asked(drum(), slab(0.0, OFF_DRUM));
    assert!(departure(&got), "{got:?}");
    assert!(sides.is_empty(), "{sides:?}");
}

/// **The same slab leaning off the plane by 0.3 ε** must be refused too;
/// tier 3′ reads its sides in band.
#[test]
#[ignore = "probe: most of a minute, minutes at 1e-6"]
fn a_face_within_the_band_of_a_rims_tangent_is_never_certified() {
    let (got, sides) = asked(drum(), slab(0.3 * band().zero(), OFF_DRUM));
    assert!(departure(&got), "{got:?}");
    assert!(!sides.is_empty(), "the sides are in band");
}

/// **Bodies that cross beside the point are told so**: an edge running
/// into the drum's material, a slab leaning into the drum, and over the
/// bore, whose rim bends into it, a flat slab and one leaning off by less
/// than the rim bends.
#[test]
#[ignore = "probe: seconds each"]
fn a_part_crossing_the_rim_beside_its_tied_point_is_told_crossing() {
    let into = (
        [0.0, -1.5, 1.5],
        [0.0, 1.0, -1.0],
        [-0.3, 0.2, 0.2],
        [0.3, 0.2, 0.2],
    );
    for (what, body, part) in [
        ("into the drum", drum(), into),
        ("leaning in", drum(), slab(-1e-2, OFF_DRUM)),
        ("flat over the bore", bored_plate(), slab(0.0, OFF_BORE)),
        ("leaning off the bore", bored_plate(), slab(1e-2, OFF_BORE)),
    ] {
        let (got, _) = asked(body, part);
        assert!(matches!(got, Embedding::Crosses(_)), "{what}: {got:?}");
    }
}

/// **A planar face holding a line and an arc of its rim through one
/// point**, two loops of a bored plate's top. Tier 3 refuses the face,
/// crossed or tangent (`RingMeetsOuter`). Asked past it, tier 3′ ties the
/// crossing and its sides refuse `Degenerate` (the two half-planes read
/// for one face overlap), never `Unreadable`; the tangent is not tied.
#[test]
#[ignore = "probe: beside the rows above"]
fn a_planar_face_holding_a_line_and_an_arc_at_a_point_is_refused() {
    let read = |front: f64, right: f64, at: [f64; 3]| {
        let body = bored_plate_to(front, right);
        let tier_3 = crate::validate_geometric(&body, tol()).expect_err("no simple region");
        assert!(
            tier_3
                .iter()
                .any(|e| matches!(e, crate::ValidationError::RingMeetsOuter { .. })),
            "tier 3: {tier_3:?}"
        );
        let met = through(&body, Point3::from_array(at));
        let &[(a, _), (b, _)] = met.as_slice() else {
            panic!("two edges pass the point: {met:?}");
        };
        crate::census::self_ties(
            &body,
            &decided(&[(crate::Cell::Edge(a), crate::Cell::Edge(b))]),
            false,
            band(),
        )
    };
    let crossed = read(-0.6, 0.3, [-0.8, -0.6, 1.0]);
    assert!(
        crossed.ties.meetings.len() == 1
            && matches!(
                crossed.sides.as_slice(),
                [crate::ValidationError::BoundaryCrossesItselfUndecided {
                    why: crate::TouchUnread::Degenerate,
                    ..
                }]
            ),
        "crossed: {crossed:?}"
    );
    let tangent = read(-1.0, 2.0, AT);
    assert!(
        matches!(
            tangent.unread.as_slice(),
            [(_, _, crate::UnreadTie::EdgeMeetingTangent)]
        ),
        "tangent: {tangent:?}"
    );
}
