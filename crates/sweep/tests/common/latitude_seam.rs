//! **The same-surface latitude-seam fixtures** and the readers their
//! rows share. Two bodies: the drum whose top cap carries a latitude
//! ring (one plane in three faces, the ring between them — its two
//! half-circles are the plane's only `Chart` images with a non-zero `v`
//! channel), and the sphere authored as two
//! cocircular arcs (one sphere in four faces, a seam at `v = π/4`, cut
//! by hand as the revolve builds the arc run whole).
//! With them: the axial door's cavity of either, the meter the void
//! door's graft runs over a body, the evidence `shell` hands that
//! door, and a body's plane-chart images.
//!
//! Body authoring routes here ([`super`]'s rule). The three readers
//! ride with the bodies rather than beside [`super::orient`] because
//! none evaluates a surface — each reads a stored description, or
//! runs the kernel's own meter over one — and every suite that builds
//! one of these bodies reads it through them: `shell9_probe`,
//! `shell9_r1_probes`, `shell9_r2_probes`, `shell9_r2_dump` and
//! `revert_plane_charts`. The unit suites and their review probes
//! build THE SAME BODY or their rows are not about each other
//! ([`super::cavity`]'s rule), which is what a shared fixture buys.
//!
//! **Deliberately not absorbed**, and the whole of it:
//!
//! - `shell9_r1_probes::n_arc_torus` — the reviewer's own torus
//!   family, its bulges computed off the arc's geometry, kept apart
//!   under [`super::oracles`]'s rule (an independent derivation is
//!   what a probe is for);
//! - `shell7_seam_corner`'s inline drum, whose `(r, h, t)` are that
//!   row's own closed-form inputs and read beside its oracle.

use geom::{Curve3, Surface};
use geom_brep::{CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::test_support::RawEnds as _;
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{corners, revolved_about_y};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::readback::vertex_point;
use topo::{
    Body, EdgeKey, FaceKey, HalfEdgeKey, SurfaceKey, ValidationError, VertexKey, VoidContainment,
    VoidEvidence,
};

use super::charts::hollow_moves;

/// The drum's radius.
pub const DRUM_R: f64 = 1.0;
/// The drum's height.
pub const DRUM_H: f64 = 2.0;

/// The collinear-cap drum: a cylinder of radius [`DRUM_R`] and height
/// [`DRUM_H`] whose top cap carries a latitude ring at `r/2`, so the
/// cap is one plane in three faces (two half-annuli and the inner
/// disc), the ring's two half-circles and two radial lines between
/// them `Chart` images on that plane.
///
/// The revolve builds the cap whole — a station inside a run has no
/// entity in a full revolve (`crates/sweep/README.md`, "Walls: one per
/// run") — so the ring is cut by hand through the Euler door
/// ([`ring_on_cap`]), the same plane in more faces. That is
/// construction state: tier 3 refuses a plane split by an edge at rest
/// (check 12), so the drum never finishes, and its rows read it, and
/// its cavity ([`split_cavity`]), through doors that take a body in
/// construction state.
pub fn collinear_cap_drum() -> Body<f64> {
    let mut body = revolved_about_y(
        corners(&[(0.0, 0.0), (DRUM_R, 0.0), (DRUM_R, DRUM_H), (0.0, DRUM_H)]),
        Revolution::Full,
        Tol::witness(),
    );
    ring_on_cap(&mut body, DRUM_H, DRUM_R, DRUM_R / 2.0);
    body
}

/// The vertex of `body` at `p`.
fn vertex_at<T: geom_core::Bounds>(body: &Body<T>, p: Point3<f64>) -> VertexKey {
    body.vertex_points()
        .find(|(_, q)| q.distance(p.map(T::from_f64)).hi() <= 1e-12)
        .unwrap_or_else(|| panic!("no vertex at {p:?}"))
        .0
}

/// The half-edge of `face` leaving `v`.
fn leaving<T: geom_core::Real>(body: &Body<T>, face: FaceKey, v: VertexKey) -> HalfEdgeKey {
    body.half_edges()
        .find(|(h, he)| he.start == v && body.face_of_half_edge(*h) == Some(face))
        .unwrap_or_else(|| panic!("{face:?} has no half-edge leaving {v:?}"))
        .0
}

/// The `z` sign side of a wall face about `+y` that crosses height
/// `h` at radius `rr`: which of `(0, h, ±rr)` it holds.
fn wall_side(body: &Body<f64>, face: FaceKey, h: f64, rr: f64) -> f64 {
    let band = geom_core::Band::linear(Tol::witness()).expect("band");
    let held = |z: f64| {
        topo::curved_face_containment(body, face, Point3::new(0.0, h, z), band).unwrap()
            == Some(topo::FaceContainment::In)
    };
    match (held(rr), held(-rr)) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        other => panic!("{face:?} holds (0, {h}, ±{rr}) as {other:?}, not one side"),
    }
}

