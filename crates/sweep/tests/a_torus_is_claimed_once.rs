//! **A torus's seam region is claimed once**
//! (`geom_brep::props::quad::region_cover_by_area`). A ring torus is closed
//! both ways and has no singular point, so a loop on it bounds a face on
//! either side and no face's loops say which it is. A body whose torus
//! faces each take the rest of the torus claims it more than once, and is
//! refused by that count, at tier 3 and at the measurement's door alike.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{PI, TAU};

use geom::{Curve3, Frame, RingTorus, Surface};
use geom_brep::props::PropsError;
use geom_brep::{EdgeCurveSpec, FaceSense, StatedCurve};
use geom_core::{Affine3, Point2, Point3, Size, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{finished, revolved_about_y, rigid_places, try_revolved_about_y_at};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::construction::{Construct, FaceSurface, MefCreated, MefSite, MevCreated, MevSite};
use topo::{Body, FaceKey, HalfEdgeKey, ValidationError, VertexKey};

/// The donut's radii.
const MAJOR: f64 = 1.5;
const MINOR: f64 = 0.5;

/// `sweep` of a ring `radii`, `(R, r)`, about `y`, its tube two arcs.
fn ring((major, minor): (f64, f64), sweep: Revolution<f64>, tol: Tol) -> Body<f64> {
    let end = |y| (Point2::new(major, y), 1.0);
    revolved_about_y(vec![end(-minor), end(minor)], sweep, tol)
}

/// The donut `R = 1.5`, `r = 0.5` about `y`.
fn donut(tol: Tol) -> Body<f64> {
    ring((1.5, 0.5), Revolution::Full, tol)
}

/// The prism over `section`, each vertex with its bulge, on the plane `at`.
fn prism(at: SketchPlane<f64>, section: Vec<(Point2<f64>, f64)>, h: f64, tol: Tol) -> Body<f64> {
    let section = Profile::new(at, vec![bulge_loop(section)])
        .validate(tol)
        .unwrap();
    extrude(&section, Extrusion::straight(h, ExtrudeSide::Along), tol)
        .unwrap()
        .body
        .into_body()
}

/// Everything with `x` between the two.
fn slab(x0: f64, x1: f64, tol: Tol) -> Body<f64> {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, -6.0));
    let section = vec![p(x0, -5.0), p(x1, -5.0), p(x1, 5.0), p(x0, 5.0)];
    prism(at, section, 12.0, tol)
}

fn less(a: Body<f64>, b: Body<f64>, tol: Tol) -> Body<f64> {
    let (a, b) = (finished("a", a, tol), finished("b", b, tol));
    let cut = topo::subtract(&a, &b, tol).expect("the cut");
    cut.body().expect("a body").body.clone().into_body()
}

/// A round (`bulge` 1) or a square (0) rod through the donut's tube off the
/// ring's plane, tilted by `tilt` about `x`.
fn rod(round: bool, tilt: f64, tol: Tol) -> Body<f64> {
    let p = |x, y, b| (Point2::new(x, y), b);
    let section = if round {
        vec![p(-0.15, 0.0, 1.0), p(0.15, 0.0, 1.0)]
    } else {
        vec![
            p(-0.13, -0.13, 0.0),
            p(0.13, -0.13, 0.0),
            p(0.13, 0.13, 0.0),
            p(-0.13, 0.13, 0.0),
        ]
    };
    let along_y = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -core::f64::consts::FRAC_PI_2 + tilt,
    );
    let at = Affine3::translation(Vec3::new(1.5, -2.0, 0.1 - 2.0 * tilt.tan())) * along_y;
    prism(rigid_places(&[at], tol)[0], section, 4.0, tol)
}

/// The donut less a [`rod`].
fn drilled(round: bool, tilt: f64, tol: Tol) -> Body<f64> {
    less(donut(tol), rod(round, tilt, tol), tol)
}

fn torus_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(Surface::Torus { .. })))
        .collect()
}

/// `body` with the material on its other side everywhere but at its torus
/// faces, each of whose bits is turned back.
fn turned(body: &Body<f64>, tol: Tol) -> Body<f64> {
    torus_faces(body)
        .into_iter()
        .fold(body.revert().unwrap(), |b, f| {
            b.flipped_face_sense_for_tests(f, tol).unwrap()
        })
}

