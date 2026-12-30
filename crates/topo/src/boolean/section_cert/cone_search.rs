//! **The cone rows against a traced section** (a counterexample
//! search, shape 1): random cone poses at scales from 1 m to 1 km
//! against every partner the cone arms classify, each pose built at a
//! signed offset from one classification margin's zero, the offset
//! log-uniform from `1e-12` of the scale up to half of it. The oracle
//! for an offset the trace can resolve traces the zero set of the partner's residual on the double
//! cone's chart — azimuth `u` periodic, signed slant `t` over a window
//! holding every bounded component — counts its components by cell
//! adjacency, and classes each: touching the window's edge, unbounded;
//! else essential iff it crosses the seam `u = 0` an odd number of
//! times. `classify` must agree with 0 mismatches:
//!
//! - where it counts the components (plane, sphere, parallel-axis
//!   cylinder), part for part in count and class; where it lists
//!   parallels nominally (the coaxial rows), every traced component is
//!   essential and the count is the geometry's;
//! - `single` only on one traced component;
//! - every witness on both carriers, and on a traced component of its
//!   part's class — distinct components for distinct parts;
//! - against a parallel-axis cylinder, every component traced on the
//!   cylinder's chart essential there too.
//!
//! Below the trace's resolution (`0.03` of the scale) the class is not
//! traced: an offset inside the band's Zero (a quarter of it) must
//! refuse R-tan (the plane's aperture answers its Zero class, the
//! parabola's); one between must answer — R-tan only within a few
//! escalation widths, among them a cone that reads as its axis across
//! a region the offset's size — with every witness on both carriers. The class
//! at small offsets is the closed form's, in the near-axis search
//! below: a ball centred a hair off a tilted axis, at scales to 1 km,
//! against the extreme generators' distances.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

// Gated to the code it tests, as every fuzzer is: the classifier, the
// residuals the witnesses are checked against, and the band and
// geometry types a decision reads.
test_utils::gated_to![
    "crates/topo/src/boolean/section_cert.rs",
    "crates/geom-brep/src/curve_face/circle_roots.rs",
    "crates/geom-brep/src/half_angle.rs",
    "crates/geom-core/src/bisect.rs",
    "crates/geom-brep/src/implicit.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
    "crates/geom-core/src/real.rs",
    "crates/geom-core/src/linalg/",
    "crates/geom/src/surfaces/cone_slope.rs",
    "crates/geom-core/src/exact.rs",
];

use super::search_kit::{band, find, label, matched, near_cells, offset, unit_vec};
use super::*;
use crate::boolean::section_cert::SectionCertRead;
use core::f64::consts::{PI, TAU};
use geom::Surface;
use geom_core::{Point3, Vec3};
use test_utils::fuzz::{self, Rng};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Class {
    Unbounded,
    Essential,
    Null,
}

/// The zero set of a residual on a periodic chart, cut into cells.
pub(super) struct Traced {
    nu: usize,
    nv: usize,
    v0: f64,
    v1: f64,
    /// Each cell's component, if the zero set crosses it.
    comp: Vec<Option<usize>>,
    pub(super) classes: Vec<Class>,
    /// The sign changes along each column `u = 2πi/nu`.
    pub(super) column_changes: Vec<usize>,
    /// The cells whose corners alternate in sign round the cell: two
    /// arcs or a crossing, which cell adjacency cannot tell apart.
    pub(super) saddles: usize,
}