/// A half-circle of radius `rr` about the `y` axis at height `h`, from
/// angle 0 (`+x`) to angle π, on the side `z` takes the sign `side`,
/// at rest in the chart of `surface`.
fn half_circle(h: f64, rr: f64, side: f64, surface: SurfaceKey) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart(surface),
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            Point3::new(0.0, h, 0.0),
            Vec3::new(0.0, -side, 0.0),
            geom_core::Size::fixture(rr),
            Vec3::new(1.0, 0.0, 0.0),
        )),
        param_start: 0.0,
        param_end: core::f64::consts::PI,
    }
}

/// Cuts a latitude ring of radius `rr` into a full revolve's whole cap
/// at height `h` (rim radius `r`, about `+y`): a radial line from the rim
/// vertex in to the ring, the ring a whole circle from there round to
/// itself, and the radial line killed into the ring it separates, so the
/// cap is an annulus beside a disc, every edge a `Chart` image on the
/// cap's plane and every new face on it.
pub fn ring_on_cap(body: &mut Body<f64>, h: f64, r: f64, rr: f64) {
    ring_on_cap_at(body, h, r, rr);
}

/// [`ring_on_cap`] at any scalar: the ring's points and its two edges
/// stated at `f64` and lifted, so the two lanes differ in the scalar
/// and in nothing else.
pub fn ring_on_cap_at<T: geom_core::Bounds + geom_core::Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    h: f64,
    r: f64,
    rr: f64,
) {
    let tol = Tol::witness();
    let lift = |p: Point3<f64>| p.map(T::from_f64);
    let cap = body
        .faces()
        .find(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(Surface::Plane { frame, .. }) if (frame.origin().y.lo() - h).abs() <= 1e-12)
        })
        .expect("the cap")
        .0;
    let plane = body.get_face(cap).unwrap().surface;
    let rim_a = Point3::new(r, h, 0.0);
    let a = Point3::new(rr, h, 0.0);
    let from_a = leaving(body, cap, vertex_at(body, rim_a));
    let normal = match body.face_surface(cap) {
        Ok(Surface::Plane { frame, .. }) => frame.axis().y.lo().signum(),
        _ => unreachable!("the cap is a plane"),
    };
    let spoke = body
        .mev(
            MevSite::Fan {
                he1: from_a,
                he2: from_a,
            },
            lift(a),
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart(plane),
                ..EdgeCurveSpec::line_between(lift(rim_a), lift(a))
            },
            tol,
        )
        .expect("the radial line in from the rim");
    body.mef(
        MefSite::Chords {
            he1: spoke.he_minus,
            he2: spoke.he_minus,
        },
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(plane),
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                lift(Point3::new(0.0, h, 0.0)),
                Vec3::new(0.0, -normal, 0.0).map(T::from_f64),
                geom_core::Size::fixture(T::from_f64(rr)),
                Vec3::new(1.0, 0.0, 0.0).map(T::from_f64),
            )),
            param_start: T::zero(),
            param_end: T::from_f64(core::f64::consts::TAU),
        },
        FaceSurface::Inherit,
        tol,
    )
    .expect("the ring round from the spoke's end");
    let e = body.get_edge(spoke.edge).unwrap();
    let (hp, hm) = (e.he_plus, e.he_minus);
    body.kemr(hp, hm)
        .or_else(|_| body.kemr(hm, hp))
        .expect("the radial line dies into the ring it separates");
}

/// Cuts a latitude ring at height `h` into a full revolve's curved wall
/// on `surface` (a cylinder or a cone about `+y`, one band whose seam is
/// a line meridian): the seam split at its middle, and the wall split
/// there by a whole circle `Chart` image, so the wall is one surface in
/// two faces.
pub fn ring_on_wall(body: &mut Body<f64>, surface: SurfaceKey) {
    ring_on_wall_where(body, surface, |_, t0, t1| Some(0.5 * (t0 + t1)), true);
}

