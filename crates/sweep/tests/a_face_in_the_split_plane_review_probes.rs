//! **A face proved in a split's plane goes with its material, on bodies
//! and poses beside the unit's own rows** (`[topo.split-face]`,
//! `crates/topo/README.md`; the unit's rows are
//! `a_face_in_the_split_plane_goes_with_its_material_whatever_its_kind.rs`):
//!
//! - the strip of a wall in a general pose, and under a plane turned
//!   within the band of it;
//! - a strip beside a flat, both in the plane at one vertex;
//! - a cone's face at its apex with its material outside it (a pit), and
//!   on a cone standing on its apex;
//! - a plane face with circles for edges, cut within the band of it about
//!   an oblique line, at `f64` and at `Interval`.
//!
//! The strip has no `Interval` row: the first cut that makes it refuses
//! there, in the join's ordering of two crossings a strip's width apart
//! (`split_join_order_u`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SplitPart, SplitResult, split};
use topo::{AtRestBody, Isometry};

fn tol() -> Tol {
    Tol::witness()
}

fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let m = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("the body measures: {e:?}"))
        .enclosure;
    (m.volume, m.volume_pad)
}

fn plane(at: Point3<f64>, n: Vec3<f64>) -> topo::SplitPlane<f64> {
    topo::test_support::split_plane(at, n, tol())
}

fn below(body: &AtRestBody<f64>, by: &topo::SplitPlane<f64>) -> AtRestBody<f64> {
    match split(body, by, tol()).expect("the first cut").below {
        SplitPart::Body(b) => b,
        SplitPart::Empty => panic!("the first cut leaves nothing below"),
    }
}

/// The two parts' volumes, above then below, which sum to `body`'s: no
/// material is lost or doubled. A cut within the band of a face leaves
/// that face where it is and mints its section in the plane, so the sum
/// holds to `ε` over the cut's area (4π at most here) beside the pads.
fn parts(label: &str, body: &AtRestBody<f64>, got: &SplitResult<f64>) -> [f64; 2] {
    let (whole, pad) = volume(body);
    let [(a, pa), (b, pb)] = [&got.above, &got.below].map(|part| match part {
        SplitPart::Body(b) => volume(b),
        SplitPart::Empty => (0.0, 0.0),
    });
    assert!(
        (a + b - whole).abs() <= pad + pa + pb + 16.0 * tol().eps(),
        "{label}: above {a:e} + below {b:e} is not the body's {whole:e}"
    );
    [a, b]
}

/// `got` leaves `body` whole on one side and nothing on the other.
fn stays_whole(label: &str, body: &AtRestBody<f64>, got: &SplitResult<f64>) {
    let (whole, _) = volume(body);
    let [a, b] = parts(label, body, got);
    assert!(
        a.min(b) == 0.0 && (a.max(b) - whole).abs() <= 1e-9,
        "{label}: the body stays whole: {a:e} over {b:e} of {whole:e}"
    );
}

/// What stands on the bar's flat beside its wall ([`bar`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beside {
    /// A block one high.
    Block,
    /// Nothing: the flat is bare.
    Flat,
    /// No flat: the bar starts at the wall.
    Nothing,
}

fn strip_width(bow: f64) -> f64 {
    2.0 * (bow * (2.0 - bow)).sqrt()
}