fn volume(what: &str, body: &Body<f64>, tol: Tol) -> f64 {
    let body = finished(what, body.clone(), tol);
    topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// What the door that validates nothing before it measures refuses.
fn at_the_door(body: &Body<f64>, tol: Tol) -> PropsError {
    let to = topo::test_support::pinned_resolution(tol);
    // Raw door: the bodies are ones that tier 3 refuses by their torus
    // region's census (SeamRegionOvercovered) or bits (SeamRegionSensesDisagree).
    match topo::test_support::measure_unvalidated(body, tol, to) {
        Err(topo::MassPropsError::Face { source, .. }) => source,
        other => panic!("{other:?}"),
    }
}

/// Each finding's variant.
fn names(found: &[ValidationError]) -> Vec<String> {
    let name = |e: &ValidationError| format!("{e:?}").split(' ').next().unwrap().to_owned();
    found.iter().map(name).collect()
}

/// `body` passes, and [`turned`] it is refused as claimed `times` times over
/// and measures nothing. `beside` names all else that tier 3 finds of it.
fn claimed_once(what: &str, body: &Body<f64>, (times, beside): (usize, &[&str]), tol: Tol) {
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{what}");
    let turned = turned(body, tol);
    let found = topo::validate_geometric(&turned, tol).unwrap_err();
    let face = torus_faces(&turned)[0];
    let count = ValidationError::SeamRegionOvercovered { face, times };
    assert_eq!(found[0], count, "{what}, its torus faces turned: {found:?}");
    assert_eq!(
        names(&found[1..]),
        beside,
        "{what}, its torus faces turned: {found:?}"
    );
    assert_eq!(
        at_the_door(&turned, tol),
        PropsError::SeamRegionOvercovered { times },
        "{what}, its torus faces turned, at the door"
    );
}

/// What is said of two torus faces between loops of arcs, each turned.
const ARCS: [&str; 2] = ["TorusFaceOutsideItsLoops"; 2];

/// Part of a ring between two plane caps, its tube two torus faces.
#[test]
fn a_part_ring_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    for angle in [core::f64::consts::FRAC_PI_2, 4.0] {
        let part = ring((1.5, 0.5), Revolution::Partial(angle), tol);
        assert_eq!(torus_faces(&part).len(), 2);
        claimed_once(&format!("{angle} of the ring"), &part, (2, &ARCS), tol);
    }
}

/// **A slot through a ring reads as its own width**, and not as the area it
/// takes over the seams beside it: a ring all but closed is sound, at every
/// tolerance, revolved as it is or sawn. Red at `ε = 1e-6` where the gap is
/// metered over both faces' whole rims.
#[test]
fn a_ring_with_a_slot_is_sound() {
    let tol = Tol::witness();
    for (radii, slot) in [
        ((0.05, 0.0015), 0.0002),
        ((0.05, 0.0015), 0.0005),
        ((0.025, 0.001), 0.0002),
        ((0.3, 0.004), 0.001),
    ] {
        let turn = 2.0 * core::f64::consts::PI - slot / radii.0;
        let split = ring(radii, Revolution::Partial(turn), tol);
        claimed_once(&format!("{radii:?} less {slot}"), &split, (2, &ARCS), tol);
    }
}

/// The slot of [`a_ring_with_a_slot_is_sound`] as a saw leaves it.
#[test]
fn a_ring_with_a_sawn_slot_is_sound() {
    let tol = Tol::witness();
    let (radii, slot) = ((0.05, 0.005), 0.0001);
    let (major, minor) = radii;
    let p = |x: f64, y: f64| (Point2::new(x * major, 3.0 * y * minor), 0.0);
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.5 * slot));
    let blade = vec![p(0.5, -1.0), p(1.5, -1.0), p(1.5, 1.0), p(0.5, 1.0)];
    let whole = ring(radii, Revolution::Full, tol);
    let sawn = less(whole, prism(at, blade, slot, tol), tol);
    assert_eq!(torus_faces(&sawn).len(), 2);
    assert_eq!(topo::validate_geometric(&sawn, tol), Ok(()));
}

/// Two torus faces too thin to have a side say nothing of their count,
/// which is undecided: a crumb of a ring, eleven tolerances long and its
/// tube eighteen in radius. Nothing else is found of it.
#[test]
fn a_crumb_of_a_ring_is_undecided() {
    let tol = Tol::witness();
    let (long, minor) = (11.0 * tol.eps(), 18.0 * tol.eps());
    let end = |y| (Point2::new(1.0, y), 1.0);
    let tube = vec![end(-minor), end(minor)];
    let crumb = try_revolved_about_y_at(tube, Revolution::Partial(long), tol);
    let Err(sweep::RevolveError::NotFinished { findings }) = crumb else {
        panic!("{:?}", crumb.map(|_| ()));
    };
    assert!(
        matches!(
            findings.as_slice(),
            [ValidationError::SeamRegionCoverUnresolved { .. }]
        ),
        "{findings:?}"
    );
}

/// **A small window in a donut that nearly closes reads by its own rim**:
/// the donut's circles, long beside it, bound nothing and widen the count's
/// enclosure by a rounding.
#[test]
fn a_small_window_in_a_donut_is_sound() {
    let tol = Tol::witness();
    let across = |x, z| (Point2::new(1.9 + 0.01 * x, 0.01 * z), 1.0);
    let along_y = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -core::f64::consts::FRAC_PI_2,
    );
    let at = Affine3::translation(Vec3::new(0.0, 0.1, 0.0)) * along_y;
    let rod = prism(
        rigid_places(&[at], tol)[0],
        vec![across(-1.0, 0.0), across(1.0, 0.0)],
        2.0,
        tol,
    );
    let holed = less(donut(tol), rod, tol);
    assert_eq!(torus_faces(&holed).len(), 2);
    assert_eq!(topo::validate_geometric(&holed, tol), Ok(()));
}

