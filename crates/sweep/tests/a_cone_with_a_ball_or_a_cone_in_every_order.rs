//! **A cone against a ball, and against another cone, in general pose,
//! in every operation and order.** The cone `K` of base radius `1` at
//! `y = 0` and apex `(0, 2, 0)` (half-angle `atan ½`), its seam
//! meridians on `±z`, against:
//!
//! - the ball of radius `0.4` about `(0.9, 0.6, 0)`, its poles along
//!   `z` (at `(0.9, 0.6, ±0.4)`, off `K`, whose radius is `0.7` there),
//!   off the cone's axis, `0.18` outside its side's meridian line, clear
//!   of its base plane and of its apex: one null loop on the cone's side,
//!   the section value's general cone × sphere pose, marched;
//! - `K` turned a quarter about `z`, its apex moved to `(0.3, 0.8, 0)`
//!   inside `K` and its axis along `+x`: its side leaves `K`'s side in
//!   one loop about its own axis, both apexes clear of the other cone,
//!   the general cone × cone pose, marched.
//!
//! Each run's outcome is pinned at the default ε, `built` or the refusal
//! whole (its operand, face and kind), so the row goes red the day either
//! changes; the nightly reads the same pins at 1e-6 and 1e-12. Every run
//! of the two cones builds, the section loop a ring on `K`'s face that
//! the carried chords close, each body valid at tier 3. Every run of the
//! ball builds too: the ball's one wrap edge reads no point of the loop,
//! so it is interior to both faces, and the ball's face is cut in along a
//! meridian the loop crosses (`topo::boolean::ops::interior_cuts`, the
//! march's one loop), each body valid at tier 3, at tier 3′ and under the
//! certificate. Its intersection is held to the volume the two
//! cross-sections give, slice by slice (`sweep::test_support::lens`). Where an order's
//! three runs all build, the volumes close as the operations must:
//! `|A ∪ B| + |A ∩ B| = |A| + |B|` and `|A ∖ B| = |A| − |A ∩ B|`, within
//! the measured pads. A desync or a broken invariant is red whatever the
//! pin says.
//!
//! Four rows put the partner's surface through `K`'s apex. Where the
//! section is noded there, in general pose the apex corner reads the node,
//! the cone chart images the arc leaving it and coming back, and every run
//! builds, its intersection held to an oracle where one is written; with
//! the node's rays on `K`'s seams the seam refuses first, at its touch;
//! with `K` moved and the rod's axis off its own, the section's ruling
//! read escalates before any pierce. A ball centred on `K`'s axis through
//! its apex meets it in a circle and touches it at the apex, which the
//! pair's door lists on the value, and the circle's germs refuse typed
//! at the touch, which carries nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::differential::telling_apart;
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::AtRestBody;

use crate::revolve_common::{axis_y, validated};

/// The cone `K`, moved by `pose`.
fn cone(pose: Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let tri = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.0, 2.0),
    ]);
    let body = revolve(&validated(vec![tri]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    finished(
        "the cone",
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&(pose * spin), tol)).unwrap(),
        tol,
    )
}

fn ball(tol: Tol) -> AtRestBody<f64> {
    finished(
        "the ball",
        ball_poled_z(0.4, Vec3::new(0.9, 0.6, 0.0), tol),
        tol,
    )
}

/// `K` turned a quarter about `z` (its apex onto `(−2, 0, 0)`), then
/// moved so the apex stands at `(0.3, 0.8, 0)`.
fn crossing_cone(tol: Tol) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), FRAC_PI_2);
    let to = Affine3::translation(Vec3::new(2.3, 0.8, 0.0));
    cone(to * turn, tol)
}

/// Each run's outcome, ∪, ∩, ∖ with the cone first, then with the other
/// first.
const PINNED: [&str; 6] = ["built"; 6];

/// **The mean boundary displacement every body here is measured at**: a
/// micrometre, or ε where that is wider, the finest a row may ask. The
/// ball's part of the cone at an apex is `2.4e-5` to `9.2e-5` m³, and at
/// ε 1e-6 the pinned resolution's millimetre does not tell it from none.
const RESOLUTION: f64 = 1e-6;

/// A body's measured volume and pad, asked at [`RESOLUTION`].
fn volume(body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let asked = topo::test_support::resolution(RESOLUTION.max(tol.eps()));
    let m = topo::mass_properties(body, tol, asked)
        .unwrap_or_else(|e| panic!("the body does not measure: {e:?}"))
        .enclosure;
    (m.volume, m.volume_pad)
}