/// The unit's bar (`…whatever_its_kind.rs`, `Strip`), stated again since
/// its fixture is that file's own: its top at `y = 1` runs from `x = 1`
/// into a wall of radius 1 bowing `bow` off its chord over the first `w`,
/// bulging or hollow. Cut down to that strip at `x = 1 + w` where `cut`.
/// `None` where the profile does not validate.
fn bar(bow: f64, bulges: bool, beside: Beside, cut: bool) -> Option<AtRestBody<f64>> {
    let w = strip_width(bow);
    let up = if bulges { 1.0 } else { -1.0 };
    let far = 0.4;
    let cy = 1.0 - up * (1.0 - bow);
    let rise = (1.0 - (far - 0.5 * w).powi(2)).sqrt();
    let turn = (far - 0.5 * w).atan2(rise) + (0.5 * w).atan2(1.0 - bow);
    let from = if beside == Beside::Nothing { 1.0 } else { 0.0 };
    let mut pts = vec![
        ((from, -1.0), 0.0),
        ((1.0 + far, -1.0), 0.0),
        ((1.0 + far, cy + up * rise), up * (0.25 * turn).tan()),
        ((1.0, 1.0), 0.0),
    ];
    match beside {
        Beside::Block => pts.extend([((1.0, 2.0), 0.0), ((0.0, 2.0), 0.0)]),
        Beside::Flat => pts.push(((0.0, 1.0), 0.0)),
        Beside::Nothing => {}
    }
    let outline = bulge_loop(
        pts.into_iter()
            .map(|((x, y), b)| (Point2::new(x, y), b))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol())
        .ok()?;
    let along = sweep::Extrusion::Distance {
        depth: 1.0,
        side: sweep::ExtrudeSide::Along,
    };
    let bar = sweep::extrude(&profile, along, tol()).unwrap().body;
    let bar = sweep::test_support::finished("the bar", bar, tol());
    Some(if cut {
        below(&bar, &plane(Point3::new(1.0 + w, 0.0, 0.0), Vec3::unit_x()))
    } else {
        bar
    })
}

fn strip(bulges: bool, beside: Beside) -> AtRestBody<f64> {
    bar(0.2 * tol().eps(), bulges, beside, true).expect("the bar's profile validates")
}

/// **A strip in the plane goes with its material in a general pose**: the
/// body and the plane turned about an oblique axis and shifted part as in
/// the axis pose, the strip under its block and the hollow one alone.
#[test]
fn a_strip_in_the_plane_goes_with_its_material_in_a_general_pose() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let axis = UnitVec3::new(Vec3::new(1.0, -2.0, 0.5), "the probe's turn", band).unwrap();
    let motion = RigidMotion::rotation(axis, 0.7)
        .unwrap()
        .translated(Vec3::new(3.0, -1.25, 0.5))
        .unwrap();
    let map = motion.to_affine();
    for (bulges, beside) in [(true, Beside::Block), (false, Beside::Nothing)] {
        let body = strip(bulges, beside);
        let moved = body.moved_by(&Isometry::Proper(motion), tol()).unwrap();
        for s in [1.0, -1.0] {
            let label = format!("bulges {bulges}, {beside:?}, normal {s}·y");
            let (at, n) = (Point3::new(0.0, 1.0, 0.0), Vec3::unit_y() * s);
            let here = split(&body, &plane(at, n), tol())
                .unwrap_or_else(|e| panic!("{label}, axis pose: {e:?}"));
            let there = split(
                &moved,
                &plane(map.transform_point(at), map.transform_vec(n)),
                tol(),
            )
            .unwrap_or_else(|e| panic!("{label}, moved: {e:?}"));
            let [a0, b0] = parts(&label, &body, &here);
            let [a1, b1] = parts(&label, &moved, &there);
            assert!(
                (a0 - a1).abs() <= 1e-9 && (b0 - b1).abs() <= 1e-9,
                "{label}: axis pose {a0:e} over {b0:e}, moved {a1:e} over {b1:e}"
            );
            let block = if beside == Beside::Block { 1.0 } else { 0.0 };
            assert!(
                (a0.min(b0) - block).abs() <= 1e-9,
                "{label}: the block alone over the strip: {a0:e} over {b0:e}"
            );
        }
    }
}

/// **A plane turned within the band of the strip still takes it whole.**
/// The plane through the strip's near ruling is turned about that ruling
/// (`z`) and about the strip's chord (`x`), each leaving every point of
/// the strip within `0.7ε`. Under the block the plane takes the wedge the
/// turn sweeps off the bar over `x ∈ [0, 1]`, to `ε` over that square.
#[test]
fn a_plane_turned_within_the_band_of_a_strip_takes_it_whole() {
    let eps = tol().eps();
    let w = strip_width(0.2 * eps);
    for (bulges, beside) in [(true, Beside::Block), (false, Beside::Nothing)] {
        let body = strip(bulges, beside);
        let (whole, _) = volume(&body);
        for (about_z, about_x) in [
            (0.4 * eps / w, 0.0),
            (-0.4 * eps / w, 0.0),
            (0.25 * eps / w, -0.25 * eps),
        ] {
            for s in [1.0, -1.0] {
                let label = format!(
                    "bulges {bulges}, {beside:?}, turned {about_z:e} about z, {about_x:e} about \
                     x, normal {s}"
                );
                let n = Vec3::new(-about_z, 1.0, -about_x) * s;
                let got = split(&body, &plane(Point3::new(1.0, 1.0, 0.0), n), tol())
                    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
                let [a, b] = parts(&label, &body, &got);
                let (over, under) = if s > 0.0 { (a, b) } else { (b, a) };
                let block = if beside == Beside::Block {
                    1.0 + 0.5 * about_z - 0.5 * about_x
                } else {
                    0.0
                };
                assert!(
                    (over - block).abs() <= 2.0 * eps
                        && (under - (whole - block)).abs() <= 2.0 * eps,
                    "{label}: over {over:e}, under {under:e}, of {whole:e}"
                );
            }
        }
    }
}

