//! **The surface stratum on carriers whose chart has a singular point**:
//! a sphere, a ring torus and a cone, each read by
//! [`crate::cell_region`]'s placement of a set of the carrier about a
//! piece, and by the head of an edge that leaves a face over its
//! interior (`docs/DESIGN.md` `[topology.tiers]`).
//!
//! A row's face is a chart rectangle of its carrier ([`Patch`]), every
//! edge the carrier's section by a plane, or the rest of the carrier
//! beyond it, whose corners are reflex. Where a point lies is read
//! against it by the patch's own closed form ([`Patch::holds`]), which
//! shares nothing with the kernel.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// A counterexample search over the placement, the region doors it asks and
// the near run it clears a stop by.
test_utils::gated_to![
    "crates/topo/src/cell_region.rs",
    "crates/topo/src/clearance/part_distance.rs",
    "crates/topo/src/sphere_region.rs",
    "crates/topo/src/torus_region.rs",
    "crates/topo/src/ruled_region.rs",
    "crates/topo/src/region.rs",
    "crates/geom-brep/src/extent/near_run.rs",
];

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use geom::{Curve3, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::{Band, Interval, Point3, Tol, Vec3};

use crate::cell_region::margin_rows::set_side;
use crate::cell_region::{CellRegion, NearPiece, cell_region, lift_boundary};
use crate::clearance::{
    Within, head_least, head_level, head_on, head_pieces_of, piece_farthest_from_carrier,
    piece_off_plane,
};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::{Body, FaceKey};

mod door_rows;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A carrier of a row, by its lengths and angle.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Sphere(f64),
    /// The major radius, then the tube's: a spindle's sheet where the first
    /// is the less.
    Torus(f64, f64),
    Cone(f64),
    /// Its rulings meet nowhere, where a cone's meet at the apex: only the
    /// door's rows ([`door_rows`]) ask for that, and only they build it.
    Cylinder(f64),
}

/// A right-handed frame: where the carrier stands.
#[derive(Clone, Copy, Debug)]
struct Pose {
    o: Point3<f64>,
    x: Vec3<f64>,
    z: Vec3<f64>,
}

impl Pose {
    fn as_built() -> Self {
        Self {
            o: Point3::origin(),
            x: Vec3::unit_x(),
            z: Vec3::unit_z(),
        }
    }

    /// Turned about a generic axis and moved.
    fn turned() -> Self {
        let z = Vec3::new(2.0, 3.0, 6.0) * (1.0 / 7.0);
        let x = Vec3::new(3.0, -6.0, 2.0) * (1.0 / 7.0);
        Self {
            o: Point3::new(0.3, -0.2, 0.1),
            x,
            z,
        }
    }

    fn y(self) -> Vec3<f64> {
        self.z.cross(self.x)
    }

    fn at(self, p: [f64; 3]) -> Point3<f64> {
        self.o + self.along(p)
    }

    fn along(self, d: [f64; 3]) -> Vec3<f64> {
        self.x * d[0] + self.y() * d[1] + self.z * d[2]
    }

    fn local(self, p: Point3<f64>) -> [f64; 3] {
        let w = p - self.o;
        [w.dot(self.x), w.dot(self.y()), w.dot(self.z)]
    }
}

/// **A chart rectangle of a carrier**: `u` its azimuths, `v` a sphere's
/// latitudes, a torus's tube angles, a cone's slants or a cylinder's
/// heights. A sphere's `v`
/// ending at `π/2`, or a cone's starting at 0, is a triangle with the
/// pole or the apex its vertex.
#[derive(Clone, Copy, Debug)]
struct Patch {
    kind: Kind,
    pose: Pose,
    u: (f64, f64),
    v: (f64, f64),
}

impl Patch {
    /// The chart's point, and its unit partials and outward normal.
    fn jet(&self, u: f64, v: f64) -> (Point3<f64>, [Vec3<f64>; 3]) {
        let ((su, cu), (sv, cv)) = (u.sin_cos(), v.sin_cos());
        let (rho, h, dv, n) = match self.kind {
            Kind::Sphere(r) => (r * cv, r * sv, (-sv, cv), (cv, sv)),
            Kind::Torus(big, r) => (big + r * cv, r * sv, (-sv, cv), (cv, sv)),
            Kind::Cone(a) => {
                let (s, c) = a.sin_cos();
                (v * s, v * c, (s, c), (c, -s))
            }
            Kind::Cylinder(r) => (r, v, (0.0, 1.0), (1.0, 0.0)),
        };
        let turn = |(r, h): (f64, f64)| self.pose.along([r * cu, r * su, h]);
        (
            self.pose.at([rho * cu, rho * su, h]),
            [self.pose.along([-su, cu, 0.0]), turn(dv), turn(n)],
        )
    }

    /// A point's distance from the whole carrier.
    fn off(&self, p: Point3<f64>) -> f64 {
        let [x, y, h] = self.pose.local(p);
        let rho = x.hypot(y);
        match self.kind {
            Kind::Sphere(r) => (rho.hypot(h) - r).abs(),
            Kind::Torus(big, r) => ((rho - big).hypot(h) - r).abs(),
            Kind::Cone(a) => {
                let (s, c) = a.sin_cos();
                (rho * c - h.abs() * s).abs()
            }
            Kind::Cylinder(r) => (rho - r).abs(),
        }
    }

    /// The carrier's chart coordinates of a point of it, `u` in the turn
    /// about the rectangle's middle and a torus's `v` likewise.
    fn chart(&self, p: Point3<f64>) -> (f64, f64) {
        let [x, y, h] = self.pose.local(p);
        let near = |a: f64, m: f64| a - TAU * ((a - m) / TAU).round();
        let mid = |(a, b): (f64, f64)| 0.5 * (a + b);
        let (u, rho) = (near(y.atan2(x), mid(self.u)), x.hypot(y));
        match self.kind {
            Kind::Sphere(_) => (u, h.atan2(rho)),
            Kind::Torus(big, _) => (u, near(h.atan2(rho - big), mid(self.v))),
            // The mirror nappe's slants are negative, its azimuth no
            // matter: no rectangle holds one.
            Kind::Cone(_) => (u, rho.hypot(h).copysign(h)),
            Kind::Cylinder(_) => (u, h),
        }
    }

    /// Whether a point of the carrier lies in the rectangle.
    fn holds(&self, p: Point3<f64>) -> bool {
        let (u, v) = self.chart(p);
        (self.u.0..=self.u.1).contains(&u) && (self.v.0..=self.v.1).contains(&v)
    }

