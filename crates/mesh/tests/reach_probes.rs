//! **What `mesh::tessellate` answers on valid bodies the tracker says it
//! refuses**, measured through the public doors and pinned as measured.
//!
//! Each row builds its body the way its tracker row names (a shell, a
//! split, a boolean, a loft), meshes it at three or more δ, and asserts
//! the exact answer: `Ok` with `check_mesh` passing, or the refusal's
//! variant with what tells its raising function apart. A refusal's
//! sentence is not read as its cause; each [`Got`] arm names the
//! function that constructs it.
//!
//! The rows these pin:
//! `work/tesslane/trimmed-tessellation-lacks-torus-and-plane-arms.md`,
//! `work/tesslane/cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm.md`,
//! `work/tesslane/valid-ringed-torus-faces-build-but-cannot-be-meshed.md`,
//! `work/tesslane/a-notched-or-ringed-cylinder-wall-does-not-tessellate.md`,
//! `work/tesslane/a-line-rim-on-a-creased-loft-wall-does-not-mesh.md`,
//! and the trimmed NURBS arm's one-column bands
//! (`trimmed::per_cell_candidates` under
//! `nurbs_cert::NurbsCellGrid::band_schedule`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_6, SQRT_2};
use std::collections::HashSet;

use geom::{CurveKind, SurfaceKind};
use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::path::{Open, Start};
use profile::test_support::bulge_loop;
use profile::{ArcSweep, Center, Profile, ProfileLoop, RawLoop as _, SketchPlane};
use sweep::test_support::{ball_poled_z, brick, finished, revolved_about_y, stacked_at};
use sweep::{
    ExtrudeSide, Extrusion, Revolution, RevolveAxis, Section, extrude, loft_body, revolve,
};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

use crate::common::{axis_y, quad, validated};

pub(super) fn tol() -> Tol {
    Tol::witness()
}

/// One `tessellate` answer, by the function that produced it.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(super) enum Got {
    /// `Ok`, `validate::check_mesh` passes, and the mesh is the body's
    /// ([`geometry`]).
    Meshed,
    /// `UnsupportedCurve` from `chords::nurbs_chord_count`, in the chord
    /// pass, before any face is dispatched: a B-spline carrier with an
    /// interior knot of multiplicity equal to its degree.
    Kink(CurveKind),
    /// `UnsupportedCurve` from `trimmed::trim_polygon`'s crease check.
    Crease,
    /// `DomainUnread` on a face of this chart, from
    /// `trimmed::tessellate_trimmed`'s read of `topo::Body::face_lift`,
    /// with the door's cause by its name (`RingPlacementError::name`).
    Unread(SurfaceKind, &'static str),
    /// `Triangulation` on a face of this chart.
    Triangulation(SurfaceKind),
    /// `UnresolvedWinding` on a face of this chart, from `tessellate`'s
    /// read of each face's patch where it joins the mesh.
    Unresolved(SurfaceKind),
    /// `Ok`, and `check_mesh` refuses `NonManifoldEdge` with this count.
    NonManifold(u32),
    /// `CertificateExceeded` on a face of this chart, from the trimmed
    /// lane's verdict (`trimmed::TrimmedFace::attempt`).
    CertificateExceeded(SurfaceKind),
    /// `FoldedTriangle` on a face of this chart, from the chart lane's
    /// winding census.
    Folded(SurfaceKind),
    /// `OuterLoopEnclosesNoArea` on a face of this chart, from the
    /// planar lane's frame.
    NoArea(SurfaceKind),
    /// Anything else, spelled out.
    Other(String),
}

pub(super) fn kind_of(body: &Body<f64>, fk: topo::FaceKey) -> SurfaceKind {
    body.face_surface(fk).expect("a live face").kind()
}

/// The carrier kinds and stored image forms of a loop, edge by edge.
pub(super) fn loop_forms(
    body: &topo::AtRestBody<f64>,
    lk: topo::LoopKey,
) -> Vec<(CurveKind, Option<&'static str>)> {
    let topo::LoopBoundary::Cycle { first } = body.get_loop(lk).expect("a live loop").boundary
    else {
        return Vec::new();
    };
    body.loop_cycle(first)
        .expect("a loop cycle")
        .into_iter()
        .map(|hek| {
            let he = body.get_half_edge(hek).expect("a half-edge");
            let carrier = body
                .get_curve_geom(body.get_edge(he.edge).expect("an edge").curve)
                .and_then(|g| g.certified())
                .expect("a certified edge")
                .carrier()
                .kind();
            let image = body.pcurve(hek).map(|c| match c.pcurve() {
                geom_brep::Pcurve::Harmonic { .. } => "Harmonic",
                geom_brep::Pcurve::Spiric { .. } => "Spiric",
                geom_brep::Pcurve::FocalSection(_) => "FocalSection",
                geom_brep::Pcurve::Projected(_) => "Projected",
                geom_brep::Pcurve::IsoLine { .. } => "IsoLine",
                geom_brep::Pcurve::IsoArc { .. } => "IsoArc",
                geom_brep::Pcurve::Fitted(_) => "Fitted",
                geom_brep::Pcurve::General(_) => "General",
            });
            (carrier, image)
        })
        .collect()
}

fn carrier_of(body: &topo::AtRestBody<f64>, ek: topo::EdgeKey) -> CurveKind {
    body.get_curve_geom(body.get_edge(ek).expect("an edge").curve)
        .and_then(|g| g.certified())
        .expect("a certified edge")
        .carrier()
        .kind()
}

pub(super) fn got(body: &topo::AtRestBody<f64>, delta: f64) -> Got {
    got_enclosing(body, body, delta)
}

/// [`got`], with the mesh's volume read off `solid`, a finished body
/// that encloses what `body` does (`body` split where `solid` is not:
/// a body with a vertex `split_edge` left is not finished, and its mass
/// properties are not read).
pub(super) fn got_enclosing(body: &Body<f64>, solid: &Body<f64>, delta: f64) -> Got {
    use mesh::TessellateError as E;
    match mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), tol()),
        delta,
        tol(),
    ) {
        Ok(m) => match mesh::validate::check_mesh(&m) {
            Ok(()) => match geometry_enclosing(body, solid, &m, delta) {
                Ok(()) => Got::Meshed,
                Err(e) => Got::Other(format!("meshed, and {e}")),
            },
            Err(mesh::validate::MeshError::NonManifoldEdge { count, .. }) => {
                Got::NonManifold(count)
            }
            Err(e) => Got::Other(format!("meshed, and check_mesh refuses: {e:?}")),
        },
        Err(E::UnsupportedCurve { edge, note }) if note.contains("C⁰ kink") => {
            Got::Kink(carrier_of(
                &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
                edge,
            ))
        }
        Err(E::UnsupportedCurve { note, .. })
            if note.contains("crosses a C⁰ crease of the face between two chord points") =>
        {
            Got::Crease
        }
        Err(E::DomainUnread { face, cause }) => Got::Unread(kind_of(body, face), cause.name()),
        Err(E::Triangulation { face }) => Got::Triangulation(kind_of(body, face)),
        Err(E::CertificateExceeded { face, .. }) => Got::CertificateExceeded(kind_of(body, face)),
        Err(E::FoldedTriangle { face }) => Got::Folded(kind_of(body, face)),
        Err(E::UnresolvedWinding { face, .. }) => Got::Unresolved(kind_of(body, face)),
        Err(E::OuterLoopEnclosesNoArea { face, .. }) => Got::NoArea(kind_of(body, face)),
        Err(e) => Got::Other(format!("{e:?}")),
    }
}

/// **The mesh is the body's**, which `check_mesh` cannot see:
///
/// - every triangle's winding is resolved above the rounding of its own
///   positions (`validate::check_winding`, `crates/mesh/README.md`
///   `[mesh.winding]`): a triangle along one straight line of the surface
///   (a cone's ruling, a lattice point within rounding of a boundary
///   point) reds here; a thin triangle does not;
/// - it encloses the body's own volume to within its chordal deficit,
///   `δ` times the body's area, both read off the B-rep
///   (`validate::check_volume`). On a body thinner than δ the band is
///   wide: it admits a mesh that encloses nothing once that deficit
///   reaches the volume, and one turned inside out once it reaches twice
///   the volume, and `tessellate` owes no region there (`[mesh.boundary]`).
///   The volume is not read on a body with a spline face: its mass
///   properties cost seconds a δ there, and the rows meshing such bodies
///   here are about their creases;
/// - on every analytic curved face, each triangle:
///   - **winds outward**: its normal, as the mesh winds it, has a
///     positive dot with the face's outward normal at each of its corners
///     where the surface has one, read here from the surface's own closed
///     form ([`outward`]), not from the kernel's normal the lane's winding
///     census reads. A face meshed as its complement, or wound inward,
///     misses the volume by a face's worth; a triangle folded over a
///     chord beside it faces away from the surface at a corner;
///   - **lies within δ of the surface**: its true distance, sampled on a
///     barycentric grid ([`distance`]), is at most `δ`. That reds a mesh
///     that is truly past δ, not a certificate that under-reports: a
///     lattice sized at its own steps stays within δ whatever the
///     certificate says, so a certificate is held to the truth in its own
///     row (`mesh`'s `chart_table` tests,
///     `the_cone_and_torus_certificates_hold_the_true_deviation`).
///
/// Answers the first miss found, spelled out.
pub(super) fn geometry(body: &Body<f64>, mesh: &mesh::Mesh, delta: f64) -> Result<(), String> {
    geometry_enclosing(body, body, mesh, delta)
}

/// [`geometry`], with the volume read off `solid` ([`got_enclosing`]).
pub(super) fn geometry_enclosing(
    body: &Body<f64>,
    solid: &Body<f64>,
    mesh: &mesh::Mesh,
    delta: f64,
) -> Result<(), String> {
    geometry_reading(body, Some(solid), mesh, delta)
}

/// [`geometry`] but the volume: for a body whose mass properties are not
/// read at this ε (outside the session box, or escalating).
pub(super) fn geometry_but_the_volume(
    body: &Body<f64>,
    mesh: &mesh::Mesh,
    delta: f64,
) -> Result<(), String> {
    geometry_reading(body, None, mesh, delta)
}

/// [`geometry`], reading the volume off `solid` where one is given.
fn geometry_reading(
    body: &Body<f64>,
    solid: Option<&Body<f64>>,
    mesh: &mesh::Mesh,
    delta: f64,
) -> Result<(), String> {
    mesh::validate::check_winding(mesh).map_err(|e| {
        format!(
            "a {:?} face's triangle {:?} has no winding f64 resolves",
            kind_of(body, e.face),
            e.triangle
        )
    })?;
    if let Some(solid) = solid
        && !body
            .faces()
            .any(|(fk, _)| matches!(kind_of(body, fk), SurfaceKind::Nurbs | SurfaceKind::Approx))
    {
        let at_rest = sweep::test_support::at_rest(solid, tol());
        let props = topo::test_support::pinned_volume("the meshed body", &at_rest, tol());
        mesh::validate::check_volume(mesh, props.volume, props.surface_area, delta)
            .map_err(|e| format!("its volume misses the body's: {e:?}"))?;
    }
    for patch in &mesh.patches {
        let surface = body.face_surface(patch.face).expect("a live face");
        let sense = body.get_face(patch.face).expect("a live face").sense;
        let Some(_) = outward(surface, sense, Point3::origin()) else {
            continue;
        };
        for t in &patch.triangles {
            let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
            let normal = (b - a).cross(c - a);
            let at = |x: f64, y: f64| {
                let z = 1.0 - x - y;
                Point3::new(
                    x * a.x + y * b.x + z * c.x,
                    x * a.y + y * b.y + z * c.y,
                    x * a.z + y * b.z + z * c.z,
                )
            };
            let kind = surface.kind();
            // At each corner with a normal (a cone's apex and a spindle
            // sheet's have none: the closed form is not finite there), a
            // zero dot is not outward.
            let dots: Vec<f64> = [a, b, c]
                .into_iter()
                .map(|p| outward(surface, sense, p).expect("an analytic face"))
                .filter(|n| n.x.is_finite() && n.y.is_finite() && n.z.is_finite())
                .map(|n| normal.dot(n))
                .collect();
            if dots.is_empty() || dots.iter().any(|&d| d <= 0.0) {
                return Err(format!(
                    "a {kind:?} face's triangle {t:?} winds against the face at a corner, \
                     dots {dots:?}"
                ));
            }
            const N: usize = 6;
            #[allow(clippy::cast_precision_loss)]
            let worst = (0..=N)
                .flat_map(|i| (0..=N - i).map(move |j| (i as f64 / N as f64, j as f64 / N as f64)))
                .map(|(x, y)| distance(surface, at(x, y)).expect("an analytic face"))
                .fold(0.0f64, |w, d| if d.is_nan() { d } else { w.max(d) });
            if worst
                .partial_cmp(&(delta * (1.0 + 1e-9)))
                .is_none_or(core::cmp::Ordering::is_gt)
            {
                return Err(format!(
                    "a {kind:?} face's triangle {t:?} lies {worst:e} off its surface, past δ {delta:e}"
                ));
            }
        }
    }
    Ok(())
}

