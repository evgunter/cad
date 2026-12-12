//! **A curved face's cell whose side holds a reflex corner's vertex is
//! the face's whole cell**
//! (`work/embedchart/zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair.md`):
//! the face fills the cell, the line the vertex lies on is the cell's
//! own side, and the face goes on across that line past the vertex,
//! outside the cell. Such a side is open: it cuts nothing, and carries a
//! zero only by the face's injectivity (a side past the shared cell, or
//! through the vertex).
//!
//! - **The coaxial seam**: `germ_circle_torus`'s tube `A`, an eighth of a
//!   turn, against `B`'s quarter, `A` on `B`'s outer contour; `A`'s end
//!   meridian meets `B`'s wall in a seam whose ends are reflex corners on
//!   `B`'s torus at `u = π/4`, a dyadic side of its window.
//! - **The bar on the donut's meridian plane**: the ring torus `(2, 0.5)`
//!   about `y` and the bar `[−3, 3] × [0.2, 1.2] × [0, 3]`, whose face
//!   `z = 0` holds the torus's meridians at `u = 0` and `π`.
//! - **The one-face torus, its vertex on the box face**: the box
//!   `x ≥ 0 ∧ y ≥ −0.3` against the one-face torus with its vertex at
//!   `π + asin 0.6`.
//! - **The notched half donut**: a half donut less a bar over a quarter
//!   of its upper tube, whose torus walls are L-shaped in the chart; a
//!   cell in the quadrant opposite the L's reflex corner names that
//!   corner its zero.
//!
//! Each op's body is embedded through the door in the program's five
//! poses at `f64`, but the bar's mirrored union and difference. At
//! `Interval` the bar's ops that hold the reflex corner refuse in every
//! pose but the mirrored, the line through the corner enclosed wider
//! than the touch; the torus's carrier parts the rest, the coaxial
//! seam's tori and the plane faces lying in a meridian's plane. At
//! ε = 1e-12 the coaxial seam's moved poses, the mirrored bar, the
//! mirrored vertex-on-the-face and the mirrored notched half donut
//! refuse too. The coaxial seam rebuilt with `A` swept `0.7` or `0.9` puts the
//! reflex vertex strictly inside the cells halving makes; the walk cuts
//! such a cell at the vertex's line, and it is embedded as the seam is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{
    Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3,
};
use profile::{Profile, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, taken, tube_frame};
use sweep::{Revolution, RevolveAxis, TubeWindow, revolve, tube_along_arc};
use topo::LeafBody as _;
use topo::clearance::{Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal};
use topo::{AtRestBody, Body};

/// The default whole-query budget the document door runs at.
const BUDGET: usize = 65_536;

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row builds its body at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + Real
    + geom_core::Certifies
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + Real
        + geom_core::Certifies
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// The body a boolean built.
fn built<T: Scalar>(
    op: &str,
    r: Result<topo::BooleanResult<T>, topo::BooleanError>,
) -> AtRestBody<T> {
    match r {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("{op} builds: {other:?}"),
    }
}

/// A tube about `axis` through `center`, `major` and `minor`, from
/// `radial` through `turn`.
fn tube<T: Scalar>(
    center: Point3<f64>,
    axis: Vec3<f64>,
    radial: Vec3<f64>,
    (major, minor): (f64, f64),
    turn: f64,
) -> AtRestBody<T> {
    let body = tube_along_arc(
        tube_frame(
            center.map(T::from_f64),
            axis.map(T::from_f64),
            radial.map(T::from_f64),
            tol(),
        ),
        T::from_f64(major),
        TubeWindow::Arc {
            t0: T::zero(),
            t1: T::from_f64(turn),
        },
        T::from_f64(minor),
        tol(),
    )
    .expect("the tube builds")
    .body;
    finished("the tube", body.into_body(), tol())
}

