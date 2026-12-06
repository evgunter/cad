//! **The torus doors of a union, through the join** — the dumbbell with a
//! torus waist, walked door by door.
//!
//! The fixture is two halves of a dumbbell, each a FULL revolve about
//! `y` of one profile: a bell (a `1.5`-radius cylinder between the
//! planes `|y| = 0.5` and `|y| = 1.5`) on a CONCAVE torus waist — the
//! quarter of a tube of `R = 0.8`, `r = 0.5` that runs from the bell's
//! underside at `ρ = 0.8` down to the joint plane `y = 0` at `ρ = 0.3`,
//! where the two halves meet on a `0.3`-radius joint disc. The two
//! waists are one torus carrier and meet tangentially along the joint
//! circle.
//!
//! **The halves are used as built.** A full revolve builds each planar
//! wall as one face (`crates/sweep/README.md`, "Walls: one per run"), so
//! the F7 maximal-faces gate has nothing to refuse. The curved walls
//! stay split (a periodic wall keeps its parameterization cut), which is
//! the canonical maximal form.
//!
//! The doors, in the order the union meets them, each with the row that
//! holds it:
//!
//! 1. the operand gate's KIND roster, which had no torus;
//! 2. the circle rung on the waist's seam meridian against the other
//!    half's waist — a coincident pair whose sampled clearance reads
//!    definitely negative, so the glued cover behind it could not be
//!    reached on the enclosures; the carrier-identity rung answers first;
//! 3. face-level containment on a torus face, which answered nothing;
//! 4. the sector walk's outward normal on a torus face, which had no
//!    arm.
//!
//! The line×torus crossing is the other door the torus lane needs, and
//! this fixture never reaches it (no line edge of one half meets a
//! torus face of the other), so its rows run on a donut and a bar. The
//! donut's pierces go on to the pierce lane's outward normal, which
//! has a torus arm too, then through the join's germ frame and its
//! germ-pair dispatch to the chord layer's section, which has no
//! plane × torus arm; the sweep traces, which stop before that, are what
//! those rows read.
//!
//! Past every torus door the union builds, as the same dumbbell with a
//! CYLINDER handle does — the control row says so: the joint's seam
//! semicircles are edges of both halves, and the chord join copies them
//! (JOIN-1).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::{bar, framed_bar};
use crate::common::revert_ops::subtract_both_orders_and_intersect;
use crate::germ_plane_torus_frame::{TorusDoor, torus_door};
use crate::revolve_common;
use sweep::ExtrudeSide;

use geom_core::{Band, Point2, Point3, Tol};
use profile::{ProfileLoop, test_support::bulge_loop};
use revolve_common::{axis_y, validated};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body, BooleanError, FaceContainment, FaceKey};

/// The waist's tube.
const MAJOR: f64 = 0.8;
const MINOR: f64 = 0.5;
/// A quarter arc, clockwise: `−tan(π/8)`.
const QUARTER_CW: f64 = -0.414_213_562_373_095_03;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's linear band")
}

/// Which handle the half carries.
#[derive(Clone, Copy, Debug)]
enum Handle {
    /// The concave torus waist.
    Torus,
    /// The control: a straight `0.3`-radius cylinder in its place.
    Cylinder,
}

/// One half of the dumbbell, `sign = +1` above the joint plane and `−1`
/// below it, fully revolved: its end disc, shoulder annulus and joint
/// disc are each built as one face.
fn half(sign: f64, handle: Handle) -> AtRestBody<f64> {
    let s = sign;
    // CCW in the (ρ, y) half-plane.
    let mut chain = match handle {
        Handle::Torus if s > 0.0 => vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(0.3, 0.0), QUARTER_CW),
            (Point2::new(0.8, 0.5), 0.0),
            (Point2::new(1.5, 0.5), 0.0),
            (Point2::new(1.5, 1.5), 0.0),
            (Point2::new(0.0, 1.5), 0.0),
        ],
        Handle::Torus => vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(0.0, -1.5), 0.0),
            (Point2::new(1.5, -1.5), 0.0),
            (Point2::new(1.5, -0.5), 0.0),
            (Point2::new(0.8, -0.5), QUARTER_CW),
            (Point2::new(0.3, 0.0), 0.0),
        ],
        Handle::Cylinder => vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(0.3, 0.0), 0.0),
            (Point2::new(0.3, 0.5 * s), 0.0),
            (Point2::new(1.5, 0.5 * s), 0.0),
            (Point2::new(1.5, 1.5 * s), 0.0),
            (Point2::new(0.0, 1.5 * s), 0.0),
        ],
    };
    if matches!(handle, Handle::Cylinder) && s < 0.0 {
        // Mirrored, so reversed to stay CCW (every bulge is zero).
        chain.reverse();
    }
    let lp: ProfileLoop<f64> = bulge_loop(chain);
    let half = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the half revolves")
    .body;
    finished("the half dumbbell", half, Tol::witness())
}

fn surface(body: &Body<f64>, f: FaceKey) -> &geom::Surface<f64> {
    body.face_surface(f).unwrap()
}

fn faces_where(body: &Body<f64>, pred: impl Fn(&geom::Surface<f64>) -> bool) -> Vec<FaceKey> {
    body.faces()
        .map(|(k, _)| k)
        .filter(|&k| pred(surface(body, k)))
        .collect()
}

fn is_torus(s: &geom::Surface<f64>) -> bool {
    matches!(s, geom::Surface::Torus { .. })
}

/// The T2 union: both halves, the joint discs resting on each other and
/// the handle pairs — one handle carried on across the joint — gluing
/// as continuations.
fn t2(handle: Handle) -> Result<topo::BooleanResult<f64>, BooleanError> {
    let (a, b) = (half(1.0, handle), half(-1.0, handle));
    topo::union(&a, &b, Tol::witness())
}

// -------------------------------------------------------------------
// The fixture.
// -------------------------------------------------------------------