/// The bodies whose mesh refuses at the least ε, `Triangulation` on `K`'s
/// face (`work/tesslane/a-cone-face-cut-through-its-apex-refuses-its-triangulation-at-the-least-eps.md`).
const UNMESHED_AT_THE_LEAST: [&str; 3] = [
    "the second cone, the cone first: ∪",
    "the second cone, the other first: ∪",
    "the second cone, the other first: ∖",
];

/// A valid mesh of `body`, enclosing the volume it measures, or the refusal
/// that [`UNMESHED_AT_THE_LEAST`] states.
fn meshes(what: &str, body: &AtRestBody<f64>, tol: Tol) {
    let mesh = mesh::tessellate(body, 5e-3, tol);
    if test_utils::eps_row(tol.eps()) == "least" && UNMESHED_AT_THE_LEAST.contains(&what) {
        assert!(
            matches!(mesh, Err(mesh::TessellateError::Triangulation { .. })),
            "{what}: its mesh is stated as refused, and is not"
        );
        return;
    }
    let mesh = mesh.unwrap_or_else(|e| panic!("{what}: meshes: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let measured = topo::mass_properties(body, tol, topo::test_support::resolution(1e-3))
        .unwrap_or_else(|e| panic!("{what}: measures: {e:?}"))
        .enclosure;
    mesh::validate::check_volume(&mesh, measured.volume, measured.surface_area, 5e-3)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
}

/// **The pads summed in a closure tell the right bodies from wrong ones**:
/// a run that keeps or drops a wrong part is off by one of the pair's
/// three parts, `A ∩ B` of volume `common`, `A ∖ B` or `B ∖ A`
/// ([`telling_apart`]).
fn tells_the_parts_apart(what: &str, pads: f64, common: f64, (va, vb): (f64, f64)) {
    let widest = telling_apart(0.0, &[common, va - common, vb - common]);
    assert!(
        pads < widest,
        "{what}: pads of {pads:e} do not tell the pair's least part, {:e}, from none",
        2.0 * widest
    );
}

/// A run's outcome: its measured volume and pad (zero for an empty
/// result) and `built`, the body valid at tier 3 and meshed, or the refusal whole
/// (its operand, face and kind). A desync, a broken invariant or an
/// invalid body is a defect, and red.
fn outcome(
    label: &str,
    got: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    tol: Tol,
) -> (Option<(f64, f64)>, String) {
    match got {
        Ok(got) => (
            Some(got.body().map_or((0.0, 0.0), |b| {
                topo::validate_geometric(&b.body, tol)
                    .unwrap_or_else(|e| panic!("{label}: the built body is invalid: {e:?}"));
                meshes(label, &b.body, tol);
                volume(&b.body, tol)
            })),
            "built".to_owned(),
        ),
        Err(
            e @ (topo::BooleanError::JoinDesync { .. }
            | topo::BooleanError::ClassificationInvariant { .. }),
        ) => panic!("{label}: a defect: {e:?}"),
        Err(e) => {
            let shown = format!("{e:?}");
            println!("{label}: refused: {shown}");
            (None, shown)
        }
    }
}

/// Every op in both orders of `k` and `other`, each run's outcome against
/// `pinned` (∪, ∩, ∖ with the cone first, then with the other first), the
/// volumes closed where an order builds, `∩` a part of each, the pads
/// telling the parts apart ([`tells_the_parts_apart`]).
fn every_order(
    what: &str,
    (k, other): (&AtRestBody<f64>, &AtRestBody<f64>),
    v_other: f64,
    pinned: [&str; 6],
    tol: Tol,
) {
    let v_cone = 2.0 * PI / 3.0;
    let (vk, pk) = volume(k, tol);
    let (vo, po) = volume(other, tol);
    assert!(
        (vk - v_cone).abs() <= pk + 1e-9 && (vo - v_other).abs() <= po + 1e-9,
        "{what}: the operands measure as their closed forms: {vk} ± {pk}, {vo} ± {po}"
    );
    let mut got = Vec::new();
    for (name, a, b, va, pa) in [
        ("the cone first", k, other, vk, pk),
        ("the other first", other, k, vo, po),
    ] {
        let (u, ou) = outcome(&format!("{what}, {name}: ∪"), topo::union(a, b, tol), tol);
        let (i, oi) = outcome(
            &format!("{what}, {name}: ∩"),
            topo::intersect(a, b, tol),
            tol,
        );
        let (d, od) = outcome(
            &format!("{what}, {name}: ∖"),
            topo::subtract(a, b, tol),
            tol,
        );
        got.extend([ou, oi, od]);
        let (Some((vu, pu)), Some((vi, pi)), Some((vd, pd))) = (u, i, d) else {
            continue;
        };
        assert!(
            vi > 0.0 && vi < vk.min(vo),
            "{what}, {name}: the two cross, so ∩ is a part of each ({vi})"
        );
        tells_the_parts_apart(
            &format!("{what}, {name}"),
            (pu + pi + pk + po).max(pd + pa + pi),
            vi,
            (vk, vo),
        );
        assert!(
            (vu + vi - vk - vo).abs() <= pu + pi + pk + po + 1e-9,
            "{what}, {name}: |A ∪ B| + |A ∩ B| = {} misses |A| + |B| = {}",
            vu + vi,
            vk + vo
        );
        assert!(
            (vd - (va - vi)).abs() <= pd + pa + pi + 1e-9,
            "{what}, {name}: |A ∖ B| = {vd} misses |A| − |A ∩ B| = {}",
            va - vi
        );
    }
    assert_eq!(got, pinned, "{what}: each run's outcome");
}

/// **The cone and the ball off its axis build every op in either
/// order.** Each body passes tier 3, tier 3′ and the certificate, the
/// volumes close as the ops must, and the intersection, in either order,
/// the slice-by-slice integral of the ball's part within its pad and ten
/// times the integral's error estimate (`sweep::test_support::lens`). Main before the one
/// band built this pose on the ball's two lune seams; the one-band ball
/// cuts its face in instead
/// (`work/lathe/a-cone-and-a-one-band-ball-meet-in-a-loop-inside-both-faces-and-refuse-its-cut-in.md`).
#[test]
fn a_cone_and_a_ball_off_its_axis_build_in_every_order() {
    let tol = Tol::witness();
    let (k, ball) = (cone(Affine3::identity(), tol), ball(tol));
    every_order(
        "the ball",
        (&k, &ball),
        4.0 * PI * 0.4f64.powi(3) / 3.0,
        PINNED,
        tol,
    );
    // The ball's part of the cone, slice by slice across the cone's axis:
    // the ball's slice a disc about a centre `0.9` off the axis at height
    // `0.6`, the cone's the disc of radius `(2 − y)/2`, their overlap a lens
    // in closed form (`sweep::test_support::lens`), an oracle that reads
    // neither body.
    let (want, error) = sweep::test_support::lens::ball_in_revolved(
        0.4,
        (0.9, 0.6),
        (
            |y: f64| (0.0..=2.0).contains(&y).then_some((0.0, (2.0 - y) / 2.0)),
            &[],
        ),
        2000,
    );
    for (name, a, b) in [("the cone first", &k, &ball), ("the ball first", &ball, &k)] {
        for (op, r) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let r = r.unwrap_or_else(|e| panic!("{name}, {op}: builds: {e:?}"));
            let out = r.body().unwrap_or_else(|| panic!("{name}, {op}: a body"));
            assert_eq!(
                topo::validate_pseudomanifold(&out.body, out.contacts(), tol),
                Ok(()),
                "{name}, {op}: tier 3′"
            );
            assert!(
                topo::validate_geometric_certificate(&out.body, tol).is_ok(),
                "{name}, {op}: the certificate"
            );
            if op == "∩" {
                let (v, pad) = volume(&out.body, tol);
                println!(
                    "[oracle] {name}: |K ∩ ball| = {v} ± {pad:e}, slices {want} ± {error:e}, off {:e}",
                    v - want
                );
                assert!(
                    (v - want).abs() <= pad + 10.0 * error,
                    "{name}: |K ∩ ball| = {v} ± {pad:e}, the slices give {want}"
                );
            }
        }
    }
}

#[test]
fn two_cones_in_general_pose_build_in_every_order() {
    let tol = Tol::witness();
    every_order(
        "the crossing cone",
        (&cone(Affine3::identity(), tol), &crossing_cone(tol)),
        2.0 * PI / 3.0,
        PINNED,
        tol,
    );
}

/// **A ball whose sphere runs through the cone's apex with both seam
/// meridians tangent to it** (the ball of radius `0.4` about
/// `(0.4, 2, 0)`, its normal at the apex square to `K`'s axis and to
/// its seams on `±z`): the section is noded at the apex, its two
/// rulings in the sphere's tangent plane `x = 0` the cone's two seam
/// meridians. Each run refuses `CurvedPierceUnsupported` with the cone as
/// the piercing operand, never a desync or a misbuilt body; the face
/// and edge it names are arena keys, not asserted. Read in a run, the
/// edge is a seam of the cone, which leaves the apex along a node ray
/// tangent to the ball's face: the sweep reads that as a touch at its
/// span's end on a curved face and does not settle it. The general pose
/// builds
/// (`a_ball_through_the_cones_apex_builds_in_every_order`);
/// this pose waits on the seam's touch
/// (`work/sectcone/a-cone-seam-along-a-node-ray-on-a-curved-face-is-an-unsettled-touch.md`).
#[test]
fn a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let ball = finished(
        "the ball",
        ball_poled_z(0.4, Vec3::new(0.4, 2.0, 0.0), tol),
        tol,
    );
    // The refusal by its variant and the operand whose edge pierces, the
    // cone's: its face and edge keys are the arenas', not the geometry's.
    for (name, a, b, seam) in [
        ("the cone first", &k, &ball, topo::Operand::A),
        ("the ball first", &ball, &k, topo::Operand::B),
    ] {
        for (op, r) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let label = format!("{name}, {op}");
            match r {
                Err(topo::BooleanError::CurvedPierceUnsupported { operand, .. }) => assert_eq!(
                    operand, seam,
                    "{label}: the cone's seam pierces the ball's face"
                ),
                other => {
                    let (_, shown) = outcome(&label, other, tol);
                    panic!("{label}: {shown}, not the cone's pierce of the ball's face");
                }
            }
        }
    }
}

