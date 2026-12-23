//! **A face every point of which lies in a split's plane to the band goes
//! whole with its material, curved or not** (`[topo.split-face]`,
//! `crates/topo/README.md`).
//!
//! A curved face lies in a plane only as a strip so narrow that it bows
//! less than ε off its chord. The profile layer snaps so flat an arc
//! straight, so the strips here are cut off a wide wall by a first split;
//! the second split's plane holds the strip's two straight edges.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SectorReading, SplitError, SplitPart, SplitResult, split, split_reduce};
use topo::{AtRestBody, Isometry, SplitFinishError, SplitReduceError};

/// `body`'s measured volume, and its pad.
fn measured(body: &AtRestBody<f64>) -> (f64, f64) {
    let m = topo::mass_properties(
        body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap_or_else(|e| panic!("the body measures: {e:?}"))
    .enclosure;
    (m.volume, m.volume_pad)
}

/// `body`'s measured volume is `want`, to the rounding of coordinates of
/// `size` or less.
fn holds_volume(label: &str, body: &AtRestBody<f64>, want: f64, size: f64) {
    let (got, pad) = measured(body);
    let slack = 16.0 * f64::EPSILON * size * size;
    assert!(
        slack <= 1e-3 * want && (got - want).abs() <= pad + slack,
        "{label}: volume {got:e} for {want:e}, pad {pad:e}, slack {slack:e}"
    );
}

fn plane(at: Point3<f64>, n: Vec3<f64>) -> topo::SplitPlane<f64> {
    topo::test_support::split_plane(at, n, Tol::witness())
}

fn below(body: &AtRestBody<f64>, by: &topo::SplitPlane<f64>) -> AtRestBody<f64> {
    match split(body, by, Tol::witness())
        .expect("the first cut")
        .below
    {
        SplitPart::Body(b) => b,
        SplitPart::Empty => panic!("the first cut leaves nothing below"),
    }
}

/// How many cylinder walls `body` holds.
fn walls(body: &AtRestBody<f64>) -> usize {
    body.faces()
        .filter(|&(f, _)| {
            topo::query::face_surface_kind(body, f) == Some(geom::SurfaceKind::Cylinder)
        })
        .count()
}

/// A bar one deep whose top at `y = 1` ends in a strip `w` wide, over
/// `x ∈ [1, 1 + w]`, of a wall of radius `r`: bulging up off its chord
/// (`bulges`) or hollow, and with a block one high on the bar's flat top
/// beside it (`boss`) or alone. `w` with the bar's height is returned.
struct Strip {
    r: f64,
    bow: f64,
    bulges: bool,
    boss: bool,
}

impl Strip {
    fn width(&self) -> f64 {
        2.0 * (self.bow * (2.0 * self.r - self.bow)).sqrt()
    }

    fn body(&self) -> AtRestBody<f64> {
        let (r, w) = (self.r, self.width());
        let up = if self.bulges { 1.0 } else { -1.0 };
        // The wall runs on from the strip to `far` along the bar.
        let far = 0.4 * r;
        let cy = 1.0 - up * (r - self.bow);
        let rise = (r * r - (far - 0.5 * w).powi(2)).sqrt();
        let turn = (far - 0.5 * w).atan2(rise) + (0.5 * w).atan2(r - self.bow);
        let mut pts = vec![
            ((if self.boss { 0.0 } else { 1.0 }, -r), 0.0),
            ((1.0 + far, -r), 0.0),
            ((1.0 + far, cy + up * rise), up * (0.25 * turn).tan()),
            ((1.0, 1.0), 0.0),
        ];
        if self.boss {
            pts.extend([((1.0, 2.0), 0.0), ((0.0, 2.0), 0.0)]);
        }
        let outline = bulge_loop(
            pts.into_iter()
                .map(|((x, y), b)| (Point2::new(x, y), b))
                .collect(),
        );
        let tol = Tol::witness();
        let profile = Profile::new(SketchPlane::xy(), vec![outline])
            .validate(tol)
            .unwrap();
        let along = sweep::Extrusion::Distance {
            depth: 1.0,
            side: sweep::ExtrudeSide::Along,
        };
        let bar = sweep::extrude(&profile, along, tol).unwrap().body;
        let bar = sweep::test_support::finished("the bar", bar, tol);
        below(&bar, &plane(Point3::new(1.0 + w, 0.0, 0.0), Vec3::unit_x()))
    }

    /// The volume under the strip's plane: the bar's rectangle, with the
    /// strip's circular segment on it or out of it.
    fn volume(&self) -> f64 {
        let (r, w) = (self.r, self.width());
        let half = (0.5 * w / r).asin();
        // `2·half − sin(2·half)`, by its series: the difference cancels.
        let t = 2.0 * half;
        let segment = 0.5 * r * r * t.powi(3) / 6.0 * (1.0 - t * t / 20.0);
        let from = if self.boss { 0.0 } else { 1.0 };
        let side = if self.bulges { 1.0 } else { -1.0 };
        (1.0 + w - from) * (1.0 + r) + side * segment
    }
}

/// The rows of a strip of a wall of radius `r` in the plane. A strip
/// bowing `0.2ε` off its chord, bulging and hollow, with a block beside it
/// and without, under either normal: the split lands, the strip whole on
/// the bar beneath it, and each piece holds its closed form. Without the
/// block nothing stands over the plane, and the reduction adds no vertex.
///
/// Red where a vertex on the strip is read by its arc's bend, which the
/// band cannot tell from flat (`conic_bend`), ahead of the face's claim,
/// and where its arcs take a vertex at the crest they touch the plane at.
fn a_strip_goes_with_its_material(r: f64) {
    let eps = Tol::witness().eps();
    for (bulges, boss) in [(true, true), (true, false), (false, true), (false, false)] {
        let strip = Strip {
            r,
            bow: 0.2 * eps,
            bulges,
            boss,
        };
        let body = strip.body();
        for s in [1.0, -1.0] {
            let label = format!("radius {r}, bulges {bulges}, block {boss}, normal {s}·y");
            let cut = plane(Point3::new(0.0, 1.0, 0.0), Vec3::unit_y() * s);
            let got =
                split(&body, &cut, Tol::witness()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let (over, under) = if s > 0.0 {
                (got.above, got.below)
            } else {
                (got.below, got.above)
            };
            let SplitPart::Body(under) = under else {
                panic!("{label}: nothing under the plane")
            };
            assert_eq!(walls(&under), 1, "{label}: the strip is the bar's");
            holds_volume(&label, &under, strip.volume(), 1.0 + r);
            match (over, boss) {
                (SplitPart::Body(over), true) => {
                    assert_eq!(walls(&over), 0, "{label}: the block has no wall");
                    holds_volume(&label, &over, 1.0, 1.0 + r);
                }
                (SplitPart::Empty, false) => {
                    let reduced = split_reduce(&body, &cut, Tol::witness()).unwrap();
                    assert_eq!(
                        reduced.body.vertices().count(),
                        body.vertices().count(),
                        "{label}: no arc is divided"
                    );
                }
                (over, _) => panic!("{label}: over the plane: {over:?}"),
            }
        }
    }
}

/// **A strip of a rod's wall in the plane goes with its material.**
#[test]
fn a_strip_of_a_wall_in_the_plane_goes_with_its_material() {
    a_strip_goes_with_its_material(1.0);
}

/// **So does a strip of a wide wall**: a radius of 1000, or as near it as
/// the bar's own edges certify at ε.
#[test]
fn a_strip_of_a_wide_wall_in_the_plane_goes_with_its_material() {
    a_strip_goes_with_its_material((1e12 * Tol::witness().eps()).clamp(10.0, 1000.0));
}

/// The predicate and margin the split of `body` by `cut` refuses on.
fn refused(label: &str, body: &AtRestBody<f64>, cut: &topo::SplitPlane<f64>) -> &'static str {
    let diag = match split(body, cut, Tol::witness()) {
        Err(SplitError::Reduce(SplitReduceError::SliverSector {
            reading: SectorReading::Escalated(diag),
            ..
        })) => diag,
        Err(SplitError::Reduce(SplitReduceError::CrossingEscalated { fault, .. })) => fault
            .diag()
            .unwrap_or_else(|| panic!("{label}: no reading: {fault:?}")),
        other => panic!("{label}: {other:?}"),
    };
    diag.predicate.unwrap()
}

/// **A strip not proved in the plane is read as before**, and refuses in
/// band:
///
/// - **bowing `3ε`**: its crest is in the band, and its arcs graze the
///   plane there;
/// - **bowing `0.2ε`, the plane turned `100ε` a unit about the chord of
///   one of its arcs**: that arc lies in the plane to the band and the
///   strip, one long, does not, so the arc's bend is read.
///
/// Red on the second where an arc's flatness stands for its face's claim.
#[test]
fn a_strip_not_proved_in_the_plane_is_read_as_before() {
    let eps = Tol::witness().eps();
    let strip = |bow: f64| Strip {
        r: 1.0,
        bow: bow * eps,
        bulges: true,
        boss: false,
    };
    let at = Point3::new(1.0, 1.0, 0.0);
    for (label, bow, tilt, want) in [
        ("bowing 3ε", 3.0, 0.0, "curve_face_pose_belly_graze"),
        ("turned 100ε", 0.2, 100.0 * eps, "conic_bend"),
        ("turned −100ε", 0.2, -100.0 * eps, "conic_bend"),
    ] {
        let cut = plane(at, Vec3::new(0.0, 1.0, tilt));
        assert_eq!(refused(label, &strip(bow).body(), &cut), want, "{label}");
    }
}

/// **A cone's face in the plane goes with its material at its apex too.**
/// A sliver of a cone of radius 1 and height 1 between two planes through
/// its axis, its wall bowing `0.2ε` off the plane through its two rulings:
/// that plane holds the apex and leaves the sliver whole, under either
/// normal.
#[test]
fn a_cones_face_in_the_plane_goes_with_its_material_at_its_apex() {
    let tol = Tol::witness();
    let cone = sweep::test_support::finished(
        "the cone",
        sweep::test_support::revolved_about_y(
            sweep::test_support::corners(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]),
            sweep::Revolution::Full,
            tol,
        ),
        tol,
    );
    // The rim's sagitta over a turn `t` leans off the plane by the slant.
    let t = 2.0 * (1.0 - 0.2 * tol.eps() * std::f64::consts::SQRT_2).acos();
    let o = Point3::origin();
    let half = below(&cone, &plane(o, Vec3::unit_z()));
    // `below` keeps `z < 0`: the second plane keeps azimuths within `t`
    // of `+x` there.
    let sliver = below(&half, &plane(o, Vec3::new(-t.sin(), 0.0, -t.cos())));
    let apex = Point3::new(0.0, 1.0, 0.0);
    let (a, b) = (
        Point3::new(1.0, 0.0, 0.0) - apex,
        Point3::new(t.cos(), 0.0, -t.sin()) - apex,
    );
    for s in [1.0, -1.0] {
        // `a × b` points into the cone or out of it: the sliver lies on
        // one side, and the other is empty.
        let got = split(&sliver, &plane(apex, a.cross(b) * s), tol)
            .unwrap_or_else(|e| panic!("normal {s}: {e:?}"));
        let whole = match (got.above, got.below) {
            (SplitPart::Body(b), SplitPart::Empty) | (SplitPart::Empty, SplitPart::Body(b)) => b,
            other => panic!("normal {s}: the sliver stays whole: {other:?}"),
        };
        holds_volume(&format!("normal {s}"), &whole, t / 6.0, 1.0);
    }
}

