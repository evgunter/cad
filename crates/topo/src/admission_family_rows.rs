//! **The admission floor's families at the sites that read two lines
//! and a ray's reach**: how a ray passes a line edge
//! ([`crate::census::RayPass::of`]) and how far two skew walls' axes
//! stand apart ([`crate::census::point::Skew`]), against exact
//! arithmetic, and the ray's reach. The reach's row calls
//! [`crate::solid_contain::reach_reading`], the formula `reach_margin`
//! decides on, at `f64` and at `Interval`, for a ray from a corner of
//! the session box to a sphere through it, and holds each length it
//! reads (the incidence, the rise, the passage's clearance and the
//! lengths its rounding is read at) within the admission floor of both
//! ends of the enclosure (the geom-core README, "Float rounding"). The
//! harness is shared ([`test_utils::admission`]), and its draws pass
//! the session-box door's own predicate
//! ([`geom_brep::session_box::admits_stored`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::test_support::RawEnds;
use geom_core::tolerance::{
    ADMISSION_FLOOR, SESSION_BOX_DIAGONAL, rounding_reach, stored_extent_bound,
};
use geom_core::{Decide, Interval, Point3, Real, UNIT_ROUNDOFF, Vec3};
use test_utils::admission::{
    Draw, Floor, Held, Reading, V, at_corners, family, in_the_box, up_to_the_box,
};

use crate::solid_contain::reach_reading;

/// The run's band, at which the session-box door is asked.
fn band() -> geom_core::Band {
    geom_core::Band::linear(geom_core::Tol::witness()).unwrap()
}

/// The box the session-box door reads at the run's tolerance, and the
/// floor read at it ([`Floor`]).
pub(crate) fn floor() -> Floor {
    let b = band();
    let reach = rounding_reach(b.zero(), b.k());
    Floor {
        extent: stored_extent_bound(b.zero(), b.k()),
        diagonal: reach,
        roundoff: UNIT_ROUNDOFF,
        floor: ADMISSION_FLOOR * (reach / SESSION_BOX_DIAGONAL),
    }
}

/// The session-box door's own predicate, at the run's band: the draws'
/// stored points pass it ([`test_utils::admission::Admits`]).
pub(crate) fn admits(p: [f64; 3], radii: f64) -> bool {
    geom_brep::session_box::admits_stored(geom_core::Point3::new(p[0], p[1], p[2]), radii, band())
}

