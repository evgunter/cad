//! **A torus's seam region is claimed once**
//! (`geom_brep::props::quad::torus_region_cover`). A ring torus is closed
//! both ways and has no singular point, so a loop on it bounds a face on
//! either side and no face's loops say which it is. A body whose torus
//! faces each take the rest of the torus claims it more than once, and is
//! refused by that count, at tier 3 and at the measurement's door alike.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom::{Curve3, Frame, RingTorus, Surface};
use geom_brep::props::PropsError;
use geom_brep::{EdgeCurveSpec, FaceSense, StatedCurve};
use geom_core::{Affine3, Point2, Point3, Size, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{finished, revolved_about_y, rigid_places, try_revolved_about_y_at};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, FaceKey, ValidationError};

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

/// The donut with a round (`bulge` 1) or a square (0) rod through its tube
/// off the ring's plane, tilted by `tilt` about `x`.
fn drilled(round: bool, tilt: f64, tol: Tol) -> Body<f64> {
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
    let rod = prism(rigid_places(&[at], tol)[0], section, 4.0, tol);
    less(donut(tol), rod, tol)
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

/// `body` passes, and [`turned`] it is refused as claimed `times` times over
/// and measures nothing. `beside` names all else that tier 3 finds of it.
fn claimed_once(what: &str, body: &Body<f64>, (times, beside): (usize, &[&str]), tol: Tol) {
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{what}");
    let turned = turned(body, tol);
    let found = topo::validate_geometric(&turned, tol).unwrap_err();
    let face = torus_faces(&turned)[0];
    let count = ValidationError::SeamRegionOvercovered { face, times };
    assert_eq!(found[0], count, "{what}, its torus faces turned: {found:?}");
    let names: Vec<String> = found[1..]
        .iter()
        .map(|e| format!("{e:?}").split(' ').next().unwrap().to_owned())
        .collect();
    assert_eq!(names, beside, "{what}, its torus faces turned: {found:?}");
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
    // Each is a band round the ring, whose other side crosses at its rims.
    claimed_once("a groove", &groove, (2, &["PinchCornerCrossed"; 4]), tol);
}

/// A donut cut by a plane beside its axis, across both ovals and across
/// one: the pieces closed by the donut's own circles.
#[test]
fn a_cut_donut_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    // Nothing else sees the first two. The last leaves one torus face between
    // loops of arcs, and other checks place its caps' loops too.
    let ringed = [
        "CurvedSenseInverted",
        "PinchCornerCrossed",
        "PinchCornerCrossed",
        "CycleOffFaceSide",
        "CycleOffFaceSide",
        "CycleOffFaceSide",
    ];
    for (c, beside) in [(0.5, &[][..]), (1.2, &[]), (1.6, &ringed)] {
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
/// circles. With both turned, no edge between them disagrees and, for the
/// round rod across the ring, no other check says a word.
#[test]
fn a_drilled_donut_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    let pinched = ["PinchCornerCrossed"; 2];
    for (round, tilt, beside) in [
        (true, 0.0, &[][..]),
        (true, 0.3, &pinched),
        (false, 0.3, &pinched),
    ] {
        let body = drilled(round, tilt, tol);
        let faces = torus_faces(&body).len();
        assert_eq!(faces, 2, "round {round}, tilt {tilt}");
        let what = format!("a round ({round}) rod tilted {tilt}");
        claimed_once(&what, &body, (faces, beside), tol);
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

/// The donut with a notch in its top, made by hand, and its torus face: one
/// face whose one loop is the notch's rim, four arcs. The notch lies between
/// the azimuths `u` and above the tube angles `v0` and `π − v0`.
fn notched(u: (f64, f64), v0: f64, tol: Tol) -> (Body<f64>, FaceKey) {
    let v1 = PI - v0;
    let torus = Surface::Torus {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: RingTorus::fixture(MAJOR, MINOR, tol),
    };
    let at = |u: f64, v: f64| torus.eval(u, v);
    let radial = |u: f64| Vec3::new(u.cos(), u.sin(), 0.0);
    let arc = |centre, axis: Vec3<f64>, radius, from, (a, b): (f64, f64)| {
        let s = (b - a).signum();
        let circle = Curve3::circle(centre, axis * s, Size::fixture(radius), from);
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), s * a, s * b).unwrap()
    };
    let parallel = |v: f64, span| {
        let centre = Point3::new(0.0, 0.0, MINOR * v.sin());
        let radius = MAJOR + MINOR * v.cos();
        arc(centre, Vec3::unit_z(), radius, Vec3::unit_x(), span)
    };
    let meridian = |u: f64, span| {
        let r = radial(u);
        arc(
            Point3::origin() + r * MAJOR,
            r.cross(Vec3::unit_z()),
            MINOR,
            r,
            span,
        )
    };
    // The rim, which parts the torus into the notch's patch and the rest.
    let mut b = Body::<f64>::new();
    let seed = b.mvfs(at(u.0, v0), FaceSense::ALONG).unwrap();
    let whole = FaceSurface::New {
        surface: torus.clone(),
        sense: FaceSense::ALONG,
    };
    b.set_face_surface(seed.face, whole).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let e1 = b.mev(lone, at(u.1, v0), parallel(v0, u), tol).unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let e2 = b
        .mev(fan(e1.he_minus), at(u.1, v1), meridian(u.1, (v0, v1)), tol)
        .unwrap();
    let e3 = b
        .mev(fan(e2.he_minus), at(u.0, v1), parallel(v1, (u.1, u.0)), tol)
        .unwrap();
    let chord = |b: &mut Body<f64>, he1, he2, curve| {
        b.mef(
            MefSite::Chords { he1, he2 },
            curve,
            FaceSurface::Inherit,
            tol,
        )
        .unwrap()
    };
    let e4 = chord(&mut b, e3.he_minus, e1.he_plus, meridian(u.0, (v1, v0)));
    // The patch, parted into the notch's three planes.
    let line = |u| EdgeCurveSpec::line_between(at(u, v0), at(u, v1));
    let near = EdgeCurveSpec::line_between(at(u.0, v1), at(u.0, v0));
    let near = chord(&mut b, e4.he_plus, e1.he_plus, near).face;
    let far = chord(&mut b, e2.he_plus, e3.he_plus, line(u.1)).face;
    let along = |u: f64| Vec3::unit_z().cross(radial(u));
    for (face, origin, normal, x) in [
        (near, at(u.0, v0), along(u.0), radial(u.0)),
        (far, at(u.1, v0), -along(u.1), radial(u.1)),
        (seed.face, at(u.0, v0), Vec3::unit_z(), Vec3::unit_x()),
    ] {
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
    (b, e4.face)
}

/// The volume of `body` at the door that validates nothing before it.
fn unvalidated(body: &Body<f64>, tol: Tol) -> f64 {
    let to = topo::test_support::pinned_resolution(tol);
    // Raw door: the bodies are ones that tier 3 refuses by name as a limit
    // (TorusFaceOutsideItsLoops), and their measure is a claim of its own.
    let read = topo::test_support::measure_unvalidated(body, tol, to);
    read.unwrap().enclosure.volume
}

/// **A torus face that is the rest round a loop of arcs is refused by name,
/// and measures as the rest**: the donut less its notch, a segment of the
/// tube carried round the axis. The measure is red where the loop is read as
/// the side of its disc.
#[test]
fn a_notched_donuts_torus_face_is_the_rest_round_its_rim() {
    let tol = Tol::witness();
    let (u, v0) = ((0.4, 1.3), 0.9);
    let (body, face) = notched(u, v0, tol);
    assert_eq!(torus_faces(&body), [face]);
    assert_eq!(
        topo::validate_geometric(&body, tol),
        Err(vec![ValidationError::TorusFaceOutsideItsLoops { face }])
    );
    let segment = MINOR.powi(2) * (PI - 2.0 * v0 - (2.0 * v0).sin()) / 2.0;
    let whole = 2.0 * PI.powi(2) * MAJOR * MINOR.powi(2);
    let want = whole - segment * MAJOR * (u.1 - u.0);
    let got = unvalidated(&body, tol);
    assert!((got - want).abs() < 1e-9, "{got} is {want}");
    // With the material on the other side of every face, it is the plug that
    // fills the notch, whose torus face is the patch.
    let plug = segment * MAJOR * (u.1 - u.0);
    let got = volume("the plug", &turned(&body, tol), tol);
    assert!((got - plug).abs() < 1e-9, "{got} is {plug}");
    // Its bit alone puts the material outside.
    let bit = body.flipped_face_sense_for_tests(face, tol).unwrap();
    let found = topo::validate_geometric(&bit, tol).unwrap_err();
    assert!(
        matches!(found.as_slice(), [ValidationError::NegativeVolume { .. }]),
        "{found:?}"
    );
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
/// what is left outside them. Nothing else sees it.
#[test]
fn a_part_turns_torus_face_with_its_bit_turned_is_refused_by_name() {
    let tol = Tol::witness();
    for (what, body, face) in with_a_torus_face(Revolution::Partial(1.5), tol) {
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "{what}");
        let bit = body.flipped_face_sense_for_tests(face, tol).unwrap();
        assert_eq!(
            topo::validate_geometric(&bit, tol),
            Err(vec![ValidationError::TorusFaceOutsideItsLoops { face }]),
            "{what}"
        );
    }
}

/// **A band between two rims is not outside its loops**, whichever way its
/// bit points: the other side of them is a band too. Turned, the face is
/// refused where it crosses its neighbours, and not by that name. Red where
/// the loop that the band's seam closes is taken to bound a disc.
#[test]
fn a_whole_turns_torus_face_with_its_bit_turned_is_a_band_still() {
    let tol = Tol::witness();
    for (what, body, face) in with_a_torus_face(Revolution::Full, tol) {
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "{what}");
        let bit = body.flipped_face_sense_for_tests(face, tol).unwrap();
        let found = topo::validate_geometric(&bit, tol).unwrap_err();
        let outside =
            |e: &ValidationError| matches!(e, ValidationError::TorusFaceOutsideItsLoops { .. });
        assert!(!found.iter().any(outside), "{what}: {found:?}");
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