/// `germ_circle_torus`'s coaxial seam: `A` swept `turn` on `B`'s outer
/// contour, and `B`'s quarter.
fn coaxial<T: Scalar>(turn: f64) -> (AtRestBody<T>, AtRestBody<T>) {
    let (b_major, b_minor, a_minor, a_height) = (1.0, 0.2, 0.05, 0.1);
    let contour = b_major + (b_minor * b_minor - a_height * a_height).sqrt();
    let a = tube::<T>(
        Point3::new(0.0, a_height, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        (contour + a_minor, a_minor),
        turn,
    );
    let b = tube::<T>(
        Point3::origin(),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        (b_major, b_minor),
        core::f64::consts::FRAC_PI_2,
    );
    (a, b)
}

/// The two ops of the coaxial seam that hold `B`'s reflex corners.
fn coaxial_ops<T: Scalar>(turn: f64) -> Vec<(&'static str, AtRestBody<T>)> {
    let (a, b) = coaxial::<T>(turn);
    vec![
        ("A ∪ B", built("A ∪ B", topo::union(&a, &b, tol()))),
        ("B − A", built("B − A", topo::subtract(&b, &a, tol()))),
    ]
}

/// A revolve about `y` of the loop `lp`, whole.
fn revolved<T: Scalar>(lp: profile::ProfileLoop<T>) -> AtRestBody<T> {
    revolved_by(lp, Revolution::Full)
}

/// A revolve about `y` of the loop `lp` through `by`.
fn revolved_by<T: Scalar>(lp: profile::ProfileLoop<T>, by: Revolution<T>) -> AtRestBody<T> {
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: geom_core::Vec2::new(T::zero(), T::one()),
    };
    let body = revolve(&profile, axis, by, tol()).unwrap().body;
    taken::<T>(body, tol()).expect("the torus is a finished body")
}

/// The ring torus `(big_r, r)` about `y`, its profile two half circles,
/// through `by`.
fn ring_by<T: Scalar>(big_r: f64, r: f64, by: Revolution<T>) -> AtRestBody<T> {
    revolved_by(
        profile::test_support::bulge_loop(vec![
            (Point2::new(big_r, -r).map(T::from_f64), T::one()),
            (Point2::new(big_r, r).map(T::from_f64), T::one()),
        ]),
        by,
    )
}

/// The ring torus `(big_r, r)` about `y`, whole.
fn ring<T: Scalar>(big_r: f64, r: f64) -> AtRestBody<T> {
    ring_by(big_r, r, Revolution::Full)
}

/// The one-face torus `(big_r, r)` about `y`: its profile one whole
/// circle, its vertex at profile angle `phase`.
fn one_face<T: Scalar>(big_r: f64, r: f64, phase: f64) -> AtRestBody<T> {
    let at = Point2::new(big_r + r * phase.cos(), r * phase.sin()).map(T::from_f64);
    revolved(profile::ProfileLoop::new([(
        at,
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(big_r, 0.0).map(T::from_f64),
            radius: T::from_f64(r),
            sweep: T::from_f64(core::f64::consts::TAU),
        }),
    )]))
}

/// A box, at rest.
fn boxed<T: Scalar>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<T> {
    finished("the box", brick::<T>(x, y, z, tol()), tol())
}

/// A torus and a box, in the four ops.
fn four_ops<T: Scalar>(t: &AtRestBody<T>, p: &AtRestBody<T>) -> Vec<(&'static str, AtRestBody<T>)> {
    vec![
        ("T ∪ P", built("T ∪ P", topo::union(t, p, tol()))),
        ("T ∩ P", built("T ∩ P", topo::intersect(t, p, tol()))),
        ("T − P", built("T − P", topo::subtract(t, p, tol()))),
        ("P − T", built("P − T", topo::subtract(p, t, tol()))),
    ]
}

/// The bar on the donut's meridian plane, in the four ops.
fn bar_ops<T: Scalar>() -> Vec<(&'static str, AtRestBody<T>)> {
    four_ops(
        &ring::<T>(2.0, 0.5),
        &boxed::<T>((-3.0, 3.0), (0.2, 1.2), (0.0, 3.0)),
    )
}

/// The one-face torus with its vertex on the box's face, in the four
/// ops.
fn vertex_on_face_ops<T: Scalar>() -> Vec<(&'static str, AtRestBody<T>)> {
    let h = -0.3;
    four_ops(
        &one_face::<T>(2.0, 0.5, core::f64::consts::PI + 0.6_f64.asin()),
        &boxed::<T>((0.0, 6.0), (h, h + 12.0), (-6.0, 6.0)),
    )
}

