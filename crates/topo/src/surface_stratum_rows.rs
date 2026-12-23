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

use crate::cell_region::{CellRegion, Near, NearPiece, lift_boundary, near_region_lifted};
use crate::clearance::{Within, head_level, head_on, piece_farthest_from_carrier};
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
/// pole among them), a line as
/// built and a circle of radius `0.05` turned, at sines 0.1, 0.5 and
/// 0.85.
///
/// Up to a sine of 0.5 each head reaches its leave. At 0.85 the edge
/// rises close beside the corner's sides. Let `x` be the ratio of its
/// distance from the carrier to its distance from a side. The side's own
/// stratum holds the head until the edge is `(K + 1)ε` from the side, so
/// `x(K + 1)ε` from the carrier. The set about a piece there clears the
/// side by its error, `ε`, where `(K + 1)(1 − x) > 1`. Where it does
/// not, `x ≥ K/(K + 1)`: the edge already stands `K·ε` off the face, and
/// the rest begins past the band.
///
/// Red where a face on any of the three carriers is not read (the head
/// ends at the corner's reach, inside the band at a half), its station is
/// placed at the band and not at the trim's error, or a foot near a pole
/// names no station.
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
    ];
    let mut short = Vec::new();
    for (what, patch, corner, phi) in rows {
        for (pose, r) in [(Pose::as_built(), None), (Pose::turned(), Some(0.05))] {
            let patch = posed(patch, pose);
            let (body, [face, _]) = patch.body::<T>();
            for sine in [0.1, 0.5, 0.85] {
                {
                    let edge = patch.leaving(corner, phi, sine, r);
                    let (curve, per) = edge.curve();
                    let head: Within =
                        head_on(&body, face, &curve, (0.0, 0.05 * per), band()).unwrap();
                    // The leave: the first length where the edge stands
                    // the level off the carrier, its feet in the face.
                    let (mut a, mut b) = (0.0, 4.0 * level / sine);
                    for _ in 0..80 {
                        let m = 0.5 * (a + b);
                        if patch.off(edge.at(m)) <= level {
                            a = m;
                        } else {
                            b = m;
                        }
                    }
                    let got = head.reached / per;
                    let ends = if sine > 0.8 {
                        got <= a * 1.000_01 && patch.off(edge.at(got)) >= band().escalate()
                    } else {
                        (0.999 * a..=a * 1.000_01).contains(&got)
                    };
                    if !ends {
                        short.push(format!(
                            "{what} {r:?} sine {sine}: {got:e} of {a:e} {:?}",
                            head.stop
                        ));
                    }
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
    let (curve, per) = edge.curve();
    let at = |x: f64| Interval::from_bounds(x, x);
    let piece = NearPiece::Span(Box::new((curve, (at(0.0), at(len * per)))));
    let stored = body.face(face).unwrap().surface().unwrap();
    let surface = geom_core::scalar_map::Reads::read_brackets(stored);
    near_region_lifted(
        body,
        face,
        (stored, &surface, &lift_boundary(body, face)),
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
///   under a quarter of that, undecided over it, where the reach check
///   refuses (it refuses a set in one piece: any ball cuts a ring torus
///   in one piece, so the check costs a reading there and guards none);
/// - a cone's apex inside a cap of one nappe, the piece over the apex:
///   undecided at a reach past its height, where the ball holds points
///   of the other nappe, which no trim parts from the cap; `Inside`
///   under it.
///
/// Red where the reach check is dropped (the torus), or the cone's
/// height is not held to the reach (the apex, read `Inside` over points
/// off the face).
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
    for (reach, want) in [(2e-4, Inside), (3e-4, Undecided)] {
        assert_eq!(
            placed((&body, face), &ring, 1e-4, reach, uv),
            want,
            "at a thin ring's inner equator, at {reach}"
        );
    }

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
}

/// **No carrier point within a placed set's reach lies on the other
/// side**, over random pieces at every scale from the band to the face,
/// beside a side, a corner or the middle of a rectangle on each
/// carrier: each point is sampled in the piece's ball, put on the
/// carrier, and read against the rectangle by its closed form.
#[test]
fn no_sampled_point_of_a_placed_set_lies_across_the_trim() {
    let mut rng = test_utils::fuzz::start("surface_stratum_sampled");
    let replay = test_utils::fuzz::replay();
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
    for patch in [SPHERE, polar, TORUS, inner, CONE, tipped] {
        let patch = posed(patch, Pose::turned());
        let (body, faces) = patch.body::<f64>();
        let rest = !matches!(patch.kind, Kind::Cone(_));
        // Pieces placed inside and outside the face asked, and points read.
        let mut counts = [0usize; 3];
        for k in 0..test_utils::fuzz::scaled(60) {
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
                || matches!(patch.kind, Kind::Sphere(_)) && uv.1 >= FRAC_PI_2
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
            let (curve, per) = edge.curve();
            let at = |x: f64| Interval::from_bounds(x, x);
            let piece = NearPiece::Span(Box::new((curve, (at(0.0), at(len * per)))));
            let surface = geom_core::scalar_map::Reads::read_brackets(&patch.surface::<f64>());
            let Some(farthest) = piece_farthest_from_carrier(&surface, &piece) else {
                continue;
            };
            let within = farthest * rng.log_uniform(1.0, 20.0);
            let foot = patch.chart(edge.at(0.5 * len));
            for (face, inside) in [(faces[0], true), (faces[1], false)] {
                if !(inside || rest) {
                    continue;
                }
                let got = placed((&body, face), &edge, len, within, foot);
                let holds = match got {
                    CellRegion::Undecided => continue,
                    CellRegion::Inside => {
                        counts[0] += 1;
                        inside
                    }
                    CellRegion::Outside => {
                        counts[1] += 1;
                        !inside
                    }
                };
                for _ in 0..40 {
                    let c = edge.at(rng.range(0.0, len));
                    let d = Vec3::new(
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                    );
                    let (u, v) = patch.chart(c + d * within);
                    let y = patch.jet(u, v).0;
                    if (y - c).norm() > within {
                        continue;
                    }
                    counts[2] += 1;
                    assert_eq!(
                        patch.holds(y),
                        holds,
                        "piece {k}: {got:?} on {patch:?}, {edge:?} over {len:e} at {within:e}: \
                         {y:?} at {:?}; {replay}",
                        patch.chart(y)
                    );
                }
            }
        }
        println!(
            "SAMPLED\t{:?}\tinside {}\toutside {}\tpoints {}",
            patch.kind, counts[0], counts[1], counts[2]
        );
    }
}

/// Reviewer probes of PR 9896 (not rows of the unit).
mod review_probes {
    use super::*;
    use crate::cell_region::cell_region;

    fn region(
        (body, face): (&Body<f64>, FaceKey),
        edge: &Leaving,
        len: f64,
        within: f64,
        uv: (f64, f64),
    ) -> CellRegion {
        placed((body, face), edge, len, within, uv)
    }

    /// Feet of `p` on the double cone (both generator lines of its
    /// meridian plane), as points.
    fn cone_feet(patch: &Patch, a: f64, p: Point3<f64>) -> Vec<Point3<f64>> {
        let [x, y, h] = patch.pose.local(p);
        let rho = x.hypot(y);
        let (cu, su) = if rho > 0.0 {
            (x / rho, y / rho)
        } else {
            (1.0, 0.0)
        };
        let (s, c) = a.sin_cos();
        let mut out = Vec::new();
        // the meridian plane's two lines through the apex: direction (±s, c) in (rho signed, h)
        for sg in [1.0, -1.0] {
            let t = rho * sg * s + h * c;
            out.push(patch.pose.at([sg * t * s * cu, sg * t * s * su, t * c]));
        }
        out
    }

    #[test]
    fn probe_cone_sampled() {
        let mut rng = test_utils::fuzz::start("review_cone_sampled");
        let mut wrong = Vec::new();
        for a in [0.05, 0.3, 0.5, 1.0, 1.45, 1.55] {
            for v in [(0.5, 1.5), (0.0, 1.5), (1e-6, 1e-3)] {
                for pose in [Pose::as_built(), Pose::turned()] {
                    let patch = Patch {
                        kind: Kind::Cone(a),
                        pose,
                        u: (0.25, 1.25),
                        v,
                    };
                    let (body, faces) = patch.body::<f64>();
                    let mut counts = [0usize; 4];
                    for k in 0..test_utils::fuzz::scaled(150) {
                        let vmax = v.1;
                        let sv = match rng.below(4) {
                            0 => rng.log_uniform(1e-9, vmax),
                            1 => -rng.log_uniform(1e-9, vmax),
                            _ => rng.range(-0.3 * vmax, 1.3 * vmax),
                        };
                        let su = rng.range(-0.3, 1.8);
                        let (p0, [_, _, n]) = patch.jet(su, sv);
                        let off = if rng.below(2) == 0 {
                            0.0
                        } else {
                            rng.log_uniform(1e-10, 0.5 * vmax)
                                * if rng.below(2) == 0 { -1.0 } else { 1.0 }
                        };
                        let d = Vec3::new(
                            rng.range(-1.0, 1.0),
                            rng.range(-1.0, 1.0),
                            rng.range(-1.0, 1.0),
                        );
                        if d.norm() < 0.1 {
                            continue;
                        }
                        let edge = Leaving {
                            p: p0 + n * off,
                            t: d * (1.0 / d.norm()),
                            c: None,
                        };
                        let len = rng.log_uniform(1e-9, vmax);
                        let (curve, per) = edge.curve();
                        let at = |x: f64| Interval::from_bounds(x, x);
                        let piece = NearPiece::Span(Box::new((curve, (at(0.0), at(len * per)))));
                        let surface =
                            geom_core::scalar_map::Reads::read_brackets(&patch.surface::<f64>());
                        let Some(farthest) = piece_farthest_from_carrier(&surface, &piece) else {
                            counts[3] += 1;
                            continue;
                        };
                        let within = farthest * rng.log_uniform(1.0, 20.0)
                            + if rng.below(3) == 0 {
                                rng.log_uniform(1e-9, vmax)
                            } else {
                                0.0
                            };
                        // station: a foot of the piece's middle
                        let mid = edge.at(0.5 * len);
                        let feet = cone_feet(&patch, a, mid);
                        let foot = feet[rng.below(2)];
                        let uv = patch.chart(foot);
                        let got = region((&body, faces[0]), &edge, len, within, uv);
                        let want_in = match got {
                            CellRegion::Undecided => continue,
                            CellRegion::Inside => {
                                counts[0] += 1;
                                true
                            }
                            CellRegion::Outside => {
                                counts[1] += 1;
                                false
                            }
                        };
                        for _ in 0..80 {
                            let c = edge.at(rng.range(0.0, len));
                            let d = Vec3::new(
                                rng.range(-1.0, 1.0),
                                rng.range(-1.0, 1.0),
                                rng.range(-1.0, 1.0),
                            );
                            for y in cone_feet(&patch, a, c + d * within) {
                                if (y - c).norm() > within || patch.off(y) > 1e-12 {
                                    continue;
                                }
                                counts[2] += 1;
                                if patch.holds(y) != want_in {
                                    wrong.push(format!("a {a} v {v:?} piece {k}: {got:?} {edge:?} len {len:e} within {within:e} uv {uv:?}: {y:?} chart {:?}", patch.chart(y)));
                                    break;
                                }
                            }
                        }
                    }
                    println!(
                        "CONE\ta {a}\tv {v:?}\tinside {}\toutside {}\tpoints {}\tnofar {}",
                        counts[0], counts[1], counts[2], counts[3]
                    );
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong: {:#?}",
            wrong.len(),
            &wrong[..wrong.len().min(5)]
        );
    }

    #[test]
    fn probe_cone_belt() {
        let (cone, tip) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());
        let nappe = Patch {
            kind: Kind::Cone(0.5),
            u: (-PI, PI),
            v: (0.0, 1.0 / 0.5_f64.cos()),
            ..SPHERE
        };
        for (x, h0, len, within, sh) in [
            (0.0, 0.3, 0.1, 0.25, 0.35),
            (0.01, 0.3, 0.1, 0.25, 0.35),
            (0.01, 0.3, 0.1, 0.2, 0.35),
            (0.01, 0.6, 0.1, 0.5, 0.65),
            (0.01, 0.3, 0.1, 0.29, 0.35),
            (0.01, 0.3, 0.1, 0.31, 0.35),
            (0.01, -0.4, 0.1, 0.25, -0.35),
            (0.02, 0.35, 1e-4, 0.25, 0.35),
            (0.02, 0.35, 1e-4, 0.3, 0.35),
            (0.02, 0.35, 1e-4, 0.36, 0.35),
            (0.02, 0.8, 1e-4, 0.5, 0.8),
            (0.02, 0.35, 1e-4, 0.17, 0.35),
        ] {
            let edge = Leaving {
                p: Point3::new(x, 0.0, h0),
                t: Vec3::unit_z(),
                c: None,
            };
            let uv = (0.3, sh / 0.5_f64.cos());
            let got = region((&cone, tip), &edge, len, within, uv);
            {
                let (curve, per) = edge.curve();
                let at = |x: f64| Interval::from_bounds(x, x);
                let piece = NearPiece::Span(Box::new((curve, (at(0.0), at(len * per)))));
                let stored = cone.face(tip).unwrap().surface().unwrap();
                let surface = geom_core::scalar_map::Reads::read_brackets(stored);
                println!(
                    "  farthest {:?} station {:?}",
                    piece_farthest_from_carrier(&surface, &piece),
                    surface.eval_at(uv.0, uv.1)
                );
            }
            // belt? the ball about the middle holds the antipodal azimuth's point at its height
            let hm = h0 + 0.5 * len;
            let anti = Point3::new(-hm * 0.5_f64.tan(), 0.0, hm);
            let belt = (anti - edge.at(0.5 * len)).norm() < within;
            println!("BELT\tx {x}\th0 {h0}\tlen {len}\twithin {within}\tbelt {belt}\t{got:?}");
            if got != CellRegion::Undecided {
                let mut rng = test_utils::fuzz::start("review_belt");
                let (mut n, mut bad, mut far) = (0, 0, 0);
                for _ in 0..4000 {
                    let c = edge.at(rng.range(0.0, len));
                    let d = Vec3::new(
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                    );
                    for y in cone_feet(&nappe, 0.5, c + d * within) {
                        if (y - c).norm() > within {
                            continue;
                        }
                        n += 1;
                        if y.x < -0.1 {
                            far += 1;
                        }
                        if nappe.holds(y) != (got == CellRegion::Inside) {
                            bad += 1;
                        }
                    }
                }
                println!("  sampled {n} far-side {far} bad {bad}");
                assert_eq!(bad, 0);
            }
            let _ = &nappe;
        }
    }

    #[test]
    fn probe_cells_at_the_trim() {
        let eps = band().zero();
        let old = std::env::var("PROBE_OLD_BAND").is_ok();
        let polar = Patch {
            v: (0.5, FRAC_PI_2),
            ..SPHERE
        };
        let inner = Patch {
            v: (PI - 0.5, PI + 0.5),
            kind: Kind::Torus(0.3, 0.2),
            ..SPHERE
        };
        let mut patches = vec![
            ("sphere", SPHERE),
            ("polar", polar),
            ("torus", TORUS),
            ("inner", inner),
        ];
        for a in [0.05, 0.5, 1.5, 1.57] {
            patches.push((
                "cone",
                Patch {
                    kind: Kind::Cone(a),
                    ..CONE
                },
            ));
            patches.push((
                "tipped",
                Patch {
                    kind: Kind::Cone(a),
                    v: (0.0, 1.5),
                    ..CONE
                },
            ));
        }
        let mut wrong = Vec::new();
        for (name, patch) in patches {
            for pose in [Pose::as_built(), Pose::turned()] {
                let patch = posed(patch, pose);
                let (body, faces) = patch.body::<f64>();
                let ((u0, u1), (v0, v1)) = (patch.u, patch.v);
                let (um, vm) = (0.5 * (u0 + u1), 0.5 * (v0 + v1));
                let mut tally = std::collections::BTreeMap::<(String, i64), [usize; 3]>::new();
                for (side, base, du, dv) in [
                    ("u0", (u0, vm), 1.0, 0.0),
                    ("u1", (u1, vm), -1.0, 0.0),
                    ("v0", (um, v0), 0.0, 1.0),
                    ("v1", (um, v1), 0.0, -1.0),
                    ("u0 low", (u0, v0 + 0.01 * (v1 - v0)), 1.0, 0.0),
                    ("v1 hi", (u1 - 0.01, v1), 0.0, -1.0),
                ] {
                    let p = patch.jet(base.0, base.1).0;
                    let per_u = (patch.jet(base.0 + 1e-6, base.1).0 - p).norm() / 1e-6;
                    let per_v = (patch.jet(base.0, base.1 + 1e-6).0 - p).norm() / 1e-6;
                    if (du != 0.0 && per_u < 1e-3) || (dv != 0.0 && per_v < 1e-3) {
                        continue;
                    }
                    for k in [0.3, 0.8, 1.2, 2.0, 5.0, 9.0, 12.0, 30.0, 1e3] {
                        for sign in [1.0, -1.0] {
                            let d = sign * k * eps;
                            let c = (base.0 + du * d / per_u, base.1 + dv * d / per_v);
                            if matches!(patch.kind, Kind::Cone(_)) && c.1 <= 0.0 {
                                continue;
                            }
                            if matches!(patch.kind, Kind::Sphere(_)) && c.1 >= FRAC_PI_2 {
                                continue;
                            }
                            let w = 1e-13;
                            for (fi, face) in faces.iter().enumerate() {
                                if fi == 1 && matches!(patch.kind, Kind::Cone(_)) {
                                    continue;
                                }
                                let got = cell_region(
                                    &body,
                                    *face,
                                    (c.0 - w, c.0 + w),
                                    (c.1 - w, c.1 + w),
                                    band(),
                                );
                                let truth = (sign > 0.0) == (fi == 0);
                                let slot = tally
                                    .entry((format!("{side}"), (k * 10.0) as i64))
                                    .or_default();
                                match got {
                                    CellRegion::Undecided => slot[2] += 1,
                                    CellRegion::Inside => {
                                        slot[0] += 1;
                                        if !truth {
                                            wrong.push(format!("{name} {patch:?} {side} k {k} sign {sign} face {fi}: Inside"));
                                        }
                                    }
                                    CellRegion::Outside => {
                                        slot[1] += 1;
                                        if truth {
                                            wrong.push(format!("{name} {patch:?} {side} k {k} sign {sign} face {fi}: Outside"));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let line: Vec<String> = tally
                    .iter()
                    .map(|((s, k), t)| format!("{s}@{}:{}{}{}", *k as f64 / 10.0, t[0], t[1], t[2]))
                    .collect();
                println!(
                    "CELLS old={old}\t{name}\t{:?}\t{}",
                    patch.kind,
                    line.join(" ")
                );
            }
        }
        // singular cells
        let (cap, pole_face) = crate::test_support_fixtures::sphere_cap(0.5, tol());
        for (what, u, v) in [
            ("pole cell", (0.1, 0.2), (-FRAC_PI_2, -FRAC_PI_2 + 1e-3)),
            ("pole tiny", (0.1, 0.2), (-FRAC_PI_2, -FRAC_PI_2 + 1e-12)),
            (
                "pole whole turn",
                (0.0, TAU),
                (-FRAC_PI_2, -FRAC_PI_2 + 1e-3),
            ),
            ("seam 0", (-0.01, 0.01), (-1.0, -0.99)),
            ("seam pi", (PI - 0.01, PI + 0.01), (-1.0, -0.99)),
            ("seam tau", (TAU - 0.01, TAU + 0.01), (-1.0, -0.99)),
            (
                "rim in 2e-9",
                (0.3, 0.3 + 1e-13),
                (0.5_f64.asin() - 2.3e-9 - 1e-13, 0.5_f64.asin() - 2.3e-9),
            ),
            (
                "rim out 2e-9",
                (0.3, 0.3 + 1e-13),
                (0.5_f64.asin() + 2.3e-9, 0.5_f64.asin() + 2.3e-9 + 1e-13),
            ),
        ] {
            println!(
                "SING old={old}\tsphere cap\t{what}\t{:?}",
                cell_region(&cap, pole_face, u, v, band())
            );
        }
        for a in [0.5_f64, 1.5, 1.57, 1.5707] {
            let z = 0.01;
            let (cone, tip) = crate::test_support_fixtures::cone_cap(a, z, tol());
            let rim = z / a.cos();
            for s in [
                3e-9,
                1.5e-8,
                1e-7,
                1e-6,
                1e-4,
                0.5 * rim,
                rim - 2.5e-9,
                rim + 2.5e-9,
                rim - 2.5e-8,
                rim + 2.5e-8,
            ] {
                for sg in [1.0, -1.0] {
                    let v = if sg > 0.0 {
                        (s, s + 1e-13)
                    } else {
                        (-s - 1e-13, -s)
                    };
                    let got = cell_region(&cone, tip, (0.3, 0.3 + 1e-13), v, band());
                    let truth = sg > 0.0 && s < rim;
                    let bad = matches!(
                        (got, truth),
                        (CellRegion::Inside, false) | (CellRegion::Outside, true)
                    );
                    println!(
                        "SING old={old}\tcone cap a {a}\tslant {:e} h {:e}\t{got:?}{}",
                        sg * s,
                        sg * s * a.cos(),
                        if bad { " WRONG" } else { "" }
                    );
                    if bad {
                        wrong.push(format!("cone cap a {a} slant {}: {got:?}", sg * s));
                    }
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong: {:#?}",
            wrong.len(),
            &wrong[..wrong.len().min(8)]
        );
    }

    /// Directed: sets on a cone cap (apex inside the face, no trim near it)
    /// that hold points of the mirror nappe must not be placed.
    #[test]
    fn probe_cone_sets_across_the_apex() {
        let (cone, tip) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());
        let nappe = Patch {
            kind: Kind::Cone(0.5),
            u: (-PI, PI),
            v: (0.0, 1.0 / 0.5_f64.cos()),
            ..SPHERE
        };
        let mut bad = Vec::new();
        // a generator through the apex: from slant -0.01 to 0.03, station at its middle (slant 0.01)
        let (p, [_, dv, _]) = nappe.jet(0.3, 0.01);
        let through = Leaving {
            p: p - dv * 0.02,
            t: dv,
            c: None,
        };
        for within in [1e-3, 1e-4, 5e-3] {
            let got = region((&cone, tip), &through, 0.04, within, (0.3, 0.01));
            println!("APEX\tgenerator through the apex\twithin {within}\t{got:?}");
            if got != CellRegion::Undecided {
                bad.push(format!("through {within} {got:?}"));
            }
        }
        // the same generator kept on one nappe: slant 0.005..0.03
        let kept = Leaving {
            p: p - dv * 0.005,
            t: dv,
            c: None,
        };
        println!(
            "APEX\tgenerator on one nappe\t{:?}",
            region((&cone, tip), &kept, 0.025, 1e-3, (0.3, 0.01))
        );
        // a short piece 2e-3 up the nappe, its station far up it: the set read is as wide as the station is far
        let near = Leaving {
            p: nappe.jet(0.3, 2e-3).0,
            t: dv,
            c: None,
        };
        for sv in [2.2e-3, 0.01, 0.05, 0.3] {
            let got = region((&cone, tip), &near, 1e-4, 1e-3, (0.3, sv));
            println!("APEX\tshort piece at 2e-3, station at slant {sv}\t{got:?}");
            if sv > 5e-3 && got != CellRegion::Undecided {
                bad.push(format!("station {sv} {got:?}"));
            }
        }
        // a chord below the apex plane to above it, near the axis, short
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// The apex row's table: a line leaving the apex of the tipped patch over its middle.
    #[test]
    fn probe_apex_row_table() {
        let tipped = Patch {
            u: (-1.4, 1.4),
            v: (0.0, 1.5),
            ..CONE
        };
        let (body, [face, _]) = tipped.body::<f64>();
        for sine in [0.1, 0.5, 0.8] {
            let edge = tipped.leaving((0.0, 0.0), FRAC_PI_2, sine, None);
            let (curve, per) = edge.curve();
            let head = head_on(&body, face, &curve, (0.0, 0.05 * per), band()).unwrap();
            let got = head.reached / per;
            println!(
                "APEXROW\tsine {sine}\thead ends {got:e}\toff there {:e}\t{:?}",
                tipped.off(edge.at(got)),
                head.stop
            );
        }
    }
}
