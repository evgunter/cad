//! **A torus face's corners of its wall images, against the plane that
//! cut them** (`work/embedchart/a-torus-wall-meeting-another-wall-or-a-parallel-reads-no-corner.md`):
//! two bodies whose torus faces meet a plane cap along a spiric, at a
//! corner the torus reads as one run of its edges.
//!
//! - **The pierced ring**: the ring torus `(2, 0.5)` about `y` and a bar
//!   along `z` through its hole, both ends inside the tube, united. The
//!   bar's side planes cut the inner face in spiric arcs that meet the
//!   parallels splitting the torus at a reflex angle on the face's side.
//! - **The lens**: the fat ring torus `(1, 0.6)` about `y` and its
//!   corner bar `x, y ∈ (−0.1, 0.1)`, `|z|` to the tube's inner reach at
//!   the bar's corners, intersected (`germ_plane_torus_spiric`'s B5).
//!   The bar's end squares and its sides `x = ±0.1` cut the torus in
//!   spirics of two planes, which meet on each torus face: corners of two
//!   wall images of different spirics.
//!
//! Each body is asked the door in each of the program's five poses (as
//! built, turned about a generic axis, a hundred units out, on non-dyadic
//! coordinates, mirrored across a generic plane) at both scalars, and is
//! never read to cross. The lens holds: its torus corners are wedges of
//! two wall images, read over `u` as one run. The pierced ring holds:
//! its torus is stuck at each reflex corner of a wall image and a
//! parallel, and the torus's carrier signs the cap's plane there, the
//! plane's side the spiric's cap image, whose `ψ` against its torus is
//! read in closed form (`injective`'s `CapImage`)
//! (`work/embedchart/the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{
    Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3,
};
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished, taken};
use sweep::{Revolution, RevolveAxis, revolve};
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
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// The ring torus `(big_r, r)` about `y`, one full revolve of its tube's
/// circle.
fn ring<T: Scalar>(big_r: f64, r: f64) -> AtRestBody<T> {
    let lp = profile::test_support::bulge_loop(vec![
        (Point2::new(big_r, -r).map(T::from_f64), T::one()),
        (Point2::new(big_r, r).map(T::from_f64), T::one()),
    ]);
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let a = crate::revolve_common::axis_y();
    let axis = RevolveAxis {
        origin: a.origin.map(T::from_f64),
        dir: a.dir.map(T::from_f64),
    };
    let ring = revolve(&profile, axis, Revolution::Full, tol())
        .unwrap()
        .body;
    taken::<T>(ring, tol()).expect("the torus is a finished body")
}

/// The one-face ring torus `(big_r, r)` about `y`: the one-segment
/// circle about `(big_r, 0)`, its vertex at profile angle `phase`,
/// revolved whole (`germ_plane_torus_frame`'s `one_face_torus`).
fn one_face_ring<T: Scalar>(big_r: f64, r: f64, phase: f64) -> AtRestBody<T> {
    let lp: profile::ProfileLoop<T> = profile::RawLoop::new([(
        Point2::new(big_r + r * phase.cos(), r * phase.sin()).map(T::from_f64),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(big_r, 0.0).map(T::from_f64),
            radius: T::from_f64(r),
            sweep: T::from_f64(core::f64::consts::TAU),
        }),
    )]);
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let a = crate::revolve_common::axis_y();
    let axis = RevolveAxis {
        origin: a.origin.map(T::from_f64),
        dir: a.dir.map(T::from_f64),
    };
    let ring = revolve(&profile, axis, Revolution::Full, tol())
        .unwrap()
        .body;
    taken::<T>(ring, tol()).expect("the one-face torus is a finished body")
}

/// A box, at rest.
fn boxed<T: Scalar>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<T> {
    finished("the box", brick::<T>(x, y, z, tol()), tol())
}

/// The body a boolean built.
fn built<T: Scalar + Real>(r: Result<topo::BooleanResult<T>, topo::BooleanError>) -> AtRestBody<T> {
    match r {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("the op builds: {other:?}"),
    }
}

/// [`ring`] and a bar along `z` through its hole, united.
fn pierced<T: Scalar + Real>() -> AtRestBody<T> {
    let bar = boxed::<T>((-0.1, 0.1), (-0.1, 0.1), (-2.0, 2.0));
    built(topo::union(&ring::<T>(2.0, 0.5), &bar, tol()))
}

