//! **A torus face whose edges stand off its torus reads no wrong side**
//! ([`geom_brep::curve_pair::on_surface::OnSurface::meet`], "An edge off
//! its surface"): faces of a torus bounded by curves of another, within
//! the band of it in place, pose and radii ([`Own`]). What bounds the face
//! is each edge's foot on the torus, so a station's side is read off its
//! chart point against the foot's ([`chart`]).
//!
//! A leg read across an edge's plane crosses the face's torus where the
//! plane cuts it, `m/sin θ` from the edge at the angle `θ` between them,
//! for an edge `m` off. A station between the two is one the door cannot
//! place.

use super::tests::{region, turned, villarceau_frame};
use super::*;
use core::f64::consts::{PI, TAU};
use geom_core::{Interval, Point2, Real};

/// The band's top the rows read at, and how far the edges' torus is moved
/// under it.
const TOP: f64 = 1e-9;
const STAND: f64 = 0.9 * TOP;

/// The band a trim certified within `top` of its face is read at.
fn placed(top: f64) -> Band {
    Band::new(top / 2.0, top).unwrap()
}

/// The torus a face's edges lie on: about `origin`, its axis turned by
/// `tilt` from the face's toward `x`.
#[derive(Clone, Copy, Debug)]
struct Own {
    origin: Vec3<f64>,
    tilt: f64,
    big: f64,
    small: f64,
}

impl Own {
    fn along(&self, v: Vec3<f64>) -> Vec3<f64> {
        let (s, c) = self.tilt.sin_cos();
        Vec3::new(c * v.x + s * v.z, v.y, c * v.z - s * v.x)
    }

    fn at(&self, v: Vec3<f64>) -> Point3<f64> {
        Point3::origin() + self.origin + self.along(v)
    }

    fn circle(
        &self,
        (centre, axis, seam): (Vec3<f64>, Vec3<f64>, Vec3<f64>),
        radius: f64,
    ) -> geom::Curve3<f64> {
        geom::Curve3::circle(
            self.at(centre),
            self.along(axis),
            geom_core::Size::fixture(radius),
            self.along(seam),
        )
    }
}

/// The torus `(big, small)` itself, then moved by `STAND` either way in
/// each of its places and radii, a turn at the arm of its outer equator.
fn owns(big: f64, small: f64) -> Vec<(String, Own)> {
    let on = Own {
        origin: Vec3::zero(),
        tilt: 0.0,
        big,
        small,
    };
    let mut out = vec![("exact".to_owned(), on)];
    for s in [STAND, -STAND] {
        let shift = |x, y, z| Own {
            origin: Vec3::new(x, y, z) * s,
            ..on
        };
        out.extend(
            [
                (
                    "tube",
                    Own {
                        small: small + s,
                        ..on
                    },
                ),
                ("major", Own { big: big + s, ..on }),
                ("along x", shift(1.0, 0.0, 0.0)),
                ("along y", shift(0.0, 1.0, 0.0)),
                ("along z", shift(0.0, 0.0, 1.0)),
                (
                    "tilt",
                    Own {
                        tilt: s / (big + small),
                        ..on
                    },
                ),
            ]
            .map(|(name, own)| (format!("{name} by {s:e}"), own)),
        );
    }
    out
}

/// The chart point of `p`'s foot on the torus of major radius `big`.
fn chart(big: f64, p: Point3<f64>) -> (f64, f64) {
    let rho = p.x.hypot(p.y);
    (p.y.atan2(p.x), p.z.atan2(rho - big))
}