/// Traces `f ∘ chart` over `u ∈ [0, 2π)` (periodic) and `v ∈ [v0, v1]`.
pub(super) fn trace(
    chart: &dyn Fn(f64, f64) -> Point3<f64>,
    f: &dyn Fn(Point3<f64>) -> f64,
    (v0, v1): (f64, f64),
    nu: usize,
    nv: usize,
) -> Traced {
    let pos: Vec<bool> = (0..=nv)
        .flat_map(|j| {
            let v = v0 + (v1 - v0) * j as f64 / nv as f64;
            (0..nu).map(move |i| (i, v))
        })
        .map(|(i, v)| f(chart(TAU * i as f64 / nu as f64, v)) >= 0.0)
        .collect();
    let s = |i: usize, j: usize| pos[j * nu + i % nu];
    let cell = |i: usize, j: usize| j * nu + i % nu;
    let n = nu * nv;
    let mut parent: Vec<usize> = (0..n).collect();
    let mut active = vec![false; n];
    let mut column_changes = vec![0usize; nu];
    let mut saddles = 0usize;
    for j in 0..nv {
        for i in 0..nu {
            let (a, b, c, d) = (s(i, j), s(i + 1, j), s(i, j + 1), s(i + 1, j + 1));
            active[cell(i, j)] = !(a == b && b == c && c == d);
            column_changes[i] += usize::from(a != c);
            saddles += usize::from(a == d && b == c && a != b);
            // The right neighbour shares column i + 1.
            if s(i + 1, j) != s(i + 1, j + 1) {
                let (x, y) = (
                    find(&mut parent, cell(i, j)),
                    find(&mut parent, cell(i + 1, j)),
                );
                parent[x] = y;
            }
            // The upper neighbour shares row j + 1.
            if j + 1 < nv && s(i, j + 1) != s(i + 1, j + 1) {
                let (x, y) = (
                    find(&mut parent, cell(i, j)),
                    find(&mut parent, cell(i, j + 1)),
                );
                parent[x] = y;
            }
        }
    }
    let (comp, count) = label(&mut parent, &active);
    let mut unbounded = vec![false; count];
    let mut seam = vec![0usize; count];
    for i in 0..nu {
        if s(i, 0) != s(i + 1, 0) {
            unbounded[comp[cell(i, 0)].unwrap()] = true;
        }
        if s(i, nv) != s(i + 1, nv) {
            unbounded[comp[cell(i, nv - 1)].unwrap()] = true;
        }
    }
    for j in 0..nv {
        if s(0, j) != s(0, j + 1) {
            seam[comp[cell(nu - 1, j)].unwrap()] += 1;
        }
    }
    let classes = (0..count)
        .map(|c| match (unbounded[c], seam[c] % 2) {
            (true, _) => Class::Unbounded,
            (false, 1) => Class::Essential,
            (false, _) => Class::Null,
        })
        .collect();
    Traced {
        nu,
        nv,
        v0,
        v1,
        comp,
        classes,
        column_changes,
        saddles,
    }
}

impl Traced {
    /// The components crossing the cells about chart point `(u, v)`.
    pub(super) fn near(&self, u: f64, v: f64) -> Vec<usize> {
        let i = (u.rem_euclid(TAU) / TAU * self.nu as f64) as isize;
        let j = ((v - self.v0) / (self.v1 - self.v0) * self.nv as f64) as isize;
        near_cells(&self.comp, (self.nu, self.nv), (i, j), 1, false)
    }
}

/// A cone's frame, and its chart on the double carrier: `(u, t)` is
/// the point `t` along the generator at azimuth `u`.
pub(super) struct Frame {
    /// The pose's length scale.
    pub(super) scale: f64,
    pub(super) apex: Point3<f64>,
    pub(super) a: Vec3<f64>,
    pub(super) e1: Vec3<f64>,
    pub(super) e2: Vec3<f64>,
    pub(super) slope: geom::ConeSlope<f64>,
}