/// **A strip beside a flat, both in the plane, stay with the bar**: the
/// bar's flat top over `x ∈ [0, 1]` runs on into the strip along a ruling,
/// at a turn of about `w/2`. Two faces in the plane at one vertex, a plane
/// and a wall; the bar is whole on the side its material is.
#[test]
fn a_strip_beside_a_flat_both_in_the_plane_stay_with_the_bar() {
    let eps = tol().eps();
    for bulges in [true, false] {
        let body = strip(bulges, Beside::Flat);
        for (about_z, about_x) in [(0.0, 0.0), (-0.3 * eps, 0.2 * eps)] {
            for s in [1.0, -1.0] {
                let label = format!("bulges {bulges}, turned {about_z:e}, {about_x:e}, normal {s}");
                let n = Vec3::new(-about_z, 1.0, -about_x) * s;
                let got = split(&body, &plane(Point3::new(1.0, 1.0, 0.0), n), tol())
                    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
                stays_whole(&label, &body, &got);
                assert_eq!(
                    matches!(got.above, SplitPart::Empty),
                    s > 0.0,
                    "{label}: the bar is under `y = 1`"
                );
            }
        }
    }
}

fn about_y(what: &str, pts: &[(f64, f64)]) -> AtRestBody<f64> {
    sweep::test_support::finished(
        what,
        sweep::test_support::revolved_about_y(
            sweep::test_support::corners(pts),
            sweep::Revolution::Full,
            tol(),
        ),
        tol(),
    )
}

/// The turn over which a cone's rim of radius 1, slant 45°, bows `bow`
/// off the plane through its two rulings.
fn sliver_turn(bow: f64) -> f64 {
    2.0 * (1.0 - bow * std::f64::consts::SQRT_2).acos()
}

/// The part of `body`, a solid about `y`, between azimuths 0 and `t` on
/// the `z < 0` side.
fn wedge(body: &AtRestBody<f64>, t: f64) -> AtRestBody<f64> {
    let o = Point3::origin();
    let half = below(body, &plane(o, Vec3::unit_z()));
    below(&half, &plane(o, Vec3::new(-t.sin(), 0.0, -t.cos())))
}

/// **A cone's face in the plane goes with its material at its apex,
/// whichever side of the cone the material is on and whichever way the
/// cone opens**: a sliver of a conical pit (material outside the cone,
/// apex at `(0, 1, 0)`, mouth of radius 1 at `y = 2`), and of a solid cone
/// standing on its apex at the origin. The plane through the sliver's two
/// rulings, and that plane turned about one ruling within the band, leave
/// the sliver whole.
#[test]
fn a_cones_face_in_the_plane_goes_with_its_material_inside_or_outside_it() {
    let eps = tol().eps();
    let t = sliver_turn(0.2 * eps);
    let pit = about_y(
        "the pitted disc",
        &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (1.0, 2.0), (0.0, 1.0)],
    );
    let upturned = about_y("the upturned cone", &[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    for (name, body, apex) in [
        ("the pit", pit, Point3::new(0.0, 1.0, 0.0)),
        ("the upturned cone", upturned, Point3::origin()),
    ] {
        let sliver = wedge(&body, t);
        let rim = apex.y + 1.0;
        let (a, b) = (
            Point3::new(1.0, rim, 0.0) - apex,
            Point3::new(t.cos(), rim, -t.sin()) - apex,
        );
        let n = a.cross(b).normalize();
        let across = n.cross(a).normalize();
        for turn in [0.0, 0.3 * eps / t, -0.3 * eps / t] {
            for s in [1.0, -1.0] {
                let label = format!("{name}, turned {turn:e}, normal {s}");
                let got = split(&sliver, &plane(apex, (n + across * turn) * s), tol())
                    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
                stays_whole(&label, &sliver, &got);
            }
        }
    }
}

/// A solid about `y` with a plane face at `y = 1` that has circles for
/// edges and reaches 2 from the axis: its name, its profile, and the
/// volume over that face.
type Turned = (&'static str, Vec<(f64, f64)>, f64);

fn turned() -> Vec<Turned> {
    use std::f64::consts::PI;
    let boss = [(1.0, 1.0), (1.0, 2.0), (0.0, 2.0)];
    let plate = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0)];
    vec![
        ("a boss on a plate", [plate, boss].concat(), PI),
        (
            "a cone on a plate",
            [&plate[..], &[(1.0, 1.0), (0.0, 2.0)]].concat(),
            PI / 3.0,
        ),
        (
            "a countersunk plate",
            [&plate[..], &[(1.0, 1.0), (0.5, 0.5), (0.0, 0.5)]].concat(),
            0.0,
        ),
        (
            "a bored plate under a collar",
            vec![
                (0.5, 0.0),
                (2.0, 0.0),
                (2.0, 1.0),
                (1.0, 1.0),
                (1.0, 2.0),
                (0.5, 2.0),
            ],
            PI * 0.75,
        ),
    ]
}

