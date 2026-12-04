//! **A blend band crosses a curved support's period cut inside a mixed
//! or open chain as one face.**
//!
//! The witness is the stadium boss on a round post
//! (`sweep::test_support::stadium_on_a_post`), built through public
//! unions: its top rim is one closed mixed chain, a line, two arcs of the
//! post, a line and the far end's arc, and the post's period cut at
//! `(1, 0, 1)` lies between the two post arcs, two faces of one cylinder
//! record. The slot on the same post (`slot_on_a_post`) has the open
//! run: the two lines and the two post arcs, cut off square at `x = −3`.
//! At the cut the two links lie on one support pair, so the band runs on
//! over it as one torus or frustum face, the post's wall keeping its cut
//! below the band.
//!
//! The oracle is Pappus by pieces. A convex fillet of radius `r` removes
//! the section `A = r²(1 − π/4)`, its centroid `d = r(10 − 3π)/(3(4 − π))`
//! in from both faces, along each line and about each unit arc at
//! `1 − d`; a chamfer at setback `s` removes the triangle `s²/2` with
//! its centroid `s/3` in. The area moves by each support's lost strip
//! against the band's own: per unit length of a line `r(π/2 − 2)` or
//! `s(√2 − 2)`, and per radian of a unit arc a further `r²(3/2 − π/2)`
//! or `−(s²/2)(√2 − 1)`. A cut-off end face loses its sliver, the
//! section itself.
//!
//! Every row runs at `f64` and at `Interval`, as built, moved off the
//! grid and turned about a generic axis. The witnesses are built here at
//! either scalar ([`slot_at`], [`stadium_at`]), the same unions as the
//! `f64` fixtures: the boolean door's bound is a compound a suite under
//! `tests/` may spell and `test_support` may not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, SQRT_2};

use crate::band_closed_mixed_chain_shapes::{assert_touch_escalation, tightest_interval};
use crate::band_open_mixed_chain::assert_chamfer_unbuilt_at_the_tightest;
use geom_core::Point2;
use geom_core::{Affine3, Bounds, CertifiedBounds, Decide, Interval, Point3, Tol, Vec3};
use sweep::blend::{BlendError, Blended, chamfer_edges, fillet_edges};
use sweep::test_support::{arc_polygon, assert_naming_totality, brick, finished, prism_at};
use topo::boolean::{BooleanInputs, BooleanOp, SweepStrategy, boolean_op_with};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, FinishedBody, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row runs at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + geom_core::Certifies
    + topo::AtRestPolicy<Finished = AtRestBody<Self>>
{
}
impl<T> Scalar for T where
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + geom_core::Certifies
        + topo::AtRestPolicy<Finished = AtRestBody<T>>
{
}

fn mid<T: Bounds>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The verb a row runs.
#[derive(Clone, Copy, Debug)]
enum Verb {
    Fillet,
    Chamfer,
}

impl Verb {
    /// The section's area and its centroid's inset from each face.
    fn section(self, r: f64) -> (f64, f64) {
        match self {
            Self::Fillet => (
                r * r * (1.0 - PI / 4.0),
                r * (10.0 - 3.0 * PI) / (3.0 * (4.0 - PI)),
            ),
            Self::Chamfer => (0.5 * r * r, r / 3.0),
        }
    }

    /// The area moved per unit length of a line, and per radian of a
    /// unit arc beyond its length's share.
    fn strip(self, r: f64) -> (f64, f64) {
        match self {
            Self::Fillet => (r * (PI / 2.0 - 2.0), r * r * (1.5 - PI / 2.0)),
            Self::Chamfer => (r * (SQRT_2 - 2.0), -0.5 * r * r * (SQRT_2 - 1.0)),
        }
    }

    fn run<T: Scalar>(
        self,
        body: &AtRestBody<T>,
        edges: &[EdgeKey],
        r: T,
    ) -> Result<Blended<T>, BlendError> {
        match self {
            Self::Fillet => fillet_edges(body, edges, r, tol()),
            Self::Chamfer => chamfer_edges(body, edges, r, tol()),
        }
        .map_err(|e| e.error)
    }