/// **The halves are what the module says they are**: valid at every
/// tier as built, each carrying its waist on the `R = 0.8`, `r = 0.5`
/// torus about `y` — a FAT ring (`R < 2r`), which is what makes the
/// waist bend harder along its inner equator than across the tube. And
/// no pre-merge is owed: the revolve builds its planar walls whole, so
/// F7's maximal-faces door never answers on them.
#[test]
fn the_half_dumbbell_is_a_valid_torus_waisted_solid_as_built() {
    for sign in [1.0, -1.0] {
        let body = half(sign, Handle::Torus);
        assert_eq!(topo::validate(&body), Ok(()));
        assert_eq!(topo::validate_closed(&body), Ok(()));
        assert_eq!(topo::validate_geometric(&body, Tol::witness()), Ok(()));
        let tori = faces_where(&body, is_torus);
        assert_eq!(tori.len(), 1, "a full revolve's wall is one face");
        for f in tori {
            let geom::Surface::Torus { frame, ring, .. } = *surface(&body, f) else {
                unreachable!()
            };
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let center = frame.origin();
            assert!(center.distance(Point3::origin()) < 1e-12);
            assert!((major_radius - MAJOR).abs() < 1e-12);
            assert!((minor_radius - MINOR).abs() < 1e-12);
        }
    }
    let (a, b) = (half(1.0, Handle::Torus), half(-1.0, Handle::Torus));
    for body in [&a, &b] {
        let mut m = (**body).clone();
        let out = m.merge_coplanar_faces(Tol::witness()).unwrap();
        assert!(out.groups.is_empty(), "no planar wall is split: {out:?}");
    }
    let r = topo::union(&a, &b, Tol::witness());
    assert!(
        !matches!(r, Err(BooleanError::NonMaximalFaces { .. })),
        "F7 does not answer on the halves as built: {r:?}"
    );
}

// -------------------------------------------------------------------
// Door 1: the operand gate admits the torus.
// -------------------------------------------------------------------

/// **The KIND roster has a torus, and the gate admits it in every
/// variant of the union**: a waist face against the other half's
/// joint disc, boxes overlapping, is no `CurvedPairUnsupported` at the
/// gate.
///
/// The waists are one carrier by margin, so the boolean glues them as
/// the continuation they are, and the union builds
/// (`the_torus_waisted_union_builds_like_the_cylinder_control`).
#[test]
fn the_operand_gate_admits_the_torus_and_the_pair_glues() {
    let (a, b) = (half(1.0, Handle::Torus), half(-1.0, Handle::Torus));
    let built = topo::union(&a, &b, Tol::witness());
    assert!(
        !matches!(built, Err(BooleanError::CurvedPairUnsupported { .. })),
        "the gate must admit the torus: {built:?}"
    );
}

// -------------------------------------------------------------------
// Door 2: the carrier-identity rung, before the sampled clearance.
// -------------------------------------------------------------------

/// **What the sampled enclosure says about the waist's seam meridian,
/// and why it cannot be the rung that decides.** The meridian lies ON
/// the other half's waist carrier — the residual is identically zero
/// along it — but the arc's sampled enclosure is `±charge` about that
/// zero, and the carrier's harmonic one is wider still, so the folded
/// one-sidedness margin is `−charge`: 1.73e-5 m here, definitely
/// negative at every eps row the run matrix draws. The glued-cover
/// rung needs a `Zero`, so on the enclosures alone the covered pair
/// could never reach it. The carrier-identity rung answers first.
#[test]
fn the_waist_meridian_reads_definitely_negative_on_the_sampled_enclosure() {
    let (a, b) = (half(1.0, Handle::Torus), half(-1.0, Handle::Torus));
    let mut meridians = 0;
    for (_, e) in a.edges() {
        let c = a.get_curve_geom(e.curve).unwrap().certified().unwrap();
        let geom::Curve3::Circle(conic_k) = *c.carrier() else {
            continue;
        };
        let radius = conic_k.radius();
        if (radius - MINOR).abs() > 1e-12 {
            continue;
        }
        meridians += 1;
        let (t0, t1) = c.params();
        for fb in faces_where(&b, is_torus) {
            let s = surface(&b, fb);
            let (lo, hi) = geom_brep::circle_residual_extremes(
                s,
                &geom::Circle::new(conic_k.frame(), geom_core::Size::fixture(radius)),
            )
            .unwrap();
            let (arc_lo, arc_hi) = geom_brep::circle_arc_residual_range(
                s,
                &geom::Circle::new(conic_k.frame(), geom_core::Size::fixture(radius)),
                t0,
                t1,
            )
            .unwrap();
            let margin = (lo.max(-hi)).max(arc_lo.max(-arc_hi));
            assert!(
                (margin + 1.733_498_408_828_498e-5).abs() < 1e-12,
                "the folded margin is the chord-dip charge: {margin}"
            );
            assert!(
                margin < -band().escalate(),
                "and it is definitely negative at this run's band: {margin}"
            );
        }
    }
    assert_eq!(meridians, 1, "the waist carries its one seam meridian");
}

/// **The glued waists pass the crossing layer.** With both waist pairs
/// glued as continuations, the seam meridian reaches the glued-cover
/// rung through the carrier identity, and neither the circle rung's
/// frontier nor its escalation is what the union answers: it builds.
#[test]
fn the_glued_waists_pass_the_circle_rung() {
    let r = t2(Handle::Torus);
    assert!(
        matches!(r, Ok(topo::BooleanResult::Body(_))),
        "the carrier-identity rung must carry the glued waists past the circle rung: {:?}",
        r.err()
    );
}

// -------------------------------------------------------------------
// Door 3: face containment on a torus face.
// -------------------------------------------------------------------

/// A point on the upper waist at azimuth `alpha` about `y` and profile
/// angle `theta` (`0` at the joint circle, `π/2` at the bell), pushed
/// `off` metres along the tube's outward normal.
fn waist_point(alpha: f64, theta: f64, off: f64, sign: f64) -> Point3<f64> {
    let (st, ct) = theta.sin_cos();
    let rho = MAJOR - (MINOR + off) * ct;
    let y = sign * (MINOR + off) * st;
    let (sa, ca) = alpha.sin_cos();
    Point3::new(rho * ca, y, rho * sa)
}

/// **The waist face holds its band, and nothing else.** Every point
/// sampled strictly inside the upper waist, at every azimuth, is `In`
/// A's one waist face; its mirror image below the joint plane — the SAME
/// carrier, outside the face's minor window — is `Out`; and a point a
/// millimetre off the tube is `Out` at the carrier test. A containment
/// that answered on the wrong side of the window puts a mirror point in
/// the face, and one that read the azimuth as trimmed leaves a waist
/// point out of it.
#[test]
fn the_waist_face_holds_its_band_under_face_containment() {
    let a = half(1.0, Handle::Torus);
    let tori = faces_where(&a, is_torus);
    assert_eq!(tori.len(), 1, "a full revolve's waist is one face");
    let at = |f, p| {
        topo::curved_face_containment(&a, f, p, band())
            .expect("containment decides without escalating")
    };
    for k in 0..12 {
        let alpha = 0.1 + f64::from(k) * core::f64::consts::TAU / 12.0;
        for theta in [0.2, 0.7, 1.3] {
            let p = waist_point(alpha, theta, 0.0, 1.0);
            let verdicts: Vec<_> = tori.iter().map(|&f| at(f, p)).collect();
            let ins = verdicts
                .iter()
                .filter(|v| **v == Some(FaceContainment::In))
                .count();
            let outs = verdicts
                .iter()
                .filter(|v| **v == Some(FaceContainment::Out))
                .count();
            assert_eq!(
                (ins, outs),
                (1, 0),
                "alpha {alpha}, theta {theta}: {verdicts:?}"
            );
            for q in [
                waist_point(alpha, theta, 0.0, -1.0),
                waist_point(alpha, theta, 1e-3, 1.0),
            ] {
                for &f in &tori {
                    assert_eq!(
                        at(f, q),
                        Some(FaceContainment::Out),
                        "{q:?} is in no waist face"
                    );
                }
            }
        }
    }
}