/// **The outward normal of an analytic curved surface at the foot of
/// `p`**, from the surface's closed form (`geom::Surface`'s variant
/// docs), signed by the face's `sense`: a cylinder's radial, a cone's
/// `radial·cos α ∓ axis·sin α` on the `v > 0` and `v < 0` nappes, with
/// `radial` the direction of `p` from the axis, a sphere's direction from its centre, a torus's or a
/// spindle's from the point of its tube's centre circle nearest `p`.
/// `None` on a plane or a spline surface.
fn outward(
    surface: &geom::Surface<f64>,
    sense: geom_brep::FaceSense,
    p: Point3<f64>,
) -> Option<Vec3<f64>> {
    use geom::Surface as S;
    let radial = |w: Vec3<f64>, axis: Vec3<f64>| w - axis * w.dot(axis);
    let n = match *surface {
        S::Cylinder { frame, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            radial(p - origin, axis)
        }
        S::Cone {
            frame, half_angle, ..
        } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            let w = p - apex;
            let r = radial(w, axis);
            // Off the axis on either nappe: the chart's `−(radial(u)·cos α
            // − axis·sin α)` at `v < 0`, whose point lies along
            // `−radial(u)`.
            let tilt = if w.dot(axis) < 0.0 { -1.0 } else { 1.0 };
            r * (half_angle.cos() / r.norm()) - axis * (tilt * half_angle.sin())
        }
        S::Sphere { frame, .. } => {
            let center = frame.origin();
            p - center
        }
        S::Torus { frame, .. } | S::Spindle { frame, .. } => {
            let (major_radius, _) = surface.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let w = p - center;
            let r = radial(w, axis);
            w - r * (major_radius / r.norm())
        }
        _ => return None,
    };
    Some(sense.signed(n))
}

/// **The distance from `p` to an analytic curved surface**, from its
/// closed form: to a cylinder's axis less its radius, to the nearer of a
/// cone's two nappes (the nearer ray of its meridian section, or the
/// apex), to a sphere's centre less its radius, to a torus's or a
/// spindle's tube centre circle less its minor radius. `None` on a plane
/// or a spline surface.
fn distance(surface: &geom::Surface<f64>, p: Point3<f64>) -> Option<f64> {
    use geom::Surface as S;
    let split = |w: Vec3<f64>, axis: Vec3<f64>| {
        let h = w.dot(axis);
        (h, (w - axis * h).norm())
    };
    Some(match *surface {
        S::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            (split(p - origin, axis).1 - radius.get()).abs()
        }
        S::Cone {
            frame, half_angle, ..
        } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            let (h, rho) = split(p - apex, axis);
            let (s, c) = (half_angle.sin(), half_angle.cos());
            // The meridian section is two rays from the apex,
            // `t·(s, ±c)`, `t ≥ 0` in `(ρ, h)`.
            [1.0, -1.0]
                .map(|sign| {
                    let t = (rho * s + h * sign * c).max(0.0);
                    (rho - t * s).hypot(h - t * sign * c)
                })
                .into_iter()
                .fold(f64::INFINITY, f64::min)
        }
        S::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            ((p - center).norm() - radius.get()).abs()
        }
        S::Torus { frame, .. } | S::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = surface.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let (h, rho) = split(p - center, axis);
            ((rho - major_radius).hypot(h) - minor_radius).abs()
        }
        _ => return None,
    })
}

/// `body` answers `want` at every δ.
fn assert_at_every(what: &str, body: &topo::AtRestBody<f64>, deltas: &[f64], want: &Got) {
    for &delta in deltas {
        assert_eq!(&got(body, delta), want, "{what}, δ = {delta:e}");
    }
}

pub(super) type Run = (&'static str, Result<BooleanResult<f64>, BooleanError>);

/// Every op of `a` and `b` in both member orders.
pub(super) fn six(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> [Run; 6] {
    [
        ("A ∪ B", topo::union(a, b, tol())),
        ("B ∪ A", topo::union(b, a, tol())),
        ("A ∩ B", topo::intersect(a, b, tol())),
        ("B ∩ A", topo::intersect(b, a, tol())),
        ("A ∖ B", topo::subtract(a, b, tol())),
        ("B ∖ A", topo::subtract(b, a, tol())),
    ]
}

/// Every op of `a` and `b` builds a body, and op `k` answers `want[k]`
/// at every δ.
fn assert_six(
    what: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    deltas: &[f64],
    want: &[Got; 6],
) {
    for ((op, run), want) in six(a, b).into_iter().zip(want) {
        let label = format!("{what}, {op}");
        let built = run.unwrap_or_else(|e| panic!("{label}: the op builds, got {e:?}"));
        let body = built
            .body()
            .unwrap_or_else(|| panic!("{label}: a body, not the empty result"));
        assert_at_every(&label, &body.body, deltas, want);
    }
}

pub(super) fn posed(what: &str, raw: topo::AtRestBody<f64>, pose: Affine3<f64>) -> AtRestBody<f64> {
    finished(
        what,
        topo::transform_rigid(&raw, &geom_core::test_support::rigid(&pose, tol())).unwrap(),
        tol(),
    )
}

/// The ball of radius `r` about the origin, poled along `y`.
pub(super) fn ball(r: f64) -> topo::AtRestBody<f64> {
    topo::test_support::finished(
        "the body",
        revolved_about_y(
            vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
            Revolution::Full,
            tol(),
        ),
        geom_core::Tol::witness(),
    )
}

/// The δ of a row whose bodies a spline section's projected image bounds.
pub(super) const SECTION_DELTAS: [f64; 4] = [2e-2, 5e-3, 1e-3, 2e-4];

/// A disc of radius `r` about `(0, 0, z0)` extruded `depth` along `z`.
pub(super) fn rod(r: f64, z0: f64, depth: f64) -> topo::AtRestBody<f64> {
    let lp = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let profile = Profile::new(plane, vec![lp.into()])
        .validate(tol())
        .unwrap();
    let side = ExtrudeSide::Along;
    extrude(&profile, Extrusion::Distance { depth, side }, tol())
        .unwrap()
        .body
}

pub(super) fn revolved(pts: &[(f64, f64)]) -> topo::AtRestBody<f64> {
    try_revolved(pts).unwrap()
}

/// [`revolved`], with the revolve's refusal as text.
fn try_revolved(pts: &[(f64, f64)]) -> Result<topo::AtRestBody<f64>, String> {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol())
        .map(|r| r.body)
        .map_err(|e| format!("{e:?}"))
}

/// The frustum of radius `0.5 → 1` over `y ∈ [0, 1]`.
pub(super) fn widening() -> topo::AtRestBody<f64> {
    revolved(&[(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)])
}

// ------------------------------------------------- spiric, conic trims

/// The tour's torus-walled vessel meridian revolved a quarter turn
/// (`sweep`'s `spiric_rim` rows build the same body).
pub(super) fn vessel_quarter() -> topo::AtRestBody<f64> {
    let tol = tol();
    let (r_foot, r_band, r_neck) = (5.0 / 64.0, 9.0 / 64.0, 7.0 / 64.0);
    let (y_foot, y_shoulder, y_mouth) = (4.0 / 64.0, 12.0 / 64.0, 24.0 / 64.0);
    let (h_tube, r_bellied) = (8.0 / 64.0, 6.0 / 64.0);
    let lp: ProfileLoop<f64> = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(Point2::new(r_foot, 0.0), tol)
        .unwrap()
        .line_to(Point2::new(r_foot, y_foot), tol)
        .unwrap()
        .line_to(Point2::new(r_band, y_foot), tol)
        .unwrap()
        .arc_to(
            Center {
                c: Point2::new(r_bellied, h_tube),
                winding: ArcSweep::Ccw,
                p: Point2::new(r_band, y_shoulder),
            },
            tol,
        )
        .unwrap()
        .line_to(Point2::new(r_neck, y_shoulder), tol)
        .unwrap()
        .line_to(Point2::new(r_neck, y_mouth), tol)
        .unwrap()
        .line_to(Point2::new(0.0, y_mouth), tol)
        .unwrap()
        .line_to(Start, tol)
        .unwrap()
        .into();
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve(&profile, axis, Revolution::Partial(FRAC_PI_2), tol)
        .unwrap()
        .body
}

/// The disc of radius `r` revolved a quarter turn about `x = 1.2`.
pub(super) fn klein_elbow(r: f64) -> topo::AtRestBody<f64> {
    let disc = bulge_loop(vec![
        (Point2::new(-r, 0.0), 1.0),
        (Point2::new(r, 0.0), 1.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![disc])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(1.2, 0.0),
        dir: Vec2::new(0.0, -1.0),
    };
    revolve(&profile, axis, Revolution::Partial(-FRAC_PI_2), tol())
        .unwrap()
        .body
}

/// **A hollowed partial revolve meshes, its cavity's torus wall on the
/// torus row.** `topo::shell` builds both hollows; each has plane caps
/// and a torus wall bounded by spirics, whose half-edges store
/// `Pcurve::Spiric`. The chart lane meshes the wall from its chart row
/// at every δ, and the mesh is the body's ([`geometry`]). Every plane cap
/// a spiric bounds is the planar lane's (`tessellate::route_of` sends every
/// plane there).
#[test]
fn a_spiric_bounded_torus_wall_meshes_on_the_torus_row() {
    let deltas = [5e-3, 1e-3, 2e-4];
    let want = Got::Meshed;
    for (what, operand, t) in [
        ("the sectioned vessel", vessel_quarter(), 1.0 / 128.0),
        ("the klein elbow", klein_elbow(0.275), 0.02),
    ] {
        let hollow = topo::shell(&finished("the operand", operand, tol()), t, tol())
            .unwrap_or_else(|e| panic!("{what} hollows, got {e:?}"))
            .body;
        let spiric_faces: Vec<(SurfaceKind, Vec<Option<&str>>)> = hollow
            .faces()
            .filter_map(|(fk, face)| {
                let images: Vec<_> = loop_forms(&hollow, face.outer)
                    .into_iter()
                    .filter(|(carrier, _)| *carrier == CurveKind::Spiric)
                    .map(|(_, image)| image)
                    .collect();
                (!images.is_empty()).then(|| (kind_of(&hollow, fk), images))
            })
            .collect();
        assert!(
            spiric_faces
                .iter()
                .any(|(kind, _)| *kind == SurfaceKind::Plane),
            "{what}: a plane cap carries a spiric edge: {spiric_faces:?}"
        );
        for (kind, images) in &spiric_faces {
            let stored = match kind {
                SurfaceKind::Torus => Some("Spiric"),
                _ => None,
            };
            assert!(
                matches!(kind, SurfaceKind::Plane | SurfaceKind::Torus)
                    && images.iter().all(|i| *i == stored),
                "{what}: a spiric bounds planes (no stored image) and torus walls \
                 (`Pcurve::Spiric`) only: {spiric_faces:?}"
            );
        }
        assert_at_every(what, &hollow, &deltas, &want);
    }
}

/// **A cone face cut by a tilted plane meshes on the cone row.** Both
/// frusta of `sweep`'s `reach_cone_split` rows, split through
/// `(0, 0.5, 0)` by the plane of normal `(sin 0.3, cos 0.3, 0)`: each
/// half's cone faces carry the section `Ellipse` with its exact
/// `Pcurve::FocalSection` image stored, and the chart lane meshes them
/// from the face's chart row; the mesh is the body's ([`geometry`]).
/// The widening frustum under C1's tilted brick (`sweep`'s
/// `cone_join_lane`) meshes the same way in all six ops.
#[test]
fn a_cone_face_bounded_by_a_section_ellipse_meshes_on_the_cone_row() {
    let want = Got::Meshed;
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.5, 0.0),
        Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0),
        tol(),
    );
    let narrowing = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]);
    for (name, frustum) in [("narrowing", narrowing), ("widening", widening())] {
        let split = topo::splitting::split(&finished("the frustum", frustum, tol()), &plane, tol())
            .unwrap_or_else(|e| panic!("the {name} frustum splits, got {e:?}"));
        for (side, part) in [("above", &split.above), ("below", &split.below)] {
            let what = format!("the {name} frustum, {side}");
            let half = part.body().unwrap_or_else(|| panic!("{what}: a body"));
            let images: Vec<_> = half
                .faces()
                .filter(|(fk, _)| kind_of(half, *fk) == SurfaceKind::Cone)
                .flat_map(|(_, face)| loop_forms(half, face.outer))
                .filter(|(carrier, _)| *carrier == CurveKind::Ellipse)
                .collect();
            assert!(
                !images.is_empty()
                    && images
                        .iter()
                        .all(|(_, image)| *image == Some("FocalSection")),
                "{what}: the cone faces' ellipse half-edges store the focal-section image: \
                 {images:?}"
            );
            let nappe = if name == "narrowing" { -1.0 } else { 1.0 };
            assert!(
                nappes(half).iter().all(|&s| s == nappe),
                "{what}: its cone faces lie on the {nappe} nappe: {:?}",
                nappes(half)
            );
            assert_at_every(&what, half, &[5e-3, 1e-3, 2e-4], &want);
        }
    }
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        10f64.to_radians(),
    );
    let c1_brick = posed(
        "C1's brick",
        topo::test_support::finished(
            "the body",
            brick::<f64>((-3.0, 3.0), (-6.0, 0.0), (-3.0, 3.0), tol()),
            geom_core::Tol::witness(),
        ),
        Affine3::translation(Point3::new(0.0, 0.5, 0.0) - Point3::origin()) * turn,
    );
    assert_six(
        "C1 (A the cone)",
        &finished("the frustum", widening(), tol()),
        &c1_brick,
        &[2e-2, 5e-3, 1e-3],
        &[
            want.clone(),
            want.clone(),
            want.clone(),
            want.clone(),
            want.clone(),
            want,
        ],
    );
}

