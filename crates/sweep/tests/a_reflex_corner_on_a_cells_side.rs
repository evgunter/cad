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
//! poses at `f64`. At `Interval` the torus's carrier parts the coaxial
//! seam's pairs and, in the mirrored pose, the bar's, the
//! vertex-on-the-face's and the notched half donut's plane faces lying in
//! a meridian's plane. At ε = 1e-12 the coaxial seam's moved poses and
//! those mirrored poses refuse. The coaxial
//! seam rebuilt with `A` swept `0.7` or `0.9` puts the reflex vertex
//! strictly inside the cells halving makes; the walk cuts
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

/// A plane and a torus.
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

/// **At `Interval` the ops `reflex` names refuse in the poses `posed`
/// names**, on the pair `kinds`. Traced on the coaxial seam, while
/// the walk's depth floor was one count per pair: the stored line
/// through the corner is an enclosure about a hundred ulps wide (some
/// fifty either side of the cell's side), past the touch, so the cell
/// is cut by the line and not presented
/// (`work/embedchart/a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner.md`);
/// it refused then on its two tori. With each cell's own floor
/// (`topo::clearance`'s `at_floor`) the walk reads past that pair,
/// and the refusal met first is the departure on a plane and a torus
/// across their edge, untraced. The mirrored vertex-on-the-face's ends
/// at a cell on its corner line's non-face side, holding the line's
/// enclosure, about twenty ulps wide. The torus's carrier parts the
/// coaxial seam's pairs and the mirrored poses' at the default ε and at
/// 1e-6 (`work/embed/a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier.md`),
/// so the poses `posed` names are those that still refuse there.
fn at_interval(
    reflex: &'static [&'static str],
    kinds: Kinds,
    posed: fn(&str) -> bool,
) -> impl Fn(&str, &str) -> Option<Kinds> {
    move |op, pose| (reflex.contains(&op) && posed(pose)).then_some(kinds)
}

/// Whether the run's ε is the 1e-12 row, where the torus's carrier parts
/// fewer pairs than at the default ε and at 1e-6.
fn tight() -> bool {
    tol().eps() <= 1e-12
}

/// The mirrored pose, at 1e-12 alone.
fn mirrored_and_tight(pose: &str) -> bool {
    pose == "mirrored across a generic plane" && tight()
}