/// Two faces that share an edge with their bits apart are no cover: the
/// lamina is check 4's, and the door names the bits.
#[test]
fn torus_faces_whose_bits_disagree_measure_nothing() {
    let tol = Tol::witness();
    let part = ring((1.5, 0.5), Revolution::Partial(4.0), tol);
    let one = torus_faces(&part)[0];
    let part = part.flipped_face_sense_for_tests(one, tol).unwrap();
    let door = at_the_door(&part, tol);
    assert_eq!(door, PropsError::SeamRegionSensesDisagree);
}

/// **A groove's torus faces are sound with their bits false**: the material
/// is outside the donut that cut it. Red where the areas are read whatever
/// the bits.
#[test]
fn a_groove_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    let p = |x, y| (Point2::new(x, y), 0.0);
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, -3.0));
    let block = vec![p(-3.1, 0.2), p(3.0, 0.2), p(3.0, 1.0), p(-3.1, 1.0)];
    let groove = less(prism(at, block, 6.2, tol), donut(tol), tol);
    let faces = torus_faces(&groove);
    let senses = faces.iter().map(|&f| groove.get_face(f).unwrap().sense);
    assert!(senses.clone().count() == 2 && senses.into_iter().all(|s| !s.same_sense()));
    // Each is a band round the ring that its seam cuts open.
    claimed_once("a groove", &groove, (2, &["CurvedSenseInverted"; 2]), tol);
}

/// A donut cut by a plane beside its axis, across both ovals and across
/// one: the pieces closed by the donut's own circles.
#[test]
fn a_cut_donut_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    // Nothing else sees the first. The second's faces pass a point twice, and
    // turned they cross themselves there. The last leaves one torus face
    // between loops of arcs, and other checks place its caps' loops too.
    let pinched = ["PinchCornerCrossed"; 2];
    let ringed = [
        "CurvedSenseInverted",
        "PinchCornerCrossed",
        "PinchCornerCrossed",
        "PinchCornerCrossed",
        "PinchCornerCrossed",
        "CycleOffFaceSide",
        "CycleOffFaceSide",
        "CycleOffFaceSide",
    ];
    for (c, beside) in [(0.5, &[][..]), (1.2, &pinched), (1.6, &ringed)] {
        let piece = less(donut(tol), slab(c, 9.0, tol), tol);
        let faces = torus_faces(&piece).len();
        claimed_once(
            &format!("the donut less x > {c}"),
            &piece,
            (faces, beside),
            tol,
        );
    }
}

/// A rod through the tube leaves two torus faces that share the donut's own
/// circles. With both turned no edge between them disagrees, and each crosses
/// itself where its loop passes a point twice.
#[test]
fn a_drilled_donut_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    let pinched = ["PinchCornerCrossed"; 4];
    for (round, tilt) in [(true, 0.0), (true, 0.3), (false, 0.3)] {
        let body = drilled(round, tilt, tol);
        let faces = torus_faces(&body).len();
        assert_eq!(faces, 2, "round {round}, tilt {tilt}");
        let what = format!("a round ({round}) rod tilted {tilt}");
        claimed_once(&what, &body, (faces, &pinched), tol);
    }
}

/// **A torus face alone is good on either side of its loop**: a small piece
/// off a donut, its one torus face turned, is the rest of the donut.
#[test]
fn a_lone_torus_face_turned_is_the_rest_of_the_donut() {
    let tol = Tol::witness();
    let small = less(donut(tol), slab(-9.0, 1.75, tol), tol);
    assert_eq!(torus_faces(&small).len(), 1);
    let other = turned(&small, tol);
    let big = less(donut(tol), slab(1.75, 9.0, tol), tol);
    let (got, want) = (
        volume("the small piece turned", &other, tol),
        volume("the big piece", &big, tol),
    );
    assert!((got - want).abs() < 1e-7, "{got} is {want}");
    // Its bit alone: the material lies outside, which the volume says.
    let bit = small
        .flipped_face_sense_for_tests(torus_faces(&small)[0], tol)
        .unwrap();
    let found = topo::validate_geometric(&bit, tol).unwrap_err();
    assert!(
        matches!(found.as_slice(), [ValidationError::NegativeVolume { .. }]),
        "{found:?}"
    );
}

/// A ring torus's chart, for edges along it.
struct Tube {
    frame: Frame<f64>,
    ring: RingTorus<f64>,
}

impl Tube {
    fn of(surface: &Surface<f64>) -> Self {
        let Surface::Torus { frame, ring } = *surface else {
            panic!("a torus")
        };
        Self { frame, ring }
    }

    fn surface(&self) -> Surface<f64> {
        Surface::Torus {
            frame: self.frame,
            ring: self.ring,
        }
    }

    fn at(&self, u: f64, v: f64) -> Point3<f64> {
        self.surface().eval(u, v)
    }

    /// The azimuth and tube angle of `p`.
    fn angles(&self, p: Point3<f64>) -> (f64, f64) {
        let (x, y) = self.frame.in_plane(p);
        let up = (p - self.frame.origin()).dot(self.frame.axis());
        let out = Vec3::new(x, y, 0.0).norm() - self.ring.major_radius();
        (y.atan2(x), up.atan2(out))
    }