/// **A cone face through its apex meshes on the cone row.** The funnel
/// (apex at the origin, rim of radius 1 at `y = 1`) split by the tilted
/// plane of [`a_cone_face_bounded_by_a_section_ellipse_meshes_on_the_cone_row`]:
/// below the cut the one cone face's loop runs up its seam ruling from
/// the apex, round the section ellipse, and down the same ruling back to
/// it, so its polygon meets the apex row at the seam's azimuth a whole
/// turn apart (`crate::chart_table`'s singular-row rule). Both halves
/// mesh at every δ, and the mesh is the body's ([`geometry`]).
#[test]
fn a_cone_face_through_its_apex_meshes_on_the_cone_row() {
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.5, 0.0),
        Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0),
        tol(),
    );
    let funnel = revolved(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let split = topo::splitting::split(&finished("the funnel", funnel, tol()), &plane, tol())
        .unwrap_or_else(|e| panic!("the funnel splits, got {e:?}"));
    for (side, part, rulings) in [("above", &split.above, 2), ("below", &split.below, 2)] {
        let what = format!("the funnel, {side}");
        let half = part.body().unwrap_or_else(|| panic!("{what}: a body"));
        let loops: Vec<Vec<CurveKind>> = half
            .faces()
            .filter(|(fk, _)| kind_of(half, *fk) == SurfaceKind::Cone)
            .map(|(_, face)| {
                loop_forms(half, face.outer)
                    .into_iter()
                    .map(|(c, _)| c)
                    .collect()
            })
            .collect();
        let apex_loops = loops
            .iter()
            .filter(|l| !l.contains(&CurveKind::Circle))
            .count();
        // The wall is one face, its seam ruling walked out and back: to
        // the apex below the cut, to the rim above it.
        assert!(
            loops.len() == 1
                && loops.iter().all(|l| {
                    l.contains(&CurveKind::Ellipse)
                        && l.iter().filter(|c| **c == CurveKind::Line).count() == rulings
                })
                && apex_loops == if side == "below" { 1 } else { 0 },
            "{what}: one face, an ellipse and its seam ruling both ways, through the apex \
             below the cut and to the rim above it: {loops:?}"
        );
        assert_eq!(
            nappes(half),
            vec![1.0],
            "{what}: the face on the v > 0 nappe"
        );
        assert_at_every(&what, half, &[2e-2, 1.5e-2, 5e-3, 1e-3, 2e-4], &Got::Meshed);
    }
}

/// **The nappe each cone face lies on**: the sign of `(p − apex)·axis`
/// at its loop's vertices off the apex, `+1` where the chart's `v > 0`.
/// A face with vertices on both is reported `0`.
fn nappes(body: &topo::AtRestBody<f64>) -> Vec<f64> {
    let points: std::collections::HashMap<_, _> = body.vertex_points().collect();
    body.faces()
        .filter_map(|(fk, face)| {
            let geom::Surface::Cone { frame, .. } = *body.face_surface(fk).ok()? else {
                return None;
            };
            let (apex, axis) = (frame.origin(), frame.axis());
            let topo::LoopBoundary::Cycle { first } = body.get_loop(face.outer)?.boundary else {
                return None;
            };
            let heights: Vec<f64> = body
                .loop_cycle(first)?
                .into_iter()
                .map(|h| {
                    (points[&body.get_half_edge(h).expect("a half-edge").start] - apex).dot(axis)
                })
                .filter(|&h| h != 0.0)
                .collect();
            Some(if heights.iter().all(|&h| h > 0.0) {
                1.0
            } else if heights.iter().all(|&h| h < 0.0) {
                -1.0
            } else {
                0.0
            })
        })
        .collect()
}

/// **A cone face through its apex meshes at every scale and pose, and
/// on either nappe.** The chart lane triangulates a cone face in its
/// development (`mesh::trimmed`, "The development"), where the apex is
/// one point and a ruling a ray from it, so no triangle lies along a
/// ruling ([`geometry`]'s shape bound reds one), and the lattice, the
/// certificates and the fold census read a chart whose steps are the
/// row's at any scale. Each body here refused before that:
///
/// - the funnel of [`a_cone_face_through_its_apex_meshes_on_the_cone_row`]
///   scaled by `10⁻²`, `10²`, `300` and `10³`, translated far from the
///   origin, and turned and translated, each half at `δ` of `5·10⁻³`,
///   `10⁻³` and `2·10⁻⁴` of its size;
/// - a needle funnel, `(0, 0)`, `(0.02, 1)`, `(0, 1)`, at `δ = 10⁻³` and
///   `2·10⁻⁴`, whose triangles are the lattice's thinnest;
/// - a shifted funnel, `(0, 133.3)`, `(612.3, 911.1)`, `(0, 911.1)`, at
///   `δ = 0.18`, cut at `y = 533`;
/// - two funnels apex to apex, unioned: the lower one's face lies on
///   its surface's `v < 0` nappe and runs through its apex.
///
/// **The funnel ×10³ is pinned at the session box's refusal at the
/// default ε** (and read as it at any ε whose revolve refuses so, 10⁻⁶
/// among them), and its mesh there is lost. The funnel lies inside the
/// box: its rim, a circle of radius 1000 m, has its one vertex at
/// `(1000, 1000, 0)`, on the box's `+x` face at zero margin. The full
/// revolve joins its seam with a construction placeholder, a unit circle
/// through that vertex centred one metre further along `x`
/// (`geom_brep::EdgeCurveSpec::self_loop_circle_at`), which reaches
/// `x = 1002`; certification asks the box of it like any edge and refuses
/// it 2 m past (`OutsideSessionBox`, margin −2.0). The unit that retires
/// the placeholder,
/// `work/oneround/an-edge-with-no-locus-of-its-own-has-no-carrier.md`,
/// turns this case back to the mesh; until then the pin goes red the day
/// it builds.
#[test]
fn a_cone_face_through_its_apex_meshes_at_every_scale_and_pose() {
    let n = Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0);
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, 0.1, 0.2),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let far = Affine3::translation(Vec3::new(700.3, -577.7, 123.4));
    let unit = |k: f64| vec![(0.0, 0.0), (k, k), (0.0, k)];
    // A revolve the kernel refuses at the run's ε (at ε = 1e-12 the cone
    // certificate of the ×300, ×10³ and shifted funnels is past its
    // limit, `KernelLimit`, at their extent) is a
    // typed door refusal, printed and skipped, as `issue303`'s rows do; at
    // the default ε every body builds.
    let build = |pts: &[(f64, f64)], pose: Option<Affine3<f64>>| {
        let raw = try_revolved(pts)?;
        Ok::<_, String>(match pose {
            Some(pose) => posed("the funnel", raw, pose),
            None => finished("the funnel", raw, tol()),
        })
    };
    // (name, body, a point of the cut, its normal, the δ it meshes at)
    type Case = (
        String,
        Result<AtRestBody<f64>, String>,
        Point3<f64>,
        Vec3<f64>,
        Vec<f64>,
    );
    let cases: Vec<Case> = [1e-2, 1e2, 3e2, 1e3]
        .into_iter()
        .map(|k| {
            (
                format!("the funnel ×{k:e}"),
                build(&unit(k), None),
                Point3::new(0.0, 0.5 * k, 0.0),
                n,
                vec![5e-3 * k, 1e-3 * k, 2e-4 * k],
            )
        })
        .chain(
            [("translated", far), ("turned and translated", far * turn)].map(|(name, pose)| {
                (
                    format!("the funnel, {name}"),
                    build(&unit(1.0), Some(pose)),
                    pose.transform_point(Point3::new(0.0, 0.5, 0.0)),
                    pose.transform_vec(n),
                    vec![5e-3, 1e-3, 2e-4],
                )
            }),
        )
        .chain([
            (
                "the needle funnel".to_string(),
                build(&[(0.0, 0.0), (0.02, 1.0), (0.0, 1.0)], None),
                Point3::new(0.0, 0.5, 0.0),
                n,
                vec![1e-3, 2e-4],
            ),
            (
                "the shifted funnel".to_string(),
                build(&[(0.0, 133.3), (612.3, 911.1), (0.0, 911.1)], None),
                Point3::new(0.0, 533.0, 0.0),
                n,
                vec![0.18],
            ),
        ])
        .collect();
    for (name, body, at, normal, deltas) in cases {
        // The funnel ×10³'s seam placeholder is refused by the session box
        // at its revolve (the row's doc): required at the default ε, and
        // read so at any ε where the revolve refuses that way.
        if name == "the funnel ×1e3" {
            let refusal = body.as_ref().err().cloned().unwrap_or_default();
            let by_the_box = refusal.contains("DescriptionUncertified")
                && refusal.contains("OutsideSessionBox { margin: MarginDiag(Value(-2.0,");
            assert!(
                by_the_box || tol().eps().to_bits() != geom_core::tolerance::DEFAULT_EPS.to_bits(),
                "{name}: at the default ε its seam's placeholder circle is refused 2 m past \
                 the session box (`an-edge-with-no-locus-of-its-own-has-no-carrier` turns \
                 this back to the mesh): {refusal}"
            );
            if by_the_box {
                eprintln!("{name}: refused by the session box at its seam placeholder, pinned");
                continue;
            }
        }
        let body = match body {
            Ok(body) => body,
            Err(e) => {
                assert!(
                    tol().eps() < geom_core::tolerance::DEFAULT_EPS && e.contains("KernelLimit"),
                    "{name}: the revolve refuses at ε {:e} other than at the cone \
                     certificate's kernel limit below the default ε: {e}",
                    tol().eps()
                );
                eprintln!(
                    "{name}: the revolve refuses at ε {:e}, skipped: {e}",
                    tol().eps()
                );
                continue;
            }
        };
        let plane = topo::test_support::split_plane(at, normal, tol());
        let split = topo::splitting::split(&body, &plane, tol())
            .unwrap_or_else(|e| panic!("{name} splits, got {e:?}"));
        for (side, part) in [("above", &split.above), ("below", &split.below)] {
            let what = format!("{name}, {side}");
            let half = part.body().unwrap_or_else(|| panic!("{what}: a body"));
            assert_at_every(&what, half, &deltas, &Got::Meshed);
        }
    }
    let up = finished("the upper funnel", revolved(&unit(1.0)), tol());
    let down = finished(
        "the lower funnel",
        revolved(&[(0.0, 0.0), (0.0, -1.0), (1.0, -1.0)]),
        tol(),
    );
    let union = topo::union(&up, &down, tol()).expect("the funnels unite at their apex");
    let union = &union.body().expect("a body").body;
    let mut on = nappes(union);
    on.sort_by(f64::total_cmp);
    assert_eq!(
        on,
        vec![-1.0, 1.0],
        "one face on each nappe, each funnel's whole turn, none on both"
    );
    assert_at_every(
        "the funnels apex to apex",
        union,
        &[2e-2, 5e-3, 1e-3],
        &Got::Meshed,
    );
}

/// **The unit funnel cut near its apex meshes at every δ.** The funnel of
/// [`a_cone_face_through_its_apex_meshes_on_the_cone_row`] cut by the same
/// tilted plane through `(0, h, 0)`: the half above the cut has a section
/// ellipse within `h` of the apex, down to `h = 10⁻⁶`. Both halves mesh at
/// every δ from `2·10⁻²` to `5·10⁻⁵`, and the mesh is the body's
/// ([`geometry`]: within δ in truth, sampled).
///
/// Two things hold it. The cone's certificate is the flat triangle's own
/// deviation (`mesh`'s `cert::cert_cone`), so a triangle joining the
/// section's small end to a lattice row far round the axis is charged
/// what it sags, at its small radius; and the arm's rows are graded to
/// their own radius (`chart_table`'s `lattice_rows`), so the row next to
/// the small end stands a certified chord from it. Under rows uniform in
/// `v`, `h = 3·10⁻³` and `10⁻³` at `δ = 5·10⁻⁵` are truly past δ
/// (`1.63δ`, `1.23δ`) and refuse.
///
/// A needle funnel cut as near its apex meshes too
/// ([`a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`]).
///
/// A cut within a thousand ε of the apex is within the band's reach of
/// it: the split may refuse (at ε `10⁻⁶`, `h = 10⁻⁴` refuses
/// `KeptBoundaryUndecided`) or leave no body below (at ε `10⁻⁶`,
/// `h = 10⁻⁶`), each printed and skipped. Every half that is built meshes.
#[test]
fn the_unit_funnel_cut_near_its_apex_meshes_at_every_delta() {
    let n = Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0);
    let deltas = [2e-2, 5e-3, 1e-3, 2e-4, 5e-5];
    for h in [0.02, 1e-2, 3e-3, 1e-3, 1e-4, 1e-6] {
        let body = finished(
            "the funnel",
            revolved(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
            tol(),
        );
        let plane = topo::test_support::split_plane(Point3::new(0.0, h, 0.0), n, tol());
        // Within a thousand ε of the apex the band reaches the cut: the
        // split may refuse, or a half may be empty.
        let near = h <= 1000.0 * tol().eps();
        let split = match topo::splitting::split(&body, &plane, tol()) {
            Ok(split) => split,
            Err(e) => {
                assert!(
                    near,
                    "the funnel cut at {h:e} splits at ε {:e}, got {e:?}",
                    tol().eps()
                );
                eprintln!(
                    "the funnel cut at {h:e}: the split refuses at ε {:e}: {e:?}",
                    tol().eps()
                );
                continue;
            }
        };
        for (side, part) in [("above", &split.above), ("below", &split.below)] {
            let what = format!("the funnel cut at h = {h:e}, {side}");
            let Some(half) = part.body() else {
                assert!(near, "{what}: a body");
                eprintln!(
                    "{what}: no body at ε {:e}, the cut read through the apex",
                    tol().eps()
                );
                continue;
            };
            assert_at_every(&what, half, &deltas, &Got::Meshed);
        }
    }
}