/// **The notched half donut** (`contact11_torus_chart_l`): the ring
/// `(2, ½)` about `y` through half a turn, less the bar
/// `[0, 3] × [0, 1] × [−3, 3]` over the upper half of its tube's quarter
/// at `x > 0`. Each torus wall is an L in its chart; the bar's side
/// meets it in a meridian ending at the L's reflex corner.
fn notched_ops<T: Scalar>() -> Vec<(&'static str, AtRestBody<T>)> {
    let half = ring_by::<T>(
        2.0,
        0.5,
        Revolution::Partial(T::from_f64(core::f64::consts::PI)),
    );
    let bar = boxed::<T>((0.0, 3.0), (0.0, 1.0), (-3.0, 3.0));
    vec![("T − P", built("T − P", topo::subtract(&half, &bar, tol())))]
}

/// `b` moved rigidly by `m`, stated at `f64`.
fn moved<T: Scalar>(b: &AtRestBody<T>, m: &Affine3<f64>) -> AtRestBody<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).map_scalar(T::from_f64);
    finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
}

/// `b` mirrored across a generic plane, its image's rows completed.
fn mirrored<T: Scalar>(b: &AtRestBody<T>) -> Body<T> {
    let across = topo::Reflection::across(
        Point3::new(0.1, -0.2, 0.4).map(T::from_f64),
        Vec3::new(1.0, 2.0, 3.0).map(T::from_f64),
        tol(),
    )
    .unwrap();
    topo::test_support::completed(topo::mirror_body(b, &across).unwrap(), tol())
        .expect("the mirror image's rows complete")
}

/// `body` in the program's five poses.
fn poses<T: Scalar>(body: &AtRestBody<T>) -> Vec<(&'static str, Body<T>)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    vec![
        ("as built", body.clone().into_body()),
        (
            "turned about a generic axis",
            moved(body, &turn).into_body(),
        ),
        (
            "a hundred units out",
            moved(body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))).into_body(),
        ),
        (
            "on non-dyadic coordinates",
            moved(body, &Affine3::translation(Vec3::new(0.1, 0.2, 0.3))).into_body(),
        ),
        ("mirrored across a generic plane", mirrored(body)),
    ]
}

/// The door's verdict on every face of `body`, at the document door's
/// budgets.
fn verdict<T: Scalar>(what: &str, body: &Body<T>) -> Embedding {
    let of = topo::geometric(body, tol())
        .unwrap_or_else(|findings| panic!("{what}: tier 3 passes it: {findings:?}"));
    topo::clearance::embedded(
        &of,
        body.faces().map(|(k, _)| k).collect(),
        geom_core::Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
        },
    )
    .verdict
}

/// The kinds of a pair's two faces, in order of name.
type Kinds = [&'static str; 2];

/// Two tori; a plane and a torus.
const TORI: Kinds = ["torus", "torus"];
const PLANE_TORUS: Kinds = ["plane", "torus"];

/// The kind of `body`'s surface on face `f`.
fn kind<T: Real>(body: &Body<T>, f: topo::FaceKey) -> &'static str {
    match body.face_surface(f) {
        Ok(geom::Surface::Plane { .. }) => "plane",
        Ok(geom::Surface::Torus { .. }) => "torus",
        _ => "other",
    }
}

/// `body` refuses the door, `Uncertified` by the departure, across a
/// shared edge, on a pair of the faces `kinds`: never embedded, never
/// read to cross.
fn refuses<T: Scalar>(what: &str, body: &Body<T>, kinds: Kinds) {
    let verdict = verdict(what, body);
    let Embedding::Refused(EngineRefusal::Uncertified {
        a,
        b,
        arm: CertificateArm::Departure,
        shared: topo::clearance::SharedCell::Edge(_),
    }) = verdict
    else {
        panic!("{what}: refuses uncertified across an edge, by the departure: {verdict:?}")
    };
    let mut got = [kind(body, a), kind(body, b)];
    got.sort_unstable();
    assert_eq!(got, kinds, "{what}: the refused pair");
}

/// Every op's body, in every pose, is embedded, but where `pinned`
/// names the op and pose: there it [`refuses`] on the pair it names.
fn embedded_in_every_pose<T: Scalar>(
    witness: &str,
    scalar: &str,
    ops: Vec<(&str, AtRestBody<T>)>,
    pinned: impl Fn(&str, &str) -> Option<Kinds>,
) {
    for (op, body) in &ops {
        for (pose, body) in poses(body) {
            let what = format!("{witness}, {op}, {pose}, at {scalar}");
            match pinned(op, pose) {
                Some(kinds) => refuses(&what, &body, kinds),
                None => assert_eq!(verdict(&what, &body), Embedding::Embedded, "{what}"),
            }
        }
    }
}

