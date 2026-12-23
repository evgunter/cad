//! **A blend band crosses a curved support's period cut inside a mixed
//! or open chain as one face.**
//!
//! The witnesses are a round post's top rim run into other links:
//!
//! - the stadium boss on the post
//!   (`sweep::test_support::stadium_on_a_post_at`): its top rim is one
//!   closed mixed chain, a line, two arcs of the post, a line and the far
//!   end's arc, and the post's period cut at `(1, 0, 1)` lies between the
//!   two post arcs, two faces of one cylinder record;
//! - the slot on the same post (`slot_on_a_post_at`): the open run of
//!   the two lines and the two post arcs, cut off square at `x = −3`;
//! - the stadium on a post cut at 80°, 200° and 320°: two cuts in one
//!   run, one of them 10° from the section at `(0, 1)`;
//! - the slot on a post cut at 90°, 210° and 330°: a cut on the tangent
//!   point a section stands on;
//! - the VEE TIP: a post cut at 130°, 250° and 10°, united with a square
//!   tangent to it at ±135° whose far corner, at `(−√2, 0)`, is a 90°
//!   tip. The whole top loop is requested, so the run of the post's four
//!   arcs turns 270° across three cuts, its arcs 5°, 120°, 120° and 25°.
//!   Its chord-weighted middle is the run's own, at 0°; the arc middles'
//!   plain sum points near 163°, which would seam the run's chart at
//!   about −16.5°, on the face. It is the row that holds
//!   `junction::run_middle`'s weighting.
//!
//! At each cut the two links lie on one support pair, so the band runs
//! on over it as one torus or frustum face, the post's wall keeping its
//! cut below the band, and the face's chart seam lies off the face.
//!
//! The oracle is Pappus by pieces. A convex fillet of radius `r` removes
//! the section `A = r²(1 − π/4)`, its centroid `d = r(10 − 3π)/(3(4 − π))`
//! in from both faces, along each line and about each unit arc at
//! `1 − d`; a chamfer at setback `s` removes the triangle `s²/2` with
//! its centroid `s/3` in. The area moves by each support's lost strip
//! against the band's own: per unit length of a line `r(π/2 − 2)` or
//! `s(√2 − 2)`, and per radian of a unit arc a further `r²(3/2 − π/2)`
//! or `−(s²/2)(√2 − 1)`. A cut-off end face loses its sliver, the
//! section itself. Where two line bands meet mitred at a convex corner of
//! plan angle `π − θ`, each one's centroid line and band stop short of
//! the mitre plane: the volume regains `A·d` and the area moves by the
//! per-radian term, each times `2·tan(θ/2)` (the vee's 90° tip: 2).
//!
//! Every row runs at `f64` and at `Interval`, as built, moved off the
//! grid and turned about a generic axis.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, SQRT_2};

use crate::band_closed_mixed_chain_shapes::{assert_contact_touch_escalates, tightest_interval};
use crate::band_open_mixed_chain::{
    assert_chamfer_unbuilt_at_the_tightest, assert_shared_row_unadmitted,
};
use geom_core::Point2;
use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Bounds, CertifiedBounds, Decide, Interval, Point3, Tol, Vec3};
use sweep::blend::{BlendError, Blended, chamfer_edges, fillet_edges};
use sweep::test_support::{
    Unites, assert_naming_totality, prism_at, slot_on_a_post_at, stadium_on_a_post_at,
};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, FinishedBody, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row runs at.
trait Scalar:
    Unites
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + geom_core::Certifies
    + topo::AtRestPolicy<Finished = AtRestBody<Self>>
{
}
impl<T> Scalar for T where
    T: Unites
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

    /// The refusal pinned at `Interval` at ε = 1e-12, as these
    /// witnesses read it where one refuses and neither [`SEAM_UNREAD`] nor
    /// [`TOUCH_UNREAD`] lists it: a section's shared row does not admit
    /// ([`assert_shared_row_unadmitted`]); the chamfer's mixed chain
    /// refuses as every one does. Which witness refuses is the fixture's,
    /// by its radius and pose: the pins say what these bodies do, not what
    /// every crossing does at that ε.
    fn tightest(self, what: &str, e: &BlendError) {
        match self {
            Self::Fillet => assert_shared_row_unadmitted(what, e),
            Self::Chamfer => assert_chamfer_unbuilt_at_the_tightest(what, e),
        }
    }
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