/// **A ball across a cylinder's wall meshes.** The first pose of
/// `sweep`'s `cylinder_sphere_frame` rows: the section is one closed
/// fitted loop, a periodic cubic, on a cylinder face and a sphere face
/// that store its edges' `Pcurve::Projected` images (the union's one-band
/// ball face holds it as a ring). The sphere face is the chart lane's
/// sphere row's, and the chord pass sizes the section edge from its
/// image's speed bound (`chords::chart_image` admits a spline's projected
/// image). No section edge reads an interior knot past multiplicity one,
/// so `chords::nurbs_chord_count` takes every carrier.
#[test]
fn a_sphere_face_bounded_by_a_spline_section_meshes() {
    let cylinder = finished("the cylinder", rod(0.5, -1.0, 2.0), tol());
    let ball = posed(
        "the ball",
        ball(0.3),
        Affine3::translation(Vec3::new(0.5, 0.0, 0.0)),
    );
    for (op, run) in [
        ("cylinder ∩ ball", topo::intersect(&cylinder, &ball, tol())),
        ("cylinder ∪ ball", topo::union(&cylinder, &ball, tol())),
    ] {
        let built = run.unwrap_or_else(|e| panic!("{op}: the op builds, got {e:?}"));
        let body = &built.body().unwrap_or_else(|| panic!("{op}: a body")).body;
        let spline_faces: Vec<(SurfaceKind, Vec<Option<&str>>)> = body
            .faces()
            .filter_map(|(fk, _)| {
                let images: Vec<_> = body
                    .face(fk)?
                    .loops()
                    .flat_map(|(lk, _, _)| loop_forms(body, lk))
                    .filter(|(carrier, _)| *carrier == CurveKind::Nurbs)
                    .map(|(_, image)| image)
                    .collect();
                (!images.is_empty()).then(|| (kind_of(body, fk), images))
            })
            .collect();
        for kind in [SurfaceKind::Cylinder, SurfaceKind::Sphere] {
            assert!(
                spline_faces.iter().any(|(k, images)| *k == kind
                    && images.iter().all(|i| *i == Some("Projected"))),
                "{op}: a {kind:?} face is bounded by the spline section through its \
                 projected image: {spline_faces:?}"
            );
        }
        for (_, edge) in body.edges() {
            let Some(curve) = body.get_curve_geom(edge.curve).and_then(|g| g.certified()) else {
                continue;
            };
            if let geom::Curve3::Nurbs(net) = curve.carrier() {
                let runs: Vec<(f64, usize)> = net.knot_values().runs().collect();
                assert!(
                    runs[1..runs.len() - 1].iter().all(|k| k.1 == 1),
                    "{op}: a section edge reads an interior knot past multiplicity one: {runs:?}"
                );
            }
        }
        let bounded = section_images_are_bounded_near_their_speed(op, body);
        assert!(bounded > 0, "{op}: a sphere face's section image was read");
        assert_at_every(op, body, &SECTION_DELTAS, &Got::Meshed);
    }
}

/// How far above its sampled speed a section image's bound may read on
/// a sphere face, per axis. The ball's loop winds round its pole axis
/// 0.09 from it; part by part the azimuth bound reads 1.00004 of the
/// sampled speed and the latitude's 1.003, where the whole net's control
/// box reaches the axis and read `2.5·10¹³` or nothing.
const SECTION_SPEED_SLACK: f64 = 1.1;

/// Every spline section half-edge on a sphere face of `body` has a speed
/// bound at or above its image's sampled speed and within
/// [`SECTION_SPEED_SLACK`] of it on both axes. Answers how many it read.
///
/// *Breaks if* the bound reads the whole net's control box (it refuses,
/// or reads orders above the image), or one span's for the whole edge.
fn section_images_are_bounded_near_their_speed(what: &str, body: &topo::AtRestBody<f64>) -> usize {
    let mut read = 0;
    for (fk, _) in body.faces() {
        if kind_of(body, fk) != SurfaceKind::Sphere {
            continue;
        }
        for (lk, _, _) in body.face(fk).expect("a live face").loops() {
            let topo::LoopBoundary::Cycle { first } = body.get_loop(lk).expect("a loop").boundary
            else {
                continue;
            };
            for hek in body.loop_cycle(first).expect("a loop cycle") {
                let he = body.get_half_edge(hek).expect("a half-edge");
                let curve = body
                    .get_curve_geom(body.get_edge(he.edge).expect("an edge").curve)
                    .and_then(|g| g.certified())
                    .expect("a certified edge");
                if curve.carrier().kind() != CurveKind::Nurbs {
                    continue;
                }
                let image = body.pcurve(hek).expect("a stored image").pcurve();
                let (t0, t1) = curve.params();
                let bound = image
                    .speed_bound(t0, t1)
                    .unwrap_or_else(|e| panic!("{what}: a section image's bound, got {e:?}"));
                let at = |t: f64| {
                    let p = image.eval(t);
                    (p.x, p.y)
                };
                // A sphere's azimuth is an angle; its latitude is not.
                let turn = Some(core::f64::consts::TAU);
                let moved = test_utils::rates::sampled(at, (t0, t1), 20_000, (turn, None));
                for (axis, m, b) in [("u", moved.0, bound.0), ("v", moved.1, bound.1)] {
                    assert!(
                        m <= b * (1.0 + 1e-9) && b <= SECTION_SPEED_SLACK * m,
                        "{what}: along {axis} the image moves at {m} and its bound reads {b}"
                    );
                }
                read += 1;
            }
        }
    }
    read
}

// ---------------------------------------------------------------- rings

/// **A torus wall holding a spiric ring meshes on the torus row.** The
/// donut `(2, 0.5)` about `y` and the bar through its tube (`sweep`'s
/// `germ_plane_torus_spiric`, pose B2): the unions and the donut less the
/// bar keep the ovals as rings of torus faces, which the route sends to
/// the chart lane, and the lane triangulates each face's outer loop
/// less its ring. The other three ops put the spirics on an outer loop.
/// The bar's face `y = 0.25` is the tube's latitude `π/6`, so at
/// `δ = 10⁻³` the extreme chord point of the ring's spiric is within
/// rounding of where a lattice row and column cross: the lattice lays no
/// node within its clearance of the ring (`mesh::trimmed`'s
/// `BOUNDARY_CLEARANCE`), and the face meshes with every winding
/// resolved ([`geometry`]).
#[test]
fn a_torus_wall_holding_a_spiric_ring_meshes_on_the_torus_row() {
    let bar = brick::<f64>((-0.05, 0.05), (0.25, 0.35), (1.0, 3.0), tol());
    let (donut, bar) = (donut(), finished("B2", bar, tol()));
    let what = "the donut and B2 (A the donut)";
    assert_six(
        what,
        &donut,
        &bar,
        &[2e-2, 5e-3, 1e-3],
        &core::array::from_fn(|_| Got::Meshed),
    );
}

/// **A ball face holed by a tilted tube's rim meshes on the sphere
/// row.** `sweep`'s `a_tube_ending_on_a_ball` pose "tilted 1.2": the rim
/// misses the seam meridian and stays a ring of the one sphere face. Both
/// unions and ball ∖ tube mesh it as a ring. On ball ∖ tube the ring is
/// one whole projected circle stored a `u` period below its outer loop
/// (`lift_probes`), and the lane meshes it where `Body::face_lift` moves
/// it.
#[test]
fn a_ball_face_holding_a_tilted_ring_meshes_on_the_sphere_row() {
    let tube = posed(
        "the tube",
        rod(1.0, 1.0, 2.0),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 1.2),
    );
    let ball = finished("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
    assert_six(
        "the tilted tube on the ball (A the tube)",
        &tube,
        &ball,
        &[2e-2, 5e-3, 1e-3],
        &core::array::from_fn(|_| Got::Meshed),
    );
}

/// **The `z`-poled ball meshes at every radius.**
/// `sweep::test_support::ball_poled_z` turns a revolved ball a quarter
/// turn about `x`, which leaves its chart axis at `(0, cos(π/2), 1)`
/// with `cos(π/2) = 6.1e−17` in floats. The seam meridian's column is
/// `atan2(p · v_ref, p · u_ref)` at the meridian's mid point, and
/// `p · v_ref` is the residue of an exact zero. At `r = 1` and `0.3`
/// it rounds to `0.0`; at `r = √2` and `0.1` it is a nonzero below
/// spade's coordinate floor (`u = −4.8e−49` at `√2`), which the crate's
/// CDT feed (`cdt::spade_point`) enters as `0.0`.
#[test]
fn a_z_poled_ball_of_radius_root_two() {
    let deltas = [2e-2, 5e-3];
    for r in [SQRT_2, 0.1, 1.0, 0.3] {
        assert_at_every(
            &format!("the z-poled ball, r = {r}"),
            &topo::test_support::finished(
                "the body",
                ball_poled_z(r, Vec3::zero(), tol()),
                geom_core::Tol::witness(),
            ),
            &deltas,
            &Got::Meshed,
        );
    }
}

/// `body` meshes at `delta`, passes `check_mesh`, and its signed volume.
fn meshed_volume(what: &str, body: &topo::AtRestBody<f64>, delta: f64) -> f64 {
    let m = mesh::tessellate(body, delta, tol())
        .unwrap_or_else(|e| panic!("{what}: meshes at δ = {delta:e}, got {e:?}"));
    mesh::validate::check_mesh(&m).unwrap_or_else(|e| panic!("{what}: check_mesh: {e:?}"));
    mesh::validate::signed_volume(&m)
}

/// **A ball, turned and placed every way a user turns one, meshes and
/// encloses the ball**, at about forty radii over `[0.07, 40]`. Every
/// mesh vertex lies on the sphere, so the mesh is an inscribed
/// polyhedron: its volume is at most `4/3·π·r³` and short of it by at
/// most the sphere's area times δ. `check_mesh` alone cannot see a
/// wrong region; the bracket can.
#[test]
fn a_turned_ball_meshes_its_whole_volume_at_every_radius() {
    use core::f64::consts::{FRAC_PI_3, PI};
    let n = 40;
    let rot =
        |axis: Vec3<f64>, angle: f64| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let diagonal = Vec3::new(1.0, 1.0, 0.0) * (1.0 / SQRT_2);
    for k in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let r = 0.07 * (40.0f64 / 0.07).powf(k as f64 / (n - 1) as f64);
        let delta = r / 50.0;
        let z = ball_poled_z(r, Vec3::zero(), tol());
        let poses: [(&str, topo::AtRestBody<f64>); 8] = [
            (
                "poled z",
                topo::test_support::finished("the body", z.clone(), geom_core::Tol::witness()),
            ),
            (
                "poled x",
                topo::test_support::finished(
                    "the body",
                    sweep::test_support::ball_poled(r, Vec3::zero(), Vec3::unit_x(), tol()),
                    geom_core::Tol::witness(),
                ),
            ),
            (
                "then ¼ turn about y",
                topo::test_support::finished(
                    "the body",
                    (*posed(
                        "y",
                        topo::test_support::finished(
                            "the body",
                            z.clone(),
                            geom_core::Tol::witness(),
                        ),
                        rot(Vec3::unit_y(), FRAC_PI_2),
                    ))
                    .clone(),
                    geom_core::Tol::witness(),
                ),
            ),
            (
                "then ¼ turn about x",
                topo::test_support::finished(
                    "the body",
                    (*posed(
                        "x",
                        topo::test_support::finished(
                            "the body",
                            z.clone(),
                            geom_core::Tol::witness(),
                        ),
                        rot(Vec3::unit_x(), FRAC_PI_2),
                    ))
                    .clone(),
                    geom_core::Tol::witness(),
                ),
            ),
            (
                "then π/3 about z",
                topo::test_support::finished(
                    "the body",
                    (*posed(
                        "π/3",
                        topo::test_support::finished(
                            "the body",
                            z.clone(),
                            geom_core::Tol::witness(),
                        ),
                        rot(Vec3::unit_z(), FRAC_PI_3),
                    ))
                    .clone(),
                    geom_core::Tol::witness(),
                ),
            ),
            (
                "then 3π/2 about z",
                topo::test_support::finished(
                    "the body",
                    (*posed(
                        "3π/2",
                        topo::test_support::finished(
                            "the body",
                            z.clone(),
                            geom_core::Tol::witness(),
                        ),
                        rot(Vec3::unit_z(), 1.5 * PI),
                    ))
                    .clone(),
                    geom_core::Tol::witness(),
                ),
            ),
            (
                "then ¼ turn about (1,1,0)/√2",
                topo::test_support::finished(
                    "the body",
                    (*posed(
                        "diag",
                        topo::test_support::finished(
                            "the body",
                            z.clone(),
                            geom_core::Tol::witness(),
                        ),
                        rot(diagonal, FRAC_PI_2),
                    ))
                    .clone(),
                    geom_core::Tol::witness(),
                ),
            ),
            (
                "off the origin",
                topo::test_support::finished(
                    "the body",
                    ball_poled_z(r, Vec3::new(0.3, -1.7, 2.9), tol()),
                    geom_core::Tol::witness(),
                ),
            ),
        ];
        let ball = 4.0 / 3.0 * PI * r.powi(3);
        let slack = 4.0 * PI * r * r * delta;
        for (pose, body) in &poses {
            let what = format!("ball r = {r}, {pose}");
            let v = meshed_volume(&what, body, delta);
            assert!(
                v <= ball && v >= ball - slack,
                "{what}: volume {v} outside [{}, {ball}]",
                ball - slack
            );
        }
    }
}