/// The strip of a wall of radius 1 bowing `0.2ε`.
fn thin_strip(bulges: bool, boss: bool) -> Strip {
    Strip {
        r: 1.0,
        bow: 0.2 * Tol::witness().eps(),
        bulges,
        boss,
    }
}

/// The two parts' volumes, above then below, which sum to `body`'s: no
/// material is lost or doubled. A cut within the band of a face leaves
/// that face where it is and mints its section in the plane, so the sum
/// holds to `ε` over the cut's area (4π at most here) beside the pads.
fn parts(label: &str, body: &AtRestBody<f64>, got: &SplitResult<f64>) -> [f64; 2] {
    let (whole, pad) = measured(body);
    let [(a, pa), (b, pb)] = [&got.above, &got.below].map(|part| match part {
        SplitPart::Body(b) => measured(b),
        SplitPart::Empty => (0.0, 0.0),
    });
    assert!(
        (a + b - whole).abs() <= pad + pa + pb + 16.0 * Tol::witness().eps(),
        "{label}: above {a:e} + below {b:e} is not the body's {whole:e}"
    );
    [a, b]
}

/// `got` leaves `body` whole on one side and nothing on the other.
fn stays_whole(label: &str, body: &AtRestBody<f64>, got: &SplitResult<f64>) {
    let (whole, _) = measured(body);
    let [a, b] = parts(label, body, got);
    assert!(
        a.min(b) == 0.0 && (a.max(b) - whole).abs() <= 1e-9,
        "{label}: the body stays whole: {a:e} over {b:e} of {whole:e}"
    );
}