/// The ball of radius `0.4` whose sphere runs through `K`'s apex, moved
/// by `pose`, its centre along `n` from the apex (in `K`'s rest frame):
/// the sphere's outward normal there is `−n`.
fn ball_on_the_apex(pose: Affine3<f64>, n: Vec3<f64>, tol: Tol) -> AtRestBody<f64> {
    let apex = pose.transform_point(Point3::new(0.0, 2.0, 0.0));
    let centre = apex + pose.transform_vec(n).normalize() * 0.4;
    finished(
        "the ball",
        ball_poled_z(0.4, centre - Point3::origin(), tol),
        tol,
    )
}

/// The slice-by-slice volume of the rod of radius `r` along `z` about
/// `(cx, cy)` inside `K` at rest: at height `y` the cone's slice is the
/// disc of radius `(2 − y)/2` about the axis, and the rod's the strip
/// `|x − cx| ≤ √(r² − (y − cy)²)` across it (the rod runs past the disc
/// in `z`), so the slice is the disc between two chords, in closed form.
/// Integrated in `y = y₀ + s²` from the rod's lowest height in `K`
/// `y₀ = cy − r`, which takes the strip's square root out of the
/// integrand, by the midpoint rule at `2n` panels, with the difference
/// from the rule at `n` as its error estimate. An oracle that reads
/// neither body.
fn rod_in_the_cone(r: f64, (cx, cy): (f64, f64), n: u32) -> (f64, f64) {
    // The disc of radius `radius`'s area left of the chord at `x`.
    let left = |radius: f64, x: f64| {
        if x <= -radius {
            0.0
        } else if x >= radius {
            PI * radius * radius
        } else {
            radius * radius * (-x / radius).acos() + x * (radius * radius - x * x).sqrt()
        }
    };
    let y0 = cy - r;
    let top = (2.0 - y0).max(0.0).sqrt().min((2.0 * r).sqrt());
    let rule = |panels: u32| {
        let h = top / f64::from(panels);
        (0..panels)
            .map(|k| {
                let s = (f64::from(k) + 0.5) * h;
                let y = y0 + s * s;
                let w = (r * r - (y - cy).powi(2)).max(0.0).sqrt();
                let radius = ((2.0 - y) / 2.0).max(0.0);
                (left(radius, cx + w) - left(radius, cx - w)) * 2.0 * s * h
            })
            .sum::<f64>()
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

/// `K` turned about `(0.3, 0.2, 1)` by `2` and moved so that its side's
/// point at height `1` and azimuth `0.4` (at rest) stands on `K`'s
/// apex: a second cone whose side holds `K`'s apex, off every axis.
fn a_cone_whose_side_holds_the_apex(tol: Tol) -> AtRestBody<f64> {
    let turn =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, 0.2, 1.0).normalize(), 2.0);
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    // `cone` builds `pose · spin · K₀`, so the side point is spun first.
    let side = spin.transform_point(Point3::new(0.5 * 0.4_f64.cos(), 1.0, 0.5 * 0.4_f64.sin()));
    let to = Point3::new(0.0, 2.0, 0.0) - turn.transform_point(side);
    cone(Affine3::translation(to) * turn, tol)
}