// -------------------------------------------------------------------
// The line × torus crossing, on a donut.
// -------------------------------------------------------------------

fn donut() -> AtRestBody<f64> {
    let vp = validated(vec![revolve_common::donut_profile()]);
    let donut = revolve(&vp, axis_y(), Revolution::Full, Tol::witness())
        .expect("the donut revolves")
        .body;
    finished("the donut", donut, Tol::witness())
}

/// **A segment through the tube is pierced at both quartic roots, one
/// in each half of the donut.** The bar runs along `z` at `y ≈ 0.3`,
/// from the hole (`z = 1`) to beyond the ring (`z = 3`): both ends are
/// OUTSIDE the tube, so each of its four long edges is a
/// `(Positive, Positive)` span whose residual dips through the tube —
/// the belly the cylinder's convex bound covers and the torus's
/// non-convex residual does not. The certified quartic finds both
/// roots; each edge is split once in the donut's inner face and once
/// in its outer face, so the sweep mints eight fragments. A missed root
/// mints fewer; a skipped belly mints none.
#[test]
fn a_segment_through_the_tube_is_pierced_at_both_quartic_roots() {
    let d = donut();
    let b = bar((-0.05, 0.05), (0.25, 0.35), (1.0, 3.0));
    let original: Vec<_> = b.edges().map(|(k, _)| k).collect();
    let (_, b_on_a) =
        topo::sweep_traces(&d, &b, topo::SweepStrategy::Realized, None, Tol::witness())
            .expect("the sweep completes on a transverse bar");
    let mut minted: Vec<_> = b_on_a
        .accepted()
        .iter()
        .map(|&(e, _)| e)
        .filter(|e| !original.contains(e))
        .collect();
    minted.sort();
    minted.dedup();
    assert_eq!(
        minted.len(),
        8,
        "two pierces on each of four edges: {b_on_a:?}"
    );
    let pierced: std::collections::BTreeSet<_> =
        b_on_a.accepted().iter().map(|&(_, f)| f).collect();
    assert_eq!(
        pierced,
        d.faces().map(|(k, _)| k).collect(),
        "both donut faces are pierced"
    );
}

/// **A chord across the hole is pierced, not passed, and the chord
/// between the pierces passes the face it does not meet.** The bar runs
/// along `z` through the hole with both ends INSIDE the tube: a
/// `(Negative, Negative)` span, which a convex residual would clear at
/// its endpoints and a torus's does not — the line leaves the tube,
/// runs through the hole and re-enters, both times through the donut's
/// INNER face. The quartic splits each long edge at both roots, so the
/// sweep mints eight fragments.
///
/// The middle fragment of each edge is a chord with both ends on the
/// carrier, and it is also tested against the donut's OUTER face, whose
/// box spans the hole. There the `(Zero, Zero)` arm gets
/// `NoInterior` from the quartic and both ends certified `Elsewhere` by
/// the chart trim: the chord meets the outer face nowhere, so it is no
/// event there. Nothing lands on the outer face — a chord recorded
/// against it would be an incidence that does not exist.
///
/// The union passes the join, and stops where the result's volume does
/// not read the inner face's ring (`germ_plane_torus_spiric` holds the
/// pose's six ops).
#[test]
fn a_chord_across_the_hole_is_pierced_not_passed() {
    let d = donut();
    let b = bar((-0.1, 0.1), (-0.1, 0.1), (-2.0, 2.0));
    let original: Vec<_> = b.edges().map(|(k, _)| k).collect();
    let (_, b_on_d) =
        topo::sweep_traces(&d, &b, topo::SweepStrategy::Realized, None, Tol::witness())
            .expect("the chord between the pierces is no event on the face it misses");
    let mut minted: Vec<_> = b_on_d
        .accepted()
        .iter()
        .map(|&(e, _)| e)
        .filter(|e| !original.contains(e))
        .collect();
    minted.sort();
    minted.dedup();
    assert_eq!(
        minted.len(),
        8,
        "two pierces on each of four edges: {b_on_d:?}"
    );
    // The inner face holds the point of the tube nearest the axis, a
    // quarter-turn off the seam meridian.
    let inner: Vec<_> = faces_where(&d, is_torus)
        .into_iter()
        .filter(|&f| {
            topo::curved_face_containment(&d, f, Point3::new(0.0, 0.0, 1.5), band())
                .is_ok_and(|c| c == Some(FaceContainment::In))
        })
        .collect();
    assert_eq!(inner.len(), 1, "the donut has one inner face");
    let pierced: std::collections::BTreeSet<_> =
        b_on_d.accepted().iter().map(|&(_, f)| f).collect();
    assert_eq!(
        pierced,
        inner.iter().copied().collect(),
        "every event lands on the inner face; the chords record nothing on the outer one"
    );
    // Its result keeps a torus face holding a ring the spiric ovals
    // bound, which the spiric wall lane reads; `germ_plane_torus_spiric`'s
    // B1 holds the union to its oracle.
    assert_eq!(
        torus_door(topo::BooleanOp::Union, &d, &b),
        Ok(TorusDoor::Built),
        "the union passes the join and builds"
    );
}