/// **At `Interval` and ε = 1e-12 the ops that hold the reflex corner
/// refuse**, in the poses `posed` names, on the pair `kinds`; at the
/// default ε and at 1e-6 the torus's carrier parts every pair there
/// (`work/embed/a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier.md`),
/// and the bodies are embedded. Traced on the coaxial seam: the stored
/// line through the corner is an enclosure about a hundred ulps wide
/// (some fifty either side of the cell's side), past the touch, so the
/// cell is cut by the line and not presented
/// (`work/embedchart/a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner.md`).
/// The bar's is pinned under that cause untraced; the mirrored
/// vertex-on-the-face's ends at a cell on its corner line's non-face
/// side, holding the line's enclosure, about twenty ulps wide.
fn at_interval(
    reflex: &'static [&'static str],
    kinds: Kinds,
    posed: fn(&str, &str) -> bool,
) -> impl Fn(&str, &str) -> Option<Kinds> {
    move |op, pose| (tight() && reflex.contains(&op) && posed(op, pose)).then_some(kinds)
}

/// Whether the run's ε is the 1e-12 row, where the pinned refusals
/// below hold; at the default ε and at 1e-6 the bodies are embedded.
fn tight() -> bool {
    Tol::witness().eps() <= 1e-12
}

/// The coaxial seam's pins at `Interval`: at 1e-12 every pose of `B − A`
/// and `A ∪ B` turned, moved out or mirrored refuse, mirrored on its two
/// tori and otherwise on a plane and a torus, the torus pair parted by
/// one torus's carrier; at the default ε and 1e-6, none.
fn seam_at_interval(op: &str, pose: &str) -> Option<Kinds> {
    let refuses = op == "B − A" || !matches!(pose, "as built" | "on non-dyadic coordinates");
    let kinds = if pose == "mirrored across a generic plane" {
        TORI
    } else {
        PLANE_TORUS
    };
    (tight() && refuses).then_some(kinds)
}

/// The mirrored pose alone.
fn mirrored_pose(_: &str, pose: &str) -> bool {
    pose == "mirrored across a generic plane"
}

/// **The bar mirrored across a generic plane** refuses its union on two
/// tori and its difference on a plane and a torus, at `f64`
/// (`work/embedchart/the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64.md`).
fn mirrored_bar(op: &str, pose: &str) -> Option<Kinds> {
    match (op, pose) {
        ("T ∪ P", "mirrored across a generic plane") => Some(TORI),
        ("T − P", "mirrored across a generic plane") => Some(PLANE_TORUS),
        _ => None,
    }
}

/// **The coaxial seam is embedded**, `A ∪ B` and `B − A`, in the five
/// poses at `f64`. Red if a cell whose side holds `B`'s reflex corner is
/// refused.
#[test]
fn the_coaxial_seam_is_embedded_at_f64() {
    let turn = core::f64::consts::FRAC_PI_4;
    embedded_in_every_pose(
        "the coaxial seam",
        "f64",
        coaxial_ops::<f64>(turn),
        |_, _| None,
    );
}

/// [`the_coaxial_seam_is_embedded_at_f64`], at `Interval`: embedded,
/// the torus pairs parted by one torus's carrier; at 1e-12 `B − A` and
/// the moved `A ∪ B` refuse ([`seam_at_interval`]).
#[test]
fn the_coaxial_seam_at_interval() {
    let turn = core::f64::consts::FRAC_PI_4;
    embedded_in_every_pose(
        "the coaxial seam",
        "Interval",
        coaxial_ops::<Interval>(turn),
        seam_at_interval,
    );
}

/// **The bar on the donut's meridian plane at `f64`**: every op is
/// embedded in the five poses, but the mirrored `T ∪ P` and `T − P`
/// ([`mirrored_bar`]). The torus's meridians at `u = 0` and `π` span its
/// whole turn, so its window is the turn from the middle of the widest
/// gap between them, and the meridian through the reflex corners is a
/// line strictly inside it, where the walk cuts a cell holding a corner.
/// Red if the window keeps its slack (its grid then starts a rounding
/// below `u = 0`, and the line lies a rounding inside every cell along
/// it), or a cell holding a corner is halved.
#[test]
fn the_bar_on_the_meridian_plane_at_f64() {
    embedded_in_every_pose("the bar", "f64", bar_ops::<f64>(), mirrored_bar);
}