/// One pose through the apex: its name, `K`, the partner, the partner's
/// closed-form volume, and the oracle's `|K ∩ partner|` with its error
/// estimate, where one is written.
type ApexPose = (
    String,
    AtRestBody<f64>,
    AtRestBody<f64>,
    f64,
    Option<(f64, f64)>,
);

/// **Every op and order of each pose through the apex builds**
/// ([`PINNED`]; `every_order`, its volumes closed), and the intersection,
/// in each order, is the oracle's within its pad and ten times the
/// oracle's error estimate.
fn through_the_apex_builds(poses: &[ApexPose], tol: Tol) {
    for (what, k, other, v_other, oracle) in poses {
        every_order(what, (k, other), *v_other, PINNED, tol);
        let Some((want, error)) = *oracle else {
            continue;
        };
        for (name, a, b) in [("the cone first", k, other), ("the other first", other, k)] {
            let r = topo::intersect(a, b, tol)
                .unwrap_or_else(|e| panic!("{what}, {name}: ∩ builds: {e:?}"));
            let out = r
                .body()
                .unwrap_or_else(|| panic!("{what}, {name}: ∩ is a body"));
            let (v, pad) = volume(&out.body, tol);
            println!(
                "[oracle] {what}, {name}: |∩| = {v} ± {pad:e}, the slices {want} ± {error:e}, \
                 off {:e}",
                v - want
            );
            assert!(
                (v - want).abs() <= pad + 10.0 * error,
                "{what}, {name}: |∩| = {v} ± {pad:e}, the slices give {want} ± {error:e}"
            );
        }
    }
}