/// **A cut within the band of a plane face with circles for edges parts
/// the body at that face.** The plane hinged at the face's rim and turned
/// about an oblique line so that the far rim stands `0.9ε` off: the part
/// over the face is the closed form's, to `ε` over the face.
///
/// Red at the merge base (4a25ea7c71), where each refuses `SliverSector`
/// on `conic_bend`: a rim's bend read at a vertex, ahead of the face's
/// claim.
#[test]
fn a_cut_within_the_band_of_a_plane_face_with_circles_parts_it_there() {
    let eps = tol().eps();
    for (name, profile, over) in turned() {
        let body = about_y(name, &profile);
        let (whole, _) = volume(&body);
        for s in [1.0, -1.0] {
            let tilt = s * 0.9 * eps / 4.0;
            let label = format!("{name}, turned {tilt:e}");
            let cut = plane(
                Point3::new(-1.2, 1.0, -1.6),
                Vec3::new(tilt * 0.6, 1.0, tilt * 0.8),
            );
            let got = split(&body, &cut, tol()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let [a, b] = parts(&label, &body, &got);
            let slack = 8.0 * std::f64::consts::PI * eps;
            assert!(
                (a - over).abs() <= slack && (b - (whole - over)).abs() <= slack,
                "{label}: above {a:e} for {over:e}, below {b:e} of {whole:e}"
            );
        }
    }
}

/// Each side's face count, `None` where it is empty.
fn shape<T>(got: &SplitResult<T>) -> [Option<usize>; 2]
where
    T: geom_core::Decide + topo::AtRestPolicy,
    T::Finished: topo::FinishedBody<Scalar = T>,
{
    [&got.above, &got.below].map(|part| part.body().map(|b| b.faces().count()))
}

/// The plate under its boss ([`turned`]) at scalar `T`, cut `k·ε` off
/// level about an oblique line for each `k`.
fn boss_parts_at<T>(scalar: &str) -> Vec<[Option<usize>; 2]>
where
    T: geom_core::Decide + topo::AtRestPolicy,
    T::Finished: topo::FinishedBody<Scalar = T>,
{
    let f = T::from_f64;
    let eps = tol().eps();
    let boss = sweep::test_support::finished(
        "the boss on a plate",
        sweep::test_support::revolved_about_y_at(
            turned()[0]
                .1
                .iter()
                .map(|&(x, y)| (Point2::new(f(x), f(y)), f(0.0)))
                .collect(),
            sweep::Revolution::Full,
            tol(),
        ),
        tol(),
    );
    [0.0, 0.9, -0.9]
        .into_iter()
        .map(|k| {
            let tilt = k * eps / 4.0;
            let cut = topo::test_support::split_plane(
                Point3::new(f(-1.2), f(1.0), f(-1.6)),
                Vec3::new(f(tilt * 0.6), f(1.0), f(tilt * 0.8)),
                tol(),
            );
            let got = split(&boss, &cut, tol())
                .unwrap_or_else(|e| panic!("the boss at {scalar}, turned {tilt:e}: {e:?}"));
            shape(&got)
        })
        .collect()
}

/// **The plate parts from its boss the same at `Interval`.**
#[test]
fn a_plate_cut_under_its_boss_parts_the_same_at_interval() {
    let at_f64 = boss_parts_at::<f64>("f64");
    assert!(
        at_f64.iter().all(|s| *s == [Some(3), Some(3)]),
        "a boss over a plate: {at_f64:?}"
    );
    assert_eq!(
        boss_parts_at::<geom_core::Interval>("Interval"),
        at_f64,
        "Interval against f64"
    );
}

/// A split's outcome as one line: the two volumes, or the refusal's
/// leading variants and the predicate it escalated on.
fn outcome(body: &AtRestBody<f64>, by: &topo::SplitPlane<f64>, label: &str) -> String {
    match split(body, by, tol()) {
        Ok(got) => {
            let [a, b] = parts(label, body, &got);
            format!("above {a:.6e} below {b:.6e}")
        }
        Err(e) => {
            let shown = format!("{e:?}");
            let head: Vec<_> = shown
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|w| w.chars().next().is_some_and(char::is_uppercase))
                .take(3)
                .collect();
            let predicate = shown
                .split("predicate: Some(\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or("-");
            format!("refused {} on {predicate}", head.join("/"))
        }
    }
}

/// **The outcomes of cuts at and near a plane face with curved edges**,
/// printed one a line for a comparison between two trees: the turned
/// bodies above and a frustum, the plane hinged at the face's rim and
/// turned to stand `k·ε` off at the far rim, about three lines, both ways.
/// A cut that lands loses no material ([`parts`]).
#[test]
#[ignore = "a differential, read between two trees: cargo test -p sweep --test all outcomes_of_cuts -- --ignored --nocapture"]
fn outcomes_of_cuts_at_a_plane_face_with_curved_edges() {
    let eps = tol().eps();
    let mut bodies = turned();
    bodies.push((
        "a frustum",
        vec![(0.0, 0.0), (2.5, 0.0), (2.0, 1.0), (0.0, 1.0)],
        0.0,
    ));
    for (name, profile, _) in bodies {
        let body = about_y(name, &profile);
        for k in [0.0, 0.3, 0.9, 0.99, 1.5, 3.0, 20.0] {
            for (dx, dz) in [(1.0, 0.0), (0.0, 1.0), (0.6, 0.8)] {
                for s in [1.0, -1.0] {
                    let tilt = s * k * eps / 4.0;
                    let label = format!("{name} k={k} about ({dx},{dz}) sign {s}");
                    let cut = plane(
                        Point3::new(-2.0 * dx, 1.0, -2.0 * dz),
                        Vec3::new(tilt * dx, 1.0, tilt * dz),
                    );
                    let got = outcome(&body, &cut, &label);
                    println!("OUT {label}: {got}");
                }
            }
        }
    }
}

/// **The outcomes of cuts along a flat that runs on into a wide wall**
/// nearly tangent to it, printed for a comparison between two trees: the
/// bar not cut down to its strip, so its flat is in the plane `y = 1` and
/// its wall, bowing `bow` over its first stretch, is not. The second act
/// of `[topo.split-face]` is what reads these.
#[test]
#[ignore = "a differential, read between two trees: cargo test -p sweep --test all outcomes_of_cuts -- --ignored --nocapture"]
fn outcomes_of_cuts_along_a_flat_that_runs_on_into_a_wall() {
    let eps = tol().eps();
    for bulges in [true, false] {
        for bow in [0.2, 3.0, 1e3, 1e6] {
            let Some(body) = bar(bow * eps, bulges, Beside::Flat, false) else {
                println!("OUT wall bulges {bulges} bow {bow:e}ε: no such profile");
                continue;
            };
            for tilt in [0.0, 0.3, -0.3] {
                for s in [1.0, -1.0] {
                    let label =
                        format!("wall bulges {bulges} bow {bow:e}ε turned {tilt}ε normal {s}");
                    let n = Vec3::new(-tilt * eps, 1.0, 0.0) * s;
                    let got = outcome(&body, &plane(Point3::new(1.0, 1.0, 0.0), n), &label);
                    println!("OUT {label}: {got}");
                }
            }
        }
    }
}