/// **A chord whose ends are the bar's own corners records on the face
/// that holds them, and on no other.** A `0.2`-square bar across the
/// hole, cut to the length that puts all eight corners ON the donut's
/// inner face (by the torus's `x ↦ −x`, `y ↦ −y` symmetry, one corner
/// on the tube puts all of them there). Every edge of the bar is then a
/// `(Zero, Zero)` span: the long edges cross the hole; of the end
/// squares' edges, the two along `x` dip toward the axis, out of the
/// tube into the hole, and the two along `y` keep a constant `ρ` and run
/// INSIDE the tube; and no quartic root lies strictly inside any of
/// them. (The lens those inside edges bound is what the union cannot
/// yet see: `work/germ/torus-face-meeting-a-partner-only-in-an-interior-loop-while-crossings-exist-elsewhere`.) Against the inner face each edge's
/// corners are `In`, so every edge records there, and those records are
/// the only place the corners' incidences come from. Against the outer
/// face every corner is certified `Elsewhere`, so nothing lands there.
#[test]
fn a_bar_with_its_corners_on_the_inner_face_records_there_and_nowhere_else() {
    let d = donut();
    let (half_w, big_r, r) = (0.1_f64, 2.0_f64, 0.5_f64);
    // ρ at a corner is the inner equator's side of the tube at height
    // `y = ±half_w`: `(ρ − R)² + half_w² = r²`.
    let rho = big_r - (r * r - half_w * half_w).sqrt();
    let z = (rho * rho - half_w * half_w).sqrt();
    let b = bar((-half_w, half_w), (-half_w, half_w), (-z, z));
    let inner: Vec<_> = faces_where(&d, is_torus)
        .into_iter()
        .filter(|&f| {
            topo::curved_face_containment(&d, f, Point3::new(0.0, 0.0, 1.5), band())
                .is_ok_and(|c| c == Some(FaceContainment::In))
        })
        .collect();
    assert_eq!(inner.len(), 1, "the donut has one inner face");
    let (_, b_on_d) =
        topo::sweep_traces(&d, &b, topo::SweepStrategy::Realized, None, Tol::witness())
            .expect("a chord between two corners on the inner face is no event on the outer");
    let recorded: std::collections::BTreeSet<_> =
        b_on_d.accepted().iter().map(|&(e, _)| e).collect();
    assert_eq!(
        recorded,
        b.edges().map(|(k, _)| k).collect(),
        "every edge of the bar records its corners: {b_on_d:?}"
    );
    assert!(
        b_on_d.accepted().iter().all(|&(_, f)| f == inner[0]),
        "every record lands on the inner face: {b_on_d:?}"
    );
}

/// **The chord rule is kind-generic, and a cylinder reaches it too.** A
/// wall split into THREE faces (seams at 0°, 120° and 240°) and a thin
/// rod through it at mid-height, pierced at 60° and at 180°: the two
/// pierces land in two different faces, and the chord between them is
/// tested against the THIRD, whose box it grazes along the 180°
/// diameter. Both ends are outside that face's window, and the
/// quadratic's two roots are the pierces themselves, so the chord meets
/// the third face nowhere: no event there, and nothing recorded on it.
#[test]
fn a_cylinder_chord_passes_the_wall_face_it_does_not_meet() {
    let cyl = three_face_cylinder();
    let walls = faces_where(&cyl, |s| matches!(s, geom::Surface::Cylinder { .. }));
    assert_eq!(walls.len(), 3, "the wall is split into three faces");
    let at = |deg: f64| {
        let t = deg.to_radians();
        Point3::new(t.cos(), t.sin(), 1.0)
    };
    let third: Vec<_> = walls
        .iter()
        .copied()
        .filter(|&f| {
            topo::curved_face_containment(&cyl, f, at(300.0), band())
                .is_ok_and(|c| c == Some(FaceContainment::In))
        })
        .collect();
    assert_eq!(third.len(), 1, "one wall face holds 300°");
    let (p60, p180) = (at(60.0), at(180.0));
    let rod = framed_bar(p60, p180 - p60, -0.5, 2.2, 0.02);
    let (_, rod_on_cyl) = topo::sweep_traces(
        &cyl,
        &rod,
        topo::SweepStrategy::Realized,
        None,
        Tol::witness(),
    )
    .expect("the chord is no event on the face it misses");
    let pierced: std::collections::BTreeSet<_> =
        rod_on_cyl.accepted().iter().map(|&(_, f)| f).collect();
    assert_eq!(
        pierced.len(),
        2,
        "the rod is pierced in the two faces holding 60° and 180°: {rod_on_cyl:?}"
    );
    assert!(
        !pierced.contains(&third[0]),
        "nothing lands on the wall face the rod never meets: {rod_on_cyl:?}"
    );
    assert!(
        rod_on_cyl.examined().iter().any(|&(_, f)| f == third[0]),
        "the third face must be examined, or this row tests nothing: {rod_on_cyl:?}"
    );
}

/// **The relaxation opens the cylinder body it should.** The same rod
/// through the three-face wall, under every op: the chord is no event on
/// the third face, the rod's pierces mint rings in the two walls it
/// meets, the rings join, and every op builds to its closed form. The
/// rod is a horizontal square bar of half-width `h` whose axis runs
/// `c = ½` from the cylinder's, so each horizontal offset `w` across it
/// holds a chord of length `2√(1 − (c + w)²)` at every height.
#[test]
fn a_three_face_cylinder_rod_builds_under_every_op() {
    let cyl = three_face_cylinder();
    let at = |deg: f64| {
        let t = deg.to_radians();
        Point3::new(t.cos(), t.sin(), 1.0)
    };
    let (p60, p180) = (at(60.0), at(180.0));
    let (t0, t1, width) = (-0.5, 2.2, 0.02);
    let rod = finished(
        "the rod",
        framed_bar(p60, p180 - p60, t0, t1, width),
        Tol::witness(),
    );
    let (h, c) = (width / 2.0, 0.5);
    let chord_integral = |y: f64| y * (1.0 - y * y).sqrt() + y.asin();
    let shared = 2.0 * h * (chord_integral(c + h) - chord_integral(c - h));
    let (v_cyl, v_rod) = (2.0 * core::f64::consts::PI, width * width * (t1 - t0));
    for (what, r, truth) in [
        (
            "∪",
            topo::union(&cyl, &rod, Tol::witness()),
            v_cyl + v_rod - shared,
        ),
        ("∩", topo::intersect(&cyl, &rod, Tol::witness()), shared),
        (
            "cyl ∖ rod",
            topo::subtract(&cyl, &rod, Tol::witness()),
            v_cyl - shared,
        ),
        (
            "rod ∖ cyl",
            topo::subtract(&rod, &cyl, Tol::witness()),
            v_rod - shared,
        ),
    ] {
        let out = r.unwrap_or_else(|e| panic!("{what}: refused {e:?}"));
        let body = &out.body().unwrap_or_else(|| panic!("{what}: empty")).body;
        assert_eq!(
            topo::validate_geometric(body, Tol::witness()),
            Ok(()),
            "{what}: tier 3"
        );
        let v = topo::test_support::pinned_volume("the measured body", body, Tol::witness()).volume;
        assert!(
            (v - truth).abs() <= 1e-12 * truth.max(1.0),
            "{what}: volume {v} against the closed form {truth}"
        );
    }
}