    /// The refusal pinned at `Interval` at ε = 1e-12: the fillet's
    /// torus touch stalls ([`assert_torus_touch_stalls`]) or, at the
    /// larger radius, a section's shared row escalates its touch first,
    /// as on every mixed rim ([`assert_touch_escalation`]); the chamfer's
    /// mixed chain refuses as every one does.
    fn tightest(self, what: &str, e: &BlendError) {
        match self {
            Self::Fillet if format!("{e:?}").contains("shared_row_touch") => {
                assert_touch_escalation(what, e);
            }
            Self::Fillet => assert_torus_touch_stalls(what, e),
            Self::Chamfer => assert_chamfer_unbuilt_at_the_tightest(what, e),
        }
    }
}

/// **The post's torus at `Interval` at the tightest ε**: the band's
/// contact edge's tangent touch stalls, the enclosure of its gap's hull
/// ending just past ε, as the post's own rim does when filleted alone
/// and as the teardrop's arc band does
/// (`band_open_mixed_chain::assert_torus_touch_stalls`): the torus
/// composite's conditioning
/// (`work/shell/the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding.md`).
/// The poses move it, up to `2.2e-12` measured turned; it stays inside the
/// escalation band. Red when that row's fix lands, so the pin moves with
/// it.
fn assert_torus_touch_stalls(what: &str, e: &BlendError) {
    let text = format!("{e:?}");
    let stalled = text.contains("surgery contact edge")
        && text.contains("check: TangentHull")
        && text.contains("tangent_gap_hull_sup");
    let hi = text
        .split("hi: ")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .and_then(|x| x.trim().parse::<f64>().ok());
    assert!(
        stalled && hi.is_some_and(|hi| 1.0e-12 < hi && hi <= 1.0e-11),
        "{what}: at Interval at ε 1e-12 the post's torus touch stalls just past ε, got {e:?}"
    );
}

/// A finished body's volume and area, each with the half-width of its
/// certified enclosure.
fn measure<T: Scalar>(body: &AtRestBody<T>) -> ((f64, f64), (f64, f64)) {
    let p = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("certified props");
    let e = p.enclosure;
    let half = |x: T| 0.5 * (x.hi() - x.lo());
    (
        (mid(e.volume), half(e.volume) + e.volume_pad),
        (mid(e.surface_area), half(e.surface_area) + e.area_pad),
    )
}

/// The poses a row runs in: as built, moved off the grid, and turned
/// about a generic axis.
fn poses<T: Scalar>(body: Body<T>) -> Vec<(&'static str, AtRestBody<T>)> {
    let built = sweep::test_support::finished("the witness", body, tol());
    let rigid = |m: Affine3<f64>| geom_core::test_support::rigid(&m.map(T::from_f64), tol());
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    vec![
        ("as built", built.clone()),
        (
            "moved off the grid",
            built
                .moved(
                    &rigid(Affine3::translation(Vec3::new(0.13, 1.0 / 3.0, 60.07))),
                    tol(),
                )
                .expect("a move keeps it finished"),
        ),
        (
            "turned about a generic axis",
            built
                .moved(
                    &rigid(Affine3::rotation_about_axis(Point3::origin(), axis, 0.7)),
                    tol(),
                )
                .expect("a turn keeps it finished"),
        ),
    ]
}

/// The top rim's edges, read as built: both ends at `z = 1`, and
/// `keep` admits the edge's two ends.
fn top<T: Decide + Bounds>(
    body: &Body<T>,
    keep: impl Fn(Point3<f64>, Point3<f64>) -> bool,
) -> Vec<EdgeKey> {
    let at = |v| {
        topo::readback::vertex_point(body, v)
            .expect("a live vertex")
            .map(mid)
    };
    let mut edges: Vec<EdgeKey> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (u, v) = body.edge_vertices(e).expect("a live edge");
            let (p, q) = (at(u), at(v));
            near(p.z, 1.0) && near(q.z, 1.0) && keep(p, q)
        })
        .collect();
    edges.sort_unstable();
    edges
}