/// The four balls on `K`'s apex moved by `pose` (named `where_`): the
/// ball of radius `0.4`, its normal there off the seams, within one face
/// (`(1, 0.3, 0.5)`) and across a seam meridian (`(0.3, 0.2, 1)`), each
/// with its centre along that direction from the apex and mirrored
/// through it. Their oracle is the ball's part of `K` at rest, slice by
/// slice (`sweep::test_support::lens`), which a rigid motion keeps.
fn balls_on_the_apex(where_: &str, pose: Affine3<f64>, tol: Tol) -> Vec<ApexPose> {
    let (one_face, across) = (Vec3::new(1.0, 0.3, 0.5), Vec3::new(0.3, 0.2, 1.0));
    // The ball's centre `0.4·n̂` from the apex, `e` off the axis at
    // height `h`.
    let oracle = |n: Vec3<f64>| {
        let c = n.normalize() * 0.4;
        sweep::test_support::lens::ball_in_revolved(
            0.4,
            (c.x.hypot(c.z), 2.0 + c.y),
            (
                |y: f64| (0.0..=2.0).contains(&y).then_some((0.0, (2.0 - y) / 2.0)),
                &[],
            ),
            4000,
        )
    };
    let mut poses = Vec::new();
    for (what, n) in [("within one face", one_face), ("across a seam", across)] {
        for (side, n) in [("", n), (", mirrored", -n)] {
            poses.push((
                format!("the ball {what}{side}, {where_}"),
                cone(pose, tol),
                ball_on_the_apex(pose, n, tol),
                4.0 * PI * 0.4f64.powi(3) / 3.0,
                Some(oracle(n)),
            ));
        }
    }
    poses
}

/// `K` turned `0.9` about `(1, 0.4, −0.7)` through its apex, then moved
/// by `(0.3, −0.2, 0.5)`: off every axis.
fn moved() -> Affine3<f64> {
    let apex = Point3::new(0.0, 2.0, 0.0);
    Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(apex, Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9)
}