/// A radius-1 cylinder about `z`, two metres tall, its wall split into
/// three faces by seams at 0°, 120° and 240°.
fn three_face_cylinder() -> AtRestBody<f64> {
    let bulge = (std::f64::consts::PI / 6.0).tan();
    let s = 3f64.sqrt() / 2.0;
    let lp = bulge_loop(vec![
        (Point2::new(1.0, 0.0), bulge),
        (Point2::new(-0.5, s), bulge),
        (Point2::new(-0.5, -s), bulge),
    ]);
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the three-arc circle validates");
    let cylinder = sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: 2.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the cylinder extrudes")
    .body;
    finished("the three-face cylinder", cylinder, Tol::witness())
}

// -------------------------------------------------------------------
// Door 4, the sector walk, and where the union stops.
// -------------------------------------------------------------------

/// **Past every torus door, the union builds, as the cylinder-handled
/// dumbbell does.** The torus-waisted union used to refuse
/// `CurvedBooleanUnsupported { kind: Torus }` at the sector walk; with
/// the torus arm it reaches the chord join. The joint's seam
/// semicircles are edges of both halves, and each section segment along
/// one names that edge on both operands at both of its ends, so the
/// join matches them; at their edge-edge sites each half folds the seam
/// by its own membership (the one fold rule), and each half's chord is
/// a copy of its own semicircle, so neither the torus×plane section
/// frame nor the face pair the germ was recorded against is read. The
/// union is the two halves, which only touch: `vol(a) + vol(b)`, sound
/// at every tier (`dumbbell-joint-union-leaves-four-loose-ends`, JOIN, closed by PR 3790).
#[test]
fn the_torus_waisted_union_builds_like_the_cylinder_control() {
    for handle in [Handle::Torus, Handle::Cylinder] {
        let (a, b) = (half(1.0, handle), half(-1.0, handle));
        let want = [&a, &b]
            .map(|h| {
                topo::test_support::pinned_volume("the measured body", h, Tol::witness()).volume
            })
            .iter()
            .sum::<f64>();
        let r = t2(handle).unwrap_or_else(|e| panic!("{handle:?}: the dumbbell builds: {e:?}"));
        let bb = r.body().unwrap_or_else(|| panic!("{handle:?}: a body"));
        assert_eq!(
            topo::validate_closed(&bb.body),
            Ok(()),
            "{handle:?}: tier 2"
        );
        assert_eq!(
            topo::validate_geometric(&bb.body, Tol::witness()),
            Ok(()),
            "{handle:?}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&bb.body, bb.contacts(), Tol::witness()),
            Ok(()),
            "{handle:?}: tier 3′"
        );
        assert!(
            topo::validate_geometric_certificate(&bb.body, Tol::witness()).is_ok(),
            "{handle:?}: the at-rest certificate"
        );
        let v =
            topo::test_support::pinned_volume("the measured body", &bb.body, Tol::witness()).volume;
        assert!(
            (v - want).abs() < 1e-9,
            "{handle:?}: the halves only touch, so the union is their sum: {v} against {want}"
        );
        // The waists' seam is a recorded curved skip, the planar
        // continuation none (both halves' discs are consumed).
        sweep::test_support::assert_legal_operand(
            &format!("{handle:?} dumbbell"),
            &bb.body,
            Tol::witness(),
        );
    }
}

// -------------------------------------------------------------------
// A certified root the landing point contradicts keeps the door.
// -------------------------------------------------------------------

/// **A bar through the tube is never answered as disjoint.** A near-
/// perpendicular pose puts a certified quartic root a hair off the
/// tube, and the landing point then reads definitely OFF the carrier.
/// That used to be taken for "outside this face's trim", the root was
/// stepped over, and the union came back as an assembly of two solids
/// that overlap. Whatever the band does with this pose, it must not
/// be that: it refuses, or seams the two into one valid solid.
#[test]
fn a_near_perpendicular_bar_through_the_tube_never_comes_back_disjoint() {
    let d = geom_core::Vec3::new(
        -0.990_360_666_876_138_8,
        1.376_996_009_986_983_2e-4,
        0.138_512_564_568_957,
    )
    .normalize();
    let o = Point3::new(
        -2.109_637_800_205_744_5,
        0.170_221_792_550_834_86,
        1.920_645_887_674_835_4,
    );
    // A square narrower than a hundred ε is not a valid profile at the
    // run's band, so the thinnest bar is taken only where it is one.
    let floor = 100.0 * Tol::witness().get().eps;
    for w in [1e-6, 1e-3].into_iter().filter(|&w| w > floor) {
        let b = finished("the bar", framed_bar(o, d, -4.6, -0.1, w), Tol::witness());
        if let Ok(r) = topo::union(&donut(), &b, Tol::witness()) {
            let body = r.body();
            assert_eq!(
                body.map(|x| x.kind),
                Some(topo::BooleanResultKind::Seamed),
                "a bar through the tube is not disjoint (w = {w})"
            );
            if let Some(x) = body {
                assert_eq!(
                    topo::validate_geometric(&x.body, Tol::witness()),
                    Ok(()),
                    "the seamed union is valid (w = {w})"
                );
            }
        }
    }
}

/// **A rod lying inside the tube is crossed twice, and never passed
/// silently.** Its span leaves and re-enters the tube, so the sweep
/// either accepts a crossing or refuses; and whatever the union
/// answers, it is not two solids side by side.
#[test]
fn a_rod_inside_the_tube_is_not_passed_silently() {
    let d = donut();
    let rod = framed_bar(
        Point3::new(
            -1.647_779_393_496_495_5,
            0.270_473_450_406_354_4,
            1.497_185_557_815_917,
        ),
        geom_core::Vec3::new(
            -0.980_697_285_232_897,
            7.766_907_203_911_848e-5,
            -0.195_532_167_952_848_92,
        ),
        -3.6,
        4.5,
        // The pose's own width, raised to a valid profile at a coarse
        // run band (a square must stand clear of a hundred ε).
        1e-5_f64.max(200.0 * Tol::witness().get().eps),
    );
    let rod = finished("the rod", rod, Tol::witness());
    if let Ok((_, on_d)) = topo::sweep_traces(
        &d,
        &rod,
        topo::SweepStrategy::Realized,
        None,
        Tol::witness(),
    ) {
        assert!(
            !on_d.accepted().is_empty(),
            "the rod crosses the tube twice"
        );
    }
    if let Ok(r) = topo::union(&d, &rod, Tol::witness()) {
        assert!(!matches!(
            r.body().expect("non-empty").kind,
            topo::BooleanResultKind::Assembly
        ));
    }
}