/// The fat [`ring`] `(1, 0.6)` and its corner bar, half-width `0.1`,
/// intersected.
fn lens<T: Scalar + Real>() -> AtRestBody<T> {
    let (big_r, r, w) = (1.0_f64, 0.6_f64, 0.1_f64);
    let rho = big_r - (r * r - w * w).sqrt();
    let z = (rho * rho - w * w).sqrt();
    let bar = boxed::<T>((-w, w), (-w, w), (-z, z));
    built(topo::intersect(&ring::<T>(big_r, r), &bar, tol()))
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

/// `body` in the five poses.
fn poses<T: Scalar + Real>(body: &AtRestBody<T>) -> Vec<(&'static str, Body<T>)> {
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

/// The kind of `body`'s surface on face `f`.
fn kind<T: Real>(body: &Body<T>, f: topo::FaceKey) -> &'static str {
    match body.face_surface(f) {
        Ok(Surface::Plane { .. }) => "plane",
        Ok(Surface::Torus { .. }) => "torus",
        _ => "other",
    }
}

/// **The door's verdict on `body`**, every face against every face.
fn verdict<T: Scalar + Real + geom_core::Certifies>(what: &str, body: &Body<T>) -> Embedding {
    let of = topo::geometric(body, tol())
        .unwrap_or_else(|findings| panic!("{what}: tier 3 passes it: {findings:?}"));
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: BUDGET,
    };
    topo::clearance::embedded(
        &of,
        body.faces().map(|(k, _)| k).collect(),
        geom_core::Band::linear(tol()).unwrap(),
        budgets,
    )
    .verdict
}

/// **`body` refuses the door on a plane face against the torus**, across
/// the spiric they share, `Departure`: never embedded, never read to
/// cross.
fn waits_on_the_plane<T: Scalar + Real + geom_core::Certifies>(what: &str, body: &Body<T>) {
    let verdict = verdict(what, body);
    let Embedding::Refused(EngineRefusal::Uncertified { a, b, arm, .. }) = verdict else {
        panic!("{what}: refuses uncertified: {verdict:?}")
    };
    assert_eq!(arm, CertificateArm::Departure, "{what}");
    let mut kinds = [kind(body, a), kind(body, b)];
    println!("[torus-wall-corner] {what}: refuses {kinds:?}");
    kinds.sort_unstable();
    assert_eq!(
        kinds,
        ["plane", "torus"],
        "{what}: the refused pair is a cap's plane against the torus"
    );
}

/// **The pierced ring is embedded, in every pose at both scalars, but
/// one** ([`pierced_holds`]). Its torus corners are a wall image against
/// a parallel, reflex on the torus's side, so the torus is stuck there
/// and the one arm left is its carrier signing the cap's plane, whose
/// side is the spiric's cap image. Red if that image is read by its
/// enclosures alone: the door then refused `Departure` on a cap's plane
/// against the torus, both stuck at the corner's vertex, in every pose
/// but where the carrier parted the bar's sides first.
#[test]
fn the_pierced_ring_holds_against_its_caps_plane() {
    for (pose, body) in poses(&pierced::<f64>()) {
        let what = format!("the pierced ring {pose} at f64");
        if pierced_holds("f64", pose) {
            let v = verdict(&what, &body);
            assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
        } else {
            waits_on_the_plane(&what, &body);
        }
    }
    for (pose, body) in poses(&pierced::<Interval>()) {
        let what = format!("the pierced ring {pose} at Interval");
        if pierced_holds("Interval", pose) {
            let v = verdict(&what, &body);
            assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
        } else {
            waits_on_the_plane(&what, &body);
        }
    }
}

/// **Where the pierced ring is embedded**: everywhere but turned about
/// the generic axis at `Interval` at 1e-12, which refuses `Departure` on
/// a cap's plane against the torus at an exit not traced
/// (`work/embedchart/the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric.md`).
fn pierced_holds(scalar: &str, pose: &str) -> bool {
    let fine = tol().eps() < 1e-9;
    !(fine && scalar == "Interval" && pose == "turned about a generic axis")
}