/// **A slab cut by a ball whose chart axis is an ulp off the cut's
/// normal** (`ball_poled_z`'s pole is `(0, 6.1e−17, 1)` against the
/// slab's `z` face) meshes, and its volume is the slab's less the cap,
/// `π·h²·(3r − h)/3`, within the cap's area times δ: every vertex of
/// the cavity lies on the sphere or on the cut circle, so the cavity
/// mesh is inscribed in the cap.
#[test]
fn a_slab_cut_by_an_ulp_tilted_ball_meshes_its_volume() {
    use core::f64::consts::PI;
    let slab = finished(
        "the slab",
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let (r, h, delta) = (0.09, 0.05, 1e-3);
    let ball = finished(
        "the ball",
        ball_poled_z(r, Vec3::new(0.5, 0.5, 1.0 + r - h), tol()),
        tol(),
    );
    let cut = topo::subtract(&slab, &ball, tol()).expect("the cut builds");
    let body = &cut.body().expect("a body").body;
    let v = meshed_volume("the slab less the cap", body, delta);
    let cap = PI * h * h * (3.0 * r - h) / 3.0;
    let slack = 2.0 * PI * r * h * delta;
    assert!(
        v >= 1.0 - cap && v <= 1.0 - cap + slack,
        "volume {v} outside [{}, {}]",
        1.0 - cap,
        1.0 - cap + slack
    );
}

/// **A bar through a pipe's wall meshes in every op**, the three bars of
/// `work/tesslane/a-notched-or-ringed-cylinder-wall-does-not-tessellate.md`
/// and the brick turned 0.3 rad about `x` (`sweep`'s `verbs_germarms`).
/// The notched walls, an iso domain that is no rectangle, and the holed
/// walls, rings of rulings and arcs or of ellipse arcs alike, take the
/// chart lane's cylinder lattice. ∩ and
/// bar ∖ pipe mesh, the turned bar's through the same arm.
#[test]
fn a_notched_or_holed_pipe_wall_meshes() {
    let pipe = finished("the pipe", rod(1.0, -2.0, 4.0), tol());
    let deltas = [5e-3, 1e-3, 2e-4];
    let meshed = core::array::from_fn(|_| Got::Meshed);
    for (what, x, y, z) in [
        ("the bar through", (-1.1, 1.1), (-0.3, 0.3), (-0.3, 0.3)),
        ("the bar half in", (0.5, 1.1), (-0.3, 0.3), (-0.3, 0.3)),
        (
            "the bar off the axis",
            (-1.1, 1.1),
            (0.15, 0.7),
            (-0.4, 0.1),
        ),
    ] {
        let bar = finished("the bar", brick::<f64>(x, y, z, tol()), tol());
        assert_six(
            &format!("{what} (A the pipe)"),
            &pipe,
            &bar,
            &deltas,
            &meshed,
        );
    }
    let turned = posed(
        "the turned bar",
        topo::test_support::finished(
            "the body",
            brick::<f64>((-1.1, 1.1), (0.2, 0.7), (-0.15, 0.15), tol()),
            geom_core::Tol::witness(),
        ),
        Affine3::rotation_about_axis(Point3::new(0.0, 0.45, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.3),
    );
    assert_six(
        "the bar turned 0.3 (A the pipe)",
        &pipe,
        &turned,
        &deltas,
        &meshed,
    );
}

/// **A sphere face notched by parallels and meridians meshes on the
/// sphere row.** The `z`-poled ball less a quarter-turn wedge of a box
/// whose two side planes hold the axis — once from below the south pole
/// to a parallel, across the chart's seam and beside it, and once from a
/// parallel past the north pole: the ball's face keeps a re-entrant
/// corner at the parallel, bounded by rims and meridians alone. Like
/// every curved face it meshes on the chart lane's sphere arm, over the
/// domain the lift reads from its loop, and every op meshes at every δ
/// and is the body's ([`geometry`]). The cone and the torus have
/// no such row: the boolean refuses a box through either wall
/// (`CurvedPierceUnsupported`), so no door builds their notch.
#[test]
fn a_notched_sphere_face_meshes_on_the_sphere_row() {
    let ball = finished(
        "the ball",
        ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()),
        tol(),
    );
    let band = geom_core::Band::linear(tol()).expect("the probes' band");
    for (what, z, turn) in [
        ("from below, across the seam", (-2.0, 0.3), -0.785),
        ("from below, beside the seam", (-2.0, 0.3), 0.3),
        ("from above", (0.3, 2.0), 2.0),
    ] {
        let wedge = posed(
            "the wedge",
            topo::test_support::finished(
                "the body",
                brick::<f64>((0.0, 3.0), (0.0, 3.0), z, tol()),
                geom_core::Tol::witness(),
            ),
            Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), turn),
        );
        let cut = op_of(&ball, &wedge, "A ∖ B");
        let notched = cut
            .faces()
            .filter(|(fk, f)| {
                let surface = cut.face_surface(*fk).expect("a live face");
                f.rings.is_empty()
                    && surface.kind() == SurfaceKind::Sphere
                    && geom_brep::props::require_iso_rectangle(
                        surface,
                        &topo::props::loop_edges(cut.cycle_loop(f.outer).expect("a cycle loop"))
                            .expect("a loop")
                            .0,
                        band,
                    ) == Err(geom_brep::props::PropsError::NotIsoRectangle {
                        what: "props_rim_level",
                    })
            })
            .count();
        assert!(notched > 0, "{what}: the cut keeps a notched sphere face");
        assert_six(
            &format!("{what} (A the ball)"),
            &ball,
            &wedge,
            &[5e-3, 1e-3, 2e-4],
            &core::array::from_fn(|_| Got::Meshed),
        );
    }
}

/// **A needle funnel cut near its apex meshes at every δ.** The funnel
/// of rim radius `0.02` cut by the tilted plane of
/// [`the_unit_funnel_cut_near_its_apex_meshes_at_every_delta`] through
/// `(0, h, 0)`, `h` of `10⁻³` and `10⁻⁵`: the half above is one cone
/// face a whole turn round whose small end is `h` from the apex. Both
/// halves mesh at δ `10⁻³`, `2·10⁻⁴` and `3·10⁻⁵`, each mesh is the
/// body's ([`geometry`]), and the two halves' volumes sum to the cone's
/// within the mesh's chord loss. It holds because the chart lane
/// grades every gap of a cone face more than a quarter turn round to its
/// lower radius (`trimmed::reach_graded`): with no row inside the radius
/// where every chord certifies, the triangulation joined the small end
/// to the first row across most of a turn, and a triangle reaching past
/// a quarter turn winds into the surface (`FoldedTriangle`).
///
/// Off the default ε a split that refuses or leaves no half is printed
/// and skipped.
#[test]
fn a_needle_funnel_cut_at_its_apex_meshes_at_every_delta() {
    let n = Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0);
    let (rim, height) = (0.02_f64, 1.0);
    let whole = core::f64::consts::PI * rim * rim * height / 3.0;
    // The lateral area, a loose bound on what the chords cut off.
    let side = core::f64::consts::PI * rim * rim.hypot(height);
    let exact = tol().eps() == geom_core::tolerance::DEFAULT_EPS;
    for h in [1e-3, 1e-5] {
        let body = finished(
            "the needle funnel",
            revolved(&[(0.0, 0.0), (rim, height), (0.0, height)]),
            tol(),
        );
        let plane = topo::test_support::split_plane(Point3::new(0.0, h, 0.0), n, tol());
        let split = match topo::splitting::split(&body, &plane, tol()) {
            Ok(split) => split,
            Err(e) => {
                assert!(!exact, "the needle funnel cut at {h:e} splits, got {e:?}");
                eprintln!(
                    "the needle funnel cut at {h:e}: the split refuses at ε {:e}: {e:?}",
                    tol().eps()
                );
                continue;
            }
        };
        let (Some(above), Some(below)) = (split.above.body(), split.below.body()) else {
            assert!(!exact, "the needle funnel cut at {h:e}: two halves");
            eprintln!(
                "the needle funnel cut at {h:e}: a half empty at ε {:e}",
                tol().eps()
            );
            continue;
        };
        for delta in [1e-3, 2e-4, 3e-5] {
            let mut sum = 0.0;
            for (side_name, half) in [("above", above), ("below", below)] {
                let what =
                    format!("the needle funnel cut at h = {h:e}, {side_name}, δ = {delta:e}");
                assert_eq!(got(half, delta), Got::Meshed, "{what}");
                sum += meshed_volume(&what, half, delta);
            }
            assert!(
                sum <= whole * (1.0 + 1e-9) && whole - sum <= side * delta,
                "the needle funnel cut at h = {h:e}, δ = {delta:e}: the halves hold {sum:e} \
                 of the cone's {whole:e}"
            );
        }
    }
}

/// **A needle funnel a quarter turn round meshes as its lattice lays it,
/// ungraded.** The funnel of
/// [`a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`] revolved a
/// quarter turn and cut at `h = 10⁻³` by the same plane: its cone faces
/// span a quarter turn, where no triangle reaches past one, so the
/// chart lane grades none of their gaps (`trimmed::reach_graded`), and
/// each half meshes to the triangle count its ungraded lattice gives:
/// 554 triangles above, the lattice's 544 and 10 more from the fold
/// rebuild of its triangles beside the apex that face away from the cone
/// at a corner, and 362 below. The half below is the cone within
/// `h = 10⁻³` of the apex, whose radius is far inside δ, so its azimuth
/// step is vacuous: it is counted at the angular cap, two columns over
/// its quarter turn however that window was read (here 1.3e-14 long),
/// which `repeat_columns` lifts to three, and its rows are laid at
/// `ρ_max` times the cap. `ρ_max` is the cut section's slant box's
/// largest, times `sin α`: the image's slant is the section's height
/// held as the section is, whose box over the edge reads the rim's own
/// slant, `1.0002e-3` (`h/cos α`), where the slant restated as a free
/// harmonic read `1.0021e-3`; a radius a fifth of a percent smaller
/// lays four more triangles (358 on the free slant). The half above has a finite step under the
/// cap, and the cap moves neither. What the row is for is that the grading
/// leaves a quarter-turn face alone: with the quarter-turn exemption taken
/// out of `reach_graded` the half above holds 578. The count is held at
/// the default ε; off
/// it each half meshes, and a split that refuses is printed and skipped.
#[test]
fn a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice() {
    let n = Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0);
    let lp = ProfileLoop::polygon(
        [(0.0, 0.0), (0.02, 1.0), (0.0, 1.0)]
            .iter()
            .map(|&(x, y)| Point2::new(x, y)),
    );
    let quarter = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(FRAC_PI_2),
        tol(),
    )
    .expect("the quarter funnel revolves")
    .body
    .into_body();
    let body = finished("the quarter funnel", quarter, tol());
    let plane = topo::test_support::split_plane(Point3::new(0.0, 1e-3, 0.0), n, tol());
    let exact = tol().eps() == geom_core::tolerance::DEFAULT_EPS;
    let split = match topo::splitting::split(&body, &plane, tol()) {
        Ok(split) => split,
        Err(e) => {
            assert!(!exact, "the quarter funnel splits, got {e:?}");
            eprintln!(
                "the quarter funnel: the split refuses at ε {:e}: {e:?}",
                tol().eps()
            );
            return;
        }
    };
    let mut counts = Vec::new();
    for (side, part) in [("above", &split.above), ("below", &split.below)] {
        let half = part.body().unwrap_or_else(|| panic!("{side}: a body"));
        let m = mesh::tessellate(half, 1e-3, tol())
            .unwrap_or_else(|e| panic!("the quarter funnel, {side}: meshes, got {e:?}"));
        mesh::validate::check_mesh(&m).expect("a closed mesh");
        assert_eq!(got(half, 1e-3), Got::Meshed, "the quarter funnel, {side}");
        counts.push(m.patches.iter().map(|p| p.triangles.len()).sum::<usize>());
    }
    if tol().eps() == geom_core::tolerance::DEFAULT_EPS {
        assert_eq!(
            counts,
            vec![554, 362],
            "the halves' triangles, above and below"
        );
    }
}