/// **A ball whose sphere runs through the cone's apex builds in every op
/// and order**, `K` in place: the four balls of [`balls_on_the_apex`]. In
/// each the sphere's tangent plane at the apex cuts the cone in two
/// rulings, the section's node (C5), and the section arc's fitted carrier
/// leaves the apex along one ray and comes back along the other. Its
/// image on the cone's chart reads its azimuth at each apex end off the
/// end span's reduced radial (`geom_brep::ProjectedImage::apex`), so it
/// certifies, and every run builds, each body valid at tier 3, its
/// volumes closed and its intersection the oracle's
/// ([`through_the_apex_builds`]). Not every pose through the apex gets
/// here (the rows below).
#[test]
fn a_ball_through_the_cones_apex_builds_in_every_order() {
    let tol = Tol::witness();
    through_the_apex_builds(
        &balls_on_the_apex("in place", Affine3::identity(), tol),
        tol,
    );
}

/// **The same four balls build with `K` moved off every axis**
/// ([`moved`]), as
/// [`a_ball_through_the_cones_apex_builds_in_every_order`] reads them.
#[test]
fn a_ball_through_the_moved_cones_apex_builds_in_every_order() {
    let tol = Tol::witness();
    through_the_apex_builds(&balls_on_the_apex("moved", moved(), tol), tol);
}

/// **A rod or a second cone whose surface runs through the cone's apex
/// builds in every op and order**: the rod of radius `0.4` along `z`
/// whose wall runs through the apex, its axis `0.4` from the apex along
/// `(cos 0.2, sin 0.2, 0)`, its intersection held to the slice-by-slice
/// oracle ([`rod_in_the_cone`]); and a second cone whose side holds the
/// apex ([`a_cone_whose_side_holds_the_apex`]), its volumes closed. As
/// [`a_ball_through_the_cones_apex_builds_in_every_order`] reads them.
#[test]
fn a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
    let tol = Tol::witness();
    let (phi, rho) = (0.2_f64, 0.4);
    let rod_at = (rho * phi.cos(), 2.0 + rho * phi.sin());
    through_the_apex_builds(
        &[
            (
                "the rod".to_owned(),
                cone(Affine3::identity(), tol),
                finished(
                    "the rod",
                    crate::common::cavity::rod(Point2::new(rod_at.0, rod_at.1), rho, -1.5, 1.5),
                    tol,
                ),
                PI * rho * rho * 3.0,
                Some(rod_in_the_cone(rho, rod_at, 20_000)),
            ),
            (
                "the second cone".to_owned(),
                cone(Affine3::identity(), tol),
                a_cone_whose_side_holds_the_apex(tol),
                2.0 * PI / 3.0,
                None,
            ),
        ],
        tol,
    );
}

/// **A rod through the moved cone's apex escalates its section's ruling
/// read, in every op and order.** `K` moved as above (its apex at
/// `(0.3, 1.8, 0.5)`), and the rod of radius `0.4` along `z` whose wall
/// runs through that apex, its axis `0.4` from it along
/// `(cos −0.5, sin −0.5, 0)`: the wall's tangent plane there cuts `K` in
/// two rulings, a node, as in the rod above. Every run stops before any
/// pierce, on the section: whether the ruling's branch straddles the
/// cut is read in band (`geom_brep::RulingRead::BranchStraddle`), so the apex's node
/// is never reached. A desync, a broken invariant or a misbuilt body is
/// red; so is a run that gets past that read, which this row then no
/// longer describes.
#[test]
fn a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order() {
    let tol = Tol::witness();
    let apex = Point3::new(0.0, 2.0, 0.0);
    let moved = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(apex, Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let at = moved.transform_point(apex);
    let (phi, rho) = (-0.5_f64, 0.4);
    let k = cone(moved, tol);
    let rod = finished(
        "the rod",
        crate::common::cavity::rod(
            Point2::new(at.x + rho * phi.cos(), at.y + rho * phi.sin()),
            rho,
            at.z - 1.5,
            at.z + 1.5,
        ),
        tol,
    );
    for (name, a, b) in [("the cone first", &k, &rod), ("the rod first", &rod, &k)] {
        for (op, r) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let label = format!("{name}, {op}");
            let straddles = r
                .as_ref()
                .err()
                .and_then(topo::BooleanError::escalated)
                .is_some_and(|(_, diag)| {
                    diag.predicate == geom_brep::RulingRead::BranchStraddle.erased()
                });
            if !straddles {
                let (_, shown) = outcome(&label, r, tol);
                panic!("{label}: {shown}, not the ruling's straddle read in band");
            }
        }
    }
}