    /// The parallel at `v` over the azimuths `span`, stored `turns` whole
    /// turns on.
    fn parallel(&self, v: f64, span: (f64, f64), turns: f64) -> EdgeCurveSpec<f64> {
        let (major, minor) = (self.ring.major_radius(), self.ring.minor_radius());
        let axis = self.frame.axis();
        let centre = self.frame.origin() + axis * (minor * v.sin());
        let radius = major + minor * v.cos();
        arc((centre, axis, radius, self.frame.u_ref()), span, turns)
    }

    /// The meridian at `u` over the tube angles `span`, stored so.
    fn meridian(&self, u: f64, span: (f64, f64), turns: f64) -> EdgeCurveSpec<f64> {
        let (major, minor) = (self.ring.major_radius(), self.ring.minor_radius());
        let r = self.frame.radial(u).get();
        let centre = self.frame.origin() + r * major;
        arc((centre, r.cross(self.frame.axis()), minor, r), span, turns)
    }
}

/// The arc from `a` to `b` of the circle of this centre, axis, radius and
/// zero direction, both ends `turns` whole turns on.
fn arc(
    (centre, axis, radius, from): (Point3<f64>, Vec3<f64>, f64, Vec3<f64>),
    (a, b): (f64, f64),
    turns: f64,
) -> EdgeCurveSpec<f64> {
    let (a, b) = (a + turns * TAU, b + turns * TAU);
    let s = (b - a).signum();
    let circle = Curve3::circle(centre, axis * s, Size::fixture(radius), from);
    EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), s * a, s * b).unwrap()
}

fn fan(he: HalfEdgeKey) -> MevSite {
    MevSite::Fan { he1: he, he2: he }
}

/// The one half-edge of `face` that leaves `vertex`.
fn leaving(b: &Body<f64>, vertex: VertexKey, face: FaceKey) -> HalfEdgeKey {
    let mut out = b
        .half_edges()
        .filter(|&(he, r)| r.start == vertex && b.face_of_half_edge(he) == Some(face));
    let he = out.next().unwrap().0;
    assert!(out.next().is_none(), "one half-edge leaves");
    he
}