impl Frame {
    /// The radial direction at azimuth `u`, spelled here rather than read
    /// off `geom::Frame::radial`: this search is an oracle against the
    /// cone arms, which chart through geom's azimuth, so its own frame
    /// keeps a spelling of its own.
    pub(super) fn radial(&self, u: f64) -> Vec3<f64> {
        self.e1 * u.cos() + self.e2 * u.sin()
    }
    /// `(sin α, cos α)` off the slope, spelled here rather than read off
    /// `geom::ConeSlope::sin_cos`, as [`Self::radial`] is.
    pub(super) fn sin_cos(&self) -> (f64, f64) {
        own_sin_cos(self.slope)
    }
    /// The half-angle, for a pose drawn or told by the angle it stands off.
    pub(super) fn alpha(&self) -> f64 {
        self.slope.half_angle()
    }
    pub(super) fn at(&self, u: f64, t: f64) -> Point3<f64> {
        let (s, c) = self.sin_cos();
        self.apex + (self.a * c + self.radial(u) * s) * t
    }
    /// The chart point of a point on the carrier.
    pub(super) fn chart(&self, q: Point3<f64>) -> (f64, f64) {
        let (s, c) = self.sin_cos();
        let d = q - self.apex;
        let t = d.dot(self.a) / c;
        let r = across(d, self.a) / (t * s);
        (r.dot(self.e2).atan2(r.dot(self.e1)), t)
    }
    pub(super) fn surface(&self) -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(self.apex, self.a, self.e1),
            self.slope,
        ))
    }
}

pub(super) fn random_cone(rng: &mut Rng) -> Frame {
    let a = unit_vec(rng);
    let (e1, e2) = a.orthonormal_basis();
    let scale = rng.range(0.0, 1e3f64.ln()).exp();
    Frame {
        scale,
        apex: Point3::new(
            rng.range(-scale, scale),
            rng.range(-scale, scale),
            rng.range(-scale, scale),
        ),
        a,
        e1,
        e2,
        slope: drawn(rng),
    }
}

/// A slope whose half-angle is drawn evenly between a narrow and a wide
/// cone's.
fn drawn(rng: &mut Rng) -> geom::ConeSlope<f64> {
    geom::ConeSlope::fixture_half_angle(rng.range(0.25, 1.2))
}

/// A slope's `(sin α, cos α)`, the oracle's own spelling.
pub(super) fn own_sin_cos(slope: geom::ConeSlope<f64>) -> (f64, f64) {
    let long = slope.get().hypot(1.0);
    (slope.get() / long, 1.0 / long)
}

/// `v`'s part square to the unit `a`, by the cross product (the oracle's
/// own spelling, independent of the arm's).
fn across(v: Vec3<f64>, a: Vec3<f64>) -> Vec3<f64> {
    a.cross(v.cross(a))
}

/// The reach every search pose is classified with.
fn reach_of(k: &Frame) -> Reach<f64> {
    geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(k.apex, 5.0 * k.scale))
}

/// **The region the section value reads a cylinder or cone partner
/// over**: the ball about the apex of the trace's window, so a component
/// the region cuts is one the trace sees reach its window's edge, and
/// both read it unbounded.
fn region_of(k: &Frame, pose: &Pose) -> Option<ExtentBall<f64>> {
    Some(geom_brep::ExtentBall::fixture(k.apex, pose.window))
}

/// What the arm promises of the traced count.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Count {
    /// Part for part.
    Exact,
    /// Nominal parallels: every traced component essential, count in
    /// the set.
    Parallels(&'static [usize]),
}

struct Pose {
    what: String,
    partner: Surface<f64>,
    window: f64,
    count: Count,
    /// The value, in metres as the arm decides it, of the margin the
    /// pose was built near; `None` for a pose built near none.
    margin: Option<f64>,
}

