//! **A face every point of which lies in a split's plane to the band goes
//! whole with its material, curved or not** (`[topo.split-face]`,
//! `crates/topo/README.md`).
//!
//! A curved face lies in a plane only as a strip so narrow that it bows
//! less than ε off its chord. The profile layer snaps so flat an arc
//! straight, so the strips here are cut off a wide wall by a first split;
//! the second split's plane holds the strip's two straight edges.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SectorReading, SplitError, SplitPart, split, split_reduce};
use topo::{AtRestBody, SplitReduceError};

/// `body`'s measured volume is `want`, to the rounding of coordinates of
/// `size` or less.
fn holds_volume(label: &str, body: &AtRestBody<f64>, want: f64, size: f64) {
    let tol = Tol::witness();
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    let slack = 16.0 * f64::EPSILON * size * size;
    assert!(
        slack <= 1e-3 * want && (m.volume - want).abs() <= m.volume_pad + slack,
        "{label}: volume {:e} for {want:e}, pad {:e}, slack {slack:e}",
        m.volume,
        m.volume_pad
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