/// The two arcs of the post on the rim: those with an end at the cut.
fn post_arcs<T: Decide + Bounds>(body: &Body<T>, rim: &[EdgeKey]) -> Vec<EdgeKey> {
    let at = |v| {
        topo::readback::vertex_point(body, v)
            .expect("a live vertex")
            .map(mid)
    };
    let mut arcs: Vec<EdgeKey> = rim
        .iter()
        .copied()
        .filter(|&e| {
            let (u, v) = body.edge_vertices(e).expect("a live edge");
            [at(u), at(v)]
                .iter()
                .any(|p| near(p.x, 1.0) && near(p.y, 0.0))
        })
        .collect();
    arcs.sort_unstable();
    arcs
}

/// One witness: the body, its requested edges, the line length and the
/// arc turn the request rounds, and how many end faces cut it off.
struct Witness<T: Decide> {
    what: &'static str,
    body: Body<T>,
    edges: Vec<EdgeKey>,
    /// The post's two arcs, which one band face covers.
    across: Vec<EdgeKey>,
    lines: f64,
    turn: f64,
    cut_offs: f64,
    /// The band faces: one per line, one per arc run.
    faces: usize,
    /// The junctions on two support pairs.
    sections: usize,
}

/// The `n = 3` arc cylinder of unit radius about `c`, `z ∈ [z0, z0 + h]`,
/// at `T`: `sweep::test_support::cylinder_of_arcs_at`'s prism, its
/// vertices lifted.
fn post_at<T: Scalar>(c: Point2<f64>, z0: f64, h: f64) -> Body<T> {
    let verts = arc_polygon(3, 1.0, c)
        .into_iter()
        .map(|(p, bulge)| (p.map(T::from_f64), T::from_f64(bulge)))
        .collect();
    prism_at(verts, T::from_f64(z0), T::from_f64(h), tol())
}