/// **A cone sliver between two plane faces meshes manifold.** The
/// cone of [`a_cone_wall_holding_a_ring_meshes_on_the_cone_row`]
/// met by the same box, its edge scaled toward the apex by `s` (and
/// shifted `xf·s` across the axis): the intersection is a sliver of
/// three faces, a cone face between two section-ellipse arcs and the two
/// plane faces those arcs bound. Each plane face's triangulation has no
/// interior point, so it joins the points of its arc to one another; the
/// cone face is one or two lattice cells across, so its triangulation
/// joins boundary points too. A side both make would be an edge of four
/// triangles, which only `check_mesh` sees; the
/// join splits, in each face that has it inside, every side two patches both make, and every side of a triangle all of whose corners are points two faces share where both lay such a triangle (`mesh::join`). Each cell meshes, passes
/// `check_mesh` and is the body's ([`geometry`]).
///
/// Before any of that, with the cone arm reading the ear alone, `xf = 0`,
/// `s = 10⁻³` was
/// non-manifold at every δ here in both orders, on the edge between mesh
/// points five chord steps apart on one arc, under rows uniform in `v`
/// and under the arm's graded rows alike; `xf = 0`, `s = 0.03`, `A ∩ B` at
/// δ `2·10⁻²` is under the graded rows alone. Of the twelve `xf = 0.5`
/// cells of `A ∩ B`, eight are under the graded rows (`s = 0.1` at
/// `2·10⁻²`; `0.03` at `2·10⁻²` and `5·10⁻³`; `0.01` at the same two;
/// `10⁻³` at all three) and one under rows uniform in `v` (`s = 0.03` at
/// `5·10⁻³`).
///
/// At the default ε all twelve slivers are built and mesh. Off it the
/// boolean refuses some (`CurvedPierceUnsupported`, or an escalated
/// pierce), each printed and skipped, and the built ones mesh: the row
/// prints how many.
#[test]
fn a_cone_sliver_between_two_plane_faces_meshes_manifold() {
    use core::f64::consts::FRAC_PI_6;
    let height = 1.2 / FRAC_PI_6.tan();
    let cone = posed(
        "the cone",
        revolved(&[(0.0, 0.0), (1.2, 0.0), (0.0, height)]),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), FRAC_PI_2),
    );
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        -50f64.to_radians(),
    );
    let mut meshed = 0;
    for (s, xf) in [
        (1e-3, 0.0),
        (0.03, 0.0),
        (0.1, 0.5),
        (0.03, 0.5),
        (0.01, 0.5),
        (1e-3, 0.5),
    ] {
        let edge = Point3::new(xf * s, height - 1.5 * s, 0.0);
        let wedge = posed(
            "the box",
            topo::test_support::finished(
                "the body",
                brick::<f64>((0.0, 6.0), (0.0, 6.0), (-3.0, 3.0), tol()),
                geom_core::Tol::witness(),
            ),
            Affine3::translation(edge - Point3::origin()) * turn,
        );
        // Off the default ε the boolean may not build a sliver.
        let may_not_build = tol().eps() != geom_core::tolerance::DEFAULT_EPS;
        for (op, run) in [
            ("A ∩ B", topo::intersect(&cone, &wedge, tol())),
            ("B ∩ A", topo::intersect(&wedge, &cone, tol())),
        ] {
            let what = format!("the cone met {s:e} under its apex, xf = {xf}, {op}");
            let body = match run.as_ref().map(|r| r.body()) {
                Ok(Some(body)) => &body.body,
                other => {
                    let other = format!("{:?}", other.map(|b| b.is_some()));
                    assert!(
                        may_not_build,
                        "{what}: a body at ε {:e}, got {other}",
                        tol().eps()
                    );
                    eprintln!("{what}: not built at ε {:e}: {other}", tol().eps());
                    continue;
                }
            };
            assert_at_every(&what, body, &[2e-2, 5e-3, 1e-3], &Got::Meshed);
            meshed += 1;
        }
    }
    eprintln!(
        "{meshed} of 12 slivers built and meshed at ε {:e}",
        tol().eps()
    );
    assert!(
        meshed == 12 || tol().eps() != geom_core::tolerance::DEFAULT_EPS,
        "every sliver is built at the default ε ({meshed})"
    );
}

/// **A cone wall holding a ring of ellipse arcs meshes on the cone row**
/// (`sweep`'s `cone_join_lane`, pose T1): the unions and cone ∖ box keep
/// the ring, and the chart lane meshes the face in the cone's
/// development, the ring with the outer loop; the other three ops trim
/// the cone face's outer loop by an ellipse.
#[test]
fn a_cone_wall_holding_a_ring_meshes_on_the_cone_row() {
    let height = 1.2 / FRAC_PI_6.tan();
    let cone = posed(
        "the cone",
        revolved(&[(0.0, 0.0), (1.2, 0.0), (0.0, height)]),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), FRAC_PI_2),
    );
    let edge = Point3::new(0.5 * 0.6, height - 1.5 * 0.6, 0.0);
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        -50f64.to_radians(),
    );
    let wedge = posed(
        "the box",
        topo::test_support::finished(
            "the body",
            brick::<f64>((0.0, 6.0), (0.0, 6.0), (-3.0, 3.0), tol()),
            geom_core::Tol::witness(),
        ),
        Affine3::translation(edge - Point3::origin()) * turn,
    );
    assert_six(
        "T1 (A the cone)",
        &cone,
        &wedge,
        &[2e-2, 5e-3, 1e-3],
        &core::array::from_fn(|_| Got::Meshed),
    );
}

// ------------------------------------------------------- creased lofts

/// **A line rim on a loft wall cut at its sub-arc joints meshes at
/// every δ.** Degree-1 lofts of a square whose `+x` side bulges by the
/// listed amounts, one section a metre (`sweep`'s `degree1_loft_slabs`).
/// The loft cuts the side's wall at every section's sub-arc joint, and
/// each section's line at the same joint, so no line rim crosses a
/// crease and `trim_polygon`'s crease check is never reached
/// (`work/tesslane/a-line-rim-on-a-creased-loft-wall-does-not-mesh.md`).
#[test]
fn a_line_rim_on_a_loft_wall_cut_at_its_joints_meshes_at_every_delta() {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let section = |b: f64| -> Section {
        vec![bulge_loop(
            (0..4)
                .map(|i| {
                    let (x, y) = corners[i];
                    (Point2::new(x, y), if i == 1 { b } else { 0.0 })
                })
                .collect(),
        )]
    };
    let deltas = [5e-3, 2e-3, 1e-3, 5e-4];
    let ok = Got::Meshed;
    let cases: [(&[f64], [&Got; 4]); 4] = [
        (&[0.0, 1.0, 0.0], [&ok; 4]),
        (&[1.0, 0.2, 1.0], [&ok; 4]),
        (&[1.0, 0.2, 0.0, 0.7, 1.0], [&ok; 4]),
        (&[0.0, 1.0, 0.3, 0.0], [&ok; 4]),
    ];
    for (bulges, want) in cases {
        let sections: Vec<Section> = bulges.iter().map(|&b| section(b)).collect();
        #[allow(clippy::cast_precision_loss)]
        let zs: Vec<f64> = (0..bulges.len()).map(|i| i as f64).collect();
        let lofted = loft_body::<f64>(&sections, &stacked_at(&zs), 1, tol())
            .unwrap_or_else(|e| {
                panic!(
                    "{bulges:?} lofts: {}",
                    e.render(geom_brep::recourse::Reading::Build)
                )
            })
            .body
            .into_body();
        for (delta, want) in deltas.into_iter().zip(want) {
            assert_eq!(
                &got(
                    &topo::test_support::finished(
                        "the body",
                        lofted.clone(),
                        geom_core::Tol::witness()
                    ),
                    delta
                ),
                want,
                "{bulges:?}, δ = {delta:e}"
            );
        }
    }
}

// ------------------------------------------------- one-column NURBS bands

/// The section of a blade `2·scale` wide and `0.01·scale` thick, turned
/// by `turn` about the sketch origin.
pub(super) fn blade(scale: f64, turn: f64) -> Section {
    let (s, c) = turn.sin_cos();
    let p = |x: f64, y: f64| {
        let (x, y) = (x * scale, y * scale);
        (x * c - y * s, x * s + y * c)
    };
    quad([
        p(-1.0, -0.005),
        p(1.0, -0.005),
        p(1.0, 0.005),
        p(-1.0, 0.005),
    ])
}

/// A loft of [`blade`] sections at `zs`, each turned `rate·z`.
pub(super) fn lofted_blade(zs: &[f64], rate: f64, degree: usize) -> topo::AtRestBody<f64> {
    let sections: Vec<Section> = zs.iter().map(|&z| blade(1.0, rate * z)).collect();
    loft_body::<f64>(&sections, &stacked_at(zs), degree, tol())
        .unwrap_or_else(|e| {
            panic!(
                "the blade lofts: {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        })
        .body
}

/// Per spline face of a meshed blade: `(the width of its bottom rim,
/// its triangle count, how many of its triangle corners are points no
/// edge's polyline holds)`, narrow faces first.
fn blade_walls(body: &topo::AtRestBody<f64>, delta: f64) -> Vec<(f64, usize, usize)> {
    let mesh = mesh::tessellate(body, delta, tol())
        .unwrap_or_else(|e| panic!("the blade meshes at δ = {delta:e}, got {e:?}"));
    mesh::validate::check_mesh(&mesh)
        .unwrap_or_else(|e| panic!("the blade's mesh at δ = {delta:e}: {e:?}"));
    let shared: HashSet<u32> = mesh
        .boundaries
        .iter()
        .flat_map(|b| b.points.iter().copied())
        .collect();
    let mut walls: Vec<(f64, usize, usize)> = mesh
        .patches
        .iter()
        .filter(|p| kind_of(body, p.face) == SurfaceKind::Nurbs)
        .map(|p| {
            let ids: HashSet<u32> = p.triangles.iter().flatten().copied().collect();
            let floor: Vec<Point3<f64>> = ids
                .iter()
                .map(|&i| mesh.positions[i as usize])
                .filter(|q| q.z.abs() < 1e-12)
                .collect();
            let width = floor
                .iter()
                .flat_map(|a| floor.iter().map(move |b| (*a - *b).norm()))
                .fold(0.0, f64::max);
            let interior = ids.iter().filter(|i| !shared.contains(i)).count();
            (width, p.triangles.len(), interior)
        })
        .collect();
    walls.sort_by(|a, b| a.0.total_cmp(&b.0));
    walls
}

/// **A wall narrower than one column of its own lattice meshes on its
/// boundary chords alone.** A blade `2 × 0.01` lofted at degree 3
/// through four sections turned 0.4 rad a metre. Each narrow wall's
/// band schedule is one band of ONE column (`nuc == 1`) and 165, 520 and
/// 1642 rows at these δ, so `per_cell_candidates` emits no point for
/// it: the face's triangles are two per boundary chord of its long
/// sides, and none of its corners is a lattice point. The wide walls
/// carry lattice points. Measured worst certificates of the narrow
/// walls: `7.0e−5`, `1.8e−5`, `5.2e−6`.
#[test]
fn a_one_column_wall_meshes_on_its_boundary_chords_alone() {
    let body = lofted_blade(&[0.0, 1.0, 2.0, 3.0], 0.4, 3);
    for (delta, narrow_triangles) in [(1e-2, 330), (1e-3, 1040), (1e-4, 3284)] {
        let walls = blade_walls(&body, delta);
        assert_eq!(walls.len(), 4, "δ = {delta:e}: four walls");
        for (width, triangles, interior) in &walls[..2] {
            assert!(
                (width - 0.01).abs() < 1e-9 && *triangles == narrow_triangles && *interior == 0,
                "δ = {delta:e}: a narrow wall is {narrow_triangles} triangles on no lattice \
                 point: width {width}, {triangles} triangles, {interior} lattice points"
            );
        }
        for (width, _, interior) in &walls[2..] {
            assert!(
                (width - 2.0).abs() < 1e-9 && *interior > 0,
                "δ = {delta:e}: a wide wall carries lattice points: width {width}, {interior}"
            );
        }
    }
}

/// **A one-column band whose rows are raised adds no point.** The blade
/// lofted at degree 2 through stations `0, 0.01, 0.02, 0.5, 1`
/// (`lofted_circle`'s uneven stations), so each wall has three bands of
/// unlike aspect and `band_schedule` raises the rows of the tall ones.
///
/// Straight, every wall's bands are `nuc == 1` with rows `1, 1, 1 → 3`,
/// and the mesh is the box's eight corners and twelve triangles at
/// every δ. Turned 0.01 rad a metre, the walls curve: at δ `1e−1` all
/// four walls are one-column bands with rows `1, 1 → 2, 2 → 5` and
/// carry six triangles each; at `5e−2`, rows `1, 1 → 2, 3 → 5` and
/// eight; at `1e−2` the narrow walls have rows `1, 2 → 3, 6 → 9` and
/// eighteen. None of those walls has a lattice point, and each meshes:
/// measured worst certificates `3.3e−3` (wide) and `1.9e−5` (narrow) at
/// δ `1e−1`, `2.5e−3` and `1.4e−5` at `5e−2`, `5.9e−6` (narrow) at
/// `1e−2`.
#[test]
fn a_one_column_band_with_raised_rows_adds_no_lattice_point() {
    let zs = [0.0, 0.01, 0.02, 0.5, 1.0];
    let straight = lofted_blade(&zs, 0.0, 2);
    for delta in [1e-2, 1e-3, 1e-4] {
        let mesh = mesh::tessellate(&straight, delta, tol())
            .unwrap_or_else(|e| panic!("the straight blade meshes at δ = {delta:e}, got {e:?}"));
        mesh::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("the straight blade's mesh at δ = {delta:e}: {e:?}"));
        let triangles: usize = mesh.patches.iter().map(|p| p.triangles.len()).sum();
        assert_eq!(
            (mesh.positions.len(), triangles),
            (8, 12),
            "the straight blade at δ = {delta:e}: its corners and nothing else"
        );
    }
    let turned = lofted_blade(&zs, 0.01, 2);
    for (delta, narrow, wide) in [(1e-1, 6, Some(6)), (5e-2, 8, Some(8)), (1e-2, 18, None)] {
        let walls = blade_walls(&turned, delta);
        assert_eq!(walls.len(), 4, "δ = {delta:e}: four walls");
        for (width, triangles, interior) in &walls[..2] {
            assert!(
                (width - 0.01).abs() < 1e-9 && *triangles == narrow && *interior == 0,
                "δ = {delta:e}: a narrow wall is {narrow} triangles on no lattice point: \
                 width {width}, {triangles} triangles, {interior} lattice points"
            );
        }
        for (width, triangles, interior) in &walls[2..] {
            assert!(
                (width - 2.0).abs() < 1e-9
                    && wide.is_none_or(|n| *triangles == n && *interior == 0),
                "δ = {delta:e}: a wide wall of one column is {wide:?} triangles on no lattice \
                 point: width {width}, {triangles} triangles, {interior} lattice points"
            );
        }
    }
}

/// The donut `(2, 0.5)` about `y` of the torus ring rows.
fn donut() -> AtRestBody<f64> {
    let torus = bulge_loop(vec![
        (Point2::new(2.0, -0.5), 1.0),
        (Point2::new(2.0, 0.5), 1.0),
    ]);
    let donut = revolve(&validated(vec![torus]), axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body();
    finished("the torus", donut, tol())
}

/// T1's cone, apex and all, turned a quarter about `y`, and its box,
/// whose edge sits at `(0.5·s, h − 1.5·s, 0)`: at `s = 0.6` the
/// `cone_join_lane` pose, smaller `s` moving the box's cut toward the
/// apex.
fn t1_toward_the_apex(s: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let height = 1.2 / FRAC_PI_6.tan();
    let cone = posed(
        "the cone",
        revolved(&[(0.0, 0.0), (1.2, 0.0), (0.0, height)]),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), FRAC_PI_2),
    );
    let edge = Point3::new(0.5 * s, height - 1.5 * s, 0.0);
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        -50f64.to_radians(),
    );
    let wedge = posed(
        "the box",
        topo::test_support::finished(
            "the body",
            brick::<f64>((0.0, 6.0), (0.0, 6.0), (-3.0, 3.0), tol()),
            geom_core::Tol::witness(),
        ),
        Affine3::translation(edge - Point3::origin()) * turn,
    );
    (cone, wedge)
}

