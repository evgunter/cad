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

use crate::cell_region::{
    CellRegion, Near, NearPiece, cell_region, lift_boundary, near_region_lifted,
};
use crate::clearance::{Within, head_level, head_on, piece_farthest_from_carrier, piece_off_plane};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::{Body, FaceKey};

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
    Torus(f64, f64),
    Cone(f64),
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
/// latitudes, a torus's tube angles or a cone's slants. A sphere's `v`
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
            Kind::Torus(big, r) => Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(f(big), f(r), tol()),
            },
            Kind::Cone(a) => Surface::Cone {
                frame,
                half_angle: geom::HalfAngle::fixture(f(a)),
            },
        }
    }

    /// The arc of the meridian at `u` from `v0` to `v1`, and its plane.
    fn meridian(&self, u: f64, (v0, v1): (f64, f64)) -> Side {
        let out = self.pose.along([u.cos(), u.sin(), 0.0]);
        let normal = out.cross(self.pose.z);
        let carrier = match self.kind {
            Kind::Cone(_) => None,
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
        let f = T::from_f64;
        let sides = self.sides();
        let mut body = Body::<T>::new();
        let seed = body
            .mvfs(sides[0].ends[0].map(f), FaceSense::ALONG)
            .unwrap();
        let carrier = body.add_surface(self.surface());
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
            let e = body.mev(site, s.ends[1].map(f), spec, tol()).unwrap();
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
            .unwrap()
            .face;
        (body, [seed.face, rest])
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
            carrier: Curve3::circle(c.map(f), n.map(f), geom_core::Size::fixture(f(r)), u.map(f)),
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
                let line = Curve3::line(self.p, geom_core::UnitVec3::held(self.t));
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
    NearPiece::Span(Box::new((curve, (at(a), at(b)))))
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
                let head: Within = head_on(&body, face, &curve, (0.0, 0.05 * per), band()).unwrap();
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
                // The share of its leave the head reaches: `x` from a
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
                let past = share == 1.0 || patch.off(edge.at(got)) >= band().escalate();
                if !(past && got >= 0.999 * share * a - rounding && got <= a * 1.000_01) {
                    short.push(format!(
                        "{what} {r:?} sine {sine}: {got:e} of {a:e} {:?}",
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
    near_region_lifted(
        body,
        face,
        (stored, &surface, &lift_boundary(body, face, band())),
        &Near { piece, within },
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
        let (low, _) = geom_core::CertifiedEnclosure::certified_bracket(off).unwrap();
        assert!(
            0.0 < low && low <= least,
            "{what}: {low:e} from below, {least:e} sampled"
        );
    }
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

/// Reviewer probe: no head runs past where its edge is within the level of
/// the face as trimmed, on random edges beside each patch.
mod review_probe {
    use super::*;

    /// The least distance from `p` to the patch's sides, by sampling and a
    /// local search.
    fn to_sides(patch: &Patch, p: Point3<f64>) -> f64 {
        let ((u0, u1), (v0, v1)) = (patch.u, patch.v);
        let sides: [Box<dyn Fn(f64) -> Point3<f64>>; 4] = [
            Box::new(|f| patch.jet(u0 + (u1 - u0) * f, v0).0),
            Box::new(|f| patch.jet(u0 + (u1 - u0) * f, v1).0),
            Box::new(|f| patch.jet(u0, v0 + (v1 - v0) * f).0),
            Box::new(|f| patch.jet(u1, v0 + (v1 - v0) * f).0),
        ];
        let mut best = f64::INFINITY;
        for side in &sides {
            let d = |f: f64| (side(f.clamp(0.0, 1.0)) - p).norm();
            let n = 96;
            let (mut at, mut least) = (0.0, f64::INFINITY);
            for k in 0..=n {
                let f = f64::from(k) / f64::from(n);
                if d(f) < least {
                    (at, least) = (f, d(f));
                }
            }
            let (mut a, mut b) = ((at - 1.0 / f64::from(n)).max(0.0), (at + 1.0 / f64::from(n)).min(1.0));
            for _ in 0..80 {
                let (m1, m2) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                if d(m1) < d(m2) { b = m2 } else { a = m1 }
            }
            best = best.min(d(0.5 * (a + b)));
        }
        best
    }

    /// The distance from `p` to the patch's face (`rest`: to the rest of
    /// the carrier).
    fn to_face(patch: &Patch, rest: bool, p: Point3<f64>) -> f64 {
        let sides = to_sides(patch, p);
        if patch.holds(p) != rest {
            patch.off(p).min(sides)
        } else {
            sides
        }
    }

    /// The cases the fuzz flagged, read again with the oracle's search held
    /// to the side.
    #[test]
    fn review_replay_flagged_heads() {
        let level = head_level(band());
        let polar = Patch { v: (0.5, FRAC_PI_2), ..SPHERE };
        let tipped = Patch { v: (0.0, 1.5), ..CONE };
        let fat = Patch { kind: Kind::Torus(1.0, 0.9), ..SPHERE };
        let inner = Patch { kind: Kind::Torus(1.0, 0.9), v: (2.6, 3.6), ..SPHERE };
        let cases: Vec<(&str, bool, u8, f64, f64, f64, f64, Option<f64>, f64, f64)> = vec![
            ("polar", false, 0, 0.744822771121121, 1.5707963267948966, 3.041751283306959, -4.276529230757919e-06_f64, None, -2.812514008555693e-09, 0.006854908239648525),
            ("polar", true, 0, 0.4460318497704489, 1.5707963267948966, -1.7504140420697065, -1.7040001902025986e-06_f64, None, -0.0, 0.019894798161018037),
            ("polar", false, 0, 0.6906251347329757, 1.5707963267948966, 3.1323346109064487, -3.6101336617804735e-05_f64, None, -6.537658735283774e-10, 2.457772428031734e-06),
            ("polar", false, 0, 0.2615454183962814, 1.5706699741495849, -0.0661841276626971, -9.56113037231847e-07_f64, Some(1.0), 0.0, 0.016990528430116895),
            ("polar", true, 1, 0.09161740465506657, 1.5707963267948966, -0.6020174684654567, 0.008927837728540415_f64, Some(1.0), -2.496064161165692e-09, 0.00030473165319316344),
            ("polar", false, 1, 1.0542543162798117, 1.5707963267948966, -0.032923672388718316, 1.4768861203049986e-10_f64, Some(1.0), 6.044670738163343e-09, 0.0084788396955005),
            ("polar", false, 1, 0.25000918085786444, 1.5707963267948966, -3.0885026750259845, 2.2465326867911559e-07_f64, Some(0.0274000011071534), 4.948895717232865e-09, 2.707717113417291e-06),
            ("polar", false, 1, 0.3054466438384424, 1.5707963098755726, 1.0458791363146531, 2.3509207765084686e-08_f64, None, -3.8481235598461483e-10, 2.0195104409663804e-06),
            ("torus", false, 1, 1.2499743765653877, 0.7499999927774519, 2.543168256534017, -2.3809842525005396e-10_f64, None, -6.813222781168596e-09, 0.013119711436873445),
            ("tipped", false, 1, 0.2500000761243577, 1.4999899187675536, 2.161681717633477, -2.0103793825173887e-10_f64, Some(1.0), 0.0, 2.0448455046419783e-06),
            ("tipped", false, 1, 1.2500000025706728, 1.4999943042323214, -2.455208207421129, 6.511997066823409e-05_f64, Some(1.0), -7.248897706325703e-09, 0.006788413997411338),
            ("fat torus", true, 1, 1.2497443272248325, -0.24999999923717908, -1.127204737213754, -1.812056170926563e-08_f64, Some(1.0), -7.235489094835812e-09, 0.0002589755268147054),
            ("inner", false, 0, 1.2498786439770109, 3.5999999468740413, 0.5960744001171125, 8.147472024596823e-08_f64, None, -9.254349759769754e-10, 0.1302934018461268),
            ("inner", true, 1, 1.2499704508935519, 2.599999984862936, 1.5613917187869317, -2.18067349280982e-09_f64, None, -2.2890647936545232e-09, 1.221565550167567),
        ];
        let mut bad = 0;
        for (what, rest, pose, u, v, phi, sine, r, lift, len) in cases {
            let patch = match what { "polar" => polar, "torus" => TORUS, "tipped" => tipped, "fat torus" => fat, "inner" => inner, _ => unreachable!() };
            let patch = posed(patch, if pose == 0 { Pose::as_built() } else { Pose::turned() });
            let (body, [face, rest_face]) = patch.body::<f64>();
            let mut edge = patch.leaving((u, v), phi, sine.abs(), r);
            let (_, [_, _, n]) = patch.jet(u, v);
            edge.p = edge.p + n * lift;
            if let Some((c, back, r)) = edge.c {
                edge.c = Some((c + n * lift, back, r));
            }
            if sine < 0.0 && edge.c.is_none() {
                edge.t = edge.t - n * (2.0 * edge.t.dot(n));
            }
            let (curve, per) = edge.curve();
            let which = if rest { rest_face } else { face };
            let head = head_on(&body, which, &curve, (0.0, len * per), band()).unwrap();
            let got = head.reached / per;
            let d = |s: f64| to_face(&patch, rest, edge.at(s));
            let mut worst = (0.0_f64, 0.0);
            for k in 0..=2000 {
                let s = got * f64::from(k) / 2000.0;
                if d(s) > worst.0 {
                    worst = (d(s), s);
                }
            }
            let over = worst.0 > level * (1.0 + 1e-6) + 1e-14;
            bad += usize::from(over);
            println!(
                "REPLAY {what} rest={rest} pose={pose} uv=({u}, {v}): head {got:e}, worst {:e} at {:e} ({:.4} of the level){}",
                worst.0, worst.1, worst.0 / level, if over { "  OVER" } else { "" }
            );
        }
        assert_eq!(bad, 0, "heads past the face");
    }

    #[test]
    fn review_no_head_runs_past_the_face_as_trimmed() {
        let mut rng = test_utils::fuzz::start("review_head_sound");
        let replay = test_utils::fuzz::replay();
        let level = head_level(band());
        let polar = Patch { v: (0.5, FRAC_PI_2), ..SPHERE };
        let tipped = Patch { v: (0.0, 1.5), ..CONE };
        let fan = Patch { u: (-1.4, 1.4), ..tipped };
        let fat = Patch { kind: Kind::Torus(1.0, 0.9), ..SPHERE };
        let inner = Patch { kind: Kind::Torus(1.0, 0.9), v: (2.6, 3.6), ..SPHERE };
        let patches = [
            ("sphere", SPHERE), ("polar", polar), ("torus", TORUS), ("cone", CONE),
            ("tipped", tipped), ("fan", fan), ("fat torus", fat), ("inner", inner),
        ];
        let (mut asked, mut crossed, mut bad, mut short) = (0, 0, Vec::new(), 0);
        let mut panics: Vec<String> = Vec::new();
        let mut worst_short: Vec<String> = Vec::new();
        for (what, patch) in patches {
            for pose in [Pose::as_built(), Pose::turned()] {
                let patch = posed(patch, pose);
                let (body, [face, rest_face]) = patch.body::<f64>();
                let cone = matches!(patch.kind, Kind::Cone(_));
                let (mut in_heads, mut dearest) = (0.0_f64, (0.0_f64, String::new()));
                let began = std::time::Instant::now();
                for _ in 0..test_utils::fuzz::scaled(24) {
                    let rest = !cone && rng.below(3) == 0;
                    // A start on or near a side, or anywhere about the patch.
                    let pick = |rng: &mut test_utils::fuzz::Rng, (lo, hi): (f64, f64)| {
                        match rng.below(4) {
                            0 => lo + rng.range(-1.0, 1.0) * rng.log_uniform(1e-9, 0.2),
                            1 => hi + rng.range(-1.0, 1.0) * rng.log_uniform(1e-9, 0.2),
                            _ => rng.range(lo - 0.2, hi + 0.2),
                        }
                    };
                    let (u, mut v) = (pick(&mut rng, patch.u), pick(&mut rng, patch.v));
                    if matches!(patch.kind, Kind::Sphere(_)) {
                        v = v.clamp(-FRAC_PI_2, FRAC_PI_2);
                    }
                    if cone && rng.below(6) == 0 {
                        v = rng.range(-1.0, 1.0) * rng.log_uniform(1e-10, 1e-2);
                    }
                    let phi = match rng.below(4) {
                        0 => [0.0, FRAC_PI_2, PI, -FRAC_PI_2][rng.below(4)]
                            + rng.range(-1.0, 1.0) * rng.log_uniform(1e-9, 0.1),
                        _ => rng.range(-PI, PI),
                    };
                    let sine = rng.range(-1.0, 1.0).signum() * rng.log_uniform(1e-10, 0.3);
                    let r = match rng.below(4) {
                        0 => Some(rng.log_uniform(0.02, 3.0)),
                        1 => Some(1.0),
                        _ => None,
                    };
                    let mut edge = patch.leaving((u, v), phi, sine.abs(), r);
                    // Lifted off the carrier by part of the level, either way.
                    let (_, [_, _, n]) = patch.jet(u, v);
                    let lift = rng.range(-1.0, 1.0) * level * [0.0, 0.3, 0.9][rng.below(3)];
                    edge.p = edge.p + n * lift;
                    if let Some((c, back, r)) = edge.c {
                        edge.c = Some((c + n * lift, back, r));
                    }
                    if sine < 0.0 && edge.c.is_none() {
                        // Into the carrier instead.
                        let t = edge.t - n * (2.0 * edge.t.dot(n));
                        edge.t = t;
                    }
                    let len = rng.log_uniform(1e-6, 2.0);
                    let (curve, per) = edge.curve();
                    let which = if rest { rest_face } else { face };
                    let case = format!("{what} rest={rest} pose={pose:?} uv=({u}, {v}) phi={phi} sine={sine} r={r:?} lift={lift:e} len={len}");
                    let t0 = std::time::Instant::now();
                    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        head_on(&body, which, &curve, (0.0, len * per), band())
                    }));
                    let took = t0.elapsed().as_secs_f64();
                    in_heads += took;
                    if took > dearest.0 {
                        dearest = (took, case.clone());
                    }
                    let head = match read {
                        Ok(Ok(head)) => head,
                        Ok(Err(_)) => continue,
                        Err(_) => {
                            panics.push(case);
                            continue;
                        }
                    };
                    asked += 1;
                    let got = head.reached / per;
                    let d = |s: f64| to_face(&patch, rest, edge.at(s));
                    // Every point up to the head's end is within the level.
                    let mut worst = (0.0_f64, 0.0);
                    for k in 0..=100 {
                        let s = got * f64::from(k) / 100.0;
                        if d(s) > worst.0 {
                            worst = (d(s), s);
                        }
                    }
                    for k in 0..40 {
                        let s = got * (1.0 - 0.5_f64.powi(k));
                        if d(s) > worst.0 {
                            worst = (d(s), s);
                        }
                    }
                    let in_face = |s: f64| patch.holds(edge.at(s)) != rest;
                    if got > 0.0 && (0..=50).any(|k| in_face(got * f64::from(k) / 50.0) != in_face(0.0)) {
                        crossed += 1;
                    }
                    if got > 0.0 && worst.0 > level * (1.0 + 1e-6) + 1e-14 {
                        bad.push(format!(
                            "{what} rest={rest} pose={pose:?} uv=({u}, {v}) phi={phi} sine={sine} r={r:?} lift={lift:e} len={len}: head {got:e}, {:e} off at {:e} ({:?})",
                            worst.0, worst.1, head.stop
                        ));
                    }
                    let _ = began;
                    // A head that ends inside the band, before the edge's end.
                    if got < len * 0.999 && d(got) < band().escalate() && d(0.0) <= level {
                        // its true leave, walked
                        short += 1;
                        if worst_short.len() < 12 {
                            worst_short.push(format!(
                                "{what} rest={rest} uv=({u:.4}, {v:.4}) phi={phi:.4} sine={sine:e} r={r:?} lift={lift:e}: head {got:e} of {len:e}, {:e} off there ({:?})",
                                d(got), head.stop
                            ));
                        }
                    }
                }
                println!(
                    "{what}: {:.1} s in heads of {:.1} s; dearest {:.2} s: {}; asked {asked} bad {} panics {}",
                    in_heads, began.elapsed().as_secs_f64(), dearest.0, dearest.1, bad.len(), panics.len()
                );
            }
        }
        println!("asked {asked}, crossed the trim {crossed}, ended inside the band {short}, panicked {}", panics.len());
        for s in &panics {
            println!("  PANIC: {s}");
        }
        for s in &worst_short {
            println!("  short: {s}");
        }
        assert!(bad.is_empty(), "{} heads past the face; {replay}: {bad:#?}", bad.len());
    }
}

macro_rules! REACHED { ($e:expr) => { { let w: Within = $e.unwrap(); (w.reached, w.stop) } }; }

/// Reviewer probe: heads over a fixed grid, printed, to compare trees.
mod review_compare {
    use super::*;

    #[test]
    fn review_compare_heads() {
        let level = head_level(band());
        let polar = Patch { v: (0.5, FRAC_PI_2), ..SPHERE };
        let wedge = Patch { u: (-1.4, 1.4), ..polar };
        let tipped = Patch { v: (0.0, 1.5), ..CONE };
        let fan = Patch { u: (-1.4, 1.4), ..tipped };
        let seamed = Patch { u: (2.8, 3.8), ..SPHERE };
        let seamed_torus = Patch { u: (2.8, 3.8), v: (2.6, 3.6), ..TORUS };
        let seamed_cone = Patch { u: (2.8, 3.8), ..CONE };
        let rows: Vec<(&str, Patch, Vec<(f64, f64)>)> = vec![
            ("sphere", SPHERE, vec![(0.25, -0.25), (1.25, 0.75), (0.75, 0.25), (0.75, -0.25), (0.75, -0.25 + 3e-8), (0.75, -0.25 + 3e-7)]),
            ("polar", polar, vec![(0.25, 0.5), (0.75, FRAC_PI_2), (0.75, 1.2)]),
            ("wedge", wedge, vec![(0.0, FRAC_PI_2)]),
            ("torus", TORUS, vec![(0.25, -0.25), (1.25, 0.75), (0.75, 0.25), (0.75, -0.25 + 3e-8)]),
            ("cone", CONE, vec![(0.25, 0.5), (1.25, 1.5), (0.75, 1.0), (0.75, 0.5 + 3e-8), (0.25 + 3e-8, 1.0)]),
            ("tipped", tipped, vec![(1.25, 1.5), (0.25, 0.0), (0.75, 1e-3)]),
            ("fan", fan, vec![(0.0, 0.0), (0.7, 0.0)]),
            ("seamed sphere", seamed, vec![(2.8, -0.25), (3.8, 0.75), (PI, 0.25), (PI - 1e-9, 0.25)]),
            ("seamed torus", seamed_torus, vec![(2.8, 2.6), (3.8, 3.6), (PI, PI), (3.3, PI + 1e-9)]),
            ("seamed cone", seamed_cone, vec![(2.8, 0.5), (PI, 1.0), (3.8, 1.5)]),
        ];
        for (what, patch, places) in rows {
            for (k, pose, r) in [(0, Pose::as_built(), None), (1, Pose::turned(), Some(0.05))] {
                let patch = posed(patch, pose);
                let (body, [face, _]) = patch.body::<f64>();
                for &(u, v) in &places {
                    for phi in [0.0, FRAC_PI_4, FRAC_PI_2, -3.0 * FRAC_PI_4, 0.1] {
                        for sine in [1e-6_f64, 0.1, 0.5, 0.8, -1e-3, -0.5] {
                            {
                                let mut edge = patch.leaving((u, v), phi, sine.abs(), r);
                                if sine < 0.0 {
                                    // The concave side: mirrored in the tangent plane.
                                    let (_, [_, _, n]) = patch.jet(u, v);
                                    let flip = |w: Vec3<f64>| w - n * (2.0 * w.dot(n));
                                    edge.t = flip(edge.t);
                                    if let Some((c, back, r)) = edge.c {
                                        edge.c = Some((edge.p + flip(c - edge.p), flip(back), r));
                                    }
                                }
                                let (curve, per) = edge.curve();
                                let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                    REACHED!(head_on(&body, face, &curve, (0.0, 0.05 * per), band()))
                                }));
                                let Ok((got, stop)) = read else {
                                    println!("HEAD {what}|{k}|{u}|{v}|{phi:.4}|{sine:e}|{}| PANIC", r.is_some());
                                    continue;
                                };
                                let got = got / per;
                                // its leave, by the patch's own form where the feet stay in it
                                let off = patch.off(edge.at(got));
                                let holds = patch.holds(edge.at(got));
                                println!(
                                    "HEAD {what}|{k}|{u}|{v}|{phi:.4}|{sine:e}|{}| {got:.6e} off={off:.3e} holds={holds} lvl={:.2} {stop:?}",
                                    r.is_some(), off / level
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