/// `a ∪ b` through the realized boolean, at `T`.
fn united<T: Scalar>(a: Body<T>, b: Body<T>) -> Body<T> {
    boolean_op_with(
        BooleanOp::Union,
        &finished("the witness's operand A", a, tol()),
        &finished("the witness's operand B", b, tol()),
        &BooleanInputs::default(),
        SweepStrategy::Realized,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the witness's union builds, got {e}"))
    .body()
    .expect("the witness's union is a body")
    .body
    .clone()
    .into_body()
}

/// `sweep::test_support::slot_on_a_post`, at `T`: the post, `z ∈ [0, 1]`,
/// united with the block `x ∈ [-3, 0]`, `y ∈ [-1, 1]`, `z ∈ [0.5, 1]`.
fn slot_at<T: Scalar>() -> Body<T> {
    united(
        post_at(Point2::new(0.0, 0.0), 0.0, 1.0),
        brick((-3.0, 0.0), (-1.0, 1.0), (0.5, 1.0), tol()),
    )
}

/// `sweep::test_support::stadium_on_a_post`, at `T`: the slot with a
/// second post about `(-3, 0)`, `z ∈ [0.5, 1]`, rounding its far end.
fn stadium_at<T: Scalar>() -> Body<T> {
    united(slot_at(), post_at(Point2::new(-3.0, 0.0), 0.5, 0.5))
}

fn witnesses<T: Scalar>() -> [Witness<T>; 2] {
    let stadium: Body<T> = stadium_at();
    let rim = top(&stadium, |_, _| true);
    assert_eq!(rim.len(), 5, "the stadium's rim: line, arc, arc, line, arc");
    let across = post_arcs(&stadium, &rim);
    let slot: Body<T> = slot_at();
    let run = top(&slot, |p, q| !(near(p.x, -3.0) && near(q.x, -3.0)));
    assert_eq!(run.len(), 4, "the slot's run: line, arc, arc, line");
    let slot_across = post_arcs(&slot, &run);
    [
        Witness {
            what: "the stadium's closed rim",
            body: stadium,
            edges: rim,
            across,
            lines: 6.0,
            turn: 2.0 * PI,
            cut_offs: 0.0,
            faces: 4,
            sections: 4,
        },
        Witness {
            what: "the slot's open run",
            body: slot,
            edges: run,
            across: slot_across,
            lines: 6.0,
            turn: PI,
            cut_offs: 2.0,
            faces: 3,
            sections: 2,
        },
    ]
}

/// Blend `w` at `r` under `verb` in every pose and check the carve:
/// tier 3, naming total, one band face over the post's two arcs and one
/// per other link, the post's cut kept below the band, and the volume
/// and area moved at their closed forms.
fn row<T: Scalar>(scalar: &str, verb: Verb, w: &Witness<T>, r: f64) {
    assert_eq!(w.across.len(), 2, "{}: the post's two arcs", w.what);
    let (a, d) = verb.section(r);
    let (per_length, per_radian) = verb.strip(r);
    let dv = -a * (w.lines + w.turn * (1.0 - d));
    let da = per_length * (w.lines + w.turn) + per_radian * w.turn - a * w.cut_offs;
    for (pose, body) in poses(w.body.clone()) {
        let what = format!("{scalar}: {} {verb:?}ed at {r}, {pose}", w.what);
        let out = match verb.run(&body, &w.edges, T::from_f64(r)) {
            Ok(out) => out,
            Err(e) if tightest_interval::<T>() => {
                verb.tightest(&what, &e);
                continue;
            }
            Err(e) => panic!("{what}: the band crosses the cut, got {e:?}"),
        };
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
        assert_naming_totality(&body, &out, &w.edges, &what);
        let rec = out.naming.as_ref().expect("the carve's birth records");
        let [(band, covered)] = &rec.bands[..] else {
            panic!("{what}: one band face across the cut, got {:?}", rec.bands);
        };
        let mut covered = covered.clone();
        covered.sort_unstable();
        assert_eq!(
            covered, w.across,
            "{what}: the band face covers both post arcs"
        );
        assert!(
            rec.blends
                .iter()
                .all(|(f, e)| f != band && !w.across.contains(e)),
            "{what}: no per-link face over a post arc"
        );
        assert_eq!(
            rec.blends.len() + 1,
            w.faces,
            "{what}: one band face per line and per other arc"
        );
        assert_eq!(
            out.body.faces().count(),
            body.faces().count() + w.faces,
            "{what}: the carve adds one face per band, and none at the cut"
        );
        let surface = out.body.face_surface(*band).expect("the band's surface");
        assert!(
            matches!(
                (verb, surface),
                (Verb::Fillet, geom::Surface::Torus { .. })
                    | (Verb::Chamfer, geom::Surface::Cone { .. })
            ),
            "{what}: the band over the arcs is a torus or a frustum, got {surface:?}"
        );
        let frame = match surface {
            geom::Surface::Torus { frame, .. } | geom::Surface::Cone { frame, .. } => frame,
            _ => unreachable!("matched a torus or a cone above"),
        };
        let seam = seam_gap(&out.body, *band, frame);
        assert!(
            seam > 1e-6,
            "{what}: the band's chart seam runs in the face's open turn, off the face, \
             got a margin of {seam}"
        );
        assert_eq!(
            rec.sections.len(),
            w.sections,
            "{what}: a section at every junction but the cut"
        );
        let cuts = cut_lengths(&out.body);
        assert!(
            cuts.len() == 3 && near(cuts[0], 1.0 - r) && near(cuts[1], 0.5) && near(cuts[2], 0.5),
            "{what}: the post keeps its cut at the band, up to the band's foot, got {cuts:?}"
        );
        let ((v0, wv0), (a0, wa0)) = measure(&body);
        let ((v1, wv1), (a1, wa1)) = measure(&out.body);
        assert!(
            wv0 + wv1 < 1e-7 && wa0 + wa1 < 1e-7,
            "{what}: the enclosures are claims: ±{} and ±{}",
            wv0 + wv1,
            wa0 + wa1
        );
        assert!(
            ((v1 - v0) - dv).abs() <= wv0 + wv1 + 1e-12,
            "{what}: ΔV {} is Pappus's {dv}",
            v1 - v0
        );
        assert!(
            ((a1 - a0) - da).abs() <= wa0 + wa1 + 1e-12,
            "{what}: ΔA {} is the strips' {da}",
            a1 - a0
        );
    }
}

/// How far, in turn, the chart seam of `frame` (its `u = 0` half-plane)
/// stays from `face`: each vertex of the face read as its turn about the
/// frame's axis, in `[0, 2π)`, the seam lies in the widest gap between
/// consecutive turns, the one that wraps through `0`, and the margin is
/// its distance to the nearer vertex there. Negative when the seam
/// falls in another gap, across the face.
fn seam_gap<T: Decide + Bounds>(body: &Body<T>, face: FaceKey, frame: &geom::Frame<T>) -> f64 {
    let o = frame.origin().map(mid);
    let (u, v) = (frame.u_ref().map(mid), frame.v_ref().map(mid));
    let mut turns: Vec<f64> = body
        .half_edges()
        .filter(|&(h, _)| body.face_of_half_edge(h) == Some(face))
        .map(|(_, he)| he.start)
        .map(|vk| {
            let d = topo::readback::vertex_point(body, vk)
                .expect("a live vertex")
                .map(mid)
                - o;
            d.dot(v).atan2(d.dot(u)).rem_euclid(2.0 * PI)
        })
        .collect();
    turns.sort_by(f64::total_cmp);
    let (first, last) = (turns[0], turns[turns.len() - 1]);
    let wrap = 2.0 * PI - last + first;
    let widest = turns.windows(2).map(|p| p[1] - p[0]).fold(0.0, f64::max);
    if wrap >= widest {
        first.min(2.0 * PI - last)
    } else {
        -1.0
    }
}

/// The lengths of `body`'s edges between two faces of one surface
/// record, longest first: the post's cuts, read in any pose.
fn cut_lengths<T: Decide + Bounds>(body: &Body<T>) -> Vec<f64> {
    let at = |v| topo::readback::vertex_point(body, v).expect("a live vertex");
    let mut lengths: Vec<f64> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            topo::readback::edge_sides(body, e).is_ok_and(|s| {
                let (a, b) = s.surfaces();
                a == b
            })
        })
        .map(|e| {
            let (u, v) = body.edge_vertices(e).expect("a live edge");
            mid((at(v) - at(u)).norm())
        })
        .collect();
    lengths.sort_by(|a, b| b.total_cmp(a));
    lengths
}

fn rows<T: Scalar>(scalar: &str, verb: Verb) {
    for w in &witnesses::<T>() {
        for r in [0.1, 0.25] {
            row(scalar, verb, w, r);
        }
    }
}

/// **A fillet's band crosses the post's cut as one torus face**, on the
/// stadium's closed rim and the slot's open run.
#[test]
fn a_fillet_band_crosses_a_posts_cut_as_one_face() {
    rows::<f64>("f64", Verb::Fillet);
}

#[test]
fn a_fillet_band_crosses_a_posts_cut_as_one_face_at_interval() {
    rows::<Interval>("Interval", Verb::Fillet);
}

/// **A chamfer's band crosses the post's cut as one frustum face**, on
/// the same two witnesses.
#[test]
fn a_chamfer_band_crosses_a_posts_cut_as_one_face() {
    rows::<f64>("f64", Verb::Chamfer);
}

#[test]
fn a_chamfer_band_crosses_a_posts_cut_as_one_face_at_interval() {
    rows::<Interval>("Interval", Verb::Chamfer);
}