    fn surface<T: geom_core::Decide + crate::props::AtRestPolicy>(&self) -> Surface<T> {
        let f = T::from_f64;
        let frame = geom::Frame::new(self.pose.o.map(f), self.pose.z.map(f), self.pose.x.map(f));
        match self.kind {
            Kind::Sphere(r) => Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(f(r), tol()),
            },
            Kind::Torus(big, r) if big < r => Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(f(big), f(r), tol()),
            },
            Kind::Torus(big, r) => Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(f(big), f(r), tol()),
            },
            Kind::Cone(a) => Surface::Cone(geom::Cone::at_circle(
                frame.with_origin(frame.origin() + frame.axis() * f(0.75)),
                geom::Radius::fixture(f(0.75 * a.tan()), tol()),
                geom::ConeSlope::fixture_half_angle(f(a)),
            )),
            Kind::Cylinder(r) => Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(f(r), tol()),
            },
        }
    }

    /// The arc of the meridian at `u` from `v0` to `v1`, and its plane.
    fn meridian(&self, u: f64, (v0, v1): (f64, f64)) -> Side {
        let out = self.pose.along([u.cos(), u.sin(), 0.0]);
        let normal = out.cross(self.pose.z);
        let carrier = match self.kind {
            Kind::Cone(_) | Kind::Cylinder(_) => None,
            Kind::Sphere(r) => Some((self.pose.o, normal, r, out)),
            Kind::Torus(big, r) => Some((self.pose.o + out * big, normal, r, out)),
        };
        Side {
            plane: (self.pose.o, normal, out),
            circle: carrier,
            t: (v0, v1),
            ends: [self.jet(u, v0).0, self.jet(u, v1).0],
            middle: self.jet(u, 0.5 * (v0 + v1)).0,
        }
    }

    /// The arc of the parallel at `v` from `u0` to `u1`, and its plane.
    fn parallel(&self, v: f64, (u0, u1): (f64, f64)) -> Side {
        let [x, y, h] = self.pose.local(self.jet(0.0, v).0);
        let centre = self.pose.at([0.0, 0.0, h]);
        Side {
            plane: (centre, self.pose.z, self.pose.x),
            circle: Some((centre, self.pose.z, x.hypot(y), self.pose.x)),
            t: (u0, u1),
            ends: [self.jet(u0, v).0, self.jet(u1, v).0],
            middle: self.jet(0.5 * (u0 + u1), v).0,
        }
    }

    /// The rectangle's sides, anticlockwise about the outward normal.
    fn sides(&self) -> Vec<Side> {
        let ((u0, u1), (v0, v1)) = (self.u, self.v);
        let mut sides = Vec::new();
        if !matches!(self.kind, Kind::Cone(_)) || v0 > 0.0 {
            sides.push(self.parallel(v0, (u0, u1)));
        }
        sides.push(self.meridian(u1, (v0, v1)));
        if !(matches!(self.kind, Kind::Sphere(_)) && v1 >= FRAC_PI_2) {
            sides.push(self.parallel(v1, (u1, u0)));
        }
        sides.push(self.meridian(u0, (v1, v0)));
        sides
    }

    /// The body of the rectangle and the rest of the carrier, every edge
    /// the carrier's intersection with its side's plane: the
    /// rectangle's face, then the rest's.
    fn body<T: geom_core::Decide + crate::props::AtRestPolicy>(&self) -> (Body<T>, [FaceKey; 2]) {
        self.bounded_by(&self.sides())
    }

    /// [`Self::body`], its face bounded by `sides` in turn.
    fn bounded_by<T: geom_core::Decide + crate::props::AtRestPolicy>(
        &self,
        sides: &[Side],
    ) -> (Body<T>, [FaceKey; 2]) {
        bounded_on(self.surface(), sides).unwrap()
    }

    /// The circle of radius `r` or the line (`None`) from the chart's
    /// point `(u, v)`, leaving along the chart direction at `phi`, turned
    /// to the outward side by the angle whose sine is `sine`.
    fn leaving(&self, (u, v): (f64, f64), phi: f64, sine: f64, r: Option<f64>) -> Leaving {
        let (p, [du, dv, n]) = self.jet(u, v);
        let along = du * phi.cos() + dv * phi.sin();
        let cos = (1.0 - sine * sine).sqrt();
        let t = along * cos + n * sine;
        // It bends back toward the carrier's tangent plane.
        let c = r.map(|r| {
            let w = along * sine - n * cos;
            (p + w * r, w * -1.0, r)
        });
        Leaving { p, t, c }
    }
}

/// A circle: its centre, axis, radius and zero direction.
type Round = (Point3<f64>, Vec3<f64>, f64, Vec3<f64>);

/// A side of a [`Patch`].
struct Side {
    /// Its plane: a point, the normal, a reference in it.
    plane: (Point3<f64>, Vec3<f64>, Vec3<f64>),
    /// Its circle; `None` where it is the line between its ends.
    circle: Option<Round>,
    t: (f64, f64),
    ends: [Point3<f64>; 2],
    middle: Point3<f64>,
}

impl Side {
    fn spec<T: geom_core::Decide + crate::props::AtRestPolicy>(
        &self,
        pair: SurfacePair,
    ) -> EdgeCurveSpec<T> {
        let f = T::from_f64;
        let description = EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Witness(self.middle.map(f)),
        };
        let Some((c, n, r, u)) = self.circle else {
            let mut line = EdgeCurveSpec::line_between(self.ends[0].map(f), self.ends[1].map(f));
            line.description = description;
            return line;
        };
        // An edge runs up its parameter: a side run back is read about
        // the opposite axis.
        let (t0, t1) = self.t;
        let (n, t0, t1) = if t0 < t1 { (n, t0, t1) } else { (-n, -t0, -t1) };
        EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                c.map(f),
                n.map(f),
                geom_core::Size::fixture(f(r)),
                u.map(f),
            )),
            param_start: f(t0),
            param_end: f(t1),
        }
    }
}

/// An edge leaving a point of a carrier: where it starts, its unit
/// tangent there, and its circle's centre, the direction back to the
/// start and its radius (`None` for a line).
#[derive(Clone, Copy, Debug)]
struct Leaving {
    p: Point3<f64>,
    t: Vec3<f64>,
    c: Option<(Point3<f64>, Vec3<f64>, f64)>,
}

impl Leaving {
    /// The curve by its length from the start.
    fn at(&self, s: f64) -> Point3<f64> {
        match self.c {
            None => self.p + self.t * s,
            Some((c, back, r)) => {
                let (sin, cos) = (s / r).sin_cos();
                c + (back * cos + self.t * sin) * r
            }
        }
    }

    /// The curve over `[0, len]` as a piece.
    fn piece(&self, len: f64) -> NearPiece {
        let (curve, per) = self.curve();
        span(curve, 0.0, len * per)
    }

    /// The curve as the kernel reads it, and its parameter per length.
    fn curve(&self) -> (Curve3<Interval>, f64) {
        let lift = geom_core::lift::Certified;
        match self.c {
            None => {
                let line = Curve3::line(self.p, geom_core::UnitVec3::along(self.t));
                (line.fixture_at(lift), 1.0)
            }
            Some((c, back, r)) => {
                let circle =
                    Curve3::circle(c, back.cross(self.t), geom_core::Size::fixture(r), back);
                (circle.fixture_at(lift), 1.0 / r)
            }
        }
    }
}

/// `curve` over `[a, b]` as a piece.
fn span(curve: Curve3<Interval>, a: f64, b: f64) -> NearPiece {
    let at = |x: f64| Interval::from_bounds(x, x);
    NearPiece::over(curve, (at(a), at(b)))
}

const SPHERE: Patch = Patch {
    kind: Kind::Sphere(1.0),
    pose: Pose {
        o: Point3::new(0.0, 0.0, 0.0),
        x: Vec3::new(1.0, 0.0, 0.0),
        z: Vec3::new(0.0, 0.0, 1.0),
    },
    u: (0.25, 1.25),
    v: (-0.25, 0.75),
};

/// The coaxial seam's torus.
const TORUS: Patch = Patch {
    kind: Kind::Torus(1.0, 0.2),
    ..SPHERE
};

const CONE: Patch = Patch {
    kind: Kind::Cone(0.5),
    v: (0.5, 1.5),
    ..SPHERE
};

/// The patch in a pose.
fn posed(patch: Patch, pose: Pose) -> Patch {
    Patch { pose, ..patch }
}

/// **The pieces a head may read**: one for each stratum it is held by, and
/// on a curved face the halves of the path's, which turns with the face.
/// Halving down to the leave reads a hundred.
const HEAD_PIECES: u64 = 24;