/// The op `op` of `six(a, b)`'s, built.
pub(super) fn op_of(a: &AtRestBody<f64>, b: &AtRestBody<f64>, op: &str) -> topo::AtRestBody<f64> {
    let (_, run) = six(a, b)
        .into_iter()
        .find(|(name, _)| *name == op)
        .expect("one of the six ops");
    let built = run.unwrap_or_else(|e| panic!("{op}: the op builds, got {e:?}"));
    topo::test_support::finished(
        "the body",
        Body::clone(&built.body().unwrap_or_else(|| panic!("{op}: a body")).body),
        geom_core::Tol::witness(),
    )
}

/// Each `(op, δ, want)`: op `op` of `a` and `b` answers `want` at `δ`;
/// or, where `refuses` names the boolean's refusal of the pose at this
/// run's ε, every op refuses to build with that variant.
fn assert_ops(
    what: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    refuses: Option<&str>,
    want: &[(&str, f64, Got)],
) {
    let runs = six(a, b);
    for (op, delta, want) in want {
        let (_, run) = runs
            .iter()
            .find(|(name, _)| name == op)
            .expect("one of the six ops");
        match (run, refuses) {
            (Ok(built), None) => {
                let body = &built
                    .body()
                    .unwrap_or_else(|| panic!("{what}, {op}: a body"))
                    .body;
                assert_eq!(&got(body, *delta), want, "{what}, {op}, δ = {delta:e}");
            }
            (Err(e), Some(variant)) => {
                let text = format!("{e:?}");
                assert!(
                    text.starts_with(variant),
                    "{what}, {op}: the boolean refuses {variant} at ε {:e}, got {text}",
                    tol().eps()
                );
            }
            (Ok(_), Some(variant)) => panic!(
                "{what}, {op}: builds at ε {:e}, where it refused {variant}",
                tol().eps()
            ),
            (Err(e), None) => panic!("{what}, {op}: the op builds, got {e:?}"),
        }
    }
}

/// The ε rows the suite runs a pose at: the default, `10⁻⁶` and the
/// least ε ([`test_utils::least_eps`]).
fn eps_rows() -> [f64; 3] {
    [geom_core::tolerance::DEFAULT_EPS, 1e-6, test_utils::least_eps()]
}

/// The boolean's refusal of a pose at this run's ε, by variant name,
/// from `refuses`' `(ε, variant)` rows; `None` where it builds, at every
/// other row of [`eps_rows`]. A run at an ε that is not one of those rows
/// fails loud: the pose has not been read there.
fn refused_at(refuses: &[(f64, &'static str)]) -> Option<&'static str> {
    let eps = tol().eps();
    assert!(
        eps_rows().contains(&eps),
        "ε {eps:e} is not one of the rows this pose is stated at, {:?}",
        eps_rows()
    );
    refuses.iter().find(|(e, _)| *e == eps).map(|&(_, v)| v)
}

/// The deck translation the door moves each ring of each curved face of
/// `body` by.
fn ring_moves(body: &topo::AtRestBody<f64>) -> Vec<(SurfaceKind, (i32, i32))> {
    let band = geom_core::Band::linear(tol()).expect("the probes' band");
    body.faces()
        .filter(|(fk, f)| !f.rings.is_empty() && kind_of(body, *fk) != SurfaceKind::Plane)
        .flat_map(|(fk, _)| {
            let lift = body
                .face_lift(fk, band)
                .unwrap_or_else(|e| panic!("the door places the rings, got {e:?}"));
            lift.rings()
                .iter()
                .map(|r| (kind_of(body, fk), (r.by().u, r.by().v)))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// **A ring stored a period away meshes where the door moves it**, on
/// the torus and the cylinder as on ball ∖ tube. B2 turned 0.7 about `y`
/// leaves both ringed torus faces' rings a `u` period from their outer
/// loops; the bar `(0.5, 1.1) × (0.15, 0.7) × (−0.4, 0.1)` turned 5.0
/// about `z` leaves the pipe wall's. The door moves each `(1, 0)`, and
/// every op meshes at every δ. Meshed where it is stored, the ring is a
/// period outside its face.
#[test]
fn a_ring_stored_a_period_away_meshes_where_the_door_moves_it() {
    let turned = |what, raw, axis: Vec3<f64>, angle: f64| {
        posed(
            what,
            raw,
            Affine3::rotation_about_axis(Point3::origin(), axis, angle),
        )
    };
    let pipe = finished("the pipe", rod(1.0, -2.0, 4.0), tol());
    let cases = [
        (
            "the donut and B2 turned 0.7",
            donut(),
            turned(
                "B2",
                topo::test_support::finished(
                    "the body",
                    brick::<f64>((-0.05, 0.05), (0.25, 0.35), (1.0, 3.0), tol()),
                    geom_core::Tol::witness(),
                ),
                Vec3::new(0.0, 1.0, 0.0),
                0.7,
            ),
            SurfaceKind::Torus,
        ),
        (
            "the pipe and the bar turned 5.0",
            pipe,
            turned(
                "the bar",
                topo::test_support::finished(
                    "the body",
                    brick::<f64>((0.5, 1.1), (0.15, 0.7), (-0.4, 0.1), tol()),
                    geom_core::Tol::witness(),
                ),
                Vec3::new(0.0, 0.0, 1.0),
                5.0,
            ),
            SurfaceKind::Cylinder,
        ),
    ];
    for (what, a, b, kind) in &cases {
        let moved: Vec<_> = ["A ∪ B", "B ∪ A", "A ∖ B"]
            .into_iter()
            .flat_map(|op| ring_moves(&op_of(a, b, op)))
            .collect();
        assert!(
            !moved.is_empty() && moved.iter().all(|m| *m == (*kind, (1, 0))),
            "{what}: every ring a period off, moved (1, 0): {moved:?}"
        );
        assert_six(
            what,
            a,
            b,
            &[2e-2, 5e-3, 1e-3],
            &core::array::from_fn(|_| Got::Meshed),
        );
    }
}

/// **Ringed curved faces that still refuse, by cause.** Each pose is a
/// ring the lane reads and a face it could not mesh; the ringed ops
/// (both unions and the difference that keeps the ring) answer by the
/// variant the cause raises, or mesh where the cause is gone.
///
/// - **A cone face whose ring is nearest its apex**: T1's box moved
///   toward the apex ([`t1_toward_the_apex`]) keeps the cone face's
///   ring. At `s = 0.1`, `0.03` and `0.01` the face meshes at every δ
///   and the mesh is the body's: the cone's certificate is the flat
///   triangle's own deviation (`mesh`'s `cert::cert_cone`), where a
///   bound over the triangle's chart box refused `CertificateExceeded`
///   at the finer δ. At `s = 10⁻³` the door answers
///   `Undecided { cause: None }`: no in-band decision stopped it, so the
///   reading of the outer loop ran past its work bounds or found no
///   window with lever arms round the ring's point.
/// - **A torus outer loop with spirics, which meshes**: the donut less a
///   slab has spirics on its torus faces' outer loops, and a stub turned
///   0.33 about `y` rings one of them. The spiric image's box is read
///   over the span, so it tightens as the ring reader halves it, and the
///   ring places and the face meshes at every δ; it answered
///   `undecided` while the box was the whole period's
///   (`work/lathe/an-analytic-outer-loops-whole-span-boxes-never-tighten-under-the-ring-reader.md`).
/// - **A sphere ring passing near a pole**
///   (`work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`):
///   a tube of radius 0.3 tilted 0.22 about `x` and turned 3 about `z`
///   rings the ball's face about 0.006 rad from its pole: at
///   `δ = 2·10⁻²` a triangle folds over the ring's chord there and the
///   lane splits it (`mesh::trimmed`'s winding census), and every δ
///   meshes.
///
/// **At each ε.** Where the boolean builds, every answer is the same at
/// ε `10⁻⁶` and `10⁻¹²` as at the default. Some poses are past what the
/// boolean builds there, and refuse to: at `10⁻⁶`, the cone at
/// `s = 0.01` (`Escalated`, on `PierceCurvature`) and `10⁻³`
/// (`CurvedPierceUnsupported`) and the torus pose (`Escalated`).
#[test]
fn ringed_curved_faces_that_still_refuse_answer_by_cause() {
    let ringed = |want: [Got; 3]| -> Vec<(&'static str, f64, Got)> {
        ["A ∪ B", "B ∪ A", "A ∖ B"]
            .into_iter()
            .flat_map(|op| {
                [2e-2, 5e-3, 1e-3]
                    .into_iter()
                    .zip(want.clone())
                    .map(move |(d, w)| (op, d, w))
            })
            .collect()
    };
    let meshed = || core::array::from_fn(|_| Got::Meshed);
    let unsupported = "CurvedPierceUnsupported";
    for (s, refuses, want) in [
        (0.1, refused_at(&[]), meshed()),
        (0.03, refused_at(&[]), meshed()),
        (0.01, refused_at(&[(1e-6, "Escalated")]), meshed()),
        (
            1e-3,
            refused_at(&[(1e-6, unsupported)]),
            core::array::from_fn(|_| Got::Unread(SurfaceKind::Cone, "undecided")),
        ),
    ] {
        let (a, b) = t1_toward_the_apex(s);
        assert_ops(
            &format!("T1's box at s = {s}"),
            &a,
            &b,
            refuses,
            &ringed(want),
        );
    }
    let slab = finished(
        "the slab",
        brick::<f64>((-0.6, 0.6), (-1.0, 1.0), (1.2, 2.8), tol()),
        tol(),
    );
    let holed = finished(
        "the donut less the slab",
        op_of(&donut(), &slab, "A ∖ B"),
        tol(),
    );
    let stub = posed(
        "the stub",
        topo::test_support::finished(
            "the body",
            brick::<f64>((-0.02, 0.02), (-0.1, 0.1), (2.3, 3.0), tol()),
            geom_core::Tol::witness(),
        ),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), 0.33),
    );
    assert_ops(
        "the holed donut and the stub turned 0.33",
        &holed,
        &stub,
        refused_at(&[(1e-6, "Escalated")]),
        &ringed(meshed()),
    );
    let tube = posed(
        "the tube",
        rod(0.3, 1.0, 2.0),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 3.0)
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 0.22),
    );
    let ball = finished("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
    let sphere = [Got::Meshed, Got::Meshed, Got::Meshed];
    let want: Vec<_> = ["A ∪ B", "B ∪ A", "B ∖ A"]
        .into_iter()
        .flat_map(|op| {
            [2e-2, 5e-3, 1e-3]
                .into_iter()
                .zip(sphere.clone())
                .map(move |(d, w)| (op, d, w))
        })
        .collect();
    assert_ops(
        "the near-pole tube on the ball (A the tube)",
        &tube,
        &ball,
        refused_at(&[]),
        &want,
    );
}

/// **A ringless cone face near its apex meshes sound**
/// (`work/tesslie/a-cone-face-near-its-apex-meshes-an-edge-of-four-triangles.md`,
/// one step up from `work/tesslie/two-faces-cutting-one-ear-of-a-shared-chord-chain-leave-a-four-use-edge.md`).
/// T1's cone and its box at `s = 0.03` ([`t1_toward_the_apex`]): A ∩ B
/// and B ∩ A keep no ring, and at `δ = 5·10⁻³` the mesh passes
/// `check_mesh` and is the body's. With the cone arm reading the ear
/// alone, the cone face and the plane face across one section arc both
/// made the chord between two points of that arc four steps apart, an
/// edge of four triangles in a mesh `tessellate` returned; the join splits
/// that side in each (`mesh::join`;
/// [`a_cone_sliver_between_two_plane_faces_meshes_manifold`] holds the
/// family). The same at ε `10⁻⁶` and `10⁻¹²`.
#[test]
fn a_ringless_cone_face_near_its_apex_meshes_sound() {
    let (a, b) = t1_toward_the_apex(0.03);
    assert_ops(
        "T1's box at s = 0.03",
        &a,
        &b,
        refused_at(&[]),
        &[("A ∩ B", 5e-3, Got::Meshed), ("B ∩ A", 5e-3, Got::Meshed)],
    );
}

/// **A cone face met on its axis meshes at every δ**
/// (`work/tesslane/a-cone-face-met-on-its-axis-meshes-a-triangle-wound-against-it.md`).
/// T1's cone and its box with the box's edge at `(0, h − 1.5·s, 0)`, so
/// the edge crosses the cone's axis: in the ops that keep the cone's
/// wall about that edge (both unions, cone ∖ box) the cone face is half
/// the cone, apex to rim, each side ruling split where the box meets it.
/// Its lift is two rows, the rim and the apex, so the chart lane walks it
/// (`ruled_walk`): its triangles join its rim to the apex in order of
/// angle, and no triangle takes three points of one ruling. A
/// triangulation of its chart, where the apex is a row and a ruling a
/// column, fans the apex down the column beside the split side into
/// triangles of no area, which the join refuses (`crates/mesh/README.md`
/// `[mesh.winding]`).
///
/// **By ε.** Every cell meshes at the default, `10⁻⁶` and `10⁻¹²`.
#[test]
fn a_cone_face_met_on_its_axis_meshes_at_every_delta() {
    let height = 1.2 / FRAC_PI_6.tan();
    for s in [0.6, 0.3] {
        let cone = posed(
            "the cone",
            revolved(&[(0.0, 0.0), (1.2, 0.0), (0.0, height)]),
            Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), FRAC_PI_2),
        );
        let turn = Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            -50f64.to_radians(),
        );
        let edge = Point3::new(0.0, height - 1.5 * s, 0.0);
        let wedge = posed(
            "the box",
            topo::test_support::finished(
                "the body",
                brick::<f64>((0.0, 6.0), (0.0, 6.0), (-3.0, 3.0), tol()),
                geom_core::Tol::witness(),
            ),
            Affine3::translation(edge - Point3::origin()) * turn,
        );
        for op in ["A ∪ B", "B ∪ A", "A ∖ B"] {
            let body = op_of(&cone, &wedge, op);
            for delta in [2e-2, 5e-3, 1e-3] {
                assert_eq!(
                    got(&body, delta),
                    Got::Meshed,
                    "the box's edge on the cone's axis, s = {s}, {op}, δ = {delta:e}"
                );
            }
        }
    }
}