/// [`ring_on_wall`] at height `y`, on any wall whose seam climbs
/// monotonically in `y` (a cylinder, a cone, a sphere pole to pole), and
/// again on a wall a ring already cut: the seam piece that crosses `y`
/// splits there, and the face that then holds the new vertex on both
/// sides of its seam splits there.
pub fn ring_on_wall_at(body: &mut Body<f64>, surface: SurfaceKey, y: f64) {
    ring_on_wall_where(body, surface, crossing(y), true);
}

/// A meridian piece's split parameter at height `y`, bisected on its
/// carrier; `None` for a piece that does not cross `y`.
fn crossing(y: f64) -> impl Fn(&Curve3<f64>, f64, f64) -> Option<f64> {
    move |c, mut lo, mut hi| {
        let (y_lo, y_hi) = (c.eval(lo).y, c.eval(hi).y);
        if (y_lo - y) * (y_hi - y) >= 0.0 {
            return None;
        }
        let rising = y_hi > y_lo;
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if (c.eval(mid).y < y) == rising {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(0.5 * (lo + hi))
    }
}

/// The shared cut: `at(carrier, t0, t1)` picks the seam meridian's
/// split parameter, `None` for a meridian piece the ring does not cross;
/// with `halves`, the face then holding the new vertex twice (once on
/// each side of its seam) splits there by a whole circle `Chart` image.
fn ring_on_wall_where(
    body: &mut Body<f64>,
    surface: SurfaceKey,
    at: impl Fn(&Curve3<f64>, f64, f64) -> Option<f64>,
    halves: bool,
) {
    let tol = Tol::witness();
    let on_wall = |b: &Body<f64>, he: HalfEdgeKey| {
        b.face_of_half_edge(he)
            .is_some_and(|f| b.get_face(f).unwrap().surface == surface)
    };
    let meridians: Vec<(EdgeKey, f64)> = body
        .edges()
        .filter(|(_, e)| on_wall(body, e.he_plus) && on_wall(body, e.he_minus))
        .filter_map(|(k, e)| {
            let c = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
            let (t0, t1) = c.params();
            at(c.carrier(), t0, t1).map(|t| (k, t))
        })
        .collect();
    let [(seam, t)] = meridians[..] else {
        panic!("the ring crosses the wall's one seam: {meridians:?}")
    };
    let mid = body
        .split_edge(seam, t, tol)
        .expect("the seam splits")
        .vertex;
    if !halves {
        return;
    }
    let p = *body.get_point(body.get_vertex(mid).unwrap().point).unwrap();
    let rr = (p.x * p.x + p.z * p.z).sqrt();
    let face = body
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            body.get_face(f).unwrap().surface == surface
                && body
                    .half_edges()
                    .filter(|(h, he)| he.start == mid && body.face_of_half_edge(*h) == Some(f))
                    .count()
                    == 2
        })
        .expect("the wall face holds the new vertex on both sides of its seam");
    // The half-edge leaving the vertex up the seam, then the one leaving
    // it down: the circle between them parts the wall below from above.
    let mut out: Vec<HalfEdgeKey> = body
        .half_edges()
        .filter(|(h, he)| he.start == mid && body.face_of_half_edge(*h) == Some(face))
        .map(|(h, _)| h)
        .collect();
    let rises = |b: &Body<f64>, h: HalfEdgeKey| {
        let next = b
            .get_half_edge(b.get_half_edge(h).unwrap().next)
            .unwrap()
            .start;
        b.get_point(b.get_vertex(next).unwrap().point).unwrap().y > p.y
    };
    out.sort_by_key(|&h| rises(body, h));
    body.mef(
        MefSite::Chords {
            he1: out[0],
            he2: out[1],
        },
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(surface),
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                Point3::new(0.0, p.y, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                geom_core::Size::fixture(rr),
                Vec3::new(p.x / rr, 0.0, p.z / rr),
            )),
            param_start: 0.0,
            param_end: core::f64::consts::TAU,
        },
        FaceSurface::Inherit,
        tol,
    )
    .expect("the ring splits the wall");
}