/// **A strip in the plane goes with its material in a general pose**: the
/// body and the plane turned about an oblique axis and shifted part as in
/// the axis pose, the strip under its block and the hollow one alone.
#[test]
fn a_strip_in_the_plane_goes_with_its_material_in_a_general_pose() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let axis = UnitVec3::new(Vec3::new(1.0, -2.0, 0.5), "the body's turn", band).unwrap();
    let motion = RigidMotion::rotation(axis, 0.7)
        .unwrap()
        .translated(Vec3::new(3.0, -1.25, 0.5))
        .unwrap();
    let map = motion.to_affine();
    for (bulges, boss) in [(true, true), (false, false)] {
        let body = thin_strip(bulges, boss).body();
        let moved = body
            .moved_by(&Isometry::Proper(motion), Tol::witness())
            .unwrap();
        for s in [1.0, -1.0] {
            let label = format!("bulges {bulges}, block {boss}, normal {s}·y");
            let (at, n) = (Point3::new(0.0, 1.0, 0.0), Vec3::unit_y() * s);
            let here = split(&body, &plane(at, n), Tol::witness())
                .unwrap_or_else(|e| panic!("{label}, axis pose: {e:?}"));
            let there = split(
                &moved,
                &plane(map.transform_point(at), map.transform_vec(n)),
                Tol::witness(),
            )
            .unwrap_or_else(|e| panic!("{label}, moved: {e:?}"));
            let [a0, b0] = parts(&label, &body, &here);
            let [a1, b1] = parts(&label, &moved, &there);
            assert!(
                (a0 - a1).abs() <= 1e-9 && (b0 - b1).abs() <= 1e-9,
                "{label}: axis pose {a0:e} over {b0:e}, moved {a1:e} over {b1:e}"
            );
            let block = if boss { 1.0 } else { 0.0 };
            assert!(
                (a0.min(b0) - block).abs() <= 1e-9,
                "{label}: the block alone over the strip: {a0:e} over {b0:e}"
            );
        }
    }
}