/// **A grazing line keeps the door.** A rod along `y` whose edge
/// touches the donut's outer equator at one point — a double root, a
/// root count the quartic cannot certify — must refuse typed at the
/// crossing layer. An uncertain count read as a miss would pass the
/// rod as clear.
#[test]
fn a_rod_grazing_the_outer_equator_refuses_at_the_crossing_layer() {
    let d = donut();
    let rod = bar((-1e-3, 0.0), (-1.0, 1.0), (2.5, 2.501));
    let err = topo::sweep_traces(
        &d,
        &rod,
        topo::SweepStrategy::Realized,
        None,
        Tol::witness(),
    )
    .expect_err("a tangent line has no certified root count");
    assert!(
        matches!(
            err,
            BooleanError::CurvedPierceUnsupported {
                operand: topo::Operand::B,
                ..
            }
        ),
        "the grazing edge keeps the crossing layer's door: {err:?}"
    );
}

/// **A tilted segment through the tube, off the midplane** — the
/// quartic's FERRARI arm (`e = d·a ≠ 0`, so the odd coefficient is
/// definite and the resolvent cubic is solved), where every row above
/// runs the biquadratic arm. The bar climbs from the hole to beyond the
/// ring; each of its four long edges crosses the inner half and the
/// outer half once, so the sweep mints eight fragments.
#[test]
fn a_tilted_segment_through_the_tube_is_pierced_on_the_ferrari_arm() {
    let d = donut();
    let dir = geom_core::Vec3::new(0.0, 0.3, 1.0).normalize();
    let b = framed_bar(Point3::new(0.0, 0.25, 2.0), dir, -1.0, 1.0, 0.02);
    let original: Vec<_> = b.edges().map(|(k, _)| k).collect();
    let (_, b_on_d) =
        topo::sweep_traces(&d, &b, topo::SweepStrategy::Realized, None, Tol::witness())
            .expect("the sweep completes on the tilted bar");
    let mut minted: Vec<_> = b_on_d
        .accepted()
        .iter()
        .map(|&(e, _)| e)
        .filter(|e| !original.contains(e))
        .collect();
    minted.sort();
    minted.dedup();
    assert_eq!(
        minted.len(),
        8,
        "two pierces on each of four edges: {b_on_d:?}"
    );
}

// -------------------------------------------------------------------
// A torus face that meets a partner with no crossing events.
// -------------------------------------------------------------------

/// **A torus poking through a slab face is not an assembly.** The slab
/// cuts a closed oval off the donut's outer equator that touches no
/// edge of either body, so the crossing layer sees nothing and the
/// pipeline falls to the no-crossings fallback, whose vertex probe
/// would call the two solids side by side. A torus face that may meet
/// the other operand there refuses typed.
#[test]
fn a_torus_poking_through_a_slab_face_is_not_an_assembly() {
    let d = donut();
    let slab = bar((-0.8, 0.8), (-0.4, 0.4), (2.45, 3.0));
    match topo::union(&d, &slab, Tol::witness()) {
        Err(e) => assert!(
            matches!(e, BooleanError::FallbackExtentUnsupported { .. }),
            "the fallback refuses the torus's reach typed: {e:?}"
        ),
        Ok(r) => {
            let b = r.body().expect("non-empty");
            assert!(
                !matches!(b.kind, topo::BooleanResultKind::Assembly),
                "overlapping shells returned as an assembly"
            );
        }
    }
}

/// **The no-crossings guard holds against a curved partner too.** A cylinder
/// of radius 0.55 along `x` through `(0, 0, 3)` dips into the donut's
/// outer equator at the top of the ring: the two walls meet in a closed
/// loop that touches no edge of either body, which no vertex probe can
/// see.
#[test]
fn a_cylinder_grazing_the_outer_equator_is_not_an_assembly() {
    let lp = bulge_loop(vec![
        (Point2::new(-0.55, 3.0), 1.0),
        (Point2::new(0.55, 3.0), 1.0),
    ]);
    let plane = profile::SketchPlane::from_frame(geom_core::RigidMotion::axes_yz(Point3::new(
        -1.0, 0.0, 0.0,
    )));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the circle validates");
    let cyl = sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: 2.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the cylinder extrudes")
    .body;
    let cyl = finished("the cylinder", cyl, Tol::witness());
    if let Ok(r) = topo::union(&donut(), &cyl, Tol::witness()) {
        assert!(
            !matches!(
                r.body().expect("non-empty").kind,
                topo::BooleanResultKind::Assembly
            ),
            "overlapping shells returned as an assembly"
        );
    }
}

/// **And against another torus.** Two donuts four point nine metres
/// apart along `z` overlap near the tops of both rings, in an oval
/// interior to both outer faces.
#[test]
fn two_tori_meeting_in_an_oval_are_not_an_assembly() {
    use geom_core::{Affine3, Mat3, Vec3};
    let d = donut();
    let far = topo::transform_rigid(
        &d,
        &geom_core::test_support::rigid(
            &Affine3::from_parts(Mat3::identity(), Vec3::new(0.0, 0.0, 4.9)),
            Tol::witness(),
        ),
    )
    .expect("the donut translates");
    let far = finished("the far donut", far, Tol::witness());
    if let Ok(r) = topo::union(&d, &far, Tol::witness()) {
        assert!(
            !matches!(
                r.body().expect("non-empty").kind,
                topo::BooleanResultKind::Assembly
            ),
            "overlapping shells returned as an assembly"
        );
    }
}

/// **The crossing layer itself, not the union behind it.** On the
/// near-perpendicular bar and the rod, a certified root the landing
/// test puts off the tube must keep the crossing layer's door: the
/// sweep refuses, or it records the crossings. A clean sweep with no
/// event on the donut means a root was stepped over — which the union
/// would only catch one gate later, and only at some bands.
#[test]
fn the_sweep_never_steps_over_a_contradicted_torus_root() {
    let bar = geom_core::Vec3::new(
        -0.990_360_666_876_138_8,
        1.376_996_009_986_983_2e-4,
        0.138_512_564_568_957,
    );
    let rod = geom_core::Vec3::new(
        -0.980_697_285_232_897,
        7.766_907_203_911_848e-5,
        -0.195_532_167_952_848_92,
    );
    let floor = 200.0 * Tol::witness().get().eps;
    let poses = [
        (
            Point3::new(
                -2.109_637_800_205_744_5,
                0.170_221_792_550_834_86,
                1.920_645_887_674_835_4,
            ),
            bar,
            -4.6,
            -0.1,
            1e-3_f64,
        ),
        (
            Point3::new(
                -1.647_779_393_496_495_5,
                0.270_473_450_406_354_4,
                1.497_185_557_815_917,
            ),
            rod,
            -3.6,
            4.5,
            1e-5_f64.max(floor),
        ),
    ];
    for (o, d, t0, t1, w) in poses {
        let b = framed_bar(o, d, t0, t1, w);
        if let Ok((_, on_d)) = topo::sweep_traces(
            &donut(),
            &b,
            topo::SweepStrategy::Realized,
            None,
            Tol::witness(),
        ) {
            assert!(
                !on_d.accepted().is_empty(),
                "the edges cross the tube, so a clean sweep stepped over a root"
            );
        }
    }
}