pub(crate) fn point<T: Real>(v: V) -> Point3<T> {
    Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

pub(crate) fn vector<T: Real>(v: V) -> Vec3<T> {
    Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

/// **A ray's reach against a sphere** (`reach_margin`; a root it reads
/// is a curved analytic carrier's, a plane's crossing is read by the
/// face alone): the sphere of radius `l1` about the stored centre `p`;
/// the root its point `c = p + l1·b`; the ray from `q = c − l0·a` along
/// `a`, its root at advance `l0` and the met span `[0, l0/2]` read
/// at advance zero. The chart normal is the carrier's own
/// ([`geom_brep::implicit_gradient`]) at the root.
fn sphere_reach<T: Decide>(d: &Draw) -> Vec<T> {
    let [l0, l1, _] = d.lengths;
    let (a, b) = (
        Vec3::new(d.a[0], d.a[1], d.a[2]),
        Vec3::new(d.b[0], d.b[1], d.b[2]),
    );
    let centre = point::<f64>(d.p);
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(centre, b, b.orthonormal_basis().0),
        radius: geom::Radius::fixture(l1, geom_core::Tol::witness()),
    };
    let surface: Surface<T> = sphere.fixture_at(geom_core::lift::Stated(T::from_f64));
    let q = centre + b * l1 - a * l0;
    let (q, dir) = (point::<T>([q.x, q.y, q.z]), vector::<T>(d.a));
    let root = T::from_f64(l0);
    let n = geom_brep::implicit_gradient(&surface, q + dir * root);
    let r = reach_reading(
        &surface,
        (q, dir),
        n,
        (root, T::zero(), (T::zero(), root * T::from_f64(0.5))),
    );
    vec![r.incidence, r.rise, r.clearance, r.terms]
}

fn reads(d: &Draw) -> Vec<Reading> {
    sphere_reach::<f64>(d)
        .into_iter()
        .zip(sphere_reach::<Interval>(d))
        .map(|(value, e)| Reading {
            value,
            lo: e.lo(),
            hi: e.hi(),
        })
        .collect()
}

/// **The ray's reach family holds the floor at the diagonal**, read by
/// its site's own formula on carriers the session-box door admits, at
/// the corners of its box and anywhere in it; it prints its worst reading
/// in `u·D`.
#[test]
fn the_ray_reach_family_holds_its_reading_within_the_floor_at_the_diagonal() {
    let f = floor();
    let lengths = |rng: &mut test_utils::fuzz::Rng| {
        // The passage within the sphere's diameter of it: a margin read
        // where the ray meets the carrier, not a residual far off it.
        let radius = rng.log_uniform(1e-3, 1e3);
        [radius * rng.range(0.01, 1.0), radius, 0.0]
    };
    // The lengths the margin's arithmetic reads, and the clearance, are
    // held. The incidence and the rise are printed: they divide by the
    // carrier's least radius of curvature (`residual / radius`), outside
    // the rule's form, and the margin keeps its charge
    // (`reach_margin`, `bare-rounding: re-pose`).
    // The centre keeps the sphere's radius, and the ray's start, up to the
    // advance further out, is a point of the box too.
    let radii = |[advance, radius, _]: [f64; 3]| [radius + advance, 0.0];
    let held = |d: &Draw| reads(d).into_iter().skip(2).collect::<Vec<_>>();
    let printed = |d: &Draw| reads(d).into_iter().take(2).collect::<Vec<_>>();
    family(
        &f,
        "ray_reach clearance, terms",
        Held::ToTheBudget,
        lengths,
        |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
        held,
    );
    family(
        &f,
        "ray_reach incidence, rise",
        Held::Printed,
        lengths,
        |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
        printed,
    );
    family(
        &f,
        "ray_reach clearance, terms in the box",
        Held::ToTheBudget,
        up_to_the_box(lengths),
        |rng, l| in_the_box(&f, &admits, rng, l, radii(l)),
        held,
    );
}

/// **How a ray passes an edge** ([`crate::census::RayPass::of`]): the ray
/// from `p` along `a`, and `l0` of the line from `q` along `b`, against the
/// stored lines' own in exact arithmetic
/// ([`geom_core::test_support::exact_pass`]). Its lengths are read, and not
/// its place along the ray, which is a quotient by the lines' sine.
fn ray_pass(d: &Draw) -> Vec<Reading> {
    let unit = |v: V| geom_core::UnitVec3::along(vector::<f64>(v));
    let (dir, to) = (unit(d.a), unit(d.b));
    let ray = geom::Ray::new(point::<f64>(d.p), dir);
    let line = geom::Line {
        origin: point::<f64>(d.q),
        dir: to,
    };
    let length = d.lengths[0];
    let read = crate::census::RayPass::of((&ray, floor().diagonal), (line, (0.0, length)));
    let [dir, to] = [dir, to].map(|u| [u.get().x, u.get().y, u.get().z]);
    let exact = |t| geom_core::test_support::exact_pass((d.p, dir), (d.q, to), t);
    let ([gap, ahead, start], [.., end]) = (exact(0.0), exact(length));
    let gap = if gap.1 < 0.0 { (-gap.1, -gap.0) } else { gap };
    [
        (read.gap, gap),
        (read.ahead, ahead),
        (read.inside[0], start),
        (read.inside[1], (-end.1, -end.0)),
    ]
    .map(|(value, (lo, hi))| Reading { value, lo, hi })
    .to_vec()
}

/// **How far two skew walls' axes stand apart**
/// ([`crate::census::point::Skew::gap`], of walls of no radius): the lines
/// through `p` along `a` and `q` along `b`, against the stored lines' own in
/// exact arithmetic.
fn skew_axes(d: &Draw) -> Vec<Reading> {
    let axis = |at: V, along: V| {
        let along = geom_core::UnitVec3::along(vector::<f64>(along));
        (point::<f64>(at), along, 0.0)
    };
    let (one, two) = (axis(d.p, d.a), axis(d.q, d.b));
    let value = crate::census::point::Skew::of(one, two).gap();
    let [a, b] = [one.1, two.1].map(|u| [u.get().x, u.get().y, u.get().z]);
    let [(lo, hi), ..] = geom_core::test_support::exact_pass((d.p, a), (d.q, b), 0.0);
    let (lo, hi) = if hi < 0.0 { (-hi, -lo) } else { (lo, hi) };
    vec![Reading { value, lo, hi }]
}

/// **How two lines pass is read within the floor at any angle**, by the ray's
/// edge pass and by two skew walls' touch, each by the site's own formula, at
/// the corners of the box the session-box door admits and anywhere in it:
/// with the directions drawn apart, and with one leaned off the other by a
/// sine down to the band's over the box. Red where the lines' normal is the
/// plain cross product's.
#[test]
fn two_lines_pass_is_read_within_the_floor_at_any_angle() {
    let f = floor();
    let least = band().escalate() / f.diagonal;
    let leaned = |d: &Draw| {
        let sine = least.powf(d.cs.0.abs());
        let (a, off) = (vector::<f64>(d.a), vector::<f64>(d.b));
        let b = (a * d.cs.1.signum() + a.cross(off).normalize() * sine).normalize();
        Draw {
            b: [b.x, b.y, b.z],
            ..*d
        }
    };
    let lengths = |rng: &mut test_utils::fuzz::Rng| [rng.log_uniform(1e-3, 2e2), 0.0, 0.0];
    let radii = |[length, _, _]: [f64; 3]| [0.0, length];
    type Site = fn(&Draw) -> Vec<Reading>;
    let sites: [(&str, Site); 2] = [("ray_pass", ray_pass), ("skew_axes", skew_axes)];
    for ((site, at), near) in sites.into_iter().flat_map(|s| [(s, false), (s, true)]) {
        let label = &format!("{site}{}", if near { " near parallel" } else { "" });
        let read = |d: &Draw| if near { at(&leaned(d)) } else { at(d) };
        family(
            &f,
            label,
            Held::ToTheBudget,
            lengths,
            |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
            read,
        );
        family(
            &f,
            &format!("{label} in the box"),
            Held::ToTheBudget,
            up_to_the_box(lengths),
            |rng, l| in_the_box(&f, &admits, rng, l, radii(l)),
            read,
        );
    }
}

/// **The ray's reach reads its exact pose** at both scalars: a sphere of
/// radius 2 at the origin, a ray from (3, 4, 0) along `−y` met over the
/// span `[0, 1]`, a root stated at advance 4, (3, 0, 0), 3 past it. The
/// passage's clearance is `(25 − 4)/4` and the lengths read sum to
/// `0 + 3 + 5 + 3 + 2`. The family measures the two lanes' distance, which
/// a change made to the formula in both leaves alone. *Breaks if* the
/// site's formula moves (review 2's `clearance · (1 + 1e-6)`).
#[test]
fn the_ray_reach_reads_its_exact_pose() {
    fn lane<T: Decide>(ends: fn(T) -> (f64, f64)) {
        let at = |x: f64| T::from_f64(x);
        let sphere: Surface<f64> = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        let sphere: Surface<T> = sphere.fixture_at(geom_core::lift::Stated(T::from_f64));
        let r = reach_reading(
            &sphere,
            (point([3.0, 4.0, 0.0]), vector([0.0, -1.0, 0.0])),
            vector([1.0, 0.0, 0.0]),
            (at(4.0), at(0.0), (at(0.0), at(1.0))),
        );
        for (what, got, want) in [("clearance", r.clearance, 5.25), ("terms", r.terms, 13.0)] {
            let (lo, hi) = ends(got);
            assert!(
                (lo, hi) == (want, want),
                "{what}: reads [{lo:e}, {hi:e}], the closed form {want}"
            );
        }
    }
    lane::<f64>(|x| (x, x));
    lane::<Interval>(|x| (x.lo(), x.hi()));
}