fn plane_pose(rng: &mut Rng, k: &Frame) -> Option<Pose> {
    let beta = (PI / 2.0 - k.alpha() + offset(rng)).clamp(1e-3, PI / 2.0);
    let phi = rng.range(0.0, TAU);
    let mut n = k.a * beta.cos() + k.radial(phi) * beta.sin();
    if rng.unit() < 0.5 {
        n = -n;
    }
    let m = k.scale * rng.range(0.1, 1.5) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    let p0 = k.apex - n * m;
    // Every generator's crossing with the plane: one sign throughout is
    // the ellipse, bounded by the farthest; else the branches' vertices.
    let (s, c) = k.sin_cos();
    let lam: Vec<f64> = (0..3600)
        .map(|i| {
            let g = k.a * c + k.radial(TAU * f64::from(i) / 3600.0) * s;
            (p0 - k.apex).dot(n) / g.dot(n)
        })
        .collect();
    let window = if lam.iter().all(|l| *l > 0.0) || lam.iter().all(|l| *l < 0.0) {
        1.3 * lam.iter().fold(0.0f64, |w, l| w.max(l.abs()))
    } else {
        let nearest = |pos: bool| {
            lam.iter()
                .filter(|l| (**l > 0.0) == pos)
                .fold(f64::INFINITY, |w, l| w.min(l.abs()))
        };
        3.0 * nearest(true).max(nearest(false))
    };
    let lever = (p0 - k.apex).dot(n).abs() + 2.0 * reach_of(k).ball().radius();
    let margin = (n.dot(k.a).abs() - s) * lever;
    // Near the parabola the section runs far past any trace window; the
    // check below the trace's resolution reads no window.
    (window < 30.0 * k.scale || margin.abs() < 0.03 * k.scale).then(|| Pose {
        what: format!("plane p0 {p0:?} n {n:?} (β {beta})"),
        partner: Surface::Plane {
            frame: geom::Frame::new(p0, n, n.orthonormal_basis().0),
        },
        window,
        count: Count::Exact,
        margin: Some(margin),
    })
}

fn sphere_pose(rng: &mut Rng, k: &Frame) -> Option<Pose> {
    let sc = k.scale;
    let centre = k.apex
        + k.a * (sc * rng.range(-2.0, 2.0))
        + k.radial(rng.range(0.0, TAU)) * (sc * rng.range(0.0, 2.0));
    let delta = k.apex - centre;
    let off = across(delta, k.a);
    let r = if off.norm() > 0.0 {
        off / off.norm()
    } else {
        k.e1
    };
    let (s, c) = k.sin_cos();
    let line = |w: Vec3<f64>| delta.cross(w).norm();
    let near = [delta.norm(), line(k.a * c + r * s), line(k.a * c - r * s)][rng.below(3)];
    let shift = sc * offset(rng);
    let rho = near + shift;
    (rho > 0.05 * sc).then(|| Pose {
        what: format!("sphere {centre:?} ρ {rho}"),
        partner: Surface::Sphere {
            frame: geom::Frame::new(centre, k.a, k.e1),
            radius: geom::Radius::fixture(rho, geom_core::Tol::witness()),
        },
        window: delta.norm() + rho + 0.1 * sc,
        count: Count::Exact,
        margin: Some(shift),
    })
}

fn coaxial_cylinder_pose(rng: &mut Rng, k: &Frame) -> Option<Pose> {
    let rc = k.scale * rng.range(0.1, 1.5);
    Some(Pose {
        what: format!("coaxial cylinder r {rc}"),
        partner: Surface::Cylinder {
            frame: geom::Frame::new(
                k.apex + k.a * (k.scale * rng.range(-2.0, 2.0)),
                if rng.unit() < 0.5 { k.a } else { -k.a },
                k.e1,
            ),
            radius: geom::Radius::fixture(rc, geom_core::Tol::witness()),
        },
        window: 1.4 * rc / k.sin_cos().0,
        count: Count::Parallels(&[2]),
        margin: None,
    })
}

fn coaxial_cone_pose(rng: &mut Rng, k: &Frame) -> Option<Pose> {
    let near_apex = rng.unit() < 0.3;
    let d = k.scale
        * if near_apex {
            offset(rng)
        } else {
            rng.range(0.2, 1.5) * if rng.unit() < 0.5 { 1.0 } else { -1.0 }
        };
    let slope2 = drawn(rng);
    let (t1, t2) = (k.slope.get(), slope2.get());
    if (t1 - t2).abs() < 0.15 {
        return None;
    }
    let far = [d * t2 / (t1 + t2), d * t2 / (t2 - t1)]
        .iter()
        .fold(0.0f64, |w, h| w.max(h.abs() / k.sin_cos().1));
    (far < 20.0 * k.scale).then(|| Pose {
        what: format!("coaxial cone d {d} slope {slope2:?}"),
        partner: Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                k.apex + k.a * d,
                if rng.unit() < 0.5 { k.a } else { -k.a },
                k.e1,
            ),
            slope2,
        )),
        window: 1.3 * far,
        count: Count::Parallels(&[2]),
        margin: near_apex.then_some(d),
    })
}