/// **A cube in the donut's hole answers** (the retired extent gate's
/// known conservative refusal). It touches nothing, but the outer face's
/// box spans the hole; the section certificate reads each pair's section
/// instead — the cube's side planes cut the torus in two `(0,1)` ovals,
/// its caps in two parallels, all essential on a torus face that
/// describes (W2) — so the no-crossings fallback answers the disjoint
/// union. Red against the blanket gate kept.
#[test]
fn a_cube_in_the_donuts_hole_answers_the_disjoint_union() {
    let (d, cube) = (donut(), bar((-0.5, 0.5), (-0.25, 0.25), (-0.5, 0.5)));
    let r = topo::union(&d, &cube, Tol::witness()).expect("the cube stands clear of the donut");
    let b = &r.body().expect("non-empty").body;
    let vol = |x: &Body<f64>| {
        topo::test_support::pinned_volume(
            "the volume integrates",
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(x),
                Tol::witness(),
            ),
            Tol::witness(),
        )
        .volume
    };
    let want = std::f64::consts::PI.powi(2) + 0.5;
    assert!(
        (vol(b) - want).abs() <= 1e-9 * want,
        "{} against {want}",
        vol(b)
    );
    assert!((vol(&d) + vol(&cube) - want).abs() <= 1e-9 * want);
    for (q, want) in [
        (Point3::new(0.0, 0.0, 0.0), true),
        (Point3::new(2.0, 0.0, 0.0), true),
        (Point3::new(1.0, 0.0, 0.0), false),
    ] {
        assert!(
            matches!(
                (topo::point_in_solid(b, q, band(), Tol::witness()), want),
                (Ok(topo::SolidContainment::In), true) | (Ok(topo::SolidContainment::Out), false)
            ),
            "{q:?}"
        );
    }
}

// -------------------------------------------------------------------
// ∖ and ∩ through the same doors.
// -------------------------------------------------------------------

/// **The cube in the hole under ∖ and ∩, both orders.** The section
/// certificate that answers its union answers these: `donut ∖ cube` is
/// the donut (`π²`), `cube ∖ donut` the cube (`0.5`), `donut ∩ cube`
/// empty — each result valid at tier 3 and placing the witnesses where
/// the operands do.
#[test]
fn a_cube_in_the_donuts_hole_answers_subtract_and_intersect() {
    let (d, cube) = (donut(), bar((-0.5, 0.5), (-0.25, 0.25), (-0.5, 0.5)));
    let vol = |x: &Body<f64>| {
        topo::test_support::pinned_volume(
            "the volume integrates",
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(x),
                Tol::witness(),
            ),
            Tol::witness(),
        )
        .volume
    };
    // (the cube's centre, the tube's spine, the hole beside the cube)
    let q = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    ];
    for (what, r, want, inside) in [
        (
            "donut ∖ cube",
            topo::subtract(&d, &cube, Tol::witness()),
            std::f64::consts::PI.powi(2),
            [false, true, false],
        ),
        (
            "cube ∖ donut",
            topo::subtract(&cube, &d, Tol::witness()),
            0.5,
            [true, false, false],
        ),
    ] {
        let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let b = &r.body().expect("non-empty").body;
        assert_eq!(
            topo::validate_geometric(b, Tol::witness()),
            Ok(()),
            "{what}"
        );
        assert!(
            (vol(b) - want).abs() <= 1e-9 * want,
            "{what}: {} against {want}",
            vol(b)
        );
        for (&x, want) in q.iter().zip(inside) {
            assert!(
                matches!(
                    (topo::point_in_solid(b, x, band(), Tol::witness()), want),
                    (Ok(topo::SolidContainment::In), true)
                        | (Ok(topo::SolidContainment::Out), false)
                ),
                "{what} at {x:?}"
            );
        }
    }
    assert!(
        matches!(
            topo::intersect(&d, &cube, Tol::witness()),
            Ok(topo::BooleanResult::Empty)
        ),
        "donut ∩ cube is empty"
    );
}