/// The unit sphere authored as two cocircular arcs meeting at the
/// latitude `π/4`: one sphere in four faces, a same-surface seam. The
/// revolve builds the arc run as one wall (`crates/sweep/README.md`,
/// "Walls: one per run"), so the seam is cut through the Euler door as
/// the revolve declares a latitude rim ([`latitude_on_full_wall`]).
pub fn two_arc_sphere() -> Body<f64> {
    use core::f64::consts::{FRAC_PI_2, PI};
    let r = 1.0;
    let v = PI / 4.0;
    let (s, c) = v.sin_cos();
    let station = Point2::new(r * c, r * s);
    let mut body = revolved_about_y(
        vec![
            (Point2::new(0.0, -r), ((FRAC_PI_2 + v) / 4.0).tan()),
            (station, ((FRAC_PI_2 - v) / 4.0).tan()),
            (Point2::new(0.0, r), 0.0),
        ],
        Revolution::Full,
        Tol::witness(),
    );
    let sphere = body
        .faces()
        .find(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .expect("the sphere")
        .1
        .surface;
    latitude_on_full_wall(&mut body, sphere, station);
    body
}

/// The axial door's cavity of `body` at wall thickness `t` — every
/// chart moved inward through `offset_charts_together` — finished, its
/// rows completed, which is the premise of every row that reverts or
/// grafts the cavity.
pub fn door_cavity(body: &Body<f64>, t: f64) -> Body<f64> {
    let mut cavity = body.clone();
    let band = geom_core::Band::linear(Tol::witness()).expect("band");
    topo::offset_charts_together(&mut cavity, &hollow_moves(body, t), band, Tol::witness())
        .expect("the door takes it");
    // The finish completes the rows the door left for it, as the shell
    // completes its cavity before it is grafted.
    let cavity = topo::finish(topo::Built::of(cavity), Tol::witness())
        .unwrap_or_else(|e| panic!("cavity tier 3: {e:?}"));
    topo::FinishedBody::into_body(cavity)
}

/// **The axial door's cavity of a body split by hand** (the
/// collinear-cap drum, the two-arc sphere, the two-arc lune), its rows
/// completed and no verdict taken: the body's split, and so the
/// cavity's, is a pair of faces the merge glues, which tier 3 refuses at
/// rest (check 12, [`but_check_12`]). The rows that read it are about
/// the construction doors the cavity passes through on its way to the
/// graft (the axial door, `Body::revert`, the graft's meter,
/// `insert_voids`, `injective`), each of which takes a body in
/// construction state, and about what the split carries: a plane's
/// `Chart` ring, which no door-built body at rest carries, and a
/// one-surface vertex on a sphere's latitude, which these rows read on
/// the hand-cut fixture. Asserted: the finish refuses the cavity for
/// check 12 and for nothing else.
pub fn split_cavity<T: topo::AtRestPolicy + geom_core::Decide>(body: &Body<T>, t: T) -> Body<T> {
    let mut cavity = body.clone();
    let band = geom_core::Band::linear(Tol::witness()).expect("band");
    topo::offset_charts_together(&mut cavity, &hollow_moves(body, t), band, Tol::witness())
        .expect("the door takes it");
    let rest = but_check_12(
        &cavity,
        topo::test_support::validate_completed(&cavity, Tol::witness()),
    );
    assert!(
        rest.is_empty(),
        "the split cap's cavity refuses only check 12: {rest:?}"
    );
    topo::test_support::completed(cavity, Tol::witness())
        .unwrap_or_else(|e| panic!("the cavity's rows complete: {e:?}"))
}

/// **The hollow `shell` builds of a body split by hand**, assembled by
/// hand at construction state, as `shell` assembles it: the split
/// body's cavity ([`split_cavity`]) inserted by the void door with the
/// reverted cavity's evidence, its rows completed and no verdict taken.
/// `shell` takes a finished operand, which the split is not (check 12),
/// so the rows that read the hollow (the injectivity walk over its
/// cavity's sphere halves) read this one. Asserted: the finish refuses it
/// for check 12 and for nothing else.
pub fn split_hollow<T: topo::AtRestPolicy + geom_core::Decide>(body: &Body<T>, t: T) -> Body<T> {
    let cavity = split_cavity(body, t);
    let reverted = cavity.revert().expect("the cavity reverts");
    let mut out = body.clone();
    let solids: Vec<_> = body.solids().map(|(k, _)| k).collect();
    topo::insert_voids(&mut out, &solids, cavity, &void_evidence(&reverted))
        .expect("the void door takes the cavity");
    let rest = but_check_12(
        &out,
        topo::test_support::validate_completed(&out, Tol::witness()),
    );
    assert!(
        rest.is_empty(),
        "the split hollow refuses only check 12: {rest:?}"
    );
    topo::test_support::completed(out, Tol::witness())
        .unwrap_or_else(|e| panic!("the hollow's rows complete: {e:?}"))
}

/// **Tier 3's findings of `body` but check 12's** on its split: the
/// kernel's one spelling (`topo::test_support::but_mergeable_at`),
/// pinned to the edges the merge kills
/// (`topo::test_support::glued_edges`), every other finding
/// returned in order.
pub fn but_check_12<T: topo::AtRestPolicy>(
    body: &Body<T>,
    found: Result<(), Vec<ValidationError>>,
) -> Vec<ValidationError> {
    topo::test_support::but_mergeable_at(
        found,
        &topo::test_support::glued_edges(body, geom_core::Tol::witness()),
    )
}

/// Every edge of `body` re-certified as `graft_solid`'s re-certifying
/// graft does (`combine.rs`'s `Bridge::Recertify` arm, the boolean
/// finish: the description with its image verbatim, carrier and
/// interval verbatim, endpoints from `he_plus`, surfaces from the body
/// itself, the scalar's NURBS lane), and the refusals. A `Scaffold`
/// edge is skipped, as the graft skips it.
///
/// A MIRROR of that arm, and nothing pins it to the arm: if the
/// graft's meter changes, this reads a different meter. The void door
/// is not that arm — it grafts by key remapping and carries each
/// certificate verbatim.
pub fn graft_recertify_failures(body: &Body<f64>) -> Vec<(EdgeKey, CertifyError)> {
    let band = geom_core::Band::linear(Tol::witness()).expect("band");
    body.edges()
        .filter_map(|(ek, e)| {
            let curve = body.get_curve_geom(e.curve)?.certified()?;
            if curve.description().is_scaffold() {
                return None;
            }
            let (start_v, end_v) = body.edge_vertices(ek)?;
            EdgeCurve::certify(
                curve.restated_spec(),
                vertex_point(body, start_v).expect("a live vertex"),
                vertex_point(body, end_v).expect("a live vertex"),
                |sk| body.get_surface(sk).cloned(),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band,
                geom_brep::NurbsLane::certified(),
            )
            .err()
            .map(|err| (ek, err))
        })
        .collect()
}

/// The evidence `shell` hands the void door — every cavity shell
/// `Carried { Positive }` (`shell.rs`, "The evidence"). A restatement,
/// and it can drift: a door that starts demanding a different
/// certificate refuses these rows at `insert_voids` while `shell`'s
/// own rows (`shell7_seam_corner`) keep passing, which is the signal.
pub fn void_evidence<T: geom_core::Real>(cavity: &Body<T>) -> VoidEvidence {
    VoidEvidence {
        shells: cavity
            .shells()
            .map(|(k, _)| {
                (
                    k,
                    VoidContainment::Carried {
                        sign: geom_core::Sign::Positive,
                    },
                )
            })
            .collect(),
    }
}

/// Every edge described as a `Chart` image on a PLANE, with its image,
/// in the body's edge order.
pub fn plane_images(body: &Body<f64>) -> Vec<(EdgeKey, Pcurve<f64>)> {
    body.edges()
        .filter_map(|(k, e)| {
            let curve = body.get_curve_geom(e.curve)?.certified()?;
            let c = curve.description().chart()?;
            matches!(body.get_surface(c.surface), Ok(Surface::Plane { .. }))
                .then(|| (k, (*c.pcurve).clone()))
        })
        .collect()
}

/// `station` (sketch plane `xy`) turned by `a` about `+y`.
fn turned(station: Point2<f64>, a: f64) -> Point3<f64> {
    let (sin, cos) = a.sin_cos();
    Point3::new(station.x * cos, station.y, -station.x * sin)
}

/// Cuts the latitude arc a revolve about `+y` (sketch plane `xy`)
/// strikes at `station` from azimuth `from` through `theta`, between
/// two vertices already at its ends inside one wall face on `surface`
/// (the face holding the arc's midpoint): the revolve's own
/// `RevolvedPoint` declaration, then at rest in the wall's chart.
fn latitude_arc(
    body: &mut Body<f64>,
    surface: SurfaceKey,
    station: Point2<f64>,
    from: f64,
    theta: f64,
) -> EdgeKey {
    let tol = Tol::witness();
    let (va, vb) = (
        vertex_at(body, turned(station, from)),
        vertex_at(body, turned(station, from + theta)),
    );
    let band = geom_core::Band::linear(tol).expect("band");
    let mid = turned(station, from + theta / 2.0);
    let face = body
        .faces()
        .find(|(k, f)| {
            f.surface == surface
                && topo::curved_face_containment(body, *k, mid, band).unwrap()
                    == Some(topo::FaceContainment::In)
        })
        .expect("a wall face holds the latitude's midpoint")
        .0;
    let (he1, he2) = if va == vb {
        // A whole circle from the seam vertex round to itself: the face
        // leaves the vertex up its seam and down it.
        let mut out: Vec<HalfEdgeKey> = body
            .half_edges()
            .filter(|(h, he)| he.start == va && body.face_of_half_edge(*h) == Some(face))
            .map(|(h, _)| h)
            .collect();
        let y = |b: &Body<f64>, h: HalfEdgeKey| {
            let next = b
                .get_half_edge(b.get_half_edge(h).unwrap().next)
                .unwrap()
                .start;
            b.get_point(b.get_vertex(next).unwrap().point).unwrap().y
        };
        out.sort_by(|&a, &b| y(body, a).total_cmp(&y(body, b)));
        (out[0], out[1])
    } else {
        (leaving(body, face, va), leaving(body, face, vb))
    };
    let (sin, cos) = from.sin_cos();
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(geom_brep::MappedCurve::whole(
            geom_brep::MappedSource::RevolvedPoint {
                point: station,
                place: geom_core::Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    from,
                ),
                axis: geom::Line {
                    origin: Point3::new(0.0, 0.0, 0.0),
                    dir: geom_core::UnitVec3::exact_y(),
                },
                angle: theta,
            },
        )),
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            Point3::new(0.0, station.y, 0.0),
            Vec3::new(0.0, theta.signum(), 0.0),
            geom_core::Size::fixture(station.x),
            Vec3::new(cos, 0.0, -sin),
        )),
        param_start: 0.0,
        param_end: theta.abs(),
    };
    let edge = body
        .mef(
            MefSite::Chords { he1, he2 },
            spec,
            FaceSurface::Inherit,
            tol,
        )
        .expect("the latitude splits the wall")
        .edge;
    body.describe_at_rest(edge, tol)
        .expect("the latitude rests in the wall's chart");
    edge
}