fn coaxial_torus_pose(rng: &mut Rng, k: &Frame) -> Option<Pose> {
    let (s, c) = k.sin_cos();
    let sc = k.scale;
    let z = sc * rng.range(-2.0, 2.0);
    let r = sc * rng.range(0.1, 0.5);
    let (big, margin) = if rng.unit() < 0.5 {
        (rng.range(r + 0.1 * sc, 2.5 * sc), None)
    } else {
        let side = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let shift = sc * offset(rng);
        ((side * z * s + r + shift) / c, Some(shift))
    };
    (big > r + 0.05 * sc).then(|| Pose {
        what: format!("coaxial torus z {z} R {big} r {r}"),
        partner: Surface::Torus {
            frame: geom::Frame::new(k.apex + k.a * z, k.a, k.e1),
            ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
        },
        window: z.abs() + big + r + 0.2 * sc,
        count: Count::Parallels(&[0, 2, 4]),
        margin,
    })
}

fn parallel_cylinder_pose(rng: &mut Rng, k: &Frame) -> Option<Pose> {
    let sc = k.scale;
    let e = sc * rng.range(0.2, 1.5);
    let shift = sc * offset(rng);
    let rc = e + shift;
    (rc > 0.05 * sc).then(|| Pose {
        what: format!("parallel cylinder e {e} r {rc}"),
        partner: Surface::Cylinder {
            frame: geom::Frame::new(
                k.apex + k.e1 * e + k.a * (sc * rng.range(-2.0, 2.0)),
                k.a,
                k.e1,
            ),
            radius: geom::Radius::fixture(rc, geom_core::Tol::witness()),
        },
        window: 1.3 * (e + rc) / k.sin_cos().0,
        count: Count::Exact,
        margin: Some(shift),
    })
}

fn class_of(c: &Component<f64>) -> Class {
    if c.unbounded {
        Class::Unbounded
    } else if c.essential_f {
        Class::Essential
    } else {
        Class::Null
    }
}