/// **The coaxial seam's pins at `Interval`**: none at the default ε and
/// at 1e-6, where one torus's carrier parts every pair; at 1e-12
/// `B − A` and `A ∪ B` turned, moved out or mirrored refuse on a plane
/// and a torus. As built and on non-dyadic coordinates both are embedded
/// at 1e-12 too, `B − A` since a near line's edge leaving a convex corner
/// is read from the touching line's bound (`topo::injective`'s
/// `reaching_ranges`).
fn seam_at_interval(_op: &str, pose: &str) -> Option<Kinds> {
    let refuses = !matches!(pose, "as built" | "on non-dyadic coordinates");
    (tight() && refuses).then_some(PLANE_TORUS)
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
/// the pairs parted by one torus's carrier; at 1e-12 the moved `B − A`
/// and `A ∪ B` refuse ([`seam_at_interval`]).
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
/// embedded in the five poses. Mirrored, `T ∪ P` and `T − P` hold a
/// reflex corner on a cell's side, which the walk cuts across that side
/// at the corner's other line, so each half holds it at a corner
/// (`work/embedchart/the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64.md`). The torus's meridians at `u = 0` and `π` span its
/// whole turn, so its window is the turn from the middle of the widest
/// gap between them, and the meridian through the reflex corners is a
/// line strictly inside it, where the walk cuts a cell holding a corner.
/// Red if the window keeps its slack (its grid then starts a rounding
/// below `u = 0`, and the line lies a rounding inside every cell along
/// it), or a cell holding a corner is halved.
#[test]
fn the_bar_on_the_meridian_plane_at_f64() {
    embedded_in_every_pose("the bar", "f64", bar_ops::<f64>(), |_, _| None);
}

/// [`the_bar_on_the_meridian_plane_at_f64`], at `Interval`: every op is
/// embedded in the five poses but, at 1e-12, the mirrored `T ∪ P` and
/// `T − P`, which refuse on a plane and a torus across the meridian they
/// share ([`at_interval`]). The refusal is at the torus cell beside the
/// notch's reflex corner on the meridian `u = 2π`, where the torus's
/// carrier reads the plane's curve within `±6.2e-12`, past the band
/// (`work/embed/the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12.md`).
///
/// At the default ε and at 1e-6 the mirrored two are embedded with the
/// meridian `u = π` enclosed a few ulps wide: the walk cuts the band's
/// window at the reflex corner's line, on that enclosure's far bound
/// (`topo::clearance`'s `corner_cut`), and the off-face half beside the
/// convex vertex where the meridian meets the band's parallel `v = π/2`
/// holds the parallel's edge stored starting a rounding inside it. Read
/// from the meridian's bound, where it leaves their shared vertex, that
/// edge reaches none of the cell, which holds none of the face
/// (`topo::injective`'s `reaching_ranges`). Red if the edge is read
/// from its own end: no cell there presents, and the pair splits to the
/// depth floor
/// (`work/sectcone/the-bar-mirrored-on-the-donuts-meridian-plane-refuses-its-departure-at-every-eps.md`).
///
/// The cell that refused before is the torus cell at the convex vertex
/// where the shared meridian `u = π` meets the band's parallel
/// `v = π/2`, on the meridian's non-face side within its touch and past
/// the parallel by `1.42e-13`. The band's outer loop is seamed, so it
/// closes in the chart, and its `v` hull bounds it though the hull
/// spans a turn of `u`: the rectangle is clipped to `v ≤ π/2`, and the
/// meridian's run past the vertex covers the cell's side, which reads
/// holding none of the face. Red if a closing loop's hull is left free
/// on a periodic axis it spans less than a turn of.
#[test]
fn the_bar_on_the_meridian_plane_at_interval() {
    embedded_in_every_pose(
        "the bar",
        "Interval",
        bar_ops::<Interval>(),
        at_interval(&["T ∪ P", "T − P"], PLANE_TORUS, mirrored_and_tight),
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
/// within the touch, or the torus's carrier parting the mirrored pair;
/// at 1e-12 the mirrored `T ∪ P` and `T − P` refuse ([`at_interval`]).
#[test]
fn the_vertex_on_the_box_face_at_interval() {
    embedded_in_every_pose(
        "the vertex on the face",
        "Interval",
        vertex_on_face_ops::<Interval>(),
        at_interval(&["T ∪ P", "T − P"], PLANE_TORUS, mirrored_and_tight),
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

/// **The notched half donut is embedded at `f64`**, in all five
/// poses. The walk reaches a torus cell in the quadrant opposite the
/// L's reflex corner, the face holding all of it and its edges at the
/// corner running along no side of it; presented with that corner as
/// its zero, the plane through the corner parts it from the bar's side
/// (`work/embedchart/a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero.md`).
/// Red if that corner is named only where two clips make it: every pose
/// is then refused on the torus and the bar's side.
///
/// Mirrored, the grid's side lies `3.3e-16` past the corner's line
/// `v = 0`, so the line is a rounding inside the cell; the walk cuts the
/// cell across that side at the corner's other line (`corner_cut`, a
/// corner on a cell's side), so each half holds the corner at a corner
/// (`work/embedchart/a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner.md`).
/// At `Interval` every pose is embedded, but the mirrored at 1e-12,
/// which refuses on a plane and the torus. At the vertex where the shared
/// meridian meets the parallel `9v1`, the parallel's end is read by the
/// reach as its joint's enclosure, which crosses the cell's side by
/// `6e-16`, while the touch reads the meridian's held value
/// (`work/embedsmooth/the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again.md`).
/// Where the parallel leaves that vertex onto the meridian's face side,
/// the reach reads it from the meridian's bound there
/// (`topo::injective`'s `reaching_ranges`), so it reaches no cell the
/// touch reads the meridian outside of. Red if the parallel is read from
/// its own end: every pose but the mirrored then refuses, the parallel
/// clipping a cell it does not cover. The mirrored pose is parted by the
/// torus's carrier, but at 1e-12.
#[test]
fn the_notched_half_donut_is_embedded_at_f64() {
    embedded_in_every_pose(
        "the notched half donut",
        "f64",
        notched_ops::<f64>(),
        |_, _| None,
    );
    embedded_in_every_pose(
        "the notched half donut",
        "Interval",
        notched_ops::<Interval>(),
        at_interval(&["T − P"], PLANE_TORUS, mirrored_and_tight),
    );
}

// ---- REVIEW PROBE rows (review-9577-r1) ----
mod review_probe {
    fn set(m: u8) {
        topo::REVIEW_MUTANT.store(m, core::sync::atomic::Ordering::Relaxed);
    }
    #[test]
    fn m1_bar() {
        set(1);
        super::the_bar_on_the_meridian_plane_at_interval();
    }
    #[test]
    fn m1_notched() {
        set(1);
        super::the_notched_half_donut_is_embedded_at_f64();
    }
    #[test]
    fn m1_seam() {
        set(1);
        super::the_coaxial_seam_at_interval();
    }
    #[test]
    fn m1_seam_off_grid() {
        set(1);
        super::the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex();
    }
    #[test]
    fn log_bar() {
        set(7);
        super::the_bar_on_the_meridian_plane_at_interval();
        panic!(
            "PROBE LOG bar: {} flips",
            topo::REVIEW_LOGGED.load(core::sync::atomic::Ordering::Relaxed)
        );
    }
    #[test]
    fn log_notched() {
        set(7);
        super::the_notched_half_donut_is_embedded_at_f64();
        panic!(
            "PROBE LOG notched: {} flips",
            topo::REVIEW_LOGGED.load(core::sync::atomic::Ordering::Relaxed)
        );
    }
    #[test]
    fn log_seam() {
        set(7);
        super::the_coaxial_seam_at_interval();
        panic!(
            "PROBE LOG seam: {} flips",
            topo::REVIEW_LOGGED.load(core::sync::atomic::Ordering::Relaxed)
        );
    }
    #[test]
    fn m6_bar() {
        set(6);
        super::the_bar_on_the_meridian_plane_at_interval();
    }
    #[test]
    fn m6_notched() {
        set(6);
        super::the_notched_half_donut_is_embedded_at_f64();
    }
    #[test]
    fn m6_seam() {
        set(6);
        super::the_coaxial_seam_at_interval();
    }
    #[test]
    fn m6_seam_off_grid() {
        set(6);
        super::the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex();
    }
    /// Main's reach with the corner cut off: the PR's trace says the
    /// mirrored bar then embeds.
    #[test]
    fn m9_bar_main_reach_no_corner_cut() {
        set(9);
        super::the_bar_on_the_meridian_plane_at_interval();
    }
    /// The head's reach with the corner cut off.
    #[test]
    fn m10_bar_head_reach_no_corner_cut() {
        set(10);
        super::the_bar_on_the_meridian_plane_at_interval();
    }
    #[test]
    fn m11_bar() {
        set(11);
        super::the_bar_on_the_meridian_plane_at_interval();
    }
    #[test]
    fn m11_notched() {
        set(11);
        super::the_notched_half_donut_is_embedded_at_f64();
    }
    #[test]
    fn m12_bar() {
        set(12);
        super::the_bar_on_the_meridian_plane_at_interval();
    }
    #[test]
    fn m12_notched() {
        set(12);
        super::the_notched_half_donut_is_embedded_at_f64();
    }
    #[test]
    fn m4_bar() {
        set(4);
        super::the_bar_on_the_meridian_plane_at_interval();
    }
    #[test]
    fn m4_notched() {
        set(4);
        super::the_notched_half_donut_is_embedded_at_f64();
    }
    #[test]
    fn m4_seam() {
        set(4);
        super::the_coaxial_seam_at_interval();
    }
    #[test]
    fn m4_seam_off_grid() {
        set(4);
        super::the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex();
    }
}