/// **A head ends where its edge leaves the level, or past the band**: an
/// edge that leaves the rectangle's corner over its interior (a sphere's
/// pole and a cone's apex among them), a line as built and a circle of
/// radius `0.05` turned, at sines from `1e-6` to 0.85.
///
/// Up to a sine of 0.8 each head reaches its leave, and at 0.85 from the
/// pole and the apex, whose sides stand farther from the edge. At 0.85 from
/// a square corner the edge rises close beside the two sides, at `π/4` to
/// each. Let `x` be the ratio of its distance from the carrier to its
/// distance from a side. The side's own stratum holds the head until the
/// edge is `(K + 1)ε` from the side, so `x(K + 1)ε` from the carrier. The
/// set about a piece there clears the side by its error, `ε`, where
/// `(K + 1)(1 − x) > 1`. Here `x` is 0.916, so it does not, and the head
/// ends at `x` of its leave: past the band, as `x ≥ K/(K + 1)`.
///
/// A head ends within the share of the slack it may give up of its leave
/// ([`head_least`]), in no more than [`HEAD_PIECES`].
///
/// Red where a face on any of the three carriers is not read (the head
/// ends at the corner's reach, inside the band at a half), its station is
/// placed at the band and not at the trim's error, a foot near a pole or
/// an apex names no place, or the trim is cleared from the edge itself and
/// not from its path.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
// bracket; the bound carries the row's body to the clearance engine's doors, which read it
fn heads_reach<
    T: geom_core::Certifies
        + geom_core::CertifiedBounds
        + geom_brep::ScalarLanes
        + crate::props::AtRestPolicy,
>() {
    let level = head_level(band());
    let polar = Patch {
        v: (0.5, FRAC_PI_2),
        ..SPHERE
    };
    // Its sides stand near a right angle from the edge at the pole, so no
    // side's stratum holds the head past the pole's own.
    let wedge = Patch {
        u: (-1.4, 1.4),
        ..polar
    };
    let tipped = Patch {
        v: (0.0, 1.5),
        ..CONE
    };
    let fan = Patch {
        u: (-1.4, 1.4),
        ..tipped
    };
    // The corner, and the direction into the face there.
    let rows = [
        ("a sphere", SPHERE, (0.25, -0.25), FRAC_PI_4),
        ("a sphere, beside its pole", polar, (0.25, 0.5), FRAC_PI_4),
        (
            "a sphere, from its pole",
            wedge,
            (0.0, FRAC_PI_2),
            -FRAC_PI_2,
        ),
        ("a torus", TORUS, (0.25, -0.25), FRAC_PI_4),
        ("a torus", TORUS, (1.25, 0.75), -3.0 * FRAC_PI_4),
        ("a cone", CONE, (0.25, 0.5), FRAC_PI_4),
        ("a cone", CONE, (1.25, 1.5), -3.0 * FRAC_PI_4),
        (
            "a cone with its apex",
            tipped,
            (1.25, 1.5),
            -3.0 * FRAC_PI_4,
        ),
        ("a cone, from its apex", fan, (0.0, 0.0), FRAC_PI_2),
        // A side of the face stands a third of a radian off the edge.
        ("a cone, from its apex", fan, (0.7, 0.0), FRAC_PI_2),
    ];
    let mut short = Vec::new();
    for (what, patch, corner, phi) in rows {
        for (pose, r) in [(Pose::as_built(), None), (Pose::turned(), Some(0.05))] {
            let patch = posed(patch, pose);
            let (body, [face, _]) = patch.body::<T>();
            for sine in [1e-6, 1e-4, 1e-2, 0.1, 0.5, 0.8, 0.85] {
                let edge = patch.leaving(corner, phi, sine, r);
                let (curve, per) = edge.curve();
                let (head, pieces) =
                    head_pieces_of(|| head_on(&body, face, &curve, (0.0, 0.05 * per), band()));
                let head: Within = head.unwrap();
                // The leave: the first length where the edge stands the
                // level off the carrier, its feet in the face.
                let (mut a, mut b) = (0.0, level);
                while patch.off(edge.at(b)) <= level {
                    (a, b) = (b, 1.05 * b);
                }
                for _ in 0..80 {
                    let m = 0.5 * (a + b);
                    if patch.off(edge.at(m)) <= level {
                        a = m;
                    } else {
                        b = m;
                    }
                }
                // At a wide ε the shallowest edge ends before it leaves.
                let a = a.min(0.05);
                let got = head.reached / per;
                // The share of its leave the edge holds: `x` from a
                // square corner at the steepest, else the whole of it.
                let square = phi.abs() != FRAC_PI_2;
                let share = if sine > 0.8 && square {
                    sine / (sine * sine + 0.5 * (1.0 - sine * sine)).sqrt()
                } else {
                    1.0
                };
                // A hundred roundings of a coordinate: at ε 1e-12 the
                // turned circle's head ends 2.7e-14 short.
                let rounding = 5e-14;
                let stands = patch.off(edge.at(got));
                // What a head may give up of its level ([`head_least`]); past
                // the band where the sides hold it short.
                let least = if share == 1.0 {
                    head_least(band())
                } else {
                    band().escalate().max(0.98 * share * level)
                };
                let whole = a >= 0.05 && got >= 0.05 - rounding;
                let there = whole || stands >= 0.999_9 * least - rounding;
                if !(there && got <= a * 1.000_01 && pieces <= HEAD_PIECES) {
                    short.push(format!(
                        "{what} {r:?} sine {sine}: {got:e} of {a:e} in {pieces} {:?}",
                        head.stop
                    ));
                }
            }
        }
    }
    assert!(short.is_empty(), "at {}: {short:#?}", T::NAME);
}

#[test]
fn a_head_reaches_its_leave_on_each_carrier_at_f64() {
    heads_reach::<f64>();
}

#[test]
fn a_head_reaches_its_leave_on_each_carrier_at_interval() {
    heads_reach::<Interval>();
}

/// **A head on a spindle's sheet** (an apple's, a lemon's), from two
/// corners of a rectangle of it, turned: to the edge's leave where its path
/// is past the band of the sides when their own strata let the edge go, and
/// past the corner's reach at a half, where it is not. A sheet's stations
/// are placed at the band whatever its trim certifies
/// (`cell_region::placement_band`), so there a head may stop short, by
/// where the halving falls. Red where a sheet's chart is not read (the head
/// of the sine 0.1 stops where the corner's sides leave the level).
#[test]
fn a_head_reaches_its_leave_on_a_spindles_sheet() {
    let level = head_level(band());
    for (big, r) in [(0.4, 1.0), (-0.1, 0.9)] {
        let patch = Patch {
            kind: Kind::Torus(big, r),
            pose: Pose::turned(),
            u: (-0.5, 0.7),
            v: (-0.3, 0.6),
        };
        let (body, [face, _]) = patch.body::<f64>();
        for (corner, phi) in [((-0.5, -0.3), FRAC_PI_4), ((0.7, 0.6), -3.0 * FRAC_PI_4)] {
            for sine in [1e-4, 1e-2, 0.1, 0.5] {
                let edge = patch.leaving(corner, phi, sine, None);
                let (curve, per) = edge.curve();
                let len = 0.05;
                let head = head_on(&body, face, &curve, (0.0, len * per), band()).unwrap();
                let got = head.reached / per;
                let off = patch.off(edge.at(got));
                let leaves = off >= 0.999 * head_least(band()) || got >= len;
                assert!(
                    off <= 1.000_01 * level
                        && if sine < 0.5 {
                            leaves
                        } else {
                            got > 1.2 * level
                        },
                    "{big} {r} from {corner:?} at sine {sine}: {got:e}, {off:e} off there"
                );
            }
        }
    }
}

/// Where the set of `face`'s carrier within `within` of `edge` over
/// `[0, len]` lies, its station at the chart point `uv`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
// bracket; the bound carries the row's body to the clearance engine's doors, which read it
fn placed<
    T: geom_core::Certifies
        + geom_core::CertifiedBounds
        + geom_brep::ScalarLanes
        + crate::props::AtRestPolicy,