/// How far `at` stands from the foot of `curve` by the parameter `t`, on
/// `region`'s torus of major radius `big`.
fn from_foot(
    region: &TorusFaceRegion<f64>,
    big: f64,
    curve: &geom::Curve3<f64>,
    t: f64,
    (u, v): (f64, f64),
) -> f64 {
    let surface = region.charted.surface();
    let p = surface.eval(u, v);
    let off = |t: f64| {
        let (u, v) = chart(big, curve.eval(t));
        (surface.eval(u, v) - p).norm()
    };
    let (mut lo, mut hi) = (t - 1e-4, t + 1e-4);
    for _ in 0..80 {
        let third = (hi - lo) / 3.0;
        let (a, b) = (lo + third, hi - third);
        if off(a) < off(b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    off(0.5 * (lo + hi))
}

fn edge(carrier: geom::Curve3<f64>, (t0, t1): (f64, f64), forward: bool) -> Edge<f64> {
    RegionEdge {
        edge: crate::EdgeKey::default(),
        r#loop: crate::entity::LoopKey::default(),
        cycle: 0,
        carrier,
        t0,
        t1,
        turn: crate::region::fixture_turn(t0, t1),
        forward,
        slit: false,
    }
}

/// `region` at the interval scalar.
fn enclosed(region: &TorusFaceRegion<f64>) -> TorusFaceRegion<Interval> {
    let lift = Interval::from_f64;
    let surface = region.charted.surface();
    let edges = region.edges.iter().map(|e| RegionEdge {
        edge: e.edge,
        r#loop: e.r#loop,
        cycle: e.cycle,
        carrier: e.carrier.fixture_at(geom_core::lift::Embed),
        t0: lift(e.t0),
        t1: lift(e.t1),
        turn: crate::region::fixture_turn_interval(e.t0, e.t1),
        forward: e.forward,
        slit: e.slit,
    });
    TorusFaceRegion::on(
        Charted::record(
            Default::default(),
            &surface.fixture_at(geom_core::lift::Embed),
        ),
        region.sense,
        edges.collect(),
    )
}

/// The door's answer at each scalar, at `Interval` where it answers at
/// `f64`: an enclosure decides no margin that its point leaves in band.
fn both(
    (region, twin): (&TorusFaceRegion<f64>, &TorusFaceRegion<Interval>),
    (u, v): (f64, f64),
    band: Band,
) -> impl Iterator<Item = (&'static str, Option<bool>)> {
    let p = region.charted.surface().eval(u, v);
    let at = region.contains(p, band).ok().flatten();
    let enclosing = at.map(|_| {
        let p = p.map(Interval::from_f64);
        ("Interval", twin.contains(p, band).ok().flatten())
    });
    core::iter::once(("f64", at)).chain(enclosing)
}

/// **The patch beside a spiric arc about the inner equator**, on the torus
/// `(3, 1)`: the arc of the section by the plane `offset` from the axis
/// over the minor angles `over`, two parallels and the meridian at
/// `far`, all curves of the torus `own`.
struct Patch {
    offset: f64,
    /// Whether the face lies past the arc in the azimuth, or before it.
    past: bool,
    over: (f64, f64),
    own: Own,
}

const WIDE: (f64, f64) = (PI - 0.5, PI + 0.5);

impl Patch {
    fn arc(&self) -> geom::Curve3<f64> {
        geom::Curve3::spiric(
            self.own.at(Vec3::zero()),
            self.own.along(Vec3::new(0.0, 0.0, 1.0)),
            self.own.along(Vec3::new(1.0, 0.0, 0.0)),
            geom::RingTorus::fixture(self.own.big, self.own.small, geom_core::Tol::witness()),
            self.offset,
            Band::new(1e-9, 1e-8).unwrap(),
        )
        .unwrap()
    }

    /// The azimuth of the arc's foot at the minor angle `v`. The arc's own
    /// parameter is its minor angle on its own torus, `v` but for the move.
    fn azimuth(&self, v: f64) -> f64 {
        let arc = self.arc();
        let t = (0..4).fold(v, |t, _| t + v - chart(3.0, arc.eval(t)).1.rem_euclid(TAU));
        chart(3.0, arc.eval(t)).0
    }

    fn far(&self) -> f64 {
        if self.past { 2.0 } else { -1.0 }
    }

    fn region(&self) -> TorusFaceRegion<f64> {
        let (v0, v1) = self.over;
        let (big, small) = (self.own.big, self.own.small);
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let parallel = |v: f64, forward| {
            let rho = big + small * v.cos();
            let us = ((self.offset / rho).acos(), self.far());
            let circle = self.own.circle((z * (small * v.sin()), z, x), rho);
            edge(circle, (us.0.min(us.1), us.0.max(us.1)), forward)
        };
        let radial = Vec3::new(self.far().cos(), self.far().sin(), 0.0);
        let meridian = self
            .own
            .circle((radial * big, radial.cross(z), radial), small);
        region(
            3.0,
            1.0,
            vec![
                parallel(v0, true),
                edge(meridian, (v0, v1), self.past),
                parallel(v1, false),
                edge(self.arc(), (v0, v1), !self.past),
            ],
        )
    }
}

/// **Beside a spiric arc**: stations `1.3` to `60` tops of the band from
/// the arc along a parallel, on both sides of it, with the face on either
/// side. No station past the band from the arc's foot is placed on the
/// wrong side at either scalar, however near the arc's plane stands to
/// tangent. A station past the plane's section too, `m/sin θ` from the
/// arc, is placed, and by an arc on the torus every station.
///
/// Mutants: the meeting's reach dropped (a wrong side at `1.9`, `2.2`
/// tops off); the reach as the root's own distance from the edge at its
/// parameter; the reach as the stand without the angle.
#[test]
fn a_station_beside_a_spiric_arc_off_its_torus_reads_no_wrong_side() {
    let band = placed(TOP);
    for offset in [1.0, 1.9, 1.98, 1.995, 1.9999] {
        for (i, (pose, own)) in owns(3.0, 1.0).into_iter().enumerate() {
            let past = i % 2 == 0;
            let patch = Patch {
                offset,
                past,
                over: WIDE,
                own,
            };
            let region = patch.region();
            let twin = enclosed(&region);
            let arc = patch.arc();
            for t in [PI, PI + 0.03, PI - 0.2] {
                let (u, v) = chart(3.0, arc.eval(t));
                for k in [1.3, 2.2, 6.1, 11.9, 20.0, 60.0] {
                    for side in [1.0, -1.0] {
                        let at = (u + side * k * TOP / (3.0 + v.cos()), v);
                        let far = from_foot(&region, 3.0, &arc, t, at);
                        if far <= TOP {
                            continue;
                        }
                        let want = Some((side > 0.0) == past);
                        // The section stands `m·cot θ` along the torus from
                        // the arc's foot, for an edge `m` off; twice that
                        // and the band's top is clear of both.
                        let sin = (1.0 - (offset / (3.0 + v.cos())).powi(2)).sqrt();
                        let clear = far
                            > if i == 0 {
                                2.0 * TOP
                            } else {
                                (1.8 / sin + 2.0) * TOP
                            };
                        for (scalar, got) in both((&region, &twin), at, band) {
                            let what = format!(
                                "offset {offset}, past {past}, {pose}, {scalar}, {k} off at {t}"
                            );
                            assert!(got.is_none() || got == want, "{what}: {got:?}");
                            assert!(!clear || got == want, "{what}: not placed");
                        }
                    }
                }
            }
        }
    }
}

/// **A leg whose extreme over the edge's plane is inside the edge's stand
/// is set aside, whether it meets the plane or not**: meridians about the
/// arc's middle whose height over the arc's plane at the inner equator is
/// `h`, against an arc `0.9` tops off its torus, read at a band far under
/// that. Within the stand the arc's foot may cross the leg twice where
/// the plane misses it, or not at all where the plane crosses it twice.
/// Past it on one side the leg misses the arc, and on the other it
/// crosses twice.
///
/// Mutant: the extreme's decision dropped, which reads a miss at `−0.5`.
#[test]
fn a_leg_whose_extreme_is_inside_the_stand_is_set_aside() {
    let band = placed(TOP / 100.0);
    for (pose, own) in owns(3.0, 1.0) {
        if !pose.starts_with("tube") {
            continue;
        }
        let patch = Patch {
            offset: 1.9,
            past: true,
            over: WIDE,
            own,
        };
        let region = patch.region();
        let arc = region.edges[3].clone();
        // The meridian at azimuth `u` stands `ρ·cos u − offset` over the
        // plane at the inner equator, where it stands least.
        for (h, want) in [
            (0.5, None),
            (-0.5, None),
            (0.95, Some(0)),
            (3.0, Some(0)),
            (-0.95, Some(2)),
            (-3.0, Some(2)),
        ] {
            let u = ((1.9 + h * TOP) / 2.0).acos();
            let foot = QueryFoot::of_chart(region.charted.surface(), Point2::new(u, 0.3));
            let leg = region.meridian(foot, true).unwrap();
            let got = region::landings(&region, &arc, &leg, band);
            match want {
                None => assert!(
                    matches!(&got, Err(crate::ray_walk::RayFault::InBand(_))),
                    "{pose}, extreme {h}: {got:?}"
                ),
                Some(n) => assert_eq!(
                    got.as_ref().map(Vec::len).ok(),
                    Some(n),
                    "{pose}, extreme {h}: {got:?}"
                ),
            }
        }
    }
}

/// **A leg past the corner a section leaves open is set aside**: meridian
/// legs by the corner of the arc and its first parallel, `0.1` round from
/// the inner equator, the arc's other end `0.3` round the other way. The
/// section stands some nine tops off the arc there, so a leg may cross
/// the arc just inside its end where the section's parameter reads past
/// it. Such a leg would enter the face unseen and read a station before
/// it as in the face where it leaves by the arc's far part. No station on
/// such a leg reads a wrong side, and the face on its torus places each
/// clear of the arc.
///
/// Mutant: the parameter's place read at the root alone.
#[test]
fn a_leg_by_an_edges_end_reads_no_wrong_side() {
    let band = placed(TOP);
    for (i, (pose, own)) in owns(3.0, 1.0).into_iter().enumerate() {
        for past in [true, false] {
            let patch = Patch {
                offset: 1.995,
                past,
                over: (PI - 0.1, PI + 0.3),
                own,
            };
            let region = patch.region();
            let twin = enclosed(&region);
            let (v0, v1) = patch.over;
            let corner = patch.azimuth(v0);
            for k in [-12.0, -6.0, -4.0, -2.0, 2.0, 4.0, 6.0, 12.0] {
                let u = corner + k * TOP / (3.0 + v0.cos());
                for v in [PI - 0.6, PI, PI + 0.6] {
                    let side = (u > patch.azimuth(v)) == past;
                    let want = Some(side && v0 < v && v < v1);
                    for (scalar, got) in both((&region, &twin), (u, v), band) {
                        let what = format!("past {past}, {pose}, {scalar}, {k} by the corner, {v}");
                        assert!(got.is_none() || got == want, "{what}: {got:?}");
                        assert!(i > 0 || got == want, "{what}: not placed");
                    }
                }
            }
        }
    }
}

/// **A strip between two Villarceau circles off its torus reads no wrong
/// side**, and places every station a hundred tops off its edges where
/// the edges' planes are clear of tangent. Each circle's plane is tangent
/// to the torus `(2, 0.5)` at two points of the circle; stations stand
/// `k` tops off an edge either side, all along it and `1e-5` to `1e-2`
/// round from a tangency, where each a tenth of a millimetre off is
/// placed. On the torus itself every station `4` tops off, clear of the
/// tangencies, is placed.
///
/// Mutant: a root told to be on the edge's circle where it is at the
/// circle's radius to the band, which drops the edge's own by a tangency.
#[test]
fn a_villarceau_strip_off_its_torus_reads_no_wrong_side() {
    let band = placed(TOP);
    let (big, small) = (2.0_f64, 0.5_f64);
    let width = 0.7;
    // The plane is tangent where its circle meets its mirror: on the
    // seam's line through the axis, `cos θ` of the centre's offset.
    let tangencies = [(-small / big).asin(), PI + (small / big).asin()];
    let mut thetas: Vec<(f64, bool)> = (0..12)
        .map(|i| 0.13 + f64::from(i) * TAU / 12.0)
        .map(|t| (t, tangencies.iter().all(|c| (t - c).cos() < 0.95)))
        .collect();
    for c in tangencies {
        thetas.extend([1e-5, 1e-4, 1e-3, 1e-2].map(|d| (c + d, false)));
    }
    for (i, (pose, own)) in owns(big, small).into_iter().enumerate() {
        let (centre, axis, seam) = villarceau_frame(own.big, own.small);
        let circle = |phi: f64| {
            own.circle(
                (turned(phi, centre), turned(phi, axis), turned(phi, seam)),
                own.big,
            )
        };
        let sides = [(circle(0.0), true), (circle(width), false)];
        let edges = sides
            .clone()
            .map(|(c, forward)| edge(c, (0.0, TAU), forward));
        let strip = region(big, small, edges.to_vec());
        let twin = enclosed(&strip);
        for &(theta, open) in &thetas {
            for (curve, inward) in &sides {
                let (u, v) = chart(big, curve.eval(theta));
                for k in [1.5, 4.0, 20.0, 100.0, 2000.0, 1e5] {
                    for side in [1.0, -1.0] {
                        // A turn of the circle about the torus's axis by `φ`
                        // moves its points across it by `φ·ρ·sin` of the
                        // angle between, which is `r/R` all along it.
                        let at = (u + side * k * TOP / small, v);
                        if from_foot(&strip, big, curve, theta, at) <= TOP {
                            continue;
                        }
                        let want = Some((side > 0.0) == *inward);
                        for (scalar, got) in both((&strip, &twin), at, band) {
                            let what =
                                format!("{pose}, {scalar}, {k} off at {theta}, inward {inward}");
                            assert!(got.is_none() || got == want, "{what}: {got:?}");
                            let clear = k
                                >= if !open {
                                    1e5
                                } else if i == 0 {
                                    4.0
                                } else {
                                    100.0
                                };
                            assert!(!clear || got == want, "{what}: not placed");
                        }
                    }
                }
            }
        }
    }
}