/// The rim's arcs of the post about the origin: both ends on its unit
/// circle. The lines and the far end's arc each have an end off it.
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
                .all(|p| near(p.x * p.x + p.y * p.y, 1.0))
        })
        .collect();
    arcs.sort_unstable();
    arcs
}

/// One witness: the body, its requested edges, the line length, the arc
/// turn and the mitred corners the request rounds, and how many end
/// faces cut it off.
struct Witness<T: Decide> {
    what: &'static str,
    body: Body<T>,
    edges: Vec<EdgeKey>,
    /// The post's arcs on the rim, which one band face covers.
    across: Vec<EdgeKey>,
    lines: f64,
    turn: f64,
    /// `Σ 2·tan(θ/2)` over the convex corners two line bands meet
    /// mitred at, each turning the outline by `θ`.
    mitre: f64,
    cut_offs: f64,
    /// The band faces: one per line, one per arc run.
    faces: usize,
    /// The junctions on two support pairs.
    sections: usize,
    /// The post's cuts the band crosses, each kept below it at `1 − r`.
    crossed: usize,
    /// The post's other cuts, each `0.5` long below the boss.
    below: usize,
    /// The radii a row blends at.
    radii: [f64; 2],
}

/// The unit post about the origin, `z ∈ [0, 1]`, its circle authored as
/// arcs from each of `cuts` (degrees, counter-clockwise) to the next, so
/// its period cuts stand at those turns.
fn post_cut_at<T: Scalar>(cuts: [f64; 3]) -> Body<T> {
    let f = T::from_f64;
    let verts = (0..3)
        .map(|i| {
            let a = cuts[i].to_radians();
            let mut b = cuts[(i + 1) % 3].to_radians();
            if b <= a {
                b += 2.0 * PI;
            }
            (
                Point2::new(f(a.cos()), f(a.sin())),
                f(((b - a) / 4.0).tan()),
            )
        })
        .collect();
    prism_at(verts, f(0.0), f(1.0), tol())
}

/// [`slot_on_a_post_at`] on a post cut at `cuts`.
fn slot_cut_at<T: Scalar>(cuts: [f64; 3]) -> Body<T> {
    T::united(
        post_cut_at(cuts),
        sweep::test_support::brick((-3.0, 0.0), (-1.0, 1.0), (0.5, 1.0), tol()),
        tol(),
    )
}

/// [`stadium_on_a_post_at`] on a post cut at `cuts`.
fn stadium_cut_at<T: Scalar>(cuts: [f64; 3]) -> Body<T> {
    T::united(
        slot_cut_at(cuts),
        sweep::test_support::cylinder_of_arcs_in(3, 1.0, Point2::new(-3.0, 0.0), 0.5, 0.5, tol()),
        tol(),
    )
}

/// The vee tip: the post cut at 130°, 250° and 10°, united with the
/// square `z ∈ [0.5, 1]` on the diagonal from the origin to `(−√2, 0)`,
/// whose two far sides touch the post at ±135°.
fn vee_tip<T: Scalar>() -> Body<T> {
    let f = T::from_f64;
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let square = [(-s, -s), (0.0, 0.0), (-s, s), (-SQRT_2, 0.0)]
        .into_iter()
        .map(|(x, y)| (Point2::new(f(x), f(y)), f(0.0)))
        .collect();
    T::united(
        post_cut_at([130.0, 250.0, 10.0]),
        prism_at(square, f(0.5), f(0.5), tol()),
        tol(),
    )
}

/// The slot's run: the top rim but the end at `x = −3`.
fn slot_run<T: Decide + Bounds>(body: &Body<T>) -> Vec<EdgeKey> {
    top(body, |p, q| !(near(p.x, -3.0) && near(q.x, -3.0)))
}