/// **A ball centred on the cone's axis, its sphere through the apex,
/// refuses typed in every op and order**; so does a second cone whose
/// side holds the apex, `K` moved up one of its own rulings. The ball of
/// radius `0.4` about `(0, 1.6, 0)`, with `K` in place and moved as
/// above: the sphere meets `K` in a circle about the axis and touches it
/// at the apex, which the section value reads elsewhere and the pair's
/// door lists on the value (`geom_brep::ClosedDoor::on_the_value`): the
/// circle, and the apex a touch with no carrier, so the section carries
/// nothing and the circle's germs refuse `GermSectionUnbuilt` naming the
/// touch (`work/sectcone/a-coaxial-ball-through-a-cones-apex-carries-neither-its-circle-nor-its-touch.md`).
/// Before the door listed it, the table held nothing for the pair and the
/// apex's pierce refused `CurvedBooleanUnsupported` on the sphere
/// (`topo::boolean::node::apex_node`). The second cone, `K` moved `0.5`
/// up its ruling at azimuth `0.7`, has `K`'s aperture on a parallel axis,
/// a pair the value leaves unclassified; it shares that ruling with `K`,
/// and every run refuses that ruling's pierce, `CurvedPierceUnsupported`,
/// before the apex. A desync, a broken invariant or a misbuilt body is red.
#[test]
fn a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order() {
    let tol = Tol::witness();
    let apex = Point3::new(0.0, 2.0, 0.0);
    let moved = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(apex, Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let ruling = Vec3::new(0.7_f64.cos(), -2.0, 0.7_f64.sin()).normalize();
    for (where_, pose) in [("in place", Affine3::identity()), ("moved", moved)] {
        let k = cone(pose, tol);
        let centre = pose.transform_point(Point3::new(0.0, 1.6, 0.0));
        let ball = finished(
            "the ball",
            ball_poled_z(0.4, centre - Point3::origin(), tol),
            tol,
        );
        let up = Affine3::translation(pose.transform_vec(ruling * -0.5));
        let parallel = cone(up * pose, tol);
        for (what, other, sphere) in [
            ("the ball", &ball, true),
            ("the parallel cone", &parallel, false),
        ] {
            for (name, a, b) in [
                ("the cone first", &k, other),
                ("the other first", other, &k),
            ] {
                for (op, r) in [
                    ("∪", topo::union(a, b, tol)),
                    ("∩", topo::intersect(a, b, tol)),
                    ("∖", topo::subtract(a, b, tol)),
                ] {
                    let label = format!("{what} {where_}, {name}, {op}");
                    match r {
                        Err(topo::BooleanError::GermSectionUnbuilt {
                            why:
                                topo::SectionUnbuilt::Carry(geom_brep::CarryRefusal::Unminted(
                                    geom_brep::NoCarrier::ApexTouch,
                                )),
                            ..
                        }) if sphere => {}
                        Err(topo::BooleanError::CurvedPierceUnsupported { .. }) if !sphere => {}
                        other => {
                            let (_, shown) = outcome(&label, other, tol);
                            panic!("{label}: {shown}, not the typed refusal");
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod lane_mut {
    #[test]
    fn mut__none__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__none__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__none__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__none__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__none__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__none__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__none__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order() {
        geom_brep::set_lane_mutant("");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__none__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__cone_ruled_operation__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__cone_sphere_ball__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__cover_as_ball__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__apex_regardless__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__no_window_sweep__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__march_no_window__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__march_no_window__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("march-no-window");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__march_no_window__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__march_no_window__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__march_no_window__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__march_no_window__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__march_no_window__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__march_no_window__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__coverage_no_window__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__node_keeps_window__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__window_both_ends__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__stance_by_nearest__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__near_halved__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__near_halved__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("near-halved");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__near_halved__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__near_halved__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__near_halved__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__near_halved__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__near_halved__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("near-halved");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__near_halved__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("near-halved");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__hi_dropped__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__a_cone_and_a_ball_off_its_axis_build_in_every_order() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_cone_and_a_ball_off_its_axis_build_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__two_cones_in_general_pose_build_in_every_order() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_ball_through_the_cones_apex_refuses_typed_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__a_ball_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__a_ball_through_the_moved_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order()
     {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order();
    }
    #[test]
    fn mut__lo_dropped__a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order()
     {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order();
    }
}