/// A four-sided rim cut into a face from the corner that `site` starts at,
/// its edges stored `turns` whole turns on: `u.0` to `u.1` along the parallel
/// at `v.0`, and round. The last edge's `face` is the one outside the rim; the
/// one inside keeps its key.
fn rim(
    b: &mut Body<f64>,
    tube: &Tube,
    site: MevSite,
    (u, v): ((f64, f64), (f64, f64)),
    turns: [f64; 4],
    tol: Tol,
) -> ([MevCreated; 3], MefCreated) {
    let side = tube.parallel(v.0, u, turns[0]);
    let e1 = b.mev(site, tube.at(u.1, v.0), side, tol).unwrap();
    let side = tube.meridian(u.1, v, turns[1]);
    let e2 = b
        .mev(fan(e1.he_minus), tube.at(u.1, v.1), side, tol)
        .unwrap();
    let side = tube.parallel(v.1, (u.1, u.0), turns[2]);
    let e3 = b
        .mev(fan(e2.he_minus), tube.at(u.0, v.1), side, tol)
        .unwrap();
    let side = tube.meridian(u.0, (v.1, v.0), turns[3]);
    let (he1, he2) = (e3.he_minus, e1.he_plus);
    let e4 = b
        .mef(
            MefSite::Chords { he1, he2 },
            side,
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    ([e1, e2, e3], e4)
}

/// The donut with notches in its top, made by hand, and its torus face, which
/// is the rest round them all. Each lies between the azimuths of one of `us`,
/// above the tube angles `v0` and `π − v0`, its rim four arcs. A rim is joined
/// to the one before it by an arc of the parallel at `v0`, which the one loop
/// runs out along and back. Each rim's edges are stored `turns` whole turns on.
fn notched(us: &[(f64, f64)], v0: f64, turns: [f64; 4], tol: Tol) -> (Body<f64>, FaceKey) {
    let v1 = PI - v0;
    let tube = Tube {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: RingTorus::fixture(MAJOR, MINOR, tol),
    };
    let mut b = Body::<f64>::new();
    let seed = b.mvfs(tube.at(us[0].0, v0), FaceSense::ALONG).unwrap();
    let whole = FaceSurface::New {
        surface: tube.surface(),
        sense: FaceSense::ALONG,
    };
    b.set_face_surface(seed.face, whole).unwrap();
    // The face outside every rim so far, and the site the next one starts at.
    let mut rest = seed.face;
    let mut site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let mut planes = Vec::new();
    for (k, &u) in us.iter().enumerate() {
        let ([e1, e2, e3], e4) = rim(&mut b, &tube, site, (u, (v0, v1)), turns, tol);
        let patch = std::mem::replace(&mut rest, e4.face);
        // The patch, parted into the notch's three planes.
        let mut part = |he1, he2, from, to| {
            let chord = EdgeCurveSpec::line_between(from, to);
            b.mef(
                MefSite::Chords { he1, he2 },
                chord,
                FaceSurface::Inherit,
                tol,
            )
            .unwrap()
            .face
        };
        let [low, high] = [v0, v1].map(|v| [tube.at(u.0, v), tube.at(u.1, v)]);
        let near = part(e4.he_plus, e1.he_plus, high[0], low[0]);
        let far = part(e2.he_plus, e3.he_plus, low[1], high[1]);
        let along = |u: f64| Vec3::unit_z().cross(tube.frame.radial(u).get());
        planes.extend([
            (near, low[0], along(u.0), tube.frame.radial(u.0).get()),
            (far, low[1], -along(u.1), tube.frame.radial(u.1).get()),
            (patch, low[0], Vec3::unit_z(), Vec3::unit_x()),
        ]);
        if let Some(next) = us.get(k + 1) {
            // Out along the parallel from the rim's far corner on the rest.
            let from = b.get_half_edge(e2.he_plus).unwrap().start;
            let out = leaving(&b, from, rest);
            let bridge = tube.parallel(v0, (u.1, next.0), 0.0);
            let bridge = b.mev(fan(out), tube.at(next.0, v0), bridge, tol).unwrap();
            site = fan(bridge.he_minus);
        }
    }
    for (face, origin, normal, x) in planes {
        let surface = Surface::Plane {
            frame: Frame::new(origin, normal, x),
        };
        let plane = FaceSurface::New {
            surface,
            sense: FaceSense::ALONG,
        };
        b.set_face_surface_unvouched_for_tests(face, plane).unwrap();
    }
    let edges: Vec<_> = b.edges().map(|(e, _)| e).collect();
    for e in edges {
        b.describe_at_rest(e, tol).unwrap();
    }
    topo::mint_pcurves(&mut b, tol).unwrap();
    (b, rest)
}

/// The volume of `body` at the door that validates nothing before it.
fn unvalidated(body: &Body<f64>, tol: Tol) -> f64 {
    let to = topo::test_support::pinned_resolution(tol);
    // Raw door: the bodies are ones that tier 3 refuses by name as a limit
    // (TorusFaceOutsideItsLoops), and their measure is a claim of its own.
    let read = topo::test_support::measure_unvalidated(body, tol, to);
    read.unwrap().enclosure.volume
}

/// The area of the tube's segment above the tube angles `v0` and `π − v0`,
/// which has its middle on the tube's core.
fn segment(v0: f64) -> f64 {
    MINOR.powi(2) * (PI - 2.0 * v0 - (2.0 * v0).sin()) / 2.0
}

/// **A torus face that is the rest round a loop of arcs is refused by name,
/// and measures as the rest**, wherever the notch lies: the donut less a
/// segment of the tube carried round the axis. Notches across either seam and
/// round more than half of the torus, and rims stored whole turns away. The
/// measure is red where the loop is read as the side of its disc.
#[test]
fn a_notched_donuts_torus_face_is_the_rest_round_its_rim() {
    let tol = Tol::witness();
    let none = [0.0; 4];
    let whole = 2.0 * PI.powi(2) * MAJOR * MINOR.powi(2);
    for (u, v0, turns) in [
        ((0.4, 1.3), 0.9, none),
        ((-0.5, 0.6), 0.9, none),
        ((5.9, 6.9), 0.9, none),
        ((0.4, 1.3), 0.1, none),
        ((0.4, 1.3), -0.9, none),
        ((0.2, 6.0), -1.2, none),
        ((-3.0, 2.9), -1.2, none),
        ((0.4, 0.401), 1.5, none),
        ((0.4, 1.3), 0.9, [1.0, 0.0, 0.0, 0.0]),
        ((0.4, 1.3), 0.9, [0.0, -1.0, 0.0, 1.0]),
        ((0.4, 1.3), -0.9, [-1.0, 1.0, 1.0, 0.0]),
        ((0.2, 6.0), -1.2, [0.0, 0.0, 1.0, -1.0]),
    ] {
        let at = format!("{u:?} above {v0}, turns {turns:?}");
        let (body, face) = notched(&[u], v0, turns, tol);
        assert_eq!(torus_faces(&body), [face], "{at}");
        let outside = Err(vec![ValidationError::TorusFaceOutsideItsLoops { face }]);
        assert_eq!(topo::validate_geometric(&body, tol), outside, "{at}");
        let plug = segment(v0) * MAJOR * (u.1 - u.0);
        let (got, want) = (unvalidated(&body, tol), whole - plug);
        assert!((got - want).abs() < 1e-9, "{at}: {got} is {want}");
        // With the material on the other side of every face, it is the plug
        // that fills the notch, whose torus face is the patch.
        let other = turned(&body, tol);
        let got = volume("the plug", &other, tol);
        assert!((got - plug).abs() < 1e-9, "{at}: {got} is {plug}");
        let bit = other.flipped_face_sense_for_tests(face, tol).unwrap();
        assert_eq!(topo::validate_geometric(&bit, tol), outside, "{at}");
        // The donut's bit alone puts the material outside.
        let bit = body.flipped_face_sense_for_tests(face, tol).unwrap();
        let found = topo::validate_geometric(&bit, tol).unwrap_err();
        assert!(
            matches!(found.as_slice(), [ValidationError::NegativeVolume { .. }]),
            "{at}: {found:?}"
        );
    }
}

/// **An edge that a loop uses both ways at one place is no seam**: two
/// notches whose rims an arc joins make one loop, and the face, its bit
/// right, is the rest round both with the arc inside it. Red (inside-out)
/// where any edge used both ways is taken for a seam. At rest the arc is
/// refused for itself, as an edge that one face has twice and no wrap edge.
#[test]
fn a_slit_into_the_rest_is_no_seam() {
    let tol = Tol::witness();
    let (us, v0) = ([(0.4, 1.3), (2.0, 2.6)], 0.9);
    let (body, face) = notched(&us, v0, [0.0; 4], tol);
    assert!(body.get_face(face).unwrap().rings.is_empty());
    let found = topo::validate_geometric(&body, tol).unwrap_err();
    assert!(
        matches!(
            found.as_slice(),
            [
                ValidationError::DescriptionNotAdjacent { .. },
                ValidationError::TorusFaceOutsideItsLoops { face: f },
            ] if *f == face
        ),
        "{found:?}"
    );
    let plugs: f64 = us.iter().map(|u| segment(v0) * MAJOR * (u.1 - u.0)).sum();
    let want = 2.0 * PI.powi(2) * MAJOR * MINOR.powi(2) - plugs;
    let got = unvalidated(&body, tol);
    assert!((got - want).abs() < 1e-9, "{got} is {want}");
    // Turned, the face is the two patches, and the arc that its loop runs lies
    // outside them both.
    let bit = body.flipped_face_sense_for_tests(face, tol).unwrap();
    let found = topo::validate_geometric(&bit, tol).unwrap_err();
    let crossed = [
        "DescriptionNotAdjacent",
        "PinchCornerCrossed",
        "PinchCornerCrossed",
        "CycleOffFaceSide",
        "CycleOffFaceSide",
    ];
    assert_eq!(names(&found), crossed, "{found:?}");
}

/// **A seam says the side whatever slits the loop has too**: a band whose one
/// loop runs its seam and, from a rim, an arc to a four-sided patch and back.
/// Its bit right, only the arc is refused; turned, the band is inside-out by
/// its seam, and not by the slit, which says nothing.
#[test]
fn a_band_with_a_slit_is_read_by_its_seam() {
    let tol = Tol::witness();
    let [(_, mut b, face), ..] = with_a_torus_face(Revolution::Full, tol);
    let tube = Tube::of(b.face_surface(face).unwrap());
    // The band's rims: the edges it does not have both sides of.
    let rims: Vec<_> = b
        .edges()
        .filter(|(_, e)| {
            let on = |he| b.face_of_half_edge(he) == Some(face);
            on(e.he_plus) != on(e.he_minus)
        })
        .map(|(e, _)| e)
        .collect();
    let &[from, to] = rims.as_slice() else {
        panic!("a band has two rims: {rims:?}")
    };
    let point = |b: &Body<f64>, v| *b.get_point(b.get_vertex(v).unwrap().point).unwrap();
    let start = |b: &Body<f64>, e| {
        let he = b.get_edge(e).unwrap().he_plus;
        b.get_half_edge(he).unwrap().start
    };
    let (_, end) = tube.angles(point(&b, start(&b, to)));
    let (t0, t1) = b
        .get_curve_geom(b.get_edge(from).unwrap().curve)
        .and_then(topo::null::CurveGeom::certified)
        .unwrap()
        .params();
    let root = b.split_edge(from, t0 + 0.4 * (t1 - t0), tol).unwrap();
    let (u, v) = tube.angles(point(&b, root.vertex));
    // The patch, run counterclockwise about the face's normal.
    let v = [0.0, 0.3, 0.7].map(|part| v + part * (end - v));
    let along = b.get_face(face).unwrap().sense.same_sense();
    let width = if (end > v[0]) == along { 0.5 } else { -0.5 };
    let out = fan(leaving(&b, root.vertex, face));
    let slit = tube.meridian(u, (v[0], v[1]), 0.0);
    let slit = b.mev(out, tube.at(u, v[1]), slit, tol).unwrap();
    let site = fan(slit.he_minus);
    let sides = ((u, u + width), (v[1], v[2]));
    let (edges, last) = rim(&mut b, &tube, site, sides, [0.0; 4], tol);
    for e in edges
        .map(|e| e.edge)
        .into_iter()
        .chain([slit.edge, last.edge])
    {
        b.describe_at_rest(e, tol).unwrap();
    }
    topo::mint_pcurves(&mut b, tol).unwrap();
    let band = last.face;
    let found = topo::validate_geometric(&b, tol).unwrap_err();
    assert_eq!(names(&found), ["DescriptionNotAdjacent"], "{found:?}");
    let bit = b.flipped_face_sense_for_tests(band, tol).unwrap();
    let found = topo::validate_geometric(&bit, tol).unwrap_err();
    let inside_out = ValidationError::CurvedSenseInverted { face: band };
    assert!(found.contains(&inside_out), "{found:?}");
}

/// Part or all of a turned body, one of whose faces is a torus's: a round on
/// a post and on a thin disc, a fillet of a post on a plate, a crowned rim
/// over a wide step, and a round groove and a bead on a rim.
fn with_a_torus_face(turn: Revolution<f64>, tol: Tol) -> [(&'static str, Body<f64>, FaceKey); 6] {
    let quarter = (PI / 8.0).tan();
    let p = |x, y, bulge| (Point2::new(x, y), bulge);
    let round = vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 0.8, quarter),
        p(0.8, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
    ];
    let fillet = vec![
        p(0.0, 0.0, 0.0),
        p(3.0, 0.0, 0.0),
        p(3.0, 0.5, 0.0),
        p(1.2, 0.5, -quarter),
        p(1.0, 0.7, 0.0),
        p(1.0, 2.0, 0.0),
        p(0.0, 2.0, 0.0),
    ];
    let thin = vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 0.1, quarter),
        p(0.8, 0.3, 0.0),
        p(0.0, 0.3, 0.0),
    ];
    let crowned = vec![
        p(0.0, -5.0, 0.0),
        p(20.0, -5.0, 0.0),
        p(20.0, 0.0, 0.0),
        p(1.0, 0.0, 0.2),
        p(1.0, 0.3, 0.0),
        p(0.0, 0.3, 0.0),
    ];
    let on_a_rim = |bulge| {
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, 0.3, bulge),
            p(1.0, 0.7, 0.0),
            p(1.0, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ]
    };
    [
        ("a round", round),
        ("a round on a thin disc", thin),
        ("a fillet", fillet),
        ("a crowned rim", crowned),
        ("a groove", on_a_rim(-0.2)),
        ("a bead", on_a_rim(0.6)),
    ]
    .map(|(what, profile)| {
        let body = revolved_about_y(profile, turn, tol);
        let faces = torus_faces(&body);
        assert_eq!(faces.len(), 1, "{what}");
        (what, body, faces[0])
    })
}