/// **A rod's sliver between two plane faces meshes manifold.** The
/// rod `rod(r, 0, 2)` met by `brick((0, 6), (−3, 3), (−0.4, 0.4))` turned
/// `0.05` about `y` and moved to `(r·(1 − s), 0, 1)`: the intersection's
/// cylinder face is a strip a lattice cell or two across between two
/// section-ellipse arcs, and each arc's plane face has no interior point,
/// so it joins the points of its arc freely. With the cylinder arm
/// reading the ear alone, each cell here meshed with an edge of four
/// triangles (`check_mesh`'s `NonManifoldEdge { count: 4 }`), one plane
/// face and the cylinder face each using one chord of an arc as an
/// interior edge; now the
/// join splits, in each face that has it inside, every side two patches both make, and every side of a triangle all of whose corners are points two faces share where both lay such a triangle (`mesh::join`).
#[test]
fn a_rod_sliver_between_two_plane_faces_meshes_manifold() {
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), 0.05);
    for (r, s, deltas) in [
        (1.0, 1e-2, &[2e-2, 5e-3][..]),
        (1.0, 1e-3, &[2e-2, 5e-3][..]),
        (0.2, 1e-2, &[2e-2, 5e-3, 1e-3][..]),
    ] {
        let rod = posed("the rod", rod(r, 0.0, 2.0), Affine3::identity());
        let slab = posed(
            "the slab",
            topo::test_support::finished(
                "the body",
                brick::<f64>((0.0, 6.0), (-3.0, 3.0), (-0.4, 0.4), tol()),
                geom_core::Tol::witness(),
            ),
            Affine3::translation(Vec3::new(r * (1.0 - s), 0.0, 1.0)) * turn,
        );
        let what = format!("the rod of radius {r} met {s:e} inside its wall");
        match topo::intersect(&rod, &slab, tol())
            .as_ref()
            .map(|m| m.body())
        {
            Ok(Some(body)) => assert_at_every(&what, &body.body, deltas, &Got::Meshed),
            // Off the default ε the boolean may not build a sliver.
            other => {
                let other = format!("{:?}", other.map(|b| b.is_some()));
                assert!(
                    tol().eps() != geom_core::tolerance::DEFAULT_EPS,
                    "{what}: a body at the default ε, got {other}"
                );
                eprintln!("{what}: not built at ε {:e}: {other}", tol().eps());
            }
        }
    }
}

/// **A ball less a half-space a hair under its pole meshes manifold.** The unit ball less `brick((−3, 3), (−3, 3),
/// (−6, 0))` moved to `z = 1 − 3·10⁻³` and then turned `0.8` about `y`:
/// the cap's sphere face is a cell or two across under one circle, whose
/// plane face joins the circle's points freely. With the sphere arm
/// reading the ear alone it meshed at δ `2·10⁻²` with an edge of four
/// triangles; now the
/// join splits, in each face that has it inside, every side two patches both make, and every side of a triangle all of whose corners are points two faces share where both lay such a triangle (`mesh::join`).
#[test]
fn a_ball_less_a_half_space_under_its_pole_meshes_manifold() {
    let ball = posed(
        "the ball",
        topo::test_support::finished(
            "the body",
            ball_poled_z(1.0, Vec3::zero(), tol()),
            geom_core::Tol::witness(),
        ),
        Affine3::identity(),
    );
    let half = posed(
        "the half-space",
        topo::test_support::finished(
            "the body",
            brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-6.0, 0.0), tol()),
            geom_core::Tol::witness(),
        ),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), 0.8)
            * Affine3::translation(Vec3::new(0.0, 0.0, 1.0 - 3e-3)),
    );
    let what = "the ball less a half-space 3e-3 under its pole";
    match topo::subtract(&ball, &half, tol())
        .as_ref()
        .map(|m| m.body())
    {
        Ok(Some(body)) => assert_at_every(what, &body.body, &[2e-2], &Got::Meshed),
        other => {
            let other = format!("{:?}", other.map(|b| b.is_some()));
            assert!(
                tol().eps() != geom_core::tolerance::DEFAULT_EPS,
                "{what}: a body at the default ε, got {other}"
            );
            eprintln!("{what}: not built at ε {:e}: {other}", tol().eps());
        }
    }
}

/// **Two crossing rods mesh manifold.** A rod
/// `rod(r, −2, 4)` met by a second `rod(r′, −2, 4)` turned `θ` about `y`:
/// each cylinder face of the result is bounded by arcs of the two rods'
/// intersection curve, and the face across each arc joins its points
/// freely at a coarse δ. With the cylinder arm reading the ear alone each
/// cell here meshed with an edge of four triangles; now the join splits,
/// in each face that has it inside, every side two patches both make, and
/// every side of a triangle all of whose corners are points two faces
/// share where both lay such a triangle (`mesh::join`).
///
/// **What this row holds, and what it does not.** Each cylinder face is
/// held to `n − 2 + 2h + 2p` triangles (`common::rowless::Count`), `p`
/// read off the patch. The equality is true of any triangulation of the
/// face's points, whatever inserted them — rows laid again pass it too —
/// so it holds that the patch is a triangulation of its points, and
/// neither that the face lays no row nor what the join's split costs.
/// "No rows" is held by the rowless rows (`rowless_cylinders`): `p = 0`
/// on the walls, `p = 4` on the two-hole cells.
///
/// **Before the join split them**, the chart lane's shared-side cure put
/// a point inside nearly every triangle of the first triangulation here
/// (measured on the first pair: 86 triangles at δ 0.5, 182 at 0.1, 408 at
/// 0.02, up to 2.2 times what the face took when it laid rows); that cure
/// retired with `work/tesslane/the-mesh-cures-a-side-two-faces-can-both-make-three-ways.md`.
#[test]
fn crossing_rods_mesh_manifold() {
    for (r, r2, theta, op, deltas) in [
        (1.0, 0.999, FRAC_PI_2, "A ∖ B", &[0.5, 0.1, 2e-2][..]),
        (1.0, 0.999, 1.2, "A ∖ B", &[0.5, 0.1, 2e-2][..]),
        (0.3, 0.3, 0.5, "A ∩ B", &[0.1, 2e-2][..]),
    ] {
        let a = posed("a rod", rod(r, -2.0, 4.0), Affine3::identity());
        let b = posed(
            "a rod across it",
            rod(r2, -2.0, 4.0),
            Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), theta),
        );
        let what = format!("rods of radius {r} and {r2} crossing at {theta}, {op}");
        let run = if op == "A ∩ B" {
            topo::intersect(&a, &b, tol())
        } else {
            topo::subtract(&a, &b, tol())
        };
        match run.as_ref().map(|m| m.body()) {
            // The volume a full reading takes off the B-rep costs seconds
            // on these bodies, so it is read once, at δ 0.1; the other δ
            // are held to the class's own question, `check_mesh`.
            Ok(Some(body)) => {
                let body = &body.body;
                assert_eq!(got(body, 0.1), Got::Meshed, "{what}, δ = 0.1");
                for &delta in deltas {
                    let mesh = mesh::tessellate(body, delta, tol())
                        .unwrap_or_else(|e| panic!("{what}, δ = {delta:e}: meshes, got {e:?}"));
                    mesh::validate::check_mesh(&mesh)
                        .unwrap_or_else(|e| panic!("{what}, δ = {delta:e}: {e:?}"));
                    for patch in &mesh.patches {
                        if kind_of(body, patch.face) != SurfaceKind::Cylinder {
                            continue;
                        }
                        let c = crate::common::rowless::count(body, &mesh, patch.face);
                        assert_eq!(
                            c.triangles,
                            c.euler(),
                            "{what}, δ = {delta:e}: {c:?} is no triangulation of its points"
                        );
                    }
                }
            }
            // Off the default ε the boolean may not build the pair.
            other => {
                let other = format!("{:?}", other.map(|b| b.is_some()));
                assert!(
                    tol().eps() != geom_core::tolerance::DEFAULT_EPS,
                    "{what}: a body at the default ε, got {other}"
                );
                eprintln!("{what}: not built at ε {:e}: {other}", tol().eps());
            }
        }
    }
}

/// **A pipe notched by a box cornered on the cylinder's seam meshes at
/// every δ.** The unit pipe `z ∈ [−2, 2]` less `brick((0, 3), (0, 3), z)`
/// for `z ∈ (0.5, 3)` and `z ∈ (−0.5, 0.5)`: the box's corner edge lies on
/// the seam's half-plane, so the wall beside the notch has a side on the
/// seam (`u = 0` and `u = 2π` of the chart). The retired lane refused that
/// neighbour `CertificateExceeded` at a bound of about 0.4 at every δ here
/// (`work/tesslane/a-seam-cornered-cylinder-notchs-rectangle-neighbour-exceeds-its-certificate.md`).
/// On the chart lane every face meshes and the mesh passes `check_mesh`:
/// a return of that refusal, or any other, is red.
#[test]
fn a_pipe_notched_on_its_seam_meshes_at_every_delta() {
    let pipe = finished("the pipe", rod(1.0, -2.0, 4.0), tol());
    for (what, z) in [("z (0.5, 3)", (0.5, 3.0)), ("z (-0.5, 0.5)", (-0.5, 0.5))] {
        let notch = finished(
            "the box",
            brick::<f64>((0.0, 3.0), (0.0, 3.0), z, tol()),
            tol(),
        );
        let cut = topo::subtract(&pipe, &notch, tol())
            .unwrap_or_else(|e| panic!("{what}: the cut builds: {e:?}"));
        let body = Body::clone(&cut.body().expect("a body").body);
        for delta in [5e-3, 1e-3, 2e-4] {
            let mesh = mesh::tessellate(
                &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
                delta,
                tol(),
            )
            .unwrap_or_else(|e| panic!("{what} at δ {delta}: meshes: {e:?}"));
            assert_eq!(
                mesh::validate::check_mesh(&mesh).map(|_| ()),
                Ok(()),
                "{what} at δ {delta}: check_mesh"
            );
        }
    }
}