/// [`the_bar_on_the_meridian_plane_at_f64`], at `Interval`: `T ∪ P` and
/// `T − P` refuse in every pose but the mirrored, which the torus's
/// carrier parts. `T − P` on a plane and a torus; the other `T ∪ P` on
/// its two tori across their shared parallel, as the mirrored `T ∪ P`
/// does at `f64` ([`mirrored_bar`]), once the plane's pair is cut at its
/// corner. At 1e-12 the mirrored two refuse too, on a plane and a torus
/// ([`at_interval`]).
#[test]
fn the_bar_on_the_meridian_plane_at_interval() {
    let mirrored = at_interval(&["T ∪ P", "T − P"], PLANE_TORUS, mirrored_pose);
    embedded_in_every_pose(
        "the bar",
        "Interval",
        bar_ops::<Interval>(),
        |op, pose| match (op, pose) {
            (_, "mirrored across a generic plane") => mirrored(op, pose),
            ("T − P", _) => Some(PLANE_TORUS),
            ("T ∪ P", _) => Some(TORI),
            _ => None,
        },
    );
}

/// **The one-face torus whose vertex lies on the box face is
/// embedded**, in its four ops, the five poses, at `f64`. Red if its
/// whole-turn window starts on a line, as it does at its hull's low end.
#[test]
fn the_vertex_on_the_box_face_is_embedded_at_f64() {
    embedded_in_every_pose(
        "the vertex on the face",
        "f64",
        vertex_on_face_ops::<f64>(),
        |_, _| None,
    );
}

/// [`the_vertex_on_the_box_face_is_embedded_at_f64`], at `Interval`:
/// every body is embedded, its line through the reflex corner enclosed
/// within the touch, or the torus's carrier parting the mirrored pair; at
/// 1e-12 the mirrored `T ∪ P` and `T − P` refuse ([`at_interval`]).
#[test]
fn the_vertex_on_the_box_face_at_interval() {
    embedded_in_every_pose(
        "the vertex on the face",
        "Interval",
        vertex_on_face_ops::<Interval>(),
        at_interval(&["T ∪ P", "T − P"], PLANE_TORUS, mirrored_pose),
    );
}

/// **The coaxial seam off the grid is embedded at `f64`**: `A` swept
/// `0.7` and `0.9` puts `B`'s reflex vertex strictly inside the cells
/// halving makes, and the walk cuts such a cell at the vertex's line, so
/// each half holds it on its side. In the five poses, and at `Interval`,
/// where at 1e-12 the poses the seam's refuse in refuse
/// ([`seam_at_interval`]). Red if a cell holding the corner is halved.
#[test]
fn the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex() {
    for turn in [0.7, 0.9] {
        let witness = format!("the coaxial seam swept {turn}");
        embedded_in_every_pose(&witness, "f64", coaxial_ops::<f64>(turn), |_, _| None);
        embedded_in_every_pose(
            &witness,
            "Interval",
            coaxial_ops::<Interval>(turn),
            seam_at_interval,
        );
    }
}

/// **The notched half donut is embedded at `f64`**, in every pose. The walk reaches a torus cell in the quadrant opposite the
/// L's reflex corner, the face holding all of it and its edges at the
/// corner running along no side of it; presented with that corner as
/// its zero, the plane through the corner parts it from the bar's side
/// (`work/embedchart/a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero.md`).
/// Red if that corner is named only where two clips make it: every pose
/// is then refused on the torus and the bar's side.
///
/// Mirrored, the grid's side lies `3.3e-16` past the corner's line
/// `v = 0`, so the line is a rounding inside the cell and is not its
/// side (`work/embedchart/a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner.md`),
/// and at `Interval` the meridian's end at the corner, a rounding wide,
/// reads as reaching the cell, which is the clip-end row's shape
/// (`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`):
/// the torus's carrier parts those pairs, at both scalars. At 1e-12 the
/// mirrored pose refuses on a plane and the torus at both scalars
/// ([`at_interval`]).
#[test]
fn the_notched_half_donut_is_embedded_at_f64() {
    let mirrored = at_interval(&["T − P"], PLANE_TORUS, mirrored_pose);
    embedded_in_every_pose(
        "the notched half donut",
        "f64",
        notched_ops::<f64>(),
        &mirrored,
    );
    embedded_in_every_pose(
        "the notched half donut",
        "Interval",
        notched_ops::<Interval>(),
        &mirrored,
    );
}