/// The mismatches of one pose, as sentences.
fn check(k: &Frame, pose: &Pose) -> Vec<String> {
    let cone = k.surface();
    let reach = reach_of(k);
    let b = band();
    let sec = classify(
        &cone,
        &pose.partner,
        &reach,
        region_of(k, pose),
        Some(geom_brep::SsiLane::marched()),
        b,
    );
    let back = classify(
        &pose.partner,
        &cone,
        &reach,
        region_of(k, pose),
        Some(geom_brep::SsiLane::marched()),
        b,
    );
    let m = pose.margin.map_or(f64::INFINITY, f64::abs);
    let value_read = matches!(pose.partner, Surface::Cylinder { .. } | Surface::Cone(_));
    // A witness's distance from each carrier: the classification's own,
    // and, where the section value decided the pose `Zero`, the exact
    // pose's, up to the margin off the carriers.
    let decided = if value_read && m <= b.zero() {
        super::cone_pair_search::DECIDED_SLACK * m
    } else {
        0.0
    };
    let tolerance = 1e-9 * k.scale + decided;
    // In the band's Zero: R-tan is the answer, except at the plane's
    // aperture, where Zero is the parabola's class — one part, essential,
    // no witness, uncounted.
    if m <= 0.25 * b.zero() {
        // The section value decides a cylinder's or a cone's pose in the
        // band itself (C5: the apex on the partner a node or a touch): a
        // refusal stands, a touch is checked on both carriers, and a
        // classification goes on to the witness and swapped-order checks
        // below (the trace does not resolve the band).
        if value_read {
            match &sec {
                Section::Components { .. } => {}
                Section::Touch(t) => {
                    let mut bad = Vec::new();
                    if !matches!(back, Section::Touch(_)) {
                        bad.push(format!("one order a touch, the other {back:?}"));
                    }
                    for surf in [&cone, &pose.partner] {
                        let r = crate::boolean::section_cert::section_cert_rows::off_carrier(
                            surf, t.at,
                        );
                        if r.abs() > tolerance {
                            bad.push(format!("the touch {:?} is {r} off {surf:?}", t.at));
                        }
                    }
                    return bad;
                }
                _ => return Vec::new(),
            }
        }
    }
    if m <= 0.25 * b.zero() && !value_read {
        let parabola = matches!(pose.partner, Surface::Plane { .. })
            && matches!(&sec, Section::Components { parts, single: false }
                if parts.len() == 1
                    && parts[0].essential_f
                    && !parts[0].unbounded
                    && parts[0].witness.is_none());
        return match &sec {
            Section::Tangent(_) | Section::Spent(_)
                if !matches!(pose.partner, Surface::Plane { .. }) =>
            {
                Vec::new()
            }
            // Coaxial apexes in the band: R-tan as a touch at the apex.
            Section::Touch(t) if t.name == SectionCertRead::ConeApexes.erased() => Vec::new(),
            _ if parabola => Vec::new(),
            other => vec![format!("margin {m} in the band, answered {other:?}")],
        };
    }
    let (parts, single) = match &sec {
        Section::Components { parts, single } => (parts.clone(), *single),
        Section::Tangent(_) if m < 4.0 * b.escalate() => return Vec::new(),
        // A cylinder or cone partner is the section value's, whose sweep
        // stands down, or runs out of cells, within the general search's
        // must-answer distance.
        Section::Tangent(_) | Section::Spent(_)
            if value_read && m < super::cone_pair_search::must_answer(k.scale) =>
        {
            return Vec::new();
        }
        Section::Touch(t)
            if t.name == SectionCertRead::ConeApexes.erased() && m < 4.0 * b.escalate() =>
        {
            return Vec::new();
        }
        other => return vec![format!("margin {m}: not classified: {other:?}")],
    };
    let mut bad = Vec::new();
    match &back {
        Section::Components {
            parts: b,
            single: sb,
        } if *sb == single
            && b.len() == parts.len()
            && b.iter().zip(&parts).all(|(x, y)| {
                (x.unbounded, x.essential_f, x.essential_g)
                    == (y.unbounded, y.essential_g, y.essential_f)
            }) => {}
        other => bad.push(format!("the swapped order disagrees: {other:?}")),
    }
    for c in &parts {
        let Some(w) = c.witness else {
            continue;
        };
        for surf in [&cone, &pose.partner] {
            let r = crate::boolean::section_cert::section_cert_rows::off_carrier(surf, w);
            if r.abs() > tolerance {
                bad.push(format!("the witness {w:?} is {r} off {surf:?}"));
            }
        }
    }
    // Below the trace's resolution the class is the near-axis search's.
    if m < 0.03 * k.scale {
        return bad;
    }
    let partner = pose.partner.clone();
    let traced = trace(
        &|u, t| k.at(u, t),
        &|q| crate::boolean::section_cert::section_cert_rows::off_carrier(&partner, q),
        (-pose.window, pose.window),
        400,
        401,
    );
    let mut want: Vec<Class> = traced.classes.clone();
    want.sort();
    let mut got: Vec<Class> = parts.iter().map(class_of).collect();
    got.sort();
    match pose.count {
        Count::Exact => {
            if want != got {
                bad.push(format!("traced {want:?}, classified {got:?}"));
            }
        }
        Count::Parallels(counts) => {
            if !counts.contains(&want.len()) || want.iter().any(|c| *c != Class::Essential) {
                bad.push(format!("traced {want:?}, not parallels"));
            }
            if want.is_empty() != parts.is_empty()
                || parts.iter().any(|c| !(c.essential_f && c.essential_g))
            {
                bad.push(format!("traced {want:?}, classified {parts:?}"));
            }
        }
    }
    if single && want.len() != 1 {
        bad.push(format!("single, traced {want:?}"));
    }
    // Each witness's traced components of its part's class, matched one
    // to one: two components can pass within a cell of one witness.
    let near: Vec<(Point3<f64>, Class, Vec<usize>)> = parts
        .iter()
        .filter_map(|c| {
            let w = c.witness?;
            let (u, t) = k.chart(w);
            let on = traced
                .near(u, t)
                .into_iter()
                .filter(|&i| traced.classes[i] == class_of(c))
                .collect();
            Some((w, class_of(c), on))
        })
        .collect();
    if !matched(&near.iter().map(|(_, _, on)| on.clone()).collect::<Vec<_>>()) {
        for (w, class, on) in &near {
            bad.push(format!(
                "the witness {w:?} of a {class:?} part is on traced components {on:?}, not each on its own"
            ));
        }
    }
    if let Surface::Cylinder { frame, radius, .. } = pose.partner
        && !matches!(pose.count, Count::Parallels(_))
    {
        let (origin, axis) = (frame.origin(), frame.axis());
        let (e1, e2) = axis.orthonormal_basis();
        let z0 = (k.apex - origin).dot(axis);
        let on_cyl = trace(
            &|u, z| origin + (e1 * u.cos() + e2 * u.sin()) * radius.get() + axis * z,
            &|q| crate::boolean::section_cert::section_cert_rows::off_carrier(&cone, q),
            (z0 - pose.window, z0 + pose.window),
            400,
            401,
        );
        if on_cyl.classes.len() != parts.len()
            || on_cyl.classes.iter().any(|c| *c != Class::Essential)
            || parts.iter().any(|c| !c.essential_g)
        {
            bad.push(format!(
                "on the cylinder traced {:?}, classified {parts:?}",
                on_cyl.classes
            ));
        }
    }
    bad
}