/// **The lens is embedded, in every pose at both scalars.** Its torus
/// corners are of two wall images, every one a wedge, both arcs on one
/// side of the vertex's `v` column: no graph over `v`, read over `u` as
/// one run (`injective`'s `Reading::Wedge`). Red if a wedge is typed
/// unread, as it was before that reading: the door then refused the lens
/// `Departure` on a plane cap against its torus.
#[test]
fn the_lens_holds_in_every_pose() {
    for (pose, body) in poses(&lens::<f64>()) {
        let what = format!("the lens {pose} at f64");
        let v = verdict(&what, &body);
        assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
    }
    for (pose, body) in poses(&lens::<Interval>()) {
        let what = format!("the lens {pose} at Interval");
        let v = verdict(&what, &body);
        assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
    }
}

/// The fat [`ring`] `(1, 0.6)` less its corner bar of half-width `0.3`
/// (the B5′ pose), or the bar less the ring where `bar_first`.
fn notched<T: Scalar + Real>(bar_first: bool) -> AtRestBody<T> {
    notched_by(0.3, bar_first)
}

/// [`notched`] by the corner bar of half-width `w`.
fn notched_by<T: Scalar + Real>(w: f64, bar_first: bool) -> AtRestBody<T> {
    let (big_r, r) = (1.0_f64, 0.6_f64);
    let rho = big_r - (r * r - w * w).sqrt();
    let z = (rho * rho - w * w).sqrt();
    let (t, bar) = (ring::<T>(big_r, r), boxed::<T>((-w, w), (-w, w), (-z, z)));
    built(if bar_first {
        topo::subtract(&bar, &t, tol())
    } else {
        topo::subtract(&t, &bar, tol())
    })
}

/// **The fat ring's wide corner bar differences are embedded in every
/// pose, at both scalars.** The bar less the ring: each of its plane
/// faces is the part of a bar face outside the solid torus, so it meets
/// the torus only on its own boundary; the pairs the torus's carrier
/// parts there meet at a vertex alone (a `Zero::Point` read).
/// The ring less the bar holds a torus run that turns about square at its
/// vertex (a spiric and the next edge, meeting square on the tube),
/// signed by the graph over a direction square to both faces' leaving
/// directions (`injective`'s `square_to_both`); the census's spelling of
/// this body is `germ_plane_torus_spiric`'s fat torus, B5′, `T ∖ P`. Each
/// bar plane's corner there is its extreme across the spiric
/// (`corner_extreme`), its other edge a line read within the vertex's
/// reading. Red if the graph square to both is not offered there, the
/// graph over the shared edge's tangent alone (the as-built and
/// non-dyadic poses refuse: that graph, offered beside it, does not
/// read them apart), if that line is placed by its
/// direction's exact zero (turned and mirrored refuse, the zero a
/// rounding), or if the graph's gradient norm is read per component
/// (turned and mirrored refuse). A hundred units out the line's
/// vertex end, read on its carrier, reaches past the vertex's reading
/// toward the strip, where only the vertex concession places it, and
/// the plane's corner is not read there; the torus's notch is
/// (`injective`'s `present_notch`), its second piece parted from the
/// plane presented against the vertex alone. Red too if the torus's
/// carrier stops parting the bar less the ring.
#[test]
fn the_fat_rings_wide_bar_differences_are_pinned_in_every_pose() {
    for bar_first in [false, true] {
        let which = if bar_first {
            "the bar less the ring"
        } else {
            "the ring less the bar"
        };
        for (pose, body) in poses(&notched::<f64>(bar_first)) {
            let what = format!("{which} {pose} at f64");
            let v = verdict(&what, &body);
            assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
        }
        for (pose, body) in poses(&notched::<Interval>(bar_first)) {
            let what = format!("{which} {pose} at Interval");
            let v = verdict(&what, &body);
            assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
        }
    }
}

