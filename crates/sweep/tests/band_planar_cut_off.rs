//! **The plane–plane band's cut-off** (`work/band/a-plane-plane-blend-
//! cannot-end-at-an-unrequested-corner.md`, steps 1 to 3): a straight
//! band ends at a trivalent vertex of one convexity as the request
//! decides — all three edges, the corner patch; the edge alone, the
//! cut-off in the end face's plane section of the band (a chord at any
//! angle for a chamfer, and for a fillet an arc of a circle at a
//! perpendicular end face and of an ellipse at an oblique one); two,
//! the turn, refused.
//!
//! Every built row is checked at its closed form and at tier 3, with
//! naming totality; the box rows are checked once more against an
//! independent boolean (the box less the half-space prism beyond each
//! chamfer plane), which reaches the same solid by another door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::{Curve3, Surface};
use geom_core::RigidMotion;
use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, CertifiedBounds, Point2, Point3, Real, Tol};
use profile::SketchPlane;
use sweep::blend::END_FACE_CURVED;
use sweep::blend::build::{Blended, fillet_edges};
use sweep::blend::{BlendError, UnbuiltEnd};
use sweep::chamfer::chamfer_edges;
use sweep::test_support::{
    assert_naming_totality, block, cube, pocket_die, prism, prism_on, realized,
};
use topo::{Body, EdgeKey, query, validate_geometric};

/// The band size every row asks for, meters.
pub(crate) const D: f64 = 0.1;

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

pub(crate) fn volume(body: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", body.clone(), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("closed-form props");
    assert_eq!(p.enclosure.volume_pad, 0.0, "the inventory is closed-form");
    p.enclosure.volume
}

/// The widest certified enclosure a row accepts as a claim: the
/// quadrature lane's half-width follows the run's eps, `1e-6` at the
/// default and finer rows and a thousand eps at the coarse one.
pub(crate) fn pad_ceiling() -> f64 {
    (1e3 * tol().eps()).max(1e-6)
}

/// How near a carve's volume midpoint sits to the closed form on an
/// ellipse-trimmed band, set by the run's eps alone and never by the
/// enclosure, so a row cannot pass by its enclosure widening: `1e-8` at
/// the default and finer rows (measured within `7e-9`), ten eps at the
/// coarse one (measured within `1.4e-6`).
pub(crate) fn midpoint_tol() -> f64 {
    (10.0 * tol().eps()).max(1e-8)
}

/// **How far the carve's round end arcs and mitres stray from the faces
/// they join**: over 65 points of each circle or ellipse arc the carve
/// minted, the largest distance from either face's stored plane,
/// cylinder or sphere, with the number of arcs read.
pub(crate) fn arc_residual(out: &Blended<f64>) -> (usize, f64) {
    let rec = &out.naming;
    let (mut arcs, mut worst) = (0, 0.0f64);
    let minted = rec
        .arcs
        .iter()
        .map(|(e, _, _)| e)
        .chain(rec.mitres.iter().map(|(e, _)| e));
    for arc in minted {
        let e = out.body.get_edge(*arc).expect("a minted arc");
        let c = out
            .body
            .get_curve_geom(e.curve)
            .and_then(|g| g.certified())
            .expect("a certified arc");
        if !matches!(c.carrier(), Curve3::Circle(..) | Curve3::Ellipse(..)) {
            continue;
        }
        arcs += 1;
        let surfaces = [e.he_plus, e.he_minus].map(|h| {
            let f = out.body.face_of_half_edge(h).expect("an arc's face");
            out.body.face_surface(f).expect("a stored surface").clone()
        });
        let (t0, t1) = c.params();
        for k in 0..=64 {
            let p = c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 64.0);
            for s in &surfaces {
                let d = match *s {
                    Surface::Plane { frame, .. } => {
                        let (origin, normal) = (frame.origin(), frame.axis());
                        (p - origin).dot(normal).abs()
                    }
                    Surface::Cylinder { frame, radius, .. } => {
                        let (origin, axis) = (frame.origin(), frame.axis());
                        let d = p - origin;
                        ((d - axis * d.dot(axis)).norm() - radius.get()).abs()
                    }
                    Surface::Sphere { frame, radius, .. } => {
                        let center = frame.origin();
                        ((p - center).norm() - radius.get()).abs()
                    }
                    Surface::Torus { frame, ring } => {
                        let d = p - frame.origin();
                        let up = d.dot(frame.axis());
                        let out = (d - frame.axis() * up).norm() - ring.major_radius();
                        (out.hypot(up) - ring.minor_radius()).abs()
                    }
                    ref other => panic!("an end arc joins a {other:?}"),
                };
                worst = worst.max(d);
            }
        }
    }
    (arcs, worst)
}