type Poser = fn(&mut Rng, &Frame) -> Option<Pose>;

/// **Every cone arm against the traced section**, 0 mismatches.
#[test]
fn the_cone_arms_agree_with_the_traced_section() {
    let mut rng = fuzz::start("section_cert_cone_search");
    let arms: [(&str, Poser); 6] = [
        ("plane", plane_pose),
        ("sphere", sphere_pose),
        ("coaxial cylinder", coaxial_cylinder_pose),
        ("coaxial cone", coaxial_cone_pose),
        ("coaxial torus", coaxial_torus_pose),
        ("parallel cylinder", parallel_cylinder_pose),
    ];
    let mut failures = Vec::new();
    for (name, poser) in arms {
        let mut tally = std::collections::BTreeMap::<String, usize>::new();
        let mut done = 0;
        while done < fuzz::scaled(16) {
            let k = random_cone(&mut rng);
            let Some(pose) = poser(&mut rng, &k) else {
                continue;
            };
            done += 1;
            let bad = check(&k, &pose);
            match classify(
                &k.surface(),
                &pose.partner,
                &reach_of(&k),
                region_of(&k, &pose),
                Some(geom_brep::SsiLane::marched()),
                band(),
            ) {
                Section::Components { parts, .. } => {
                    let mut cs: Vec<Class> = parts.iter().map(class_of).collect();
                    cs.sort();
                    *tally.entry(format!("{cs:?}")).or_default() += 1;
                }
                other => *tally.entry(format!("{other:?}")).or_default() += 1,
            }
            for b in bad {
                failures.push(format!(
                    "{name}: cone apex {:?} axis {:?} slope {:?}; {}: {b}",
                    k.apex, k.a, k.slope, pose.what
                ));
            }
        }
        println!("[cone search] {name}: {tally:?}");
    }
    assert!(
        failures.is_empty(),
        "{} mismatches ({}):\n{}",
        failures.len(),
        fuzz::replay(),
        failures.join("\n")
    );
}