/// **The tie bar's unions and its torus less the bar are embedded turned
/// about a generic axis**, as they are as built (`germ_plane_torus_frame`'s
/// `the_tie_bars_every_op_is_embedded`). As built the bar side's end
/// reads a few ulps past the curve's reading of their vertex. Turned,
/// both readings widen, the side's ends read within the
/// vertex's, and the side is placed by its face side (`injective`'s
/// `corner_extreme`), with no reading of the vertex beside its own. Red
/// if that placement reads the side's direction for an exact zero.
#[test]
fn the_tie_bar_turned_is_embedded() {
    use crate::germ_plane_torus_frame::{SIX, donut, run};
    let band = geom_core::Band::linear(tol()).unwrap();
    let tie = 3.2e-6;
    if band.zero() < tie && tie < band.escalate() {
        test_utils::vacuity::stood_down(
            "the turned tie bar's verdicts",
            "every op escalates the ranking at this ε, so no body is asked",
        );
        return;
    }
    let d = donut();
    let (x, w) = (0.0053, 0.277);
    let p = crate::common::operands::bar((x - w, x + w), (-w, w), (-2.0, 2.0));
    for &(label, op, swap) in &SIX {
        if !["T ∪ P", "P ∪ T", "T ∖ P"].contains(&label) {
            continue;
        }
        let (a, b) = if swap { (&p, &d) } else { (&d, &p) };
        let Ok(topo::BooleanResult::Body(r)) = run(op, a, b) else {
            panic!("{label}: the op builds");
        };
        let (pose, body) = poses(&r.body).swap_remove(1);
        let what = format!("the tie bar's {label} {pose}");
        let v = verdict(&what, &body);
        assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
    }
}

/// **The fat ring less its narrow corner bar is embedded in every pose,
/// at both scalars.** Its torus face is a notch at each of the bar's
/// corners: 35.8° of the tube is cut out between the end square's
/// spiric and the side's, so the side's arc leaves the end square's
/// continued onto its far side, about square to it along the run
/// (`injective`'s `present_notch`). The census's spelling of this body
/// is `germ_plane_torus_spiric`'s fat torus, B5, `T ∖ P`. Red if the
/// notch is read as one run (every graph's run along the side's arc
/// undecided), or if its second piece is not parted from the end
/// square by a plane through the corner.
#[test]
fn the_fat_rings_narrow_bar_notch_is_embedded_in_every_pose() {
    for (pose, body) in poses(&notched_by::<f64>(0.1, false)) {
        let what = format!("the ring less the narrow bar {pose} at f64");
        let v = verdict(&what, &body);
        assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
    }
    for (pose, body) in poses(&notched_by::<Interval>(0.1, false)) {
        let what = format!("the ring less the narrow bar {pose} at Interval");
        let v = verdict(&what, &body);
        assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
    }
}

/// **The fat one-face ring with its vertex on the inner equator holds
/// against its corner bars in every pose, at both scalars**: the
/// one-face ring `(1, 0.6)` whose vertex is at profile angle `π`, united
/// with its corner bar of half-width `0.1` and of `0.3` (either order)
/// and less it. The face closes on itself across the parallel through
/// its vertex, the inner equator, and a bar side's spiric crossing it is
/// split there: the plane and the torus share both of its arcs at that
/// vertex, at a straight angle. The torus reads its corner of two shared
/// wall images as one run (`injective`'s `walls_run`), and the torus's
/// carrier signs the plane's cap run on along its next arc, whose own
/// cap image it vanishes on too (`Curved::run_zero`). The census's
/// spelling of these bodies is `germ_plane_torus_spiric`'s fat one-face
/// torus with its vertex at `π`. Red if either reading is dropped: each
/// body then refuses `Departure`, a plane against the torus, at that
/// vertex.
#[test]
fn the_fat_one_face_ring_holds_its_corner_bars_at_its_vertex_in_every_pose() {
    fn each<T: Scalar + Real + geom_core::Certifies>(scalar: &str) {
        let (big_r, r) = (1.0_f64, 0.6_f64);
        for w in [0.1, 0.3] {
            let rho = big_r - (r * r - w * w).sqrt();
            let z = (rho * rho - w * w).sqrt();
            let t = one_face_ring::<T>(big_r, r, core::f64::consts::PI);
            let bar = boxed::<T>((-w, w), (-w, w), (-z, z));
            for (op, body) in [
                ("T ∪ P", built(topo::union(&t, &bar, tol()))),
                ("P ∪ T", built(topo::union(&bar, &t, tol()))),
                ("T ∖ P", built(topo::subtract(&t, &bar, tol()))),
            ] {
                for (pose, body) in poses(&body) {
                    let what = format!("w {w}, {op}, {pose} at {scalar}");
                    let v = verdict(&what, &body);
                    assert!(matches!(v, Embedding::Embedded), "{what}: {v:?}");
                }
            }
        }
    }
    each::<f64>("f64");
    each::<Interval>("Interval");
}