/// Cuts the latitude a full revolve about `+y` (sketch plane `xy`)
/// would have struck at `station` into its curved wall on `surface`, one
/// band whose seam is its meridian: the seam split at the station, then
/// one full-period [`latitude_arc`] round the wall, as the revolve
/// declares its rim.
pub fn latitude_on_full_wall(body: &mut Body<f64>, surface: SurfaceKey, station: Point2<f64>) {
    ring_on_wall_where(body, surface, crossing(station.y), false);
    latitude_arc(body, surface, station, 0.0, core::f64::consts::TAU);
}

/// Cuts the latitude a partial revolve about `+y` (sketch plane `xy`)
/// through `theta` would have struck at `station` into its curved wall
/// on `surface`: each wedge cap's meridian on the wall split at the
/// station, then one [`latitude_arc`] across the wall, as the revolve
/// declares a latitude rim.
pub fn latitude_on_partial_wall(
    body: &mut Body<f64>,
    surface: SurfaceKey,
    station: Point2<f64>,
    theta: f64,
) {
    latitude_on_partial_wall_at(body, surface, station, theta);
}

/// [`latitude_on_partial_wall`] at any scalar the revolve builds at: the
/// same cut, its split parameters and the latitude's frame read off the
/// scalar's brackets by their middles (exact at `f64`, so the `f64` body
/// is the one [`latitude_on_partial_wall`] builds).
pub fn latitude_on_partial_wall_at<T>(
    body: &mut Body<T>,
    surface: SurfaceKey,
    station: Point2<f64>,
    theta: f64,
) where
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let on_wall = |b: &Body<T>, he: HalfEdgeKey| {
        b.face_of_half_edge(he)
            .is_some_and(|f| b.get_face(f).unwrap().surface == surface)
    };
    let meridians: Vec<(EdgeKey, f64)> = body
        .edges()
        .filter(|(_, e)| on_wall(body, e.he_plus) != on_wall(body, e.he_minus))
        .filter_map(|(k, e)| {
            let c = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
            let (t0, t1) = c.params();
            crossing_at(station.y)(c.carrier(), mid(t0), mid(t1)).map(|t| (k, t))
        })
        .collect();
    assert_eq!(
        meridians.len(),
        2,
        "the latitude crosses both cap meridians"
    );
    for (m, t) in meridians {
        body.split_edge(m, T::from_f64(t), tol)
            .expect("the meridian splits");
    }
    latitude_arc_at(body, surface, station, 0.0, theta);
}