/// **An everyday torus face with its bit turned is refused**: on part of a
/// turn its loop is four arcs round a disc of the torus, and it is refused as
/// what is left outside them. Nothing else sees it but tier 3's edge into a
/// corner: turned, the face's corner at a vertex is the sector a neighbour's
/// edge leaves into tangent, and a face of that edge passes through it there
/// (`EdgeIntoCornerUnparted`, `Cross`, at the turned face). On the two
/// rounds the profile's lines leave the arc tangent and the end planes leave
/// each line toward the axis, away from its bend off the turned face: four
/// such findings each. The fillet's line leaves its concave arc tangent too,
/// but its end plane leaves it to the side it bends to, and the other three
/// arcs meet their lines at an angle: none.
#[test]
fn a_part_turns_torus_face_with_its_bit_turned_is_refused_by_name() {
    let tol = Tol::witness();
    let crossings = [4, 4, 0, 0, 0, 0];
    let fixtures = with_a_torus_face(Revolution::Partial(1.5), tol);
    for ((what, body, face), want) in fixtures.into_iter().zip(crossings) {
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "{what}");
        let bit = body.flipped_face_sense_for_tests(face, tol).unwrap();
        let found = topo::validate_geometric(&bit, tol).expect_err(what);
        let outside = ValidationError::TorusFaceOutsideItsLoops { face };
        assert!(found.contains(&outside), "{what}: {found:?}");
        let crossed = |e: &ValidationError| {
            matches!(
                e,
                ValidationError::EdgeIntoCornerUnparted {
                    face: f,
                    cause: topo::IntoCornerRefused::Cross(_),
                    ..
                } if *f == face
            )
        };
        let rest: Vec<_> = found.iter().filter(|e| **e != outside).collect();
        assert!(rest.iter().all(|e| crossed(e)), "{what}: {found:?}");
        assert_eq!(rest.len(), want, "{what}: {found:?}");
    }
}