/// A body's volume and the half-width of its certified enclosure, at any
/// scalar: the enclosure's midpoint, and its half-width plus the
/// quadrature lane's pad (zero on a closed-form `f64` inventory, the
/// lane's on a curved face trimmed by an ellipse: a fillet's band at an
/// oblique end face).
///
/// **Measured at the resolution the rows' claims need.** A resolution is
/// read over the whole surface (`[tolerance.measure]`), so its half-width
/// is at most `len·A/2` for the body's area `A`; the rows claim a pad
/// under [`pad_ceiling`] and a midpoint within [`midpoint_tol`], so the
/// body is asked at the `len` that holds its half-width to a quarter of
/// the tighter of the two, never finer than ε. The area is the pinned
/// reading's.
pub(crate) fn volume_enclosure<
    T: topo::CertifiedPolicy
        + Bounds
        + CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>(
    body: &Body<T>,
) -> (f64, f64) {
    let finished =
        topo::test_support::finished("the measured body", topo::Body::clone(body), tol());
    let pinned = topo::mass_properties(
        &finished,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("certified props");
    let area = pinned.enclosure.surface_area.hi();
    let len = (0.5 * midpoint_tol().min(pad_ceiling()) / area).max(tol().eps());
    let p = topo::mass_properties(&finished, tol(), topo::test_support::resolution(len))
        .expect("certified props");
    let (lo, hi) = (p.enclosure.volume.lo(), p.enclosure.volume.hi());
    (0.5 * (lo + hi), 0.5 * (hi - lo) + p.enclosure.volume_pad)
}

/// The edge of `body` between the two points, either way round, at any
/// scalar (its vertices read at their midpoints), to `1e-12` of the
/// points' scale.
pub(crate) fn edge<T: Real + Bounds>(body: &Body<T>, a: [f64; 3], b: [f64; 3]) -> EdgeKey {
    let scale = a.iter().chain(&b).fold(1.0f64, |m, x| m.max(x.abs()));
    let mid = |x: T| 0.5 * (x.lo() + x.hi());
    let at = |p: Point3<T>, q: [f64; 3]| {
        let d = [mid(p.x) - q[0], mid(p.y) - q[1], mid(p.z) - q[2]];
        d.iter().map(|x| x * x).sum::<f64>().sqrt() < 1e-12 * scale
    };
    let point = |v| {
        *body
            .get_point(body.get_vertex(v).expect("v").point)
            .expect("p")
    };
    query::all_edges(body)
        .into_iter()
        .find(|&e| {
            let (v0, v1) = body.edge_vertices(e).expect("an edge");
            let ps = point(v0);
            let pt = point(v1);
            (at(ps, a) && at(pt, b)) || (at(ps, b) && at(pt, a))
        })
        .unwrap_or_else(|| panic!("an edge between {a:?} and {b:?}"))
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Verb {
    Chamfer,
    Fillet,
}

impl Verb {
    pub(crate) fn run(
        self,
        body: &Body<f64>,
        edges: &[EdgeKey],
    ) -> Result<Blended<f64>, BlendError> {
        self.run_finished(&sweep::test_support::at_rest(body, tol()), edges)
    }

    /// [`Self::run`] on an operand already finished.
    pub(crate) fn run_finished(
        self,
        body: &topo::AtRestBody<f64>,
        edges: &[EdgeKey],
    ) -> Result<Blended<f64>, BlendError> {
        match self {
            Self::Chamfer => chamfer_edges(body, edges, D, tol()),
            Self::Fillet => fillet_edges(body, edges, D, tol()),
        }
        .map_err(|r| r.error)
    }

    /// The section a band of size `D` removes from (or adds to) a right
    /// dihedral.
    pub(crate) fn section(self) -> f64 {
        self.section_at(D, PI / 2.0)
    }

    /// The section a band of size `r` removes from (or adds to) a
    /// dihedral of interior angle `theta`: the chamfer's triangle
    /// `r²·sin θ / 2`, the fillet's kite less its sector
    /// `r²·(cot(θ/2) − (π − θ)/2)`.
    pub(crate) fn section_at(self, r: f64, theta: f64) -> f64 {
        match self {
            Self::Chamfer => r * r * theta.sin() / 2.0,
            Self::Fillet => r * r * (1.0 / (theta / 2.0).tan() - (PI - theta) / 2.0),
        }
    }

    /// How far the section's centroid stands off each support, along
    /// the other: `d/3` for the chamfer's triangle, `r·(10 − 3π)/(12 −
    /// 3π)` for the region between a right dihedral and its ball. A
    /// band cut off by two planes oblique to its edge removes the
    /// section times the length between them at that centroid.
    pub(crate) fn centroid(self) -> f64 {
        match self {
            Self::Chamfer => D / 3.0,
            Self::Fillet => D * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI),
        }
    }

    /// What one corner patch takes back from the three prisms meeting
    /// at a right trihedron: the cube closed forms' per-corner term
    /// (`common::oracles`), `(2/3)d³` for the chamfer and
    /// `(2 − 7π/12)r³` for the fillet.
    pub(crate) fn corner(self) -> f64 {
        self.corner_at(D)
    }

    /// [`Self::corner`] at band size `r`.
    pub(crate) fn corner_at(self, r: f64) -> f64 {
        match self {
            Self::Chamfer => 2.0 / 3.0 * r.powi(3),
            Self::Fillet => (2.0 - 7.0 * PI / 12.0) * r.powi(3),
        }
    }
}

/// Carve, and check what holds of every built row: tier 3, Euler on one
/// genus-0 shell, naming totality, and `ΔV = removed` (negative where
/// the band adds material) — to `1e-12` on a closed-form inventory, and
/// within the certified enclosure where an ellipse trims a band.
pub(crate) fn carve(
    body: &Body<f64>,
    edges: &[EdgeKey],
    verb: Verb,
    removed: f64,
    what: &str,
) -> Blended<f64> {
    let out = verb.run(body, edges).unwrap_or_else(|e| {
        panic!(
            "{what} ({verb:?}): builds, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    validate_geometric(&out.body, tol())
        .unwrap_or_else(|e| panic!("{what} ({verb:?}): tier 3, got {e:?}"));
    let c = topo::readback::euler_counts(&out.body);
    assert_eq!(
        (c.s, c.h()),
        (1, Ok(0)),
        "{what} ({verb:?}): one closed genus-0 shell"
    );
    assert_naming_totality(body, &out, edges, what);
    let ((v0, pad0), (v1, pad1)) = (volume_enclosure(body), volume_enclosure(&out.body));
    let (dv, pad) = (v0 - v1, pad0 + pad1);
    assert!(
        pad < pad_ceiling() && (dv - removed).abs() < 1e-12 + pad,
        "{what} ({verb:?}): ΔV {dv} ± {pad} vs the closed form {removed}"
    );
    assert!(
        (dv - removed).abs() < midpoint_tol(),
        "{what} ({verb:?}): ΔV's midpoint {dv} is off the closed form {removed}"
    );
    let (_, stray) = arc_residual(&out);
    assert!(
        stray < 1e-12,
        "{what} ({verb:?}): an end arc strays {stray} from a face it joins"
    );
    out
}

/// The box every box row carves: `2 × 1.5 × 1`, low corner at the
/// origin, so its three edge lengths are told apart.
pub(crate) fn the_box() -> Body<f64> {
    block(2.0, 1.5, 1.0, tol())
}

/// **One edge of a box**, both verbs, at the prism closed form: the
/// band runs the edge's whole length and is cut off at both end faces,
/// perpendicular to it.
#[test]
fn one_edge_of_a_box_is_cut_off_at_both_end_faces() {
    let body = the_box();
    let e = edge(&body, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    for verb in [Verb::Chamfer, Verb::Fillet] {
        let out = carve(&body, &[e], verb, verb.section() * 2.0, "one edge");
        assert_eq!(out.blend_faces.len(), 1, "one band");
        assert!(out.corner_faces.is_empty(), "no corner patch");
        let rec = &out.naming;
        assert_eq!(rec.arcs.len(), 2, "one end curve per end");
        assert_eq!(rec.feet.len(), 4, "two feet per end");
        assert_eq!(rec.dead.vertices.len(), 2, "both old vertices retired");
    }
}

/// **Every proper subset this suite names**, each ending at unrequested
/// corners: two parallel edges of one face (the rim between their
/// ends split twice), the box's four edges along `x` (every rim of both
/// end faces split twice), and the three edges of one corner — a patch
/// at the corner and a cut-off at each far end.
#[test]
fn proper_subsets_of_a_box_end_at_their_unrequested_corners() {
    let body = the_box();
    let top_front = edge(&body, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    let top_back = edge(&body, [0.0, 1.5, 1.0], [2.0, 1.5, 1.0]);
    let bottom_front = edge(&body, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    let bottom_back = edge(&body, [0.0, 1.5, 0.0], [2.0, 1.5, 0.0]);
    let up = edge(&body, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let across = edge(&body, [0.0, 0.0, 1.0], [0.0, 1.5, 1.0]);
    for verb in [Verb::Chamfer, Verb::Fillet] {
        carve(
            &body,
            &[top_front, top_back],
            verb,
            verb.section() * 4.0,
            "two parallel edges of the top",
        );
        carve(
            &body,
            &[top_front, top_back, bottom_front, bottom_back],
            verb,
            verb.section() * 8.0,
            "the four edges along x",
        );
        let out = carve(
            &body,
            &[top_front, up, across],
            verb,
            verb.section() * (2.0 + 1.0 + 1.5) - verb.corner(),
            "three edges of one corner",
        );
        assert_eq!(out.corner_faces.len(), 1, "one corner patch");
        assert_eq!(out.blend_faces.len(), 3, "three bands");
    }
}

/// **The same carves, by another door**: the box less, per chamfered
/// edge, the prism beyond its chamfer plane — whose other faces lie
/// outside the box and whose ends lie past its end faces, so the
/// boolean cuts exactly the band's region between them.
#[test]
fn a_chamfered_box_edge_matches_the_boolean_less_its_prism() {
    let body = the_box();
    // The prism beyond the chamfer plane of the edge at `y = y0`,
    // `z = 1` along `x`, the material on the `toward` side in `y`.
    let beyond = |y0: f64, toward: f64| {
        let out = -toward;
        let plane = SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(-0.5, 0.0, 0.0)));
        let mut verts = vec![
            (Point2::new(y0 + out * 0.5, 0.5 - D), 0.0),
            (Point2::new(y0 + toward * (D + 0.5), 1.5), 0.0),
            (Point2::new(y0 + out * 0.5, 1.5), 0.0),
        ];
        if toward < 0.0 {
            verts.reverse();
        }
        prism_on(plane, verts, 3.0, tol())
    };
    let front = edge(&body, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    let back = edge(&body, [0.0, 1.5, 1.0], [2.0, 1.5, 1.0]);
    let by_boolean = realized(
        topo::boolean::BooleanOp::Subtract,
        &realized(
            topo::boolean::BooleanOp::Subtract,
            &body,
            &beyond(0.0, 1.0),
            tol(),
        ),
        &beyond(1.5, -1.0),
        tol(),
    );
    let carved = chamfer_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &[front, back],
        D,
        tol(),
    )
    .expect("both edges chamfer");
    let (v_bool, v_carve) = (volume(&by_boolean), volume(&carved.body));
    assert!(
        (v_bool - v_carve).abs() < 1e-12,
        "the boolean's {v_bool} and the carve's {v_carve} agree"
    );
}

/// **An oblique end face**: a parallelogram prism's top front edge
/// ends at two parallel slanted side walls. Both verbs are cut off at
/// the prism closed form — the end planes are parallel, so the band's
/// length is the edge's — the chamfer in a chord across each wall and
/// the fillet in an arc of the wall's elliptic section of its cylinder.
#[test]
fn an_oblique_end_face_cuts_both_verbs_off_at_the_prism_closed_form() {
    let body = prism(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(2.5, 1.0), 0.0),
            (Point2::new(0.5, 1.0), 0.0),
        ],
        1.0,
        tol(),
    );
    let e = edge(&body, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    for verb in [Verb::Chamfer, Verb::Fillet] {
        let out = carve(&body, &[e], verb, verb.section() * 2.0, "oblique ends");
        assert_eq!(out.naming.arcs.len(), 2);
    }
}

/// **The concave side**: one floor edge of the pocketed die, whose ends
/// are concave trihedra with the pocket's end walls as end faces. The
/// band ADDS its section along the edge's length, and each end wall
/// LOSES the sliver between the end curve and the old vertex, which the
/// fill now covers, just as a convex end face loses the one its cut
/// takes away: the wall's outline trades the old vertex for the two
/// feet, and a chamfer's end wall, a polygon still, gives up exactly
/// `d²/2` of its area.
#[test]
fn a_concave_edge_is_cut_off_with_its_end_walls_losing_the_sliver() {
    let body = pocket_die(0.0, 0.0, 0.0, tol());
    let e = edge(&body, [0.25, 0.25, 0.5], [0.75, 0.25, 0.5]);
    for verb in [Verb::Chamfer, Verb::Fillet] {
        let out = carve(
            &body,
            &[e],
            verb,
            -verb.section() * 0.5,
            "a pocket floor edge",
        );
        for x in [0.25, 0.75] {
            let before = end_wall(&body, x);
            let after = end_wall(&out.body, x);
            let v = Point3::new(x, 0.25, 0.5);
            let feet = [Point3::new(x, 0.25 + D, 0.5), Point3::new(x, 0.25, 0.5 + D)];
            let has =
                |ps: &[Point3<f64>], p: Point3<f64>| ps.iter().any(|q| (*q - p).norm() < 1e-12);
            assert!(
                has(&before, v) && !feet.iter().any(|f| has(&before, *f)),
                "x = {x}: the source wall has the old vertex and no feet"
            );
            assert!(
                !has(&after, v) && feet.iter().all(|f| has(&after, *f)),
                "x = {x} ({verb:?}): the wall loses the old vertex to the two feet, got {after:?}"
            );
            assert_eq!(
                after.len(),
                before.len() + 1,
                "x = {x} ({verb:?}): one corner becomes two"
            );
            if let Verb::Chamfer = verb {
                let lost = shoelace_yz(&before) - shoelace_yz(&after);
                assert!(
                    (lost - D * D / 2.0).abs() < 1e-14,
                    "x = {x}: the end wall loses the sliver d²/2, got {lost}"
                );
            }
        }
    }
}

/// The outline of the one face whose outer cycle lies in the plane
/// `x = x0`, as its vertices in cycle order.
fn end_wall(body: &Body<f64>, x0: f64) -> Vec<Point3<f64>> {
    let outlines: Vec<Vec<Point3<f64>>> = query::all_faces(body)
        .into_iter()
        .filter_map(|f| {
            let lp = body.get_face(f)?.outer;
            let topo::LoopBoundary::Cycle { first } = body.get_loop(lp)?.boundary else {
                return None;
            };
            let ps: Vec<Point3<f64>> = body
                .loop_cycle(first)?
                .into_iter()
                .map(|h| {
                    let v = body.get_half_edge(h).expect("a half").start;
                    *body
                        .get_point(body.get_vertex(v).expect("v").point)
                        .expect("p")
                })
                .collect();
            ps.iter().all(|p| (p.x - x0).abs() < 1e-12).then_some(ps)
        })
        .collect();
    let [outline] = &outlines[..] else {
        panic!("one face lies in x = {x0}, got {}", outlines.len());
    };
    outline.clone()
}

/// The area a polygon in a plane `x = const` encloses.
fn shoelace_yz(ps: &[Point3<f64>]) -> f64 {
    let n = ps.len();
    let twice: f64 = (0..n)
        .map(|i| ps[i].y * ps[(i + 1) % n].z - ps[(i + 1) % n].y * ps[i].z)
        .sum();
    twice.abs() / 2.0
}

/// **The refusals the cut-off leaves**, each typed: a curved end face,
/// a foot that lands inside a face rather than on the end face's rim,
/// an end vertex of valence four, and a mixed-convexity end whose odd
/// edge is requested with another of its edges. A turn's own refusals
/// are `band_planar_mitre`'s.
#[test]
fn every_end_the_cut_off_does_not_build_refuses_typed() {
    // A curved end face: a prism whose right side is an arc.
    let d_prism = prism(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.5),
            (Point2::new(2.0, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        1.0,
        tol(),
    );
    let e = edge(&d_prism, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    for verb in [Verb::Chamfer, Verb::Fillet] {
        match verb.run(&d_prism, &[e]) {
            Err(e @ BlendError::UnbuiltEnd(UnbuiltEnd::CurvedEndFace { .. })) => {
                assert!(e.to_string().contains(END_FACE_CURVED), "{verb:?}");
            }
            other => panic!("{verb:?}: a curved end face refuses, got {other:?}"),
        }
    }

    // A foot inside a face: a triangular prism whose top's short side
    // at the edge's end turns back, so the trimline meets the end
    // face's plane past that side.
    let wedge = prism(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(1.9, 0.05), 0.0),
        ],
        1.0,
        tol(),
    );
    let e = edge(&wedge, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    match Verb::Chamfer.run(&wedge, &[e]) {
        Err(BlendError::UnbuiltEnd(UnbuiltEnd::FootInsideAFace { .. })) => {}
        other => panic!("a foot inside a face refuses its tag, got {other:?}"),
    }

    // Valence four: a chamfered cube's patch vertex, which a trimline of
    // the chamfer ends at.
    let cube_body = cube::<f64>(1.0, tol());
    let chamfered = chamfer_edges(
        &sweep::test_support::at_rest(&cube_body, tol()),
        &query::all_edges(&cube_body),
        D,
        tol(),
    )
    .expect("the cube chamfers")
    .body;
    let rec_edge = query::all_edges(&chamfered)
        .into_iter()
        .find(|&e| {
            let he = chamfered.get_edge(e).expect("e").he_plus;
            let s = chamfered.get_half_edge(he).expect("h").start;
            chamfered.edges_of_vertex(s).is_some_and(|es| es.len() == 4)
        })
        .expect("a valence-four vertex");
    match Verb::Chamfer.run(&chamfered, &[rec_edge]) {
        Err(BlendError::UnbuiltEnd(UnbuiltEnd::Valence { valence: 4, .. })) => {}
        other => panic!("a valence-four end refuses its configuration, got {other:?}"),
    }

    // Mixed convexity: an L prism's concave inner edge ends where two
    // convex outline edges meet it. With one of them it chamfers
    // (`band_mixed_corner_odd_plus_one`) and refuses the fillet; the
    // chamfer refuses where the face the two share leans off square to
    // the odd edge.
    let l_prism = prism(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(2.0, 1.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(1.0, 2.0), 0.0),
            (Point2::new(0.0, 2.0), 0.0),
        ],
        1.0,
        tol(),
    );
    let inner = edge(&l_prism, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
    let top = edge(&l_prism, [1.0, 1.0, 1.0], [2.0, 1.0, 1.0]);
    // Its top corner is a flush one at a right angle, the odd edge and
    // the pair edge each 1 long: `ΔV = (s²/2)(1 − 1) + (2/3)s³`; the
    // odd edge's foot and the pair edge's far end are cut off square.
    let out = Verb::Chamfer
        .run(&l_prism, &[inner, top])
        .unwrap_or_else(|e| panic!("a square mixed end chamfers, got {e:?}"));
    validate_geometric(&out.body, tol())
        .unwrap_or_else(|e| panic!("a square mixed end's chamfer is tier 3, got {e:?}"));
    let dv = volume(&out.body) - volume(&l_prism);
    assert!(
        (dv - 2.0 / 3.0 * D.powi(3)).abs() < 1e-12,
        "a square mixed end's chamfer adds (2/3)s³, got {dv}"
    );
    let leaning = crate::band_mixed_corner::leaning();
    let oblique = crate::band_mixed_corner::leaning_odd_and_one(&leaning);
    for (verb, body, edges) in [
        (Verb::Fillet, &l_prism, [inner, top]),
        (Verb::Chamfer, &leaning, oblique),
    ] {
        match verb.run(body, &edges) {
            Err(BlendError::UnbuiltEnd(UnbuiltEnd::RunOut { odd: Some(_), .. }))
                if matches!(verb, Verb::Fillet) => {}
            Err(BlendError::ObliqueMixedCorner { .. }) if matches!(verb, Verb::Chamfer) => {}
            other => panic!("{verb:?}: a mixed end refuses, got {other:?}"),
        }
    }
}

/// **A closed rim that turns once**: a teardrop prism's top rim — two
/// lines meeting at a corner, closed by an arc tangent to both. Its one
/// plane–plane junction is a definite turn and its two others are
/// tangent, so chain G1 breaks the closed chain into ONE open chain
/// whose head and tail are both the corner; the end there names two of
/// the corner's three edges, an isosceles turn, so the verdict admits
/// it, and the open chain — lines joined to an arc at two junctions —
/// builds, its two lines meeting in the mitre (its volume is
/// `band_open_mixed_chain`'s).
#[test]
fn a_closed_rim_with_one_turn_breaks_there_into_one_open_mixed_chain() {
    let s3 = 3f64.sqrt();
    let body = sweep::test_support::extruded(
        profile::SketchPlane::xy(),
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.5, -s3 / 2.0), s3),
            (Point2::new(1.5, s3 / 2.0), 0.0),
        ])],
        1.0,
        tol(),
    );
    let at = |p: Point3<f64>| p.z == 1.0;
    let rim: Vec<EdgeKey> = query::all_edges(&body)
        .into_iter()
        .filter(|&e| {
            let (v0, v1) = body.edge_vertices(e).expect("e");
            let p = |v| {
                *body
                    .get_point(body.get_vertex(v).expect("v").point)
                    .expect("p")
            };
            at(p(v0)) && at(p(v1))
        })
        .collect();
    assert_eq!(rim.len(), 3, "two lines and the arc");
    let band = geom_core::Band::linear(tol()).expect("the run's band");
    let request = sweep::blend::BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(rim.clone()),
        size: geom_core::Size::fixture(D),
    };
    let verdict = sweep::blend::run_battery(&request, band).expect("the verdict admits the turn");
    let [turn] = &verdict.turns[..] else {
        panic!("one turn, got {:?}", verdict.turns);
    };
    let p = *body
        .get_point(body.get_vertex(turn.vertex).expect("v").point)
        .expect("p");
    assert!(
        p.equals_exactly(Point3::new(0.0, 0.0, 1.0)),
        "the turn is the teardrop's corner, got {p:?}"
    );
    let [chain] = &verdict.chains[..] else {
        panic!("one chain, got {}", verdict.chains.len());
    };
    assert!(
        matches!(chain.closure, sweep::blend::ChainClosure::Open { head, tail }
            if head == turn.vertex && tail == turn.vertex),
        "one open chain, both of whose ends are the turn"
    );
    if let Err(e) = Verb::Fillet.run(&body, &rim) {
        panic!("a rim that turns once fillets as one open mixed chain, got {e:?}");
    }
}