/// **Near-axis balls against the closed form** (shape 1). A cone on a
/// random axis at scale `L ∈ [1, 1e3]` m, a ball centred `h = L` up the
/// axis and `e = f·L` off it, `f ∈ [1e-10, 1e-2]` log-uniform: the
/// extreme generators stand `|e·cos α ∓ h·sin α|` from the centre, and a
/// radius between them, beyond them or short of them is one null loop,
/// two essential curves or nothing on the opening nappe. Every margin
/// is half the generators' spread, `e·cos α`; where that is inside a
/// few escalation widths (plus the rounding of an `L`-sized frame), R-tan
/// is a correct answer, and anything else must be the closed form's
/// class with every witness within `1e-11·L` of both carriers.
#[test]
fn near_axis_balls_agree_with_the_closed_form() {
    let mut rng = fuzz::start("section_cert_cone_near_axis");
    let b = band();
    let mut failures = Vec::new();
    let (mut answered, mut tangent) = (0usize, 0usize);
    for _ in 0..fuzz::scaled(2000) {
        let scale = rng.range(0.0, 1e3f64.ln()).exp();
        let frac = rng.range(1e-10f64.ln(), 1e-2f64.ln()).exp();
        let a = unit_vec(&mut rng);
        let (b1, b2) = a.orthonormal_basis();
        let phi = rng.range(0.0, TAU);
        let u = b1 * phi.cos() + b2 * phi.sin();
        let slope = drawn(&mut rng);
        let apex = Point3::new(
            rng.range(-scale, scale),
            rng.range(-scale, scale),
            rng.range(-scale, scale),
        );
        let (h, e) = (scale, frac * scale);
        let centre = apex + a * h + u * e;
        let (s, c) = own_sin_cos(slope);
        let (near, far) = ((h * s - e * c).abs(), (h * s + e * c).abs());
        let gap = 0.5 * (far - near);
        let (rho, want): (f64, &[Class]) = match rng.below(3) {
            0 => (near + gap, &[Class::Null]),
            1 => (far + gap, &[Class::Essential, Class::Essential]),
            _ => (near - gap, &[]),
        };
        let cone = Surface::Cone(geom::Cone::at_apex(geom::Frame::new(apex, a, b1), slope));
        let ball = Surface::Sphere {
            frame: geom::Frame::new(centre, a, b1),
            radius: geom::Radius::fixture(rho, geom_core::Tol::witness()),
        };
        let what = format!("L {scale}, e/L {frac}, slope {slope:?}, ρ {rho}, want {want:?}");
        let reach = geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(apex, 5.0 * scale));
        match classify(
            &cone,
            &ball,
            &reach,
            None,
            Some(geom_brep::SsiLane::marched()),
            b,
        ) {
            Section::Tangent(_) => {
                tangent += 1;
                if gap > 8.0 * b.escalate() + 64.0 * f64::EPSILON * scale {
                    failures.push(format!("{what}: R-tan at a margin of {gap}"));
                }
            }
            Section::Components { parts, single } => {
                answered += 1;
                let mut got: Vec<Class> = parts.iter().map(class_of).collect();
                got.sort();
                if got != want || single != (want.len() == 1) {
                    failures.push(format!("{what}: classified {got:?}, single {single}"));
                }
                for p in &parts {
                    let w = p.witness.expect("every sphere part carries a witness");
                    for surf in [&cone, &ball] {
                        let r =
                            crate::boolean::section_cert::section_cert_rows::off_carrier(surf, w);
                        if r.abs() > 1e-11 * scale {
                            failures.push(format!("{what}: the witness {w:?} is {r} off"));
                        }
                    }
                }
            }
            other => failures.push(format!("{what}: {other:?}")),
        }
    }
    println!("[cone near-axis] {answered} answered, {tangent} R-tan");
    assert!(
        failures.is_empty(),
        "{} mismatches ({}):\n{}",
        failures.len(),
        fuzz::replay(),
        failures.join("\n")
    );
}