/// **A band's bit is read by its seam**: the loop runs the seam both ways, so
/// both sides of it are inside the loop, and the face that the turned bit
/// says has no such edge. Red where the loop that the seam closes is taken to
/// bound a disc. Turned, the face's two corners at the seam's vertex on a
/// tangent rim are what is left outside them, so they lie over its
/// neighbour's, and the two never part along the rim they share
/// (`TiedFacesUnparted`, `Narrow`). The two rounds and the fillet each run
/// tangent into a cylinder: two such findings, one for each corner of it, and
/// none against the plane each also runs into. The other three arcs meet their
/// neighbours at an angle: none.
#[test]
fn a_whole_turns_torus_face_with_its_bit_turned_is_inside_out() {
    let tol = Tol::witness();
    let unparted = [2, 2, 2, 0, 0, 0];
    let fixtures = with_a_torus_face(Revolution::Full, tol);
    for ((what, body, face), want) in fixtures.into_iter().zip(unparted) {
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "{what}");
        let cylinder = |f: FaceKey| matches!(body.face_surface(f), Ok(Surface::Cylinder { .. }));
        let bit = body.flipped_face_sense_for_tests(face, tol).unwrap();
        let found = topo::validate_geometric(&bit, tol).expect_err(what);
        let (first, rest) = found.split_first().unwrap();
        let inside_out = ValidationError::CurvedSenseInverted { face };
        assert_eq!(*first, inside_out, "{what}: {found:?}");
        let along_the_rim = |e: &ValidationError| {
            matches!(
                e,
                ValidationError::TiedFacesUnparted {
                    faces: [a, b],
                    cause: topo::TiedFacesRefused::Narrow,
                    ..
                } if (*a == face && cylinder(*b)) || (*b == face && cylinder(*a))
            )
        };
        assert!(rest.iter().all(along_the_rim), "{what}: {found:?}");
        assert_eq!(rest.len(), want, "{what}: {found:?}");
    }
}