>(
    (body, face): (&Body<T>, FaceKey),
    edge: &Leaving,
    len: f64,
    within: f64,
    uv: (f64, f64),
) -> CellRegion {
    let piece = edge.piece(len);
    let stored = body.face(face).unwrap().surface().unwrap();
    let surface = geom_core::scalar_map::Reads::read_brackets(stored);
    set_side(
        body,
        face,
        (stored, &surface, &lift_boundary(body, face, band())),
        (&piece, within),
        uv,
        band(),
    )
}

/// **A set that may reach the trim is placed on neither side of it**, on
/// each carrier, as built and turned, against the rectangle (its corners
/// convex) and, on the sphere and the torus, the rest of the carrier
/// (the same corners reflex):
/// - a piece lying on the carrier across each side in turn, its station
///   on either side of it: undecided, where the same piece run back
///   inward from its start is on the rectangle's side;
/// - a piece from `δ` inside a corner's two sides, running inward, and
///   one from `δ` outside them, running outward: on its own side at a
///   reach of `δ/2`, undecided at `2δ`;
/// - a piece that starts on the carrier and rises across a side, read at
///   its middle's height, less than its far end's: undecided.
///
/// Red where any side's stop is dropped, where the set's reach is not
/// taken off a stop's distance, or where the piece's own distance to the
/// carrier is not held to the reach.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
// bracket; the bound carries the row's body to the clearance engine's doors, which read it
fn a_set_at_the_trim<
    T: geom_core::Certifies
        + geom_core::CertifiedBounds
        + geom_brep::ScalarLanes
        + crate::props::AtRestPolicy,