/// **A plane turned within the band of the strip still takes it whole,
/// and refuses only where the edge it leaves beside the strip is neither
/// smooth nor a corner.**
///
/// - A strip bowing `0.2ε`, the plane through its near ruling turned about
///   that ruling (`z`) and about the strip's chord (`x`), each leaving
///   every point of the strip within `0.7ε`.
/// - A strip bowing `0.05ε`, the plane through the middle of its chord
///   turned `±0.9ε` over the strip's width: each arc's own reading is in
///   band (`curve_face_pose_belly_graze`), and the strip's claim answers it.
///
/// Under the block the plane takes the wedge the turn sweeps off the bar
/// over `x ∈ [0, 1]`, to `ε` over that square. There the cut's face meets
/// the bulging strip along its near ruling: the strip's tangent there
/// leaves its chord by `4·bow` over its width, so the two part by
/// `4·bow − z` over it. At `0.95ε` the edge is smooth and the split
/// builds; at `1.1ε` and `1.2ε` it is in band, and the split refuses it.
#[test]
fn a_plane_turned_within_the_band_of_a_strip_takes_it_whole() {
    let eps = Tol::witness().eps();
    for (bulges, boss) in [(true, true), (false, false)] {
        for (bow, pivot, turns) in [
            (
                0.2,
                0.0,
                &[(0.4, 0.0), (-0.4, 0.0), (-0.15, 0.0), (0.25, -0.25)][..],
            ),
            (0.05, 0.5, &[(0.9, 0.0), (-0.9, 0.0), (-0.75, 0.0)][..]),
        ] {
            let strip = Strip {
                r: 1.0,
                bow: bow * eps,
                bulges,
                boss,
            };
            let (body, w) = (strip.body(), strip.width());
            let (whole, _) = measured(&body);
            for &(z, x) in turns {
                let (about_z, about_x) = (z * eps / w, x * eps);
                for s in [1.0, -1.0] {
                    let label = format!(
                        "bow {bow}ε, bulges {bulges}, block {boss}, turned {about_z:e} about z, \
                         {about_x:e} about x, normal {s}"
                    );
                    let at = Point3::new(1.0 + pivot * w, 1.0, 0.0);
                    let n = Vec3::new(-about_z, 1.0, -about_x) * s;
                    let got = split(&body, &plane(at, n), Tol::witness());
                    if boss && 4.0 * bow - z > 1.0 {
                        assert!(
                            matches!(
                                &got,
                                Err(SplitError::Finish(SplitFinishError::WedgeEscalated {
                                    escalation,
                                    ..
                                })) if escalation.diag().predicate == Some("dihedral_wedge")
                            ),
                            "{label}: {got:?}"
                        );
                        continue;
                    }
                    let got = got.unwrap_or_else(|e| panic!("{label}: {e:?}"));
                    let [a, b] = parts(&label, &body, &got);
                    let (over, under) = if s > 0.0 { (a, b) } else { (b, a) };
                    let block = if boss {
                        1.0 + (0.5 + pivot * w) * about_z - 0.5 * about_x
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
}

fn about_y(what: &str, pts: &[(f64, f64)]) -> AtRestBody<f64> {
    sweep::test_support::finished(
        what,
        sweep::test_support::revolved_about_y(
            sweep::test_support::corners(pts),
            sweep::Revolution::Full,
            Tol::witness(),
        ),
        Tol::witness(),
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
    let eps = Tol::witness().eps();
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
                let got = split(
                    &sliver,
                    &plane(apex, (n + across * turn) * s),
                    Tol::witness(),
                )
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
/// Red where a rim's bend is read at a vertex (`conic_bend`) ahead of the
/// face's claim.
#[test]
fn a_cut_within_the_band_of_a_plane_face_with_circles_parts_it_there() {
    let eps = Tol::witness().eps();
    for (name, profile, over) in turned() {
        let body = about_y(name, &profile);
        let (whole, _) = measured(&body);
        for s in [1.0, -1.0] {
            let tilt = s * 0.9 * eps / 4.0;
            let label = format!("{name}, turned {tilt:e}");
            let cut = plane(
                Point3::new(-1.2, 1.0, -1.6),
                Vec3::new(tilt * 0.6, 1.0, tilt * 0.8),
            );
            let got =
                split(&body, &cut, Tol::witness()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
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
    let eps = Tol::witness().eps();
    let boss = sweep::test_support::finished(
        "the boss on a plate",
        sweep::test_support::revolved_about_y_at(
            turned()[0]
                .1
                .iter()
                .map(|&(x, y)| (Point2::new(f(x), f(y)), f(0.0)))
                .collect(),
            sweep::Revolution::Full,
            Tol::witness(),
        ),
        Tol::witness(),
    );
    [0.0, 0.9, -0.9]
        .into_iter()
        .map(|k| {
            let tilt = k * eps / 4.0;
            let cut = topo::test_support::split_plane(
                Point3::new(f(-1.2), f(1.0), f(-1.6)),
                Vec3::new(f(tilt * 0.6), f(1.0), f(tilt * 0.8)),
                Tol::witness(),
            );
            let got = split(&boss, &cut, Tol::witness())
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