#[allow(clippy::too_many_lines)] // one literal per witness.
fn witnesses<T: Scalar>() -> Vec<Witness<T>> {
    let stadium: Body<T> = stadium_on_a_post_at(tol());
    let rim = top(&stadium, |_, _| true);
    assert_eq!(rim.len(), 5, "the stadium's rim: line, arc, arc, line, arc");
    let slot: Body<T> = slot_on_a_post_at(tol());
    let run = slot_run(&slot);
    assert_eq!(run.len(), 4, "the slot's run: line, arc, arc, line");
    let two_cuts: Body<T> = stadium_cut_at([80.0, 200.0, 320.0]);
    let two_cuts_rim = top(&two_cuts, |_, _| true);
    assert_eq!(two_cuts_rim.len(), 6, "line, three arcs, line, arc");
    let on_tangent: Body<T> = slot_cut_at([90.0, 210.0, 330.0]);
    let on_tangent_run = slot_run(&on_tangent);
    assert_eq!(on_tangent_run.len(), 4, "line, arc, arc, line");
    let vee: Body<T> = vee_tip();
    let vee_rim = top(&vee, |_, _| true);
    assert_eq!(vee_rim.len(), 6, "the vee's rim: line, four arcs, line");
    let s = 0.1;
    [
        Witness {
            what: "the stadium's closed rim",
            across: post_arcs(&stadium, &rim),
            body: stadium,
            edges: rim,
            lines: 6.0,
            turn: 2.0 * PI,
            mitre: 0.0,
            cut_offs: 0.0,
            faces: 4,
            sections: 4,
            crossed: 1,
            below: 2,
            radii: [s, 0.25],
        },
        Witness {
            what: "the slot's open run",
            across: post_arcs(&slot, &run),
            body: slot,
            edges: run,
            lines: 6.0,
            turn: PI,
            mitre: 0.0,
            cut_offs: 2.0,
            faces: 3,
            sections: 2,
            crossed: 1,
            below: 2,
            radii: [s, 0.25],
        },
        Witness {
            what: "the stadium's rim across two cuts, one 10° from a section",
            across: post_arcs(&two_cuts, &two_cuts_rim),
            body: two_cuts,
            edges: two_cuts_rim,
            lines: 6.0,
            turn: 2.0 * PI,
            mitre: 0.0,
            cut_offs: 0.0,
            faces: 4,
            sections: 4,
            crossed: 2,
            below: 1,
            radii: [s, 0.25],
        },
        Witness {
            what: "the slot's run with a cut on a section's tangent point",
            across: post_arcs(&on_tangent, &on_tangent_run),
            body: on_tangent,
            edges: on_tangent_run,
            lines: 6.0,
            turn: PI,
            mitre: 0.0,
            cut_offs: 2.0,
            faces: 3,
            sections: 2,
            crossed: 1,
            below: 2,
            radii: [s, 0.25],
        },
        Witness {
            what: "the vee tip's 270° run across three cuts",
            across: post_arcs(&vee, &vee_rim),
            body: vee,
            edges: vee_rim,
            lines: 2.0,
            turn: 1.5 * PI,
            mitre: 2.0,
            cut_offs: 0.0,
            faces: 3,
            sections: 2,
            crossed: 3,
            below: 0,
            radii: [0.05, s],
        },
    ]
    .into()
}

/// The fillets that stop at `Interval` at ε = 1e-12 on a seam of the
/// join that reads smooth at its stations and that no bound carries
/// along it (`SeamUnspanned`)
/// (`work/embedsmooth/a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12.md`).
const SEAM_UNREAD: &[&str] = &[
    "Interval: the stadium's rim across two cuts, one 10° from a section Filleted at 0.1, \
     as built",
    "Interval: the stadium's rim across two cuts, one 10° from a section Filleted at 0.1, \
     moved off the grid",
    "Interval: the stadium's rim across two cuts, one 10° from a section Filleted at 0.25, \
     as built",
    "Interval: the stadium's rim across two cuts, one 10° from a section Filleted at 0.25, \
     moved off the grid",
    "Interval: the slot's run with a cut on a section's tangent point Filleted at 0.1, \
     moved off the grid",
    "Interval: the slot's run with a cut on a section's tangent point Filleted at 0.25, \
     moved off the grid",
];