>() {
    use CellRegion::{Inside, Outside, Undecided};
    let flip = |r| match r {
        Inside => Outside,
        Outside => Inside,
        Undecided => Undecided,
    };
    for patch in [SPHERE, TORUS, CONE] {
        for pose in [Pose::as_built(), Pose::turned()] {
            let patch = posed(patch, pose);
            let (body, faces) = patch.body::<T>();
            let rest = !matches!(patch.kind, Kind::Cone(_));
            let ((u0, u1), (v0, v1)) = (patch.u, patch.v);
            let (um, vm) = (0.5 * (u0 + u1), 0.5 * (v0 + v1));
            let check = |edge: &Leaving, len, within, uv, want, what: &str| {
                for (face, want) in [(faces[0], want), (faces[1], flip(want))] {
                    if face == faces[0] || rest {
                        assert_eq!(
                            placed((&body, face), edge, len, within, uv),
                            want,
                            "{what}: {patch:?} at {}",
                            T::NAME
                        );
                    }
                }
            };
            for (side, uv, phi) in [
                ("u0", (u0, vm), PI),
                ("u1", (u1, vm), 0.0),
                ("v0", (um, v0), -FRAC_PI_2),
                ("v1", (um, v1), FRAC_PI_2),
            ] {
                // Six thousandths long, from two thousandths inside.
                let inward = patch.leaving(uv, phi + PI, 0.0, None);
                let start = patch.chart(inward.at(2e-3));
                let across = patch.leaving(start, phi, 0.0, None);
                // Past the piece's greatest distance as the premise reads
                // it, so that only the side's stop stands in the way: the
                // same piece run back inward is placed.
                let reach = 1e-3;
                check(
                    &patch.leaving(start, phi + PI, 0.0, None),
                    6e-3,
                    reach,
                    patch.chart(inward.at(5e-3)),
                    Inside,
                    &format!("back from {side}"),
                );
                for s in [1e-3, 5e-3] {
                    check(
                        &across,
                        6e-3,
                        reach,
                        patch.chart(across.at(s)),
                        Undecided,
                        &format!("across {side}, its station at {s}"),
                    );
                }
                let rising = patch.leaving(start, phi, 0.5, None);
                let middle = 5e-4;
                check(
                    &rising,
                    2.0 * 3e-3,
                    1.01 * patch.off(rising.at(middle)),
                    patch.chart(rising.at(middle)),
                    Undecided,
                    &format!("rising across {side}, read at its start's height"),
                );
            }
            let delta = 1e-3;
            // A step in the chart as long as `delta` on the carrier.
            let step = |a: (f64, f64), du: f64, dv: f64| {
                let p = patch.jet(a.0, a.1).0;
                let per = |q: Point3<f64>| (q - p).norm() / 1e-6;
                (
                    a.0 + du * delta / per(patch.jet(a.0 + 1e-6, a.1).0),
                    a.1 + dv * delta / per(patch.jet(a.0, a.1 + 1e-6).0),
                )
            };
            for (corner, du, dv) in [
                ((u0, v0), 1.0, 1.0),
                ((u1, v0), -1.0, 1.0),
                ((u1, v1), -1.0, -1.0),
                ((u0, v1), 1.0, -1.0),
            ] {
                for (sign, want) in [(1.0, Inside), (-1.0, Outside)] {
                    let from = step(corner, sign * du, sign * dv);
                    let phi = (sign * dv).atan2(sign * du);
                    let edge = patch.leaving(from, phi, 0.0, None);
                    let len = 1e-3;
                    let uv = patch.chart(edge.at(0.5 * len));
                    for (reach, want) in [(0.5 * delta, want), (2.0 * delta, Undecided)] {
                        // A station is within half the piece of it, and
                        // the piece within a micrometre of the carrier.
                        check(
                            &edge,
                            len,
                            reach,
                            uv,
                            want,
                            &format!("beside the corner {corner:?}, {want:?} at {reach}"),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_set_that_may_reach_the_trim_is_placed_on_neither_side_at_f64() {
    a_set_at_the_trim::<f64>();
}

#[test]
fn a_set_that_may_reach_the_trim_is_placed_on_neither_side_at_interval() {
    a_set_at_the_trim::<Interval>();
}

/// **A singular point in the set**:
/// - a sphere's pole inside a cap, the piece over it: `Inside`, the pole
///   a point of the sphere like any other; and the pole a vertex of the
///   trim, the piece `1e-3` from it: `Inside` at a reach of half that,
///   undecided at twice it;
/// - a ring torus's inner equator, `R − r = 1e-3`: `Inside` at a reach
///   under a quarter of that;
/// - a cone's apex inside a cap of one nappe, the piece over the apex:
///   undecided at a reach past its height, where the ball holds points
///   of the other nappe, which no trim parts from the cap; `Inside`
///   under it;
/// - a piece up the cap's ruling from the slant 0.02 to 0.03: `Inside` at
///   the reach 0.01, undecided at 0.021, past its low end's slant and under
///   its middle's height, where the low end's ball holds the apex;
/// - a short piece at the slant 2e-3, its reach 1e-3, its station up the
///   ruling: `Inside` beside it, undecided from the slant 0.01 up, where
///   the set that holds the station holds the apex.
///
/// Red where the cone's height is not held to the reach (each of the
/// three), is held at its middle or from above (the piece up the ruling),
/// or is held to the reach asked and not the station's (the short piece):
/// each reads `Inside` over points of the other nappe.
#[test]
fn a_singular_point_in_the_set_is_read_on_each_carrier() {
    use CellRegion::{Inside, Undecided};
    let whole = |kind, u, v| Patch {
        kind,
        u,
        v,
        ..SPHERE
    };
    // The cap below `z = 0.5`, its pole at the bottom.
    let (cap, pole_face) = crate::test_support_fixtures::sphere_cap(0.5, tol());
    let sphere = whole(Kind::Sphere(1.0), (-PI, PI), (-FRAC_PI_2, 0.5));
    let over = sphere.leaving((0.3, -FRAC_PI_2 + 0.01), -FRAC_PI_2, 0.0, None);
    assert!(over.at(0.01).x.abs() < 1e-4, "the piece runs over the pole");
    for at in [1e-3, 0.01, 0.015] {
        assert_eq!(
            placed(
                (&cap, pole_face),
                &over,
                0.02,
                0.05,
                sphere.chart(over.at(at))
            ),
            Inside,
            "over the pole, its station at {at}"
        );
    }

    let polar = whole(Kind::Sphere(1.0), (0.25, 1.25), (0.5, FRAC_PI_2));
    let (body, [face, _]) = polar.body::<f64>();
    let beside = polar.leaving((0.75, FRAC_PI_2 - 1e-3), -FRAC_PI_2, 0.0, None);
    let uv = polar.chart(beside.at(5e-4));
    for (reach, want) in [(3e-4, Inside), (2e-3, Undecided)] {
        assert_eq!(
            placed((&body, face), &beside, 1e-3, reach, uv),
            want,
            "beside a pole the trim ends at, at {reach}"
        );
    }

    let thin = whole(Kind::Torus(0.201, 0.2), (-1.0, 1.0), (PI - 0.5, PI + 0.5));
    let (body, [face, _]) = thin.body::<f64>();
    let ring = thin.leaving((0.0, PI), FRAC_PI_2, 0.0, None);
    let uv = thin.chart(ring.at(5e-5));
    assert_eq!(
        placed((&body, face), &ring, 1e-4, 2e-4, uv),
        Inside,
        "at a thin ring's inner equator"
    );

    let (cone, tip) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());
    let nappe = whole(Kind::Cone(0.5), (-PI, PI), (0.0, 1.0 / 0.5_f64.cos()));
    let beside = nappe.leaving((0.3, 0.02), FRAC_PI_2, 0.0, None);
    let uv = nappe.chart(beside.at(5e-3));
    for (reach, want) in [(0.015, Inside), (0.05, Undecided)] {
        assert_eq!(
            placed((&cone, tip), &beside, 0.01, reach, uv),
            want,
            "beside an apex inside the face, at {reach}"
        );
    }
    let up = |slant| nappe.leaving((0.3, slant), FRAC_PI_2, 0.0, None);
    for (reach, want) in [(0.01, Inside), (0.021, Undecided)] {
        assert_eq!(
            placed((&cone, tip), &up(0.02), 0.01, reach, (0.3, 0.025)),
            want,
            "up a ruling, at {reach}"
        );
    }
    for (slant, want) in [
        (2.2e-3, Inside),
        (0.01, Undecided),
        (0.05, Undecided),
        (0.3, Undecided),
    ] {
        assert_eq!(
            placed((&cone, tip), &up(2e-3), 1e-4, 1e-3, (0.3, slant)),
            want,
            "a short piece near the apex, its station at the slant {slant}"
        );
    }
}

/// **A piece's distance from a plane is read from below all along it**
/// ([`piece_off_plane`]): under every sampled height, and past zero, on a
/// line, a circle, and a spline of degree one whose lowest point is its
/// end, its crease off the middle. Each is lowest away from its middle.
///
/// Red where the height is read at the middle alone, or the spline's
/// slope at its middle stands for its slope past the crease.
#[test]
fn a_pieces_distance_from_a_plane_is_from_below() {
    let lift = geom_core::lift::Certified;
    let pose = Pose::turned();
    let at = |x: f64, h: f64| pose.at([x, 0.3, h]);
    let line = Leaving {
        p: at(0.0, 0.5),
        t: pose.along([0.8, 0.0, 0.6]),
        c: None,
    };
    let circle = Leaving {
        p: at(0.0, 0.5),
        t: pose.along([0.8, 0.0, 0.6]),
        c: Some((at(-0.6, 1.3), pose.along([0.6, 0.0, -0.8]), 1.0)),
    };
    let creased = geom::NurbsCurve3::new(
        geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.3, 1.0, 1.0], 1).unwrap(),
        vec![at(0.0, 1.0), at(0.3, 2.0), at(1.0, 1.9)],
        vec![1.0; 3],
    )
    .unwrap();
    let creased = Curve3::Nurbs(creased.into());
    let height = |p: Point3<f64>| pose.local(p)[2].abs();
    let along = |of: &dyn Fn(f64) -> Point3<f64>| {
        (0..=200)
            .map(|i| height(of(f64::from(i) / 200.0)))
            .fold(f64::INFINITY, f64::min)
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(pose.o, pose.z, pose.x),
    }
    .fixture_at(lift)
    .frame()
    .unwrap();
    for (what, piece, least) in [
        ("a line", line.piece(0.5), along(&|s| line.at(0.5 * s))),
        (
            "a circle",
            circle.piece(0.5),
            along(&|s| circle.at(0.5 * s)),
        ),
        (
            "a creased spline",
            span(creased.fixture_at(lift), 0.0, 1.0),
            along(&|s| creased.eval(s)),
        ),
    ] {
        let off = piece_off_plane((plane.origin(), plane.axis_unit()), &piece).unwrap();
        let low = geom_core::CertifiedEnclosure::certified_bracket(off)
            .unwrap()
            .lo();
        assert!(
            0.0 < low && low <= least,
            "{what}: {low:e} from below, {least:e} sampled"
        );
    }
}

/// **A cell within tens of bands of a cone's apex, short of a face that
/// begins farther up, is outside it.** Its door runs a ruling from a slant
/// of `2e-8`, of which a point's rounding is a part in `1e9`: red, a debug
/// assertion, where the ruling's direction is that point less the apex. At
/// a coarser `ε` than `1e-9` every slant is as many bands, so the ruling
/// starts farther off and the row holds the side alone.
#[test]
fn a_cell_near_a_cones_apex_and_short_of_the_face_is_outside() {
    let wide = (band().zero() / 1e-9).max(1.0);
    let patch = Patch {
        kind: Kind::Cone(0.5),
        pose: Pose::turned(),
        u: (0.25, 1.25),
        v: (1e-6 * wide, 1e-3 * wide),
    };
    let (body, [face, _]) = patch.body::<f64>();
    let (u, s) = (1.114_126_844_880_259_3, 2.158_911_485_294_619_6e-8 * wide);
    assert_eq!(
        cell_region(&body, face, (u, u), (s, s), band()),
        CellRegion::Outside
    );
}

/// **A cell far from a flat cone's apex and near its apex plane is placed
/// on its own nappe**: on caps whose half-angle nears a right one, cells a
/// millionth of their slant wide, at heights between `ε` and `K·ε`:
/// `Inside` on the cap's nappe, `Outside` as far down the other.
///
/// Red where a cone's face is placed at the verdict's band, which reads no
/// nappe there.
#[test]
fn a_cell_near_a_flat_cones_apex_plane_is_placed_on_its_nappe() {
    let (eps, top) = (band().zero(), band().escalate());
    for (angle, slants) in [
        (1.5_f64, vec![15.0, 100.0]),
        (FRAC_PI_2 - 9.63e-5, vec![1e5]),
    ] {
        let (cone, face) = crate::test_support_fixtures::cone_cap(angle, 0.01, tol());
        for s in slants.into_iter().map(|k| k * eps) {
            let h = s * angle.cos();
            assert!(eps < h && h < top && s > top, "the height {h:e} of {s:e}");
            let wide = 1e-6 * s;
            for (v, want) in [
                ((s, s + wide), CellRegion::Inside),
                ((-s - wide, -s), CellRegion::Outside),
            ] {
                assert_eq!(
                    cell_region(&cone, face, (0.3, 0.3 + 1e-6), v, band()),
                    want,
                    "half-angle {angle}, slants {v:?}"
                );
            }
        }
    }
}

/// The cell `wide` across in azimuth and slant, relative to its slant `s`,
/// about the place `(u, s)` of a cone.
fn cell_about(u: f64, s: f64, wide: f64) -> ((f64, f64), (f64, f64)) {
    let (a, b) = (s * (1.0 - wide), s * (1.0 + wide));
    ((u - wide, u + wide), (a.min(b), a.max(b)))
}

/// **A cell beside a cone's apex is placed off its face, on either nappe**
/// ([`crate::cell_region`]'s `off_the_apex`): a sector two radians wide, from
/// the apex, on a sharp, a square and a flat cone, as built and turned, and
/// cells a few `ε` up the slant. On the sector's nappe across the axis from it, and on the
/// other nappe over it and across, each is `Outside`. Over the sector it is
/// `Inside` past the band of the apex and `Undecided` within it.
///
/// A cell that holds part of the sector within the band is `Undecided`: across
/// one of the rulings that end at the apex, within `ε` of it, or about it.
///
/// Red if the apex is held off at the band, or if `Inside` is read as `Outside`
/// is.
#[test]
fn a_cell_beside_a_cones_apex_is_placed_off_its_face_on_either_nappe() {
    let eps = band().zero();
    for angle in [0.5, FRAC_PI_4, 1.2] {
        for pose in [Pose::as_built(), Pose::turned()] {
            let patch = Patch {
                kind: Kind::Cone(angle),
                pose,
                u: (-1.0, 1.0),
                v: (0.0, 1.0),
            };
            let (body, [face, _]) = patch.body::<f64>();
            let d = 0.75 / angle.cos();
            let read =
                |(u, v): (_, (f64, f64))| cell_region(&body, face, u, (v.0 - d, v.1 - d), band());
            for k in [5.0, 9.0] {
                for (u, s) in [(PI, k), (0.0, -k), (PI, -k)] {
                    assert_eq!(
                        read(cell_about(u, s * eps, 1e-3)),
                        CellRegion::Outside,
                        "half-angle {angle}, {pose:?}: at azimuth {u}, {s} ε up"
                    );
                }
            }
            for (cell, want, what) in [
                (
                    cell_about(0.0, 9.0 * eps, 1e-3),
                    CellRegion::Undecided,
                    "9 ε up the sector",
                ),
                (
                    cell_about(0.0, 30.0 * eps, 1e-3),
                    CellRegion::Inside,
                    "30 ε up the sector",
                ),
                (
                    cell_about(1.0, 5.0 * eps, 1e-2),
                    CellRegion::Undecided,
                    "across a ruling",
                ),
                (
                    cell_about(1.0, 0.6 * eps, 0.1),
                    CellRegion::Undecided,
                    "across it within ε",
                ),
                (
                    cell_about(PI, 0.6 * eps, 0.1),
                    CellRegion::Undecided,
                    "within ε, off it",
                ),
                (
                    ((3.0, 3.2), (-0.5 * eps, 0.5 * eps)),
                    CellRegion::Undecided,
                    "about the apex",
                ),
            ] {
                assert_eq!(read(cell), want, "half-angle {angle}, {pose:?}: {what}");
            }
        }
    }
}

/// **A cell whose ball holds the apex is placed on no side**: a cap that
/// holds its apex with no vertex there, so no stop keeps a cell off it. A cell
/// that runs over the apex from the other nappe has its middle off the cap and
/// part of the cap in it. Beside it on that nappe a cell clear of the apex is
/// `Outside`. Red if the ball is not asked.
#[test]
fn a_cell_over_a_cones_apex_is_placed_nowhere() {
    let eps = band().zero();
    for angle in [0.5, FRAC_PI_4] {
        let (cap, face) = crate::test_support_fixtures::cone_cap(angle, 1.0, tol());
        for (v, want) in [
            ((-8.0, 0.5), CellRegion::Undecided),
            ((-8.0, 0.0), CellRegion::Undecided),
            ((-5.01, -5.0), CellRegion::Outside),
            ((5.0, 5.01), CellRegion::Undecided),
            ((30.0, 30.03), CellRegion::Inside),
        ] {
            let d = 0.75 / angle.cos();
            let slants = (v.0 * eps - d, v.1 * eps - d);
            assert_eq!(
                cell_region(&cap, face, (0.3, 0.301), slants, band()),
                want,
                "half-angle {angle}, slants {v:?} ε"
            );
        }
    }
}

/// **The apex is a stop by its vertex where no edge there is one**: a cap whose
/// only edge to the apex runs both ways, as a cone's wrap seam does, and the
/// same cap with that edge taken away and its vertex left in the face alone. A
/// cell of the other nappe whose ball does not hold the apex, and comes nearer
/// it than the vertex's error, is undecided, and one that stays past that is
/// `Outside`. The error is the edge's certified one, and the band's top at the
/// vertex alone. Red if a vertex is no stop.
#[test]
fn a_vertex_at_a_cones_apex_is_a_stop_where_no_edge_there_is_one() {
    use crate::cell_region::{BoundaryStop, StopError};
    use geom_core::test_support::RawEnds as _;
    let apex = Point3::origin();
    for alone in [false, true] {
        let (mut cap, face) = crate::test_support_fixtures::cone_cap(0.2, 1.0, tol());
        let outer = cap.get_face(face).unwrap().outer;
        let crate::LoopBoundary::Cycle { first } = cap.get_loop(outer).unwrap().boundary else {
            unreachable!("a rim of two arcs")
        };
        let site = MevSite::Fan {
            he1: first,
            he2: first,
        };
        let seam = cap.mev_line(site, apex, tol()).unwrap();
        if alone {
            cap.kemr(seam.he_plus, seam.he_minus).unwrap();
        }
        crate::pcurves::mint_pcurves(&mut cap, tol()).unwrap();
        let stops = lift_boundary(&cap, face, band());
        let at_the_apex = stops.iter().find_map(|stop| match stop {
            BoundaryStop::Vertex(p, error) if p.z.hi() < 1e-9 => Some(*error),
            _ => None,
        });
        let error = match at_the_apex.expect("the apex is a vertex") {
            StopError::Certified(error) => error,
            StopError::Band => band().escalate(),
        };
        assert_eq!(error >= band().escalate(), alone, "{error:e}");
        for (near, want) in [(0.5, CellRegion::Undecided), (1.2, CellRegion::Outside)] {
            let d = 0.75 / 0.2f64.cos();
            let slants = (-(near + 8.0) * error - d, -near * error - d);
            assert_eq!(
                cell_region(&cap, face, (0.3, 0.301), slants, band()),
                want,
                "the vertex alone {alone}, {near} of its error off"
            );
        }
    }
}

/// **A cell beside the apex whose height over it does not say its nappe is
/// placed nowhere**: on a cone so flat that 9 `ε` up the slant is a tenth of
/// `ε` up the axis, a cell of either nappe across the axis from the sector, and
/// the one as far down the other nappe under it. On a steeper cone each is
/// `Outside`. Red if the nappe is read by the bare sign of that height.
#[test]
fn a_cell_beside_a_flat_cones_apex_is_placed_only_where_its_height_says_the_nappe() {
    let eps = band().zero();
    for (angle, want) in [
        (FRAC_PI_2 - 0.01, CellRegion::Undecided),
        (FRAC_PI_2 - 0.3, CellRegion::Outside),
    ] {
        let patch = Patch {
            kind: Kind::Cone(angle),
            pose: Pose::turned(),
            u: (-1.0, 1.0),
            v: (0.0, 1.0),
        };
        let (body, [face, _]) = patch.body::<f64>();
        for (u, s) in [(PI, 9.0), (0.0, -9.0), (PI, -9.0)] {
            let (u, v) = cell_about(u, s * eps, 1e-3);
            let d = 0.75 / angle.cos();
            let v = (v.0 - d, v.1 - d);
            assert_eq!(
                cell_region(&body, face, u, v, band()),
                want,
                "half-angle {angle}, slants {v:?}"
            );
        }
    }
}

/// **No cell that holds part of a face is placed off it, however near the
/// apex**: random cells within 20 `ε` of the apex of random cones, on both
/// nappes, against the sector and against the rest of its nappe. The other
/// nappe is in neither face, as it is past the band of the apex. The cone is
/// stored with the sector on its opening nappe and on its mirror one, held at its
/// apex and at a circle, in the room and near a kilometre off.
///
/// Whether a cell holds part of a face is read on the chart, with no margin:
/// the sector is a rectangle of it. Red if a ruling that ends at the apex is not
/// asked. The ball is [`a_cell_over_a_cones_apex_is_placed_nowhere`]'s to hold,
/// the nappe [`door_rows`]', and that cells here are placed at all
/// [`a_cell_beside_a_cones_apex_is_placed_off_its_face_on_either_nappe`]'s.
#[test]
fn no_cell_beside_a_cones_apex_that_holds_its_face_is_placed_off_it() {
    let eps = band().zero();
    let mut rng = test_utils::fuzz::start("beside_a_cones_apex");
    let mut built = 0;
    // Whether two spans of azimuth overlap, and whether the second holds the
    // first, a turn apart or not.
    let turned = |(a, b): (f64, f64)| {
        (-2..=2).map(move |k| (a + TAU * f64::from(k), b + TAU * f64::from(k)))
    };
    let meets = |a, b: (f64, f64)| turned(a).any(|a| a.0 < b.1 && b.0 < a.1);
    let within = |a, b: (f64, f64)| turned(a).any(|a| b.0 <= a.0 && a.1 <= b.1);
    for case in 0..24 {
        let far = if case % 3 == 0 { 900.0 } else { 1.0 };
        let patch = Patch {
            kind: Kind::Cone(rng.range(0.2, 1.5)),
            pose: Pose {
                o: Point3::new(
                    rng.range(-far, far),
                    rng.range(-far, far),
                    rng.range(-far, far),
                ),
                ..[Pose::as_built(), Pose::turned()][case / 2 % 2]
            },
            u: (-rng.range(0.1, 3.0), rng.range(0.1, 3.0)),
            v: (0.0, 1.0),
        };
        let stored = Stored {
            mirror: case % 2 == 0,
            held: (case % 4 > 1).then(|| rng.log_uniform(1e-2, 2.0)),
        };
        let Some((body, [sector, rest])) =
            bounded_on(stored.surface::<f64>(&patch), &patch.sides())
        else {
            continue;
        };
        built += 1;
        let read = |face, us, vs| {
            let (u, v) = stored.cell(&patch, us, vs);
            cell_region(&body, face, u, v, band())
        };
        for face in [sector, rest] {
            let (u, v) = cell_about(rng.range(-PI, PI), -1e4 * eps, 1e-3);
            assert_eq!(
                read(face, u, v),
                CellRegion::Outside,
                "{patch:?}, {stored:?}: the other nappe, past the band"
            );
        }
        for _ in 0..40 {
            let (u, s) = (rng.range(-PI, PI), rng.range(-20.0, 20.0) * eps);
            let (du, ds) = (rng.range(0.0, 0.6), rng.range(0.0, 1.2) * s.abs());
            let (us, vs) = ((u - du, u + du), (s - ds, s + ds));
            let held = vs.1 > 0.0 && meets(us, patch.u);
            let free = vs.1 > 0.0 && !within(us, patch.u);
            for (face, part, what) in [(sector, held, "the sector"), (rest, free, "the rest")] {
                assert!(
                    read(face, us, vs) != CellRegion::Outside || !part,
                    "{patch:?}, {stored:?}: the cell {us:?} × {vs:?} holds part of {what} and is \
                     placed off it, {}",
                    test_utils::fuzz::replay()
                );
            }
        }
    }
    assert!(built > 0, "no patch was built");
}

/// The face of `surface` bounded by `sides` in turn, and the rest of it, every
/// edge the surface's intersection with its side's plane. `None` where an
/// edge's certificate stalls at the rounding of a place far off.
fn bounded_on<T: geom_core::Decide + crate::props::AtRestPolicy>(
    surface: Surface<T>,
    sides: &[Side],
) -> Option<(Body<T>, [FaceKey; 2])> {
    let f = T::from_f64;
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(sides[0].ends[0].map(f), FaceSense::ALONG)
        .unwrap();
    let carrier = body.add_surface(surface);
    body.set_face_surface(
        seed.face,
        FaceSurface::Shared {
            key: carrier,
            sense: FaceSense::ALONG,
        },
    )
    .unwrap();
    // A side's plane is minted beside the op that uses it: a surface
    // nothing uses yet is an orphan to every op between.
    let spec = |body: &mut Body<T>, s: &Side| {
        let (o, n, u) = s.plane;
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(o.map(f), n.map(f), u.map(f)),
        });
        s.spec(SurfacePair::new(carrier, plane))
    };
    let (last, open) = sides.split_last().unwrap();
    let (mut first, mut site) = (
        None,
        MevSite::Lone {
            r#loop: seed.r#loop,
        },
    );
    let mut end = None;
    for s in open {
        let spec = spec(&mut body, s);
        let e = body.mev(site, s.ends[1].map(f), spec, tol()).ok()?;
        first.get_or_insert(e.he_plus);
        end = Some(e.he_minus);
        site = MevSite::Fan {
            he1: e.he_minus,
            he2: e.he_minus,
        };
    }
    let last = spec(&mut body, last);
    let rest = body
        .lifting_rechart_refusals_for_tests(|body| {
            body.mef(
                MefSite::Chords {
                    he1: end.unwrap(),
                    he2: first.unwrap(),
                },
                last,
                FaceSurface::Shared {
                    key: carrier,
                    sense: FaceSense::ALONG,
                },
                tol(),
            )
        })
        .ok()?
        .face;
    Some((body, [seed.face, rest]))
}

/// **How a row stores a cone's patch**: its axis up the patch's nappe or down
/// the other, so that the patch is on the mirror nappe, and held at the apex or
/// at a circle this wide.
#[derive(Clone, Copy, Debug)]
struct Stored {
    mirror: bool,
    held: Option<f64>,
}

impl Stored {
    fn surface<T: geom_core::Decide + crate::props::AtRestPolicy>(self, of: &Patch) -> Surface<T> {
        let Kind::Cone(angle) = of.kind else {
            unreachable!("a cone's patch")
        };
        let f = T::from_f64;
        let up = if self.mirror { -of.pose.z } else { of.pose.z };
        let about = |o: Point3<f64>| geom::Frame::new(o.map(f), up.map(f), of.pose.x.map(f));
        let slope = geom::ConeSlope::fixture_half_angle(f(angle));
        Surface::Cone(match self.held {
            None => geom::Cone::at_apex(about(of.pose.o), slope),
            Some(r) => geom::Cone::at_circle(
                about(of.pose.o + up * (r / angle.tan())),
                geom::Radius::fixture(f(r), tol()),
                slope,
            ),
        })
    }

    /// The stored chart's cell at the patch's `us` by `vs`.
    fn cell(self, of: &Patch, us: (f64, f64), vs: (f64, f64)) -> ((f64, f64), (f64, f64)) {
        let Kind::Cone(angle) = of.kind else {
            unreachable!("a cone's patch")
        };
        let from = self.held.map_or(0.0, |r| r / angle.sin());
        let (us, vs) = if self.mirror {
            ((PI - us.1, PI - us.0), (-vs.1, -vs.0))
        } else {
            (us, vs)
        };
        (us, (vs.0 - from, vs.1 - from))
    }
}

/// A set of a carrier read about a piece, and the face it is asked of.
struct Asked<'a> {
    patch: &'a Patch,
    /// The face, and whether it is the rectangle or the rest.
    face: (&'a Body<f64>, FaceKey, bool),
    edge: Leaving,
    len: f64,
    within: f64,
    uv: (f64, f64),
}

impl Asked<'_> {
    /// Where the set is placed, and how many of `tries` points sampled in
    /// the piece's balls and put on the carrier lie in it: each read
    /// against the rectangle by its closed form, and on the placed side.
    fn sampled(
        &self,
        rng: &mut test_utils::fuzz::Rng,
        tries: usize,
        what: &str,
    ) -> (CellRegion, usize) {
        let Self {
            patch,
            face: (body, face, inside),
            edge,
            len,
            within,
            uv,
        } = self;
        let got = placed((body, *face), edge, *len, *within, *uv);
        let holds = match got {
            CellRegion::Undecided => return (got, 0),
            CellRegion::Inside => *inside,
            CellRegion::Outside => !*inside,
        };
        let mut read = 0;
        for _ in 0..tries {
            let c = edge.at(rng.range(0.0, *len));
            let d = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            let (u, v) = patch.chart(c + d * *within);
            let y = patch.jet(u, v).0;
            if (y - c).norm() > *within {
                continue;
            }
            read += 1;
            assert_eq!(
                patch.holds(y),
                holds,
                "{what}: {got:?} on {patch:?}, {edge:?} over {len:e} at {within:e}: {y:?} at \
                 {:?}; {}",
                patch.chart(y),
                test_utils::fuzz::replay()
            );
        }
        (got, read)
    }
}

/// **No carrier point within a placed set's reach lies on the other
/// side**: each point is sampled in the piece's ball, put on the carrier,
/// and read against the face by its closed form. Over random pieces at
/// every scale from the band to the face, beside a side, a corner or the
/// middle of a rectangle on each carrier and of two caps, a sphere's that
/// holds its pole and a cone's that holds its apex.
///
/// Before them, sets written down, each placed on its own side: one inside
/// each rectangle and one outside it, one over the sphere cap's pole, and
/// three belts round the cone cap, each about a piece near the axis whose
/// ball reaches the far side of the nappe. Red there where the kernel
/// decides nothing.
#[test]
fn no_sampled_point_of_a_placed_set_lies_across_the_trim() {
    use CellRegion::{Inside, Outside};
    let mut rng = test_utils::fuzz::start("surface_stratum_sampled");
    let polar = Patch {
        v: (0.5, FRAC_PI_2),
        ..SPHERE
    };
    let tipped = Patch {
        v: (0.0, 1.5),
        ..CONE
    };
    let inner = Patch {
        v: (PI - 0.5, PI + 0.5),
        kind: Kind::Torus(0.3, 0.2),
        ..SPHERE
    };
    // A cap's azimuths are the whole turn: its patch has no body of its own.
    let bowl = Patch {
        u: (-PI, PI),
        v: (-FRAC_PI_2, 0.5_f64.asin()),
        ..SPHERE
    };
    let nappe = Patch {
        u: (-PI, PI),
        v: (0.0, 1.0 / 0.5_f64.cos()),
        ..CONE
    };
    let (cap, pole_face) = crate::test_support_fixtures::sphere_cap(0.5, tol());
    let (cone, tip) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());

    let over = bowl.leaving((0.3, -FRAC_PI_2 + 0.01), -FRAC_PI_2, 0.0, None);
    let set = Asked {
        patch: &bowl,
        face: (&cap, pole_face, true),
        edge: over,
        len: 0.02,
        within: 0.05,
        uv: bowl.chart(over.at(0.015)),
    };
    let (got, read) = set.sampled(&mut rng, 400, "over the pole");
    assert!(got == Inside && read > 0, "over the pole: {got:?}, {read}");
    for (x, h, len, within) in [
        (0.02, 0.35, 1e-4, 0.25),
        (0.02, 0.35, 1e-4, 0.3),
        (0.02, 0.8, 1e-4, 0.5),
    ] {
        let edge = Leaving {
            p: Point3::new(x, 0.0, h),
            t: Vec3::unit_z(),
            c: None,
        };
        let middle = h + 0.5 * len;
        let far = Point3::new(-middle * 0.5_f64.tan(), 0.0, middle);
        assert!(
            (far - edge.at(0.5 * len)).norm() < within,
            "a belt holds the far side at its middle's height"
        );
        let set = Asked {
            patch: &nappe,
            face: (&cone, tip, true),
            edge,
            len,
            within,
            uv: (0.3, middle / 0.5_f64.cos()),
        };
        let what = format!("a belt at {h}, reach {within}");
        let (got, read) = set.sampled(&mut rng, 400, &what);
        assert!(got == Inside && read > 0, "{what}: {got:?}, {read}");
    }

    let turned = [SPHERE, polar, TORUS, inner, CONE, tipped].map(|p| posed(p, Pose::turned()));
    let mut faces = Vec::new();
    for patch in turned {
        let (body, [face, rest]) = patch.body::<f64>();
        let rest = (!matches!(patch.kind, Kind::Cone(_))).then_some(rest);
        faces.push((patch, body, face, rest));
    }
    for (patch, body, face, _) in &faces {
        let ((u0, u1), (v0, v1)) = (patch.u, patch.v);
        let vm = 0.5 * (v0 + v1);
        for (u, want) in [(0.5 * (u0 + u1), Inside), (u1 + 0.3, Outside)] {
            let edge = patch.leaving((u, vm), FRAC_PI_2, 0.0, None);
            let set = Asked {
                patch,
                face: (body, *face, true),
                edge,
                len: 1e-3,
                within: 1e-2,
                uv: patch.chart(edge.at(5e-4)),
            };
            let (got, read) = set.sampled(&mut rng, 40, "at a rectangle's middle, or past it");
            assert!(got == want && read > 0, "{patch:?} at {u}: {got:?}, {read}");
        }
    }
    faces.push((bowl, cap, pole_face, None));
    faces.push((nappe, cone, tip, None));

    for (patch, body, face, rest) in &faces {
        let surface = geom_core::scalar_map::Reads::read_brackets(&patch.surface::<f64>());
        // Pieces placed inside and outside the face asked, and points read.
        let mut counts = [0usize; 3];
        for k in 0..test_utils::fuzz::scaled(45) {
            let pick = |rng: &mut test_utils::fuzz::Rng, (a, b): (f64, f64)| {
                let off = rng.log_uniform(1e-9, 0.3) * if rng.below(3) == 0 { -1.0 } else { 1.0 };
                match rng.below(3) {
                    0 => a + off,
                    1 => b - off,
                    _ => rng.range(a, b),
                }
            };
            let uv = (pick(&mut rng, patch.u), pick(&mut rng, patch.v));
            if matches!(patch.kind, Kind::Cone(_)) && uv.1 <= 0.0
                || matches!(patch.kind, Kind::Sphere(_)) && uv.1.abs() >= FRAC_PI_2
            {
                continue;
            }
            let bend = (rng.below(2) == 0).then(|| rng.log_uniform(0.02, 1.0));
            let sine = if rng.below(2) == 0 {
                0.0
            } else {
                rng.range(-0.9, 0.9)
            };
            let edge = patch.leaving(uv, rng.range(0.0, TAU), sine, bend);
            let len = rng.log_uniform(1e-9, 0.3).min(bend.unwrap_or(1.0));
            let Some(farthest) = piece_farthest_from_carrier(&surface, &edge.piece(len)) else {
                continue;
            };
            let within = farthest * rng.log_uniform(1.0, 20.0);
            let foot = patch.chart(edge.at(0.5 * len));
            for (face, inside) in [(Some(*face), true), (*rest, false)] {
                let Some(face) = face else { continue };
                let set = Asked {
                    patch,
                    face: (body, face, inside),
                    edge,
                    len,
                    within,
                    uv: foot,
                };
                let (got, read) = set.sampled(&mut rng, 40, &format!("piece {k}"));
                match got {
                    CellRegion::Undecided => {}
                    CellRegion::Inside => counts[0] += 1,
                    CellRegion::Outside => counts[1] += 1,
                }
                counts[2] += read;
            }
        }
        println!(
            "SAMPLED\t{:?}\tinside {}\toutside {}\tpoints {}",
            patch.kind, counts[0], counts[1], counts[2]
        );
    }
}