/// The middle of `x`'s bracket: `x` itself at `f64`.
fn mid<T: geom_core::Bounds>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// [`crossing`] at any scalar, its carrier read at bracket middles.
fn crossing_at<T: geom_core::Real + geom_core::Bounds + geom_core::spline::SpanLocate>(
    y: f64,
) -> impl Fn(&Curve3<T>, f64, f64) -> Option<f64> {
    move |c, mut lo, mut hi| {
        let at = |t: f64| mid(c.eval(T::from_f64(t)).y);
        let (y_lo, y_hi) = (at(lo), at(hi));
        if (y_lo - y) * (y_hi - y) >= 0.0 {
            return None;
        }
        let rising = y_hi > y_lo;
        for _ in 0..200 {
            let m = 0.5 * (lo + hi);
            if (at(m) < y) == rising {
                lo = m;
            } else {
                hi = m;
            }
        }
        Some(0.5 * (lo + hi))
    }
}

/// [`latitude_arc`] at any scalar.
fn latitude_arc_at<T>(
    body: &mut Body<T>,
    surface: SurfaceKey,
    station: Point2<f64>,
    from: f64,
    theta: f64,
) -> EdgeKey
where
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let near = |b: &Body<T>, p: Point3<f64>| {
        b.vertex_points()
            .find(|(_, q)| q.map(mid).distance(p) <= 1e-12)
            .unwrap_or_else(|| panic!("no vertex at {p:?}"))
            .0
    };
    let (va, vb) = (
        near(body, turned(station, from)),
        near(body, turned(station, from + theta)),
    );
    let band = geom_core::Band::linear(tol).expect("band");
    let mid_point = turned(station, from + theta / 2.0).map(T::from_f64);
    let face = body
        .faces()
        .find(|(k, f)| {
            f.surface == surface
                && topo::curved_face_containment(body, *k, mid_point, band).unwrap()
                    == Some(topo::FaceContainment::In)
        })
        .expect("a wall face holds the latitude's midpoint")
        .0;
    let leaving = |b: &Body<T>, v: VertexKey| {
        b.half_edges()
            .find(|(h, he)| he.start == v && b.face_of_half_edge(*h) == Some(face))
            .unwrap_or_else(|| panic!("{face:?} has no half-edge leaving {v:?}"))
            .0
    };
    let (he1, he2) = (leaving(body, va), leaving(body, vb));
    let (sin, cos) = from.sin_cos();
    let l = |x: f64| T::from_f64(x);
    let p3 = |x: f64, y: f64, z: f64| Point3::new(l(x), l(y), l(z));
    let v3 = |x: f64, y: f64, z: f64| Vec3::new(l(x), l(y), l(z));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(geom_brep::MappedCurve::whole(
            geom_brep::MappedSource::RevolvedPoint {
                point: station.map(T::from_f64),
                place: geom_core::Affine3::rotation_about_axis(
                    p3(0.0, 0.0, 0.0),
                    v3(0.0, 1.0, 0.0),
                    l(from),
                ),
                axis: geom::Line {
                    origin: p3(0.0, 0.0, 0.0),
                    dir: geom_core::UnitVec3::exact_y(),
                },
                angle: l(theta),
            },
        )),
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            p3(0.0, station.y, 0.0),
            v3(0.0, theta.signum(), 0.0),
            geom_core::Size::fixture(l(station.x)),
            v3(cos, 0.0, -sin),
        )),
        param_start: l(0.0),
        param_end: l(theta.abs()),
    };
    let edge = body
        .mef(
            MefSite::Chords { he1, he2 },
            spec,
            FaceSurface::Inherit,
            tol,
        )
        .expect("the latitude splits the wall")
        .edge;
    body.describe_at_rest(edge, tol)
        .expect("the latitude rests in the wall's chart");
    edge
}