/// **Two faces that close the torus claim it once under either bit**: the
/// donut turned inside out is the volume's to refuse.
#[test]
fn a_whole_donut_inside_out_is_the_volumes() {
    let tol = Tol::witness();
    let donut = donut(tol);
    assert_eq!(torus_faces(&donut).len(), 2);
    assert_eq!(topo::validate_geometric(&donut, tol), Ok(()));
    let out = donut.revert().unwrap();
    let found = topo::validate_geometric(&out, tol).unwrap_err();
    assert!(
        matches!(found.as_slice(), [ValidationError::NegativeVolume { .. }]),
        "{found:?}"
    );
}

/// `whole` less a V-shaped keel turned all the way round `y`, its apex on the
/// tube at the tube angle `at` and the V opening towards the tube's core.
fn keeled(whole: Body<f64>, at: f64, tol: Tol) -> Body<f64> {
    let on = |r: f64, v: f64| (Point2::new(MAJOR + r * v.cos(), r * v.sin()), 0.0);
    let keel = vec![on(MINOR, at), on(0.3, at + 0.3), on(0.3, at - 0.3)];
    less(whole, revolved_about_y(keel, Revolution::Full, tol), tol)
}

/// **A keel that only touches the torus from within leaves it whole**: the
/// rim parts two faces and nothing lies between them, so the region has a
/// boundary and is the whole torus. Red, as undecided, where the region is
/// asked for a side. Turned, its three faces claim it twice.
#[test]
fn a_torus_that_a_keel_touches_from_within_is_claimed_once() {
    let tol = Tol::witness();
    for at in [0.0, 1.0, PI, -2.0] {
        let body = keeled(donut(tol), at, tol);
        assert_eq!(torus_faces(&body).len(), 3, "{at}");
        let inverted = ["CurvedSenseInverted"; 3];
        claimed_once(&format!("a keel at {at}"), &body, (2, &inverted), tol);
    }
}

/// **A real opening beside the touching rim gives the region its side**: a
/// rod through the tube clear of the keel. Turned, the three faces claim it
/// three times, and not twice as where the torus is whole.
#[test]
fn a_keeled_torus_with_a_hole_is_claimed_once() {
    let tol = Tol::witness();
    let body = less(keeled(donut(tol), PI, tol), rod(true, 0.3, tol), tol);
    assert_eq!(torus_faces(&body).len(), 3);
    let crossed = ["PinchCornerCrossed"; 6];
    claimed_once("a drilled keel", &body, (3, &crossed), tol);
}

/// The cut of `b` from `a` is refused for one torus region whose count is open.
fn undecided(a: Body<f64>, b: Body<f64>, tol: Tol) {
    let (a, b) = (finished("a", a, tol), finished("b", b, tol));
    let refused = topo::subtract(&a, &b, tol).unwrap_err();
    let topo::BooleanError::ResultInvalid { findings } = refused else {
        panic!("{refused:?}")
    };
    assert!(
        matches!(
            findings.as_slice(),
            [ValidationError::SeamRegionCoverUnresolved { .. }]
        ),
        "{findings:?}"
    );
}

/// **A real opening too small to read beside the long rim leaves the count
/// open**: a square blind pocket whose mouth is wider than the tolerance by
/// far, and whose area over the rim's whole length is under it. The areas read
/// as no opening, and that would take the turned faces, which claim the torus
/// three times, for ones that claim it twice. So the sound cut is refused.
#[test]
fn a_keeled_torus_with_a_small_hole_is_undecided() {
    let tol = Tol::witness();
    let half = tol.eps().sqrt();
    let p = |x: f64, y: f64| (Point2::new(x * half, y * half), 0.0);
    let mouth = vec![p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)];
    let x = Vec3::new(1.0, 0.0, 0.0);
    let along_y = Affine3::rotation_about_axis(Point3::origin(), x, -0.5 * PI);
    let at = Affine3::translation(Vec3::new(1.2, 0.05, 0.3)) * along_y;
    let pocket = prism(rigid_places(&[at], tol)[0], mouth, 4.0, tol);
    undecided(keeled(donut(tol), PI, tol), pocket, tol);
}

/// **Two faces that close the torus across a rim leave the count open**: a
/// coin whose sharp rim touches the tube along a meridian. The two claim the
/// torus once under either bit, and turned ones can be made that no other check
/// sees, so the sound cut is refused for it.
#[test]
fn two_torus_faces_that_close_across_a_rim_are_undecided() {
    let tol = Tol::witness();
    let coin = [(0.0, -0.1), (MINOR, 0.0), (0.0, 0.1)].map(|(x, y)| (Point2::new(x, y), 0.0));
    let coin = revolved_about_y(coin.to_vec(), Revolution::Full, tol);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let upright = Affine3::rotation_about_axis(Point3::origin(), x, 0.5 * PI);
    let to = Affine3::translation(Vec3::new(-MAJOR, 0.0, 0.0)) * upright;
    let to = geom_core::test_support::rigid(&to, tol);
    let coin = topo::transform_rigid(&coin, &to).unwrap();
    undecided(donut(tol), coin, tol);
}