// ------------------------------------------------------------ REVIEW PROBES (PR 8652)

fn review_grafts<T: Scalar>(scalar: &str) {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    let rect = |r0: f64, r1: f64, y0: f64, y1: f64| {
        revolved::<T>(profile::test_support::bulge_loop(vec![
            (Point2::new(r0, y0).map(T::from_f64), T::zero()),
            (Point2::new(r1, y0).map(T::from_f64), T::zero()),
            (Point2::new(r1, y1).map(T::from_f64), T::zero()),
            (Point2::new(r0, y1).map(T::from_f64), T::zero()),
        ]))
    };
    let only = std::env::var("REVIEW_ONLY").ok();
    let others: Vec<(&str, Box<dyn Fn() -> AtRestBody<T>>)> = vec![
        ("X1 box through the outer tube wall", Box::new(|| boxed::<T>((2.2, 3.0), (-0.2, 0.2), (-0.3, 0.3)))),
        ("X2 box across the top of the tube", Box::new(|| boxed::<T>((1.8, 2.2), (0.3, 0.9), (-0.3, 0.3)))),
        ("X3 coaxial cylinder wall through the tube", Box::new(|| rect(1.0, 2.2, -0.2, 0.9))),
        ("T1 box resting on the top parallel", Box::new(|| boxed::<T>((-3.0, 3.0), (0.5, 1.0), (-3.0, 3.0)))),
        ("T2 box touching the outer equator at a point", Box::new(|| boxed::<T>((2.5, 3.0), (-1.0, 1.0), (-1.0, 1.0)))),
        ("T3 coaxial cylinder tangent along the outer equator", Box::new(|| rect(2.5, 3.0, -1.0, 1.0))),
        ("N1 box 3e-9 above the top parallel", Box::new(|| boxed::<T>((-3.0, 3.0), (0.5 + 3e-9, 1.0), (-3.0, 3.0)))),
        ("N2 box 1e-7 above the top parallel", Box::new(|| boxed::<T>((-3.0, 3.0), (0.5 + 1e-7, 1.0), (-3.0, 3.0)))),
        ("N3 box 1e-7 into the top parallel", Box::new(|| boxed::<T>((-3.0, 3.0), (0.5 - 1e-7, 1.0), (-3.0, 3.0)))),
        ("C1 box a millimetre clear of the top", Box::new(|| boxed::<T>((-3.0, 3.0), (0.501, 1.0), (-3.0, 3.0)))),
    ];
    for (what, other) in &others {
        if only.as_deref().is_some_and(|o| !what.starts_with(o)) {
            continue;
        }
        for pose in ["as built", "turned"] {
            let (mut t, mut o) = (ring::<T>(2.0, 0.5), other());
            if pose == "turned" {
                t = moved(&t, &turn);
                o = moved(&o, &turn);
            }
            let mut body: Body<T> = t.into_body();
            topo::graft_disjoint(&mut body, &o.into_body()).expect("the other grafts");
            let started = std::time::Instant::now();
            let got = match topo::geometric(&body, tol()) {
                Err(f) => format!("tier 3 refuses: {}", format!("{f:?}").chars().take(100).collect::<String>()),
                Ok(of) => {
                    let v = topo::clearance::embedded(
                        &of,
                        body.faces().map(|(k, _)| k).collect(),
                        geom_core::Band::linear(tol()).unwrap(),
                        Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: BUDGET },
                    )
                    .verdict;
                    let kinds = match &v {
                        Embedding::Refused(EngineRefusal::Uncertified { a, b, .. }) => {
                            format!(" kinds [{}, {}]", kind(&body, *a), kind(&body, *b))
                        }
                        _ => String::new(),
                    };
                    format!("{}{kinds}", format!("{v:?}").chars().take(110).collect::<String>())
                }
            };
            println!(
                "[review G] eps {:e} {scalar} {what}, {pose}: {got} ({:.2}s)",
                tol().eps(),
                started.elapsed().as_secs_f64()
            );
        }
    }
}

#[test]
fn review_probe_grafts_f64() {
    review_grafts::<f64>("f64");
}

#[test]
fn review_probe_grafts_interval() {
    review_grafts::<Interval>("Interval");
}