/// REVIEW A ORACLE (measurement only): the turned bodies, as built at
/// f64, tessellated; each patch classified torus or plane by its
/// vertices; every plane patch's triangle centroids on one side of the
/// torus (the signed distance `d_T`), and every torus patch's projected
/// to the torus and read against the bar box (`d_B`, the box's signed
/// distance). Prints the extremes.
#[test]
fn review_a_fat_one_face_ring_corner_oracle() {
    let (big_r, r) = (1.0_f64, 0.6_f64);
    let d_t = |p: Point3<f64>| {
        let rho = (p.x * p.x + p.z * p.z).sqrt();
        ((rho - big_r).powi(2) + p.y * p.y).sqrt() - r
    };
    for w in [0.1, 0.3] {
        let rho = big_r - (r * r - w * w).sqrt();
        let z = (rho * rho - w * w).sqrt();
        let d_b = |p: Point3<f64>| {
            let q = [p.x.abs() - w, p.y.abs() - w, p.z.abs() - z];
            let out = q.iter().map(|v| v.max(0.0).powi(2)).sum::<f64>().sqrt();
            out + q.iter().cloned().fold(f64::MIN, f64::max).min(0.0)
        };
        let t = one_face_ring::<f64>(big_r, r, core::f64::consts::PI);
        let bar = boxed::<f64>((-w, w), (-w, w), (-z, z));
        for (op, body) in [
            ("T ∪ P", built(topo::union(&t, &bar, tol()))),
            ("P ∪ T", built(topo::union(&bar, &t, tol()))),
            ("T ∖ P", built(topo::subtract(&t, &bar, tol()))),
        ] {
            let v = verdict(op, &body.clone().into_body());
            let m = mesh::tessellate(&body, 1e-3, tol()).expect("meshes");
            for patch in &m.patches {
                let pts: Vec<Point3<f64>> = patch
                    .triangles
                    .iter()
                    .flat_map(|t| t.iter().map(|&i| m.positions[i as usize]))
                    .collect();
                let flat = |f: &dyn Fn(Point3<f64>) -> f64, c: f64| {
                    pts.iter().all(|&p| (f(p).abs() - c).abs() < 1e-9)
                };
                let on_torus = !(flat(&|p| p.x, w) || flat(&|p| p.y, w) || flat(&|p| p.z, z));
                let (mut lo, mut hi) = (f64::MAX, f64::MIN);
                for tri in &patch.triangles {
                    let [a, b, c] = tri.map(|i| m.positions[i as usize]);
                    let cen = Point3::new(
                        (a.x + b.x + c.x) / 3.0,
                        (a.y + b.y + c.y) / 3.0,
                        (a.z + b.z + c.z) / 3.0,
                    );
                    let d = if on_torus {
                        // project onto the torus along its tube normal
                        let rho = (cen.x * cen.x + cen.z * cen.z).sqrt();
                        let (dr, dy) = (rho - big_r, cen.y);
                        let k = r / (dr * dr + dy * dy).sqrt();
                        let rho2 = big_r + dr * k;
                        let p = Point3::new(cen.x * rho2 / rho, dy * k, cen.z * rho2 / rho);
                        d_b(p)
                    } else {
                        d_t(cen)
                    };
                    lo = lo.min(d);
                    hi = hi.max(d);
                }
                eprintln!(
                    "REVIEWA w {w} {op} verdict {v:?} face {:?} {} tris {} {} [{lo:.3e}, {hi:.3e}] {}",
                    patch.face,
                    if on_torus { "torus d_B" } else { "plane d_T" },
                    patch.triangles.len(),
                    if on_torus { "" } else { "" },
                    if lo < -1e-3 && hi > 1e-3 { "CROSSES" } else { "one side" }
                );
            }
        }
    }
}