/// **∖ and ∩ reach the doors ∪ does, both orders.** With the torus on
/// the roster every op reads, a subtract or an intersect over the fixtures above
/// reaches the same doors as their unions:
///
/// - the near-perpendicular bar's tilted faces cut general spiric
///   quartics, which the section value marches, and each op builds a
///   valid body within the bar's volume of its minuend, or stops at the
///   crossing layer's pierce door where the run's band puts its root
///   there; the bar less the donut stops at the piece sort, which reads
///   no torus face a marched edge trims; the belly bar and the chord across the hole pass the join
///   and build their bodies (`germ_plane_torus_spiric` holds them to
///   the truth);
/// - the slab's face-interior oval is a certified interior loop
///   (R-loop), and so is the bite a cylinder grazing the outer equator
///   takes out of the tube (its axis square to the torus's, its trace
///   sunk `0.05` into the tube circle), and so is the oval two tori side
///   by side cut, level tubes whose node stands beyond the section's
///   triangle;
/// - the dumbbell's halves touch across the joint disc, their waists on
///   one torus: the section pass defers the waist pair, and the halves'
///   sides (each `Out` the other) answer it, so each difference is its
///   minuend and the intersection nothing.
///
/// The slab, the two tori and the grazing cylinder refuse.
#[test]
fn subtract_and_intersect_reach_the_doors_union_does() {
    use geom_core::{Affine3, Mat3, Vec3};
    let d = donut();
    let near = framed_bar(
        Point3::new(
            -2.109_637_800_205_744_5,
            0.170_221_792_550_834_86,
            1.920_645_887_674_835_4,
        ),
        Vec3::new(
            -0.990_360_666_876_138_8,
            1.376_996_009_986_983_2e-4,
            0.138_512_564_568_957,
        ),
        -4.6,
        -0.1,
        1e-3,
    );
    let near = finished("the near-perpendicular bar", near, Tol::witness());
    // Whether the bar passes the join and builds by `torus_door`;
    // otherwise its faces cut general spiric quartics, and it builds or
    // its root falls to the pierce door.
    for (name, b, passes) in [
        ("near-perpendicular bar", near, false),
        (
            "belly bar",
            bar((-0.05, 0.05), (0.25, 0.35), (1.0, 3.0)),
            true,
        ),
        (
            "chord across the hole",
            bar((-0.1, 0.1), (-0.1, 0.1), (-2.0, 2.0)),
            true,
        ),
    ] {
        if passes {
            use topo::BooleanOp::{Intersect, Subtract};
            for (op, door) in [
                ("A ∖ B", torus_door(Subtract, &d, &b)),
                ("B ∖ A", torus_door(Subtract, &b, &d)),
                ("A ∩ B", torus_door(Intersect, &d, &b)),
            ] {
                assert!(
                    matches!(door, Ok(TorusDoor::Built)),
                    "{name}, {op}: {door:?}"
                );
            }
            continue;
        }
        // The bar's volume, `w²` over its length, bounds what any op
        // moves: each difference lies between its minuend less the bar
        // and its minuend, and ∩ under the bar.
        let (donut_v, bar_v) = (core::f64::consts::PI.powi(2), 1e-6 * 4.5);
        let (mut vols, mut pierce) = ([None; 3], 0);
        for (k, ((op, r), (lo, hi))) in subtract_both_orders_and_intersect(&d, &b)
            .into_iter()
            .zip([(donut_v - bar_v, donut_v), (0.0, bar_v), (0.0, bar_v)])
            .enumerate()
        {
            let r = match r {
                Err(BooleanError::CurvedPierceUnsupported { .. }) => {
                    pierce += 1;
                    continue;
                }
                // The piece sort's probe reads no torus face a marched
                // edge trims
                // (`work/inside/point-in-solid-refuses-a-torus-face-bounded-by-a-spline-chord.md`).
                Err(BooleanError::Pieces(topo::PieceSortError::Probe {
                    source: topo::PointInSolidError::PartialTorusFace { .. },
                    ..
                })) if op == "B ∖ A" => continue,
                r => r.unwrap_or_else(|e| panic!("{name}, {op}: {e:?}")),
            };
            let body = r
                .body()
                .unwrap_or_else(|| panic!("{name}, {op}: the bar crosses the tube"));
            assert_eq!(
                topo::validate_geometric(&body.body, Tol::witness()),
                Ok(()),
                "{name}, {op}: tier 3"
            );
            let v = topo::test_support::pinned_volume(op, &body.body, Tol::witness()).volume;
            let pad = 1e-9 * donut_v;
            assert!(
                v > lo - pad && v < hi + pad,
                "{name}, {op}: volume {v} outside [{lo}, {hi}]"
            );
            vols[k] = Some(v);
        }
        // The donut is its part outside the bar and its part inside.
        if let [Some(outside), _, Some(inside)] = vols {
            assert!(
                (outside + inside - donut_v).abs() < 1e-8 * donut_v,
                "{name}: vol(A ∖ B) + vol(A ∩ B) = {} against vol(A) = {donut_v}",
                outside + inside
            );
        }
        // Where the run's band leaves the pierce to the crossing layer
        // every op stops there; otherwise both ops on the donut build and
        // close the identity.
        assert!(
            pierce == 3 || matches!(vols, [Some(_), _, Some(_)]),
            "{name}: A ∖ B and A ∩ B build and close on the donut, got {vols:?}"
        );
    }
    let far = topo::transform_rigid(
        &d,
        &geom_core::test_support::rigid(
            &Affine3::from_parts(Mat3::identity(), Vec3::new(0.0, 0.0, 4.9)),
            Tol::witness(),
        ),
    )
    .expect("the donut translates");
    let far = finished("the far donut", far, Tol::witness());
    let cyl = {
        let lp = bulge_loop(vec![
            (Point2::new(-0.55, 3.0), 1.0),
            (Point2::new(0.55, 3.0), 1.0),
        ]);
        let plane = profile::SketchPlane::from_frame(geom_core::RigidMotion::axes_yz(Point3::new(
            -1.0, 0.0, 0.0,
        )));
        let vp = profile::Profile::new(plane, vec![lp])
            .validate(Tol::witness())
            .expect("the circle validates");
        let cyl = sweep::extrude(
            &vp,
            sweep::Extrusion::Distance {
                depth: 2.0,
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .expect("the cylinder extrudes")
        .body;
        finished("the grazing cylinder", cyl, Tol::witness())
    };
    let halves = (half(1.0, Handle::Torus), half(-1.0, Handle::Torus));
    for (name, a, b, says) in [
        (
            "slab",
            &d,
            &bar((-0.8, 0.8), (-0.4, 0.4), (2.45, 3.0)),
            "a closed loop interior to both faces",
        ),
        ("two tori", &d, &far, "a closed loop interior to both faces"),
        (
            "grazing cylinder",
            &d,
            &cyl,
            "a closed loop interior to both faces",
        ),
    ] {
        for (op, r) in subtract_both_orders_and_intersect(a, b) {
            let err = r.expect_err(op);
            let BooleanError::FallbackExtentUnsupported { what, .. } = &err else {
                panic!("{name}, {op}: the section pass refuses: {err:?}");
            };
            assert!(what.contains(says), "{name}, {op}: {what}");
        }
    }
    // The dumbbell's halves touch across the joint disc, their waists on
    // one torus meeting along its circle: each difference is its
    // minuend, and the intersection is nothing.
    let tol = Tol::witness();
    let vol = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("half", b, tol).volume;
    for (op, r) in subtract_both_orders_and_intersect(&halves.0, &halves.1) {
        let want = match op {
            "A ∖ B" => vol(&halves.0),
            "B ∖ A" => vol(&halves.1),
            _ => {
                assert!(
                    matches!(r, Ok(topo::BooleanResult::Empty)),
                    "dumbbell, {op}: nothing: {r:?}"
                );
                continue;
            }
        };
        let Ok(topo::BooleanResult::Body(bb)) = r else {
            panic!("dumbbell, {op}: the minuend: {r:?}");
        };
        assert_eq!(
            topo::validate_geometric(&bb.body, tol),
            Ok(()),
            "dumbbell, {op}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol),
            Ok(()),
            "dumbbell, {op}: tier 3′"
        );
        let v = vol(&bb.body);
        assert!(
            (v - want).abs() <= 1e-9 * want,
            "dumbbell, {op}: volume {v} against {want}"
        );
    }
}