/// The fillets that stop at `Interval` at ε = 1e-12 on a contact edge's
/// touch, each with its enclosure's upper end
/// ([`assert_contact_touch_escalates`]): the stadium turned off the axes,
/// whose sections stand as the shared rows of their bands there
/// (`work/embedsmooth/a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12.md`).
const TOUCH_UNREAD: &[(&str, f64)] = &[
    (
        "Interval: the stadium's closed rim Filleted at 0.1, turned about a generic axis",
        5.6e-8,
    ),
    (
        "Interval: the stadium's closed rim Filleted at 0.25, turned about a generic axis",
        5.4e-8,
    ),
    (
        "Interval: the stadium's rim across two cuts, one 10° from a section Filleted at 0.1, \
         turned about a generic axis",
        5.4e-8,
    ),
    (
        "Interval: the stadium's rim across two cuts, one 10° from a section Filleted at 0.25, \
         turned about a generic axis",
        5.3e-8,
    ),
];

/// Blend `w` at `r` under `verb` in every pose and check the carve:
/// tier 3, naming total, one band face over the post's two arcs and one
/// per other link, the post's cut kept below the band, and the volume
/// and area moved at their closed forms.
fn row<T: Scalar>(scalar: &str, verb: Verb, w: &Witness<T>, r: f64) {
    assert!(
        w.across.len() == w.crossed + 1,
        "{}: the post's arcs on the rim, one more than its cuts there",
        w.what
    );
    let (a, d) = verb.section(r);
    let (per_length, per_radian) = verb.strip(r);
    let dv = -a * (w.lines + w.turn * (1.0 - d) - d * w.mitre);
    let da = per_length * (w.lines + w.turn) + per_radian * (w.turn + w.mitre) - a * w.cut_offs;
    for (pose, body) in poses(w.body.clone()) {
        let what = format!("{scalar}: {} {verb:?}ed at {r}, {pose}", w.what);
        let run = verb.run(&body, &w.edges, T::from_f64(r));
        let touch = TOUCH_UNREAD
            .iter()
            .find(|(listed, _)| tightest_interval::<T>() && *listed == what);
        if tightest_interval::<T>() && SEAM_UNREAD.contains(&what.as_str()) {
            let got = format!("{:?}", run.map(|_| "built"));
            assert!(
                got.contains("SeamUnspanned"),
                "{what}: pinned to stop on a seam unspanned, got {got}"
            );
            continue;
        }
        let out = match run {
            Ok(out) => {
                assert!(
                    touch.is_none(),
                    "{what}: built where it is pinned to refuse"
                );
                out
            }
            Err(e) if tightest_interval::<T>() => {
                match touch {
                    Some((_, hi)) => assert_contact_touch_escalates(&what, &e, *hi),
                    None => verb.tightest(&what, &e),
                }
                continue;
            }
            Err(e) => panic!("{what}: the band crosses the cut, got {e:?}"),
        };
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
        assert_naming_totality(&body, &out, &w.edges, &what);
        let rec = &out.naming;
        let [(band, covered)] = &rec.bands[..] else {
            panic!("{what}: one band face across the cut, got {:?}", rec.bands);
        };
        let mut covered = covered.clone();
        covered.sort_unstable();
        assert_eq!(
            covered, w.across,
            "{what}: the band face covers the post's arcs"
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
        let seam = seam_margin(&out.body, *band, frame);
        assert!(
            seam > 1e-6,
            "{what}: the band's chart seam lies outside the face's turn, got a margin of {seam}"
        );
        assert_eq!(
            rec.sections.len(),
            w.sections,
            "{what}: a section at every junction but the cut"
        );
        let cuts = cut_lengths(&out.body);
        let want: Vec<f64> = core::iter::repeat_n(1.0 - r, w.crossed)
            .chain(core::iter::repeat_n(0.5, w.below))
            .collect();
        assert!(
            cuts.len() == want.len() && cuts.iter().zip(&want).all(|(c, w)| near(*c, *w)),
            "{what}: the post keeps each cut at the band, up to the band's foot, got {cuts:?}"
        );
        let ((v0, wv0), (a0, wa0)) = measure(&body);
        let ((v1, wv1), (a1, wa1)) = measure(&out.body);
        // The vee's mitres, where two cylinder bands meet along a curve
        // no closed form carries, widen the area's enclosure to about
        // 4e-7; every other witness's stays under 1e-7.
        assert!(
            wv0 + wv1 < 1e-6 && wa0 + wa1 < 1e-6,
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

/// **How far the chart seam of `frame` stays outside `face`'s turn**,
/// in radians, negative where it falls inside. The face's turn about
/// the frame's axis is read off its boundary: each edge of its one loop
/// is sampled along its stored carrier, in the loop's order, and the
/// turn of each sample from the frame's `u` reference is unwrapped
/// continuously around the loop. The loop must close on no net turn (a
/// face short of a whole turn about the axis), and the face then spans
/// exactly the unwrapped range its boundary sweeps; the seam, `u = 0`,
/// is every whole turn, and the margin is its distance outside that
/// range.
fn seam_margin<T: Scalar>(body: &Body<T>, face: FaceKey, frame: &geom::Frame<T>) -> f64 {
    const SAMPLES: u32 = 64;
    let o = frame.origin().map(mid);
    let (u, v) = (frame.u_ref().map(mid), frame.v_ref().map(mid));
    let turn_of = |p: Point3<f64>| {
        let d = p - o;
        d.dot(v).atan2(d.dot(u))
    };
    let f = body.get_face(face).expect("a live face");
    assert!(
        f.rings.is_empty(),
        "a band face short of a whole turn has one loop"
    );
    let mut samples: Vec<Point3<f64>> = Vec::new();
    let first = body
        .half_edges()
        .find(|(_, he)| he.parent_loop == f.outer)
        .map(|(h, _)| h)
        .expect("the face's loop is a cycle");
    let mut h = first;
    loop {
        let he = body.get_half_edge(h).expect("a live half-edge");
        let start = topo::readback::vertex_point(body, he.start)
            .expect("a live vertex")
            .map(mid);
        let curve = body.stored_curve(he.edge).expect("a stored carrier");
        let (t0, t1) = curve.params();
        let mut along: Vec<Point3<f64>> = (0..=SAMPLES)
            .map(|i| {
                let t = t0 + (t1 - t0) * T::from_f64(f64::from(i) / f64::from(SAMPLES));
                curve.carrier().eval(t).map(mid)
            })
            .collect();
        if (along[0] - start).norm() > (along[along.len() - 1] - start).norm() {
            along.reverse();
        }
        samples.extend(&along[..along.len() - 1]);
        h = he.next;
        if h == first {
            break;
        }
    }
    let mut at = turn_of(samples[0]);
    let (mut lo, mut hi) = (at, at);
    for pair in samples.windows(2).chain(core::iter::once(
        [samples[samples.len() - 1], samples[0]].as_slice(),
    )) {
        let step = (turn_of(pair[1]) - turn_of(pair[0]) + PI).rem_euclid(2.0 * PI) - PI;
        at += step;
        lo = lo.min(at);
        hi = hi.max(at);
    }
    assert!(
        (at - turn_of(samples[0])).abs() < 1e-6,
        "the face's loop winds about the band's axis: the face is no band short of a turn"
    );
    let tau = 2.0 * PI;
    let seam = (lo / tau).ceil() * tau;
    if seam < hi {
        -(seam - lo).min(hi - seam)
    } else {
        (seam - hi).min(lo - (seam - tau))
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
        for r in w.radii {
            row(scalar, verb, w, r);
        }
    }
}

/// **A fillet's band crosses the post's cuts as one torus face**, on
/// every witness: closed and open, two cuts in a run, a cut on a
/// section's tangent point, and the vee tip's three-quarter run.
#[test]
fn a_fillet_band_crosses_a_posts_cut_as_one_face() {
    rows::<f64>("f64", Verb::Fillet);
}

#[test]
fn a_fillet_band_crosses_a_posts_cut_as_one_face_at_interval() {
    rows::<Interval>("Interval", Verb::Fillet);
}

/// **A chamfer's band crosses the post's cuts as one frustum face**, on
/// the same witnesses.
#[test]
fn a_chamfer_band_crosses_a_posts_cut_as_one_face() {
    rows::<f64>("f64", Verb::Chamfer);
}

#[test]
fn a_chamfer_band_crosses_a_posts_cut_as_one_face_at_interval() {
    rows::<Interval>("Interval", Verb::Chamfer);
}
